import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { once } from 'node:events';
import { existsSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { createServer, request } from 'node:http';
import { pathToFileURL } from 'node:url';
import { chromium, expect } from '@playwright/test';

const [baselineUrl, candidateUrl, baselineBinary, candidateBinary, output, pairsArg, planPath] =
  process.argv.slice(2);
const pairs = Number(pairsArg ?? '4');
if (!output || !Number.isSafeInteger(pairs) || pairs < 1)
  throw new Error(
    'Usage: node benchmark.mjs BASELINE_URL CANDIDATE_URL BASELINE_BINARY CANDIDATE_BINARY REPORT [PAIRS] [PLAN.json]',
  );
if (existsSync(output)) throw new Error('Output must be a new path.');

const planBytes = planPath ? readFileSync(planPath) : null;
const plan = planBytes ? JSON.parse(planBytes) : {};
const here = (name) => new URL(name, planPath ? pathToFileURL(planPath) : import.meta.url);
const digest = (value) => createHash('sha256').update(value).digest('hex');
const fixtures = (
  plan.fixtures ?? [
    ['gengar-snow', '../solve-stream-parser/gengar-snow-request.json'],
    ['weighted-rain-sand', 'weighted-rain-sand-request.json'],
    ['doubles-control', '../solve-stream-parser/complete-request.json'],
  ]
).map(([name, path]) => {
  const bytes = readFileSync(here(path));
  return { name, path, sha256: digest(bytes), board: JSON.parse(bytes).board };
});

const viewport = { width: 390, height: 844 };
const config = {
  budget_ms: 30_000,
  sampling: {
    samples_per_cell: 1,
    max_turns: 256,
    seed: 1,
    threads: 1,
    policies: ['greedy', 'greedy'],
    confidence: 0.95,
  },
  solver: { iterations: 50_000, tolerance: 0.001, algorithm: 'alternating_rm_plus' },
};

const report = {
  status: 'in_progress',
  baseline_revision: readFileSync(here('baseline-revision.txt'), 'utf8').trim(),
  candidate_patch_sha256: digest(readFileSync(here('candidate.patch'))),
  ...(planBytes && { plan_sha256: digest(planBytes), network: plan.network }),
  binary_sha256: {
    baseline: digest(readFileSync(baselineBinary)),
    candidate: digest(readFileSync(candidateBinary)),
  },
  viewport,
  config,
  fixtures: fixtures.map(({ name, path, sha256 }) => ({ name, path, sha256 })),
  pairs,
  runs: [],
};

function save() {
  writeFileSync(output + '.tmp', JSON.stringify(report, null, 2) + '\n', { mode: 0o644 });
  renameSync(output + '.tmp', output);
}

function summarizeStream(body) {
  const summary = { result: null, checkpoints: [], progress: null, errors: [] };
  const records = body.split('\n\n');
  records.pop(); // The client can cancel while an incomplete event is in flight.
  for (const line of records) {
    if (!line.startsWith('data: ')) continue;
    const event = JSON.parse(line.slice(6));
    if (event.error) summary.errors.push(event.error);
    if (event.progress) summary.progress = event.progress;
    if (event.checkpoint) {
      const { coverage, provisional } = event.checkpoint;
      summary.checkpoints.push({
        coverage,
        gap: provisional.solution.nash_gap,
        strategy_value: provisional.solution.value,
      });
    }
    if (event.result) {
      const {
        actions,
        coverage,
        display_summary,
        matrix,
        provisional,
        runtime,
        solution,
        warnings,
      } = event.result;
      const displayed = solution ?? provisional?.solution;
      summary.result = {
        kind: solution ? 'full' : provisional ? 'provisional' : 'diagnostics',
        coverage,
        samples: matrix.samples,
        censored: matrix.truncations,
        runtime,
        nash_gap: displayed?.nash_gap ?? null,
        strategy_value: displayed?.value ?? null,
        confidence_upper_gap: event.result.nash_gap_upper_confidence_bound,
        warnings,
        ...(planBytes && {
          summary: Boolean(display_summary),
          dense_cells: matrix.cells.reduce((total, row) => total + row.length, 0),
          strategy_sha256: digest(JSON.stringify({ actions, coverage, solution, warnings })),
          terminal_event_bytes: Buffer.byteLength(line),
        }),
      };
    }
  }
  return { ...summary, bytes: Buffer.byteLength(body) };
}

async function captureServer(upstream) {
  const target = new URL(upstream);
  assert.equal(target.protocol, 'http:');
  assert.equal(target.hostname, '127.0.0.1');
  let capture;
  const server = createServer((req, res) => {
    const collect = req.url === '/api/solve-stream' ? capture : null;
    const chunks = [];
    const forward = request(
      {
        hostname: target.hostname,
        port: target.port,
        path: req.url,
        method: req.method,
        headers: req.headers,
      },
      (reply) => {
        res.writeHead(reply.statusCode, reply.headers);
        if (collect) reply.on('data', (chunk) => chunks.push(chunk));
        reply.on('error', () => res.destroy());
        reply.pipe(res);
      },
    );
    forward.on('error', () => res.destroy());
    res.on('close', () => {
      if (!res.writableFinished) forward.destroy();
      collect?.(chunks);
    });
    req.pipe(forward);
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  return {
    origin: 'http://127.0.0.1:' + server.address().port,
    watch: () => new Promise((resolve) => (capture = resolve)),
    close: () => server.close(),
  };
}

async function sample(browser, server, board) {
  const { origin } = server;
  const context = await browser.newContext({ viewport, reducedMotion: 'reduce' });
  try {
    const page = await context.newPage();
    if (plan.network) {
      const client = await context.newCDPSession(page);
      await client.send('Network.emulateNetworkConditions', { offline: false, ...plan.network });
    }
    await page.route('**/*', (route) =>
      route
        .request()
        .url()
        .startsWith(origin + '/')
        ? route.continue()
        : route.abort(),
    );
    await page.addInitScript((state) => {
      localStorage.setItem('vgc-gto-solver.workspace.v2', JSON.stringify(state));
    }, board);
    await page.goto(origin);
    const solve = page.getByRole('button', { name: 'Solve position' });
    await expect(solve).toBeEnabled({ timeout: 15_000 });
    await page.getByText('Advanced solver settings', { exact: false }).click();
    await page.getByLabel('Threads (0 = auto)').fill('1');
    await page.getByText('Advanced solver settings', { exact: false }).click();
    await page.evaluate(() => {
      const result = { first_solution_ms: null, first_solution_kind: null, done: null };
      window.evalResult = result;
      document.querySelector('.solve-button').addEventListener(
        'click',
        () => {
          const start = performance.now();
          let busy = false;
          const observer = new MutationObserver(() => {
            const heading = document.querySelector('.results h2')?.textContent ?? null;
            busy ||= Boolean(document.querySelector('.cancel-button'));
            if (
              result.first_solution_ms === null &&
              (heading === 'Solution' || heading === 'Provisional solution')
            ) {
              result.first_solution_ms = performance.now() - start;
              result.first_solution_kind = heading;
            }
            if (busy && document.querySelector('.solve-button:not(:disabled)')) {
              result.done = {
                elapsed_ms: performance.now() - start,
                heading,
                error: document.querySelector('.main-error')?.textContent?.trim() ?? null,
                toast: document.querySelector('.toast')?.textContent?.trim() ?? null,
                pairs:
                  document
                    .querySelector('.provisional-note strong, .diagnostic span')
                    ?.textContent?.trim() ?? null,
                document_width: document.documentElement.scrollWidth,
              };
              observer.disconnect();
            }
          });
          observer.observe(document.body, {
            subtree: true,
            childList: true,
            attributes: true,
            characterData: true,
          });
        },
        { once: true },
      );
    });
    const response = page.waitForResponse('**/api/solve-stream', { timeout: 38_000 });
    const capture = server.watch();
    await solve.click();
    const reply = await response;
    assert.deepEqual(reply.request().postDataJSON(), { board, config, anytime: true });
    if (plan.request_result_format)
      assert.equal(reply.request().headers()['vgc-result-format'], plan.request_result_format);
    await page.waitForFunction(() => window.evalResult.done, null, { timeout: 38_000 });
    const ui = await page.evaluate(() => window.evalResult);
    const body = Buffer.concat(await capture).toString('utf8');
    return { status: reply.status(), ui, stream: summarizeStream(body) };
  } finally {
    await context.close();
  }
}

const browser = await chromium.launch({
  executablePath: process.env.VGC_CHROMIUM ?? '/usr/bin/chromium',
});
const servers = {
  baseline: await captureServer(baselineUrl),
  candidate: await captureServer(candidateUrl),
};
save();
try {
  for (const arm of ['baseline', 'candidate']) {
    const warmup = await sample(browser, servers[arm], fixtures.at(-1).board);
    assert.equal(warmup.stream.result?.kind, 'full', JSON.stringify(warmup));
  }
  for (let pair = 1; pair <= pairs; pair++) {
    const order = pair % 2 ? ['baseline', 'candidate'] : ['candidate', 'baseline'];
    for (const fixture of fixtures) {
      for (const arm of order) {
        const record = { pair, fixture: fixture.name, arm };
        try {
          Object.assign(record, await sample(browser, servers[arm], fixture.board));
        } catch (error) {
          record.failure = String(error);
        }
        report.runs.push(record);
        save();
        const result = record.stream?.result;
        console.log(
          pair,
          fixture.name,
          arm,
          record.ui?.done.elapsed_ms.toFixed(1) ?? '—',
          result?.coverage?.sampled_pairs ?? '—',
          result?.censored ?? '—',
          result?.kind ?? record.failure ?? record.ui?.done.error ?? 'no SSE result',
        );
      }
    }
  }
  report.status = 'complete';
  save();
} finally {
  await browser.close();
  for (const server of Object.values(servers)) server.close();
}
