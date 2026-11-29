import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { stripTypeScriptTypes } from 'node:module';
import { join } from 'node:path';
import { chromium } from '@playwright/test';

const [scratch, capture, fixture, output] = process.argv.slice(2);
const arms = ['baseline', 'candidate'];
const source = Object.fromEntries(await Promise.all(arms.map(async (arm) => {
  const content = await readFile(join(scratch, `${arm}.ts`), 'utf8');
  return [arm, {
    js: stripTypeScriptTypes(content.replaceAll('import.meta.env.BASE_URL', '"/"')),
    sha256: sha(content),
  }];
})));
const data = await readFile(capture);
const records = data.toString().split('\n\n').filter((record) => record.startsWith('data: '));
const events = records.map((record) => JSON.parse(record.slice(6)));
const progress = events.filter((event) => event.progress).map((event) => event.progress);
const result = events.at(-1).result;
assert(result && progress.length);
const shape = [result.matrix.rows, result.matrix.columns];
const expected = sha(JSON.stringify({ progress, result }));
const server = createServer((req, res) => {
  if (req.url === '/') return res.end('<html></html>');
  if (req.url === '/capture') return res.end(data);
  const arm = req.url.slice(1);
  if (arms.includes(arm)) {
    res.setHeader('Content-Type', 'text/javascript');
    return res.end(source[arm].js);
  }
  res.writeHead(404).end();
});
await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
let browser;
try {
  browser = await chromium.launch({executablePath: process.env.CHROMIUM_PATH ?? '/usr/bin/chromium', args: ['--js-flags=--expose-gc']});
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }});
  await page.goto(`http://127.0.0.1:${server.address().port}`);
  const checks = await page.evaluate(async () => {
    const parsers = {};
    for (const arm of ['baseline', 'candidate']) parsers[arm] = (await import(`/${arm}`)).solveStream;
    const capture = new Uint8Array(await (await fetch('/capture')).arrayBuffer());
    const text = new TextEncoder();
    const solve = async (arm, bytes, chunkBytes) => {
      const orig = window.fetch;
      let offset = 0;
      window.fetch = async () => new Response(new ReadableStream({
        pull(controller) {
          if (offset >= bytes.length) return controller.close();
          controller.enqueue(bytes.subarray(offset, offset + chunkBytes));
          offset += chunkBytes;
        },
      }), { headers: { 'Content-Type': 'text/event-stream' } });
      const progress = [];
      const start = performance.now();
      let result;
      let error;
      try {
        result = await parsers[arm]({}, new AbortController().signal, (event) => progress.push(event));
      } catch (e) {
        error = e.message;
      } finally {
        window.fetch = orig;
      }
      return { elapsed_ms: performance.now() - start, progress, result, error };
    };
    window.runCapture = async (arm, chunkBytes) => {
      globalThis.gc?.();
      const { elapsed_ms, progress, result, error } = await solve(arm, capture, chunkBytes);
      if (error) throw Error(error);
      const digest = await crypto.subtle.digest('SHA-256', text.encode(JSON.stringify({ progress, result })));
      return { elapsed_ms, sha256: [...new Uint8Array(digest)].map((i) => i.toString(16).padStart(2, '0')).join('') };
    };
    const checks = [];
    for (const arm of ['baseline', 'candidate']) {
      for (const chunkBytes of [1, 2, 7, 64]) {
        const complete = await solve(arm, text.encode('comment\n\ndata: {"progress":{"covered":1}}\n\n\n\ndata: {"result":{"label":"Flabébé","text":"a\\n\\nb"}}\n\n'), chunkBytes);
        const streamedError = await solve(arm, text.encode('data: {"error":"future state"}\n\n'), chunkBytes);
        const missingResult = await solve(arm, text.encode('data: {"progress":{"covered":1}}\n\n'), chunkBytes);
        checks.push({ arm, chunkBytes, complete: { progress: complete.progress, result: complete.result }, error: streamedError.error, eof: missingResult.error });
      }
    }
    return checks;
  });
  for (const check of checks) {
    assert.deepEqual(check.complete, { progress: [{covered: 1}], result: { label: 'Flabébé', text: 'a\n\nb' } });
    assert.equal(check.error, 'future state');
    assert.equal(check.eof, 'The solver connection closed before returning a result.');
  }
  for (const arm of arms) {
    const warmup = await page.evaluate((arm) => window.runCapture(arm, 65536), arm);
    assert.equal(warmup.sha256, expected);
  }
  const trials = [];
  const configuration = [65536, 16384];
  for (const chunkBytes of configuration) {
    for (let pair = 0; pair < 5; pair += 1) {
      for (const arm of (pair % 2 === 0 ? arms : [...arms].reverse())) {
        const timing = await page.evaluate(({arm, chunkBytes}) => window.runCapture(arm, chunkBytes), {arm, chunkBytes});
        assert.equal(timing.sha256, expected);
        trials.push({ chunk_bytes: chunkBytes, pair, arm, ...timing });
        console.log(JSON.stringify(trials.at(-1)));
      }
    }
  }
  await writeFile(output, JSON.stringify({
    tested_source_sha256: Object.fromEntries(arms.map((arm) => [arm, source[arm].sha256])),
    capture: { bytes: data.length, sha256: sha(data), request_fixture: fixture, request_fixture_sha256: sha(await readFile(fixture)), shape, progress_events: progress.length, samples: result.matrix.samples, censored: result.matrix.truncations, solution_returned: Boolean(result.solution) },
    chromium: browser.version(),
    viewport_width: 390,
    checks,
    trials,
  }, null, 2) + '\n');
} finally {
  await browser?.close();
  server.close();
}

function sha(bytes) {
  return createHash('sha256').update(bytes).digest('hex');
}
