import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { gunzipSync, gzipSync } from 'node:zlib';
import { chromium, expect } from '@playwright/test';

const [origin, tracePath, requestPath, output] = process.argv.slice(2);
if (!output)
  throw new Error('Usage: node probe-full-payload.mjs SERVER TRACE.sse.gz REQUEST.json REPORT');

const requestText = readFileSync(requestPath, 'utf8');
const request = JSON.parse(requestText);
const recorded = gunzipSync(readFileSync(tracePath)).toString('utf8');
const events = recorded.trimEnd().split('\n\n');
const last = events.at(-1);
assert(last.startsWith('data: '));
const { result } = JSON.parse(last.slice(6));
const { matrix, solution } = result;
assert(solution && matrix.coverage_complete && matrix.truncations === 0);
assert(!result.reserves && !result.provisional);

// Use the same reductions as the workspace's in-memory Undo result.
const covered = result.coverage.sampled_pairs;
const outcomes = [0, 0, 0];
const worstCase = [Array(matrix.rows).fill(1), Array(matrix.columns).fill(1)];
matrix.cells.forEach((row, i) => {
  row.forEach((cell, j) => {
    const weight = (solution.player1[i] * solution.player2[j]) / cell.samples;
    outcomes[0] += weight * cell.wins;
    outcomes[1] += weight * cell.draws;
    outcomes[2] += weight * cell.losses;
    const payoff = matrix.payoff[i][j];
    worstCase[0][i] = Math.min(worstCase[0][i], payoff);
    worstCase[1][j] = Math.min(worstCase[1][j], 1 - payoff);
  });
});
const compactResult = {
  ...result,
  undoSummary: { covered, outcomes, worstCase },
  matrix: { ...matrix, cells: [], payoff: null },
};
const compact =
  [...events.slice(0, -1), 'data: ' + JSON.stringify({ result: compactResult })].join('\n\n') +
  '\n\n';

async function replay(browser, payload) {
  const viewport = { width: 390, height: 844 };
  const context = await browser.newContext({ viewport, reducedMotion: 'reduce' });
  try {
    const page = await context.newPage();
    await page.route('**/*', (route) =>
      route
        .request()
        .url()
        .startsWith(origin + '/')
        ? route.continue()
        : route.abort(),
    );
    await page.route('**/api/solve-stream', (route) =>
      route.fulfill({ status: 200, contentType: 'text/event-stream', body: payload }),
    );
    await page.addInitScript((board) => {
      localStorage.setItem('vgc-gto-solver.workspace.v2', JSON.stringify(board));
    }, request.board);
    await page.goto(origin);
    const solve = page.getByRole('button', { name: 'Solve position' });
    await expect(solve).toBeEnabled({ timeout: 15_000 });
    await solve.click();
    const panel = page.getByRole('region', { name: 'Solver results' });
    await expect(panel.getByRole('heading', { name: 'Solution', exact: true })).toBeVisible({
      timeout: 15_000,
    });
    await expect(solve).toBeEnabled();
    const players = [];
    for (const name of ['Player 1', 'Player 2']) {
      await panel.getByRole('button', { name, exact: true }).click();
      await panel.getByRole('button', { name: 'Show all actions' }).click();
      players.push(await panel.locator('.strategy-row').allTextContents());
    }
    assert(players.every((rows) => rows.length > 0));
    const outcomes = await panel.locator('.value-summary').innerText();
    await panel.locator('.strategy-row').first().click();
    const explorer = page.getByRole('region', { name: 'Turn explorer' });
    await expect(explorer).toBeFocused();
    const selectedActions = await explorer
      .locator('.slot-choices select')
      .evaluateAll((items) => items.map((select) => select.selectedOptions[0].textContent));
    assert.equal(selectedActions.length, 4);
    await explorer.getByRole('button', { name: 'Advance', exact: true }).click();
    await expect(explorer.getByRole('button', { name: 'Back', exact: true })).toBeEnabled();
    await explorer.getByRole('button', { name: 'Back', exact: true }).click();
    await expect(panel.locator('.value-summary')).toHaveText(outcomes, { useInnerText: true });
    return { players, outcomes, selectedActions };
  } finally {
    await context.close();
  }
}

const stats = (value) => ({
  bytes: Buffer.byteLength(value),
  gzip_bytes: gzipSync(value, { level: 9 }).length,
  sha256: createHash('sha256').update(value).digest('hex'),
});
const browser = await chromium.launch({
  executablePath: process.env.VGC_CHROMIUM ?? '/usr/bin/chromium',
});
try {
  const baseline = await replay(browser, recorded);
  const candidate = await replay(browser, compact);
  assert.deepEqual(candidate, baseline);
  const report = {
    status: 'complete',
    request_sha256: createHash('sha256').update(requestText).digest('hex'),
    baseline: stats(recorded),
    candidate: stats(compact),
    rows: matrix.rows,
    columns: matrix.columns,
    sampled_pairs: covered,
    censored_rollouts: matrix.truncations,
    compared_action_rows: baseline.players.map((rows) => rows.length),
    displayed_outcomes: baseline.outcomes,
    selected_actions: baseline.selectedActions,
  };
  writeFileSync(output, JSON.stringify(report, null, 2) + '\n', { flag: 'wx' });
  console.log(
    report.baseline,
    report.candidate,
    'All displayed actions and replay selections matched.',
  );
} finally {
  await browser.close();
}
