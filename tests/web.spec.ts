import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { test, expect, type Page } from '@playwright/test';
import type { Position, SearchResult } from '../web/src/types';

const workspaceKey = 'vgc-gto-solver.workspace.v2';

async function startFrom(page: Page, position: Position) {
  await page.addInitScript(
    ({ key, position }) => {
      if (!localStorage.getItem(key))
        localStorage.setItem(key, JSON.stringify({ position, history: [] }));
    },
    { key: workspaceKey, position },
  );
  await page.setViewportSize({ width: 390, height: 844 });
  await ready(page);
}

function fourOnFour(): Position {
  const fixture = resolve(
    process.env.VGC_SOLVER_ROOT ?? process.cwd(),
    'examples/four-v-four.json',
  );
  return JSON.parse(readFileSync(fixture, 'utf8'));
}
async function ready(page: Page) {
  await page.goto('/');
  await expect(page.getByRole('button', { name: 'Solve position' })).toBeEnabled();
}
async function solve(page: Page) {
  await page.getByRole('button', { name: 'Solve position' }).click();
  await expect(page.getByRole('region', { name: 'Solver results' })).toBeVisible({
    timeout: 45000,
  });
  await expect(page.getByRole('button', { name: 'Solve position' })).toBeEnabled({
    timeout: 45000,
  });
}
async function picker(page: Page, label: string, value: string) {
  await page.getByRole('button', { name: label, exact: true }).click();
  await page.getByRole('combobox', { name: 'Search ' + label, exact: true }).fill(value);
  await page
    .getByRole('option', { name: new RegExp(value) })
    .first()
    .click();
}

test('Solver and Draft keep one loading screen and an inline regulation control', async ({
  page,
}) => {
  const catalog = /\/api\/catalog\?/;
  const loading = page.getByRole('status').filter({ hasText: 'Loading solver...' });
  for (const [path, width] of [
    ['/', 1440],
    ['/vgc-draft', 320],
  ] as const) {
    await page.setViewportSize({ width, height: 844 });

    for (const navigation of [() => page.goto(path), () => page.reload()]) {
      let showCatalog!: () => void;
      const pending = new Promise<void>((resolve) => {
        showCatalog = resolve;
      });
      await page.route(catalog, async (route) => {
        await pending;
        await route.continue();
      });
      try {
        await navigation();
        await expect(loading).toHaveCount(1);
        await expect(loading).toBeVisible();
        await expect(loading).toHaveText('Loading solver...');
        const spinner = loading.locator('.loading-spinner');
        await expect(spinner).toHaveCSS('animation-name', 'none');
        await page.emulateMedia({ reducedMotion: 'no-preference' });
        await expect(spinner).toHaveCSS('animation-name', 'workspace-spin');
        await page.emulateMedia({ reducedMotion: 'reduce' });
        await expect(page.getByRole('combobox', { name: 'Regulation' })).toHaveCount(0);
      } finally {
        showCatalog();
      }

      const dropdown = page.getByRole('combobox', { name: 'Regulation' });
      const label = page.getByText('Regulation', { exact: true });
      await expect(dropdown).toBeVisible();
      await expect(label).toBeVisible();
      await expect(loading).toHaveCount(0);
      const labelBox = (await label.boundingBox())!;
      const dropdownBox = (await dropdown.boundingBox())!;
      expect(dropdownBox.x).toBeGreaterThan(labelBox.x + labelBox.width);
      expect(dropdownBox.y).toBeLessThan(labelBox.y + labelBox.height);
      expect(dropdownBox.y + dropdownBox.height).toBeGreaterThan(labelBox.y);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
        width,
      );
      await page.unroute(catalog);
    }
  }
});

test('plays a sampled battle and replays the exact recorded turn on a phone', async ({ page }) => {
  let replayRequests = 0;
  page.on('request', (request) => {
    if (request.url().endsWith('/api/replay')) replayRequests++;
  });
  await startFrom(page, {
    seed: 1,
    teams: [
      [
        {
          species: 'Rotom-Wash',
          ability: 'Levitate',
          item: null,
          moves: ['Thunderbolt', 'Protect'],
          nature: 'Timid',
          points: [0, 0, 0, 32, 2, 32],
        },
      ],
      [
        {
          species: 'Gyarados',
          ability: 'Intimidate',
          item: null,
          moves: ['Waterfall', 'Protect'],
          nature: 'Hardy',
          points: [0, 0, 0, 0, 0, 0],
          hp: 1,
        },
      ],
    ],
  });
  await solve(page);
  await page.getByRole('button', { name: 'Watch sample battle' }).click();
  const sample = page.getByRole('dialog', { name: 'Sample battle' });
  await expect(sample.getByText('P1 wins', { exact: false }).first()).toBeVisible();
  await expect(sample.getByRole('meter', { name: 'Gyarados HP' })).toHaveAttribute(
    'aria-valuenow',
    '1',
  );
  await sample.getByRole('combobox', { name: 'Playback speed' }).selectOption('4');
  await sample.getByRole('button', { name: 'Play', exact: true }).click();
  await expect(sample.getByRole('status').filter({ hasText: 'Player 1 wins' })).toBeVisible();
  await expect(sample.getByText('Gyarados fainted.', { exact: true })).toBeVisible();
  await sample.getByRole('button', { name: 'Close' }).click();

  await page.getByRole('button', { name: 'Advance', exact: true }).click();
  await expect(page.getByText('Player 1 wins', { exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Watch replay', exact: true }).click();
  const recorded = page.getByRole('dialog', { name: 'Battle replay' });
  const hp = recorded.getByRole('meter', { name: 'Gyarados HP' });
  await expect(hp).toHaveAttribute('aria-valuetext', /^1 of /);
  await recorded.getByRole('button', { name: 'Next replay step' }).click();
  await expect(recorded.getByText('Rotom used Thunderbolt!', { exact: true })).toBeVisible();
  await expect(hp).toHaveAttribute('aria-valuetext', /^0 of /);
  await recorded.getByRole('button', { name: 'Previous replay step' }).click();
  await expect(hp).toHaveAttribute('aria-valuetext', /^1 of /);
  expect(await recorded.evaluate((el) => el.scrollWidth)).toBeLessThanOrEqual(390);
  expect(replayRequests).toBe(2);
});

test('complete streamed solves negotiate the display summary and preserve the dense result', async ({
  request,
}) => {
  const path = resolve(process.env.VGC_SOLVER_ROOT ?? process.cwd(), 'examples/doubles.json');
  const data = {
    board: { position: JSON.parse(readFileSync(path, 'utf8')), history: [] },
    anytime: true,
    config: {
      budget_ms: 30_000,
      sampling: { samples_per_cell: 1, threads: 1, seed: 1 },
      solver: { algorithm: 'alternating_rm_plus' },
    },
  };
  const streamResult = async (headers?: Record<string, string>) => {
    const response = await request.post('/api/solve-stream', { data, headers });
    expect(response.ok()).toBeTruthy();
    const record = (await response.text()).trimEnd().split('\n\n').at(-1)!;
    expect(record.startsWith('data: ')).toBeTruthy();
    return (JSON.parse(record.slice(6)) as { result: SearchResult }).result;
  };

  const { runtime: _denseTime, ...dense } = await streamResult();
  const {
    runtime: _displayTime,
    display_summary: summary,
    ...display
  } = await streamResult({
    'VGC-Result-Format': 'display-v1',
  });
  expect(dense.solution).toBeTruthy();
  expect(dense.display_summary).toBeUndefined();
  expect(dense.matrix.cells).not.toHaveLength(0);
  expect(display).toEqual({ ...dense, matrix: { ...dense.matrix, cells: [], payoff: null } });
  const payoff = dense.matrix.payoff!;
  expect(summary!.covered).toBe(dense.matrix.rows * dense.matrix.columns);
  expect(summary!.worst_case[0]).toEqual(payoff.map((row) => Math.min(...row)));
  expect(summary!.worst_case[1]).toEqual(
    payoff[0].map((_, column) => Math.min(...payoff.map((row) => 1 - row[column]))),
  );
  expect(summary!.outcomes.reduce((sum, outcome) => sum + outcome, 0)).toBeCloseTo(1, 12);
  expect(summary!.outcomes[0] + summary!.outcomes[1] / 2).toBeCloseTo(dense.solution!.value, 12);
});

test('workspace restart uses the last four sets after a reload', async ({ page }) => {
  const position = fourOnFour();
  position.teams[0][0].hp = 50;
  await startFrom(page, position);

  const lead = page.getByRole('button', { name: 'Edit Player 1 Rotom-Wash', exact: true });
  const clefable = page.getByRole('button', {
    name: 'Edit Player 1 reserve Clefable',
    exact: true,
  });
  await expect(lead).toBeVisible();
  await clefable.click();
  await page.getByRole('button', { name: 'Empty slot' }).click();
  await expect(clefable).toHaveCount(0);
  await page.reload();
  await expect(page.getByRole('button', { name: 'Solve position' })).toBeEnabled();
  await expect(clefable).toHaveCount(0);

  await page.getByRole('button', { name: 'Restart workspace' }).click();
  await expect(page.getByRole('button', { name: 'Solve position' })).toBeEnabled();
  await expect(lead).toBeVisible();
  await expect(clefable).toBeVisible();
  const saved = await page.evaluate((key) => JSON.parse(localStorage.getItem(key)!), workspaceKey);
  const expected = structuredClone(position.teams[0]);
  delete expected[0].hp;
  expect(saved.position.teams[0]).toEqual(expected);
  expect(saved.history).toEqual([]);
});

test('four brought Pokémon switch, replace a knockout and replay on a phone', async ({ page }) => {
  const position = fourOnFour();
  position.teams[0][1].hp = 1;
  position.teams[0][1].item = null;
  position.teams[0].pop();
  await startFrom(page, position);
  await page.getByRole('button', { name: 'Add Player 1 reserve' }).click();
  await picker(page, 'Species', 'Clefable');
  await page.getByRole('button', { name: 'Apply changes' }).click();
  await expect(page.getByRole('button', { name: 'Edit Player 1 reserve Clefable' })).toBeVisible();
  const reserve = page.getByRole('button', { name: 'Edit Player 1 reserve Charizard' });
  await expect(reserve.locator('.sprite')).toBeVisible();
  await expect(reserve.getByText(/Lv\. 50.*HP/)).toBeVisible();
  await expect(reserve.getByText('Heat Wave', { exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Swap Player 1 Charizard to lead A' }).click();
  await expect(
    page.getByRole('button', { name: 'Edit Player 1 Charizard', exact: true }),
  ).toBeVisible();
  await page.getByRole('button', { name: 'Swap Player 1 Garchomp to lead A' }).click();
  await expect(
    page.getByRole('button', { name: 'Edit Player 1 Garchomp', exact: true }),
  ).toBeVisible();

  await page.getByLabel('Turn RNG seed').fill('17');
  await page.getByLabel('Player 1 slot A action').selectOption('switch 3');
  const partner = page.getByLabel('Player 1 slot B action');
  await expect(partner.getByRole('option', { name: /→ Charizard/ })).toHaveCount(0);
  await partner.selectOption('switch 3, move 1 1');
  await page.getByLabel('Player 2 slot A action').selectOption('move 4');
  await page.getByLabel('Player 2 slot B action').selectOption('move 4, move 1 2');
  await page.getByRole('button', { name: 'Advance', exact: true }).click();

  await expect(page.getByText('Player 2 · Waiting', { exact: true })).toBeVisible();
  await page.getByLabel('Inspect Player 1 reserve Garchomp').click();
  await expect(page.getByText(/Dragon Claw · \d+\/\d+ PP/)).toBeVisible();
  await expect(
    page.getByRole('button', { name: 'Edit Player 1 Charizard', exact: true }),
  ).toBeVisible();
  const explorer = page.getByRole('region', { name: 'Turn explorer' });
  const confirm = explorer.getByRole('button', { name: 'Send replacements' });
  const clefable = explorer.getByRole('button', { name: /Send in Clefable/ });
  await expect(confirm).toBeDisabled();
  await page.getByRole('button', { name: 'Choose replacement' }).click();
  await expect(explorer).toBeFocused();
  const request = page.waitForRequest('**/api/solve-stream');
  await solve(page);
  const replacementRequest = await request;
  expect(replacementRequest.headers()['vgc-result-format']).toBe('display-v1');
  expect(replacementRequest.postDataJSON().config.sampling.samples_per_cell).toBe(128);
  const results = page.getByRole('region', { name: 'Solver results' });
  await expect(results.getByRole('heading', { name: 'Solution' })).toBeVisible();
  await expect(results.getByText(/128 rollouts/)).toHaveCount(2);
  await results.getByText('Send in Clefable', { exact: true }).click();
  await expect(explorer).toBeFocused();
  await expect(clefable).toHaveAttribute('aria-pressed', 'true');
  await confirm.click();
  await expect(
    page.getByRole('button', { name: 'Edit Player 1 Clefable', exact: true }),
  ).toBeVisible();
  await explorer.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(confirm).toBeEnabled();
  await expect(clefable).toHaveAttribute('aria-pressed', 'true');
  await expect(results.getByText(/128 rollouts/)).toHaveCount(2);
  await page.reload();
  await expect(page.getByText('Player 2 · Waiting', { exact: true })).toBeVisible();
  await expect(confirm).toBeDisabled();
  await clefable.click();
  await expect(clefable).toHaveAttribute('aria-pressed', 'true');
  await confirm.click();
  await expect(
    page.getByRole('button', { name: 'Edit Player 1 Clefable', exact: true }),
  ).toBeVisible();
  await solve(page);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});
test('edit all four Pokémon, import six sets, configure field, solve, inspect and replay', async ({
  page,
  request,
}) => {
  test.setTimeout(120000);
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(e.message));
  await ready(page);
  for (const [side, old, name] of [
    [1, 'Incineroar', 'Charizard'],
    [1, 'Rillaboom', 'Whimsicott'],
    [2, 'Garchomp', 'Tyranitar'],
    [2, 'Gardevoir', 'Gengar'],
  ] as const) {
    await page.getByRole('button', { name: `Edit Player ${side} ${old}`, exact: true }).click();
    await picker(page, 'Species', name);
    await expect(page.getByLabel('Competitive preset')).toBeVisible();
    await page.getByRole('button', { name: 'Apply changes' }).click();
    await expect(
      page.getByRole('button', { name: `Edit Player ${side} ${name}`, exact: true }),
    ).toBeVisible();
  }
  await page.getByRole('button', { name: 'Edit Player 1 Charizard', exact: true }).click();
  await page.getByLabel('Competitive preset').selectOption({ index: 1 });
  await picker(page, 'Held item', 'Charizardite Y');
  await picker(page, 'Ability', 'Blaze');
  await page.getByLabel('Already Mega Evolved').check();
  await page.getByLabel('Protect streak').selectOption('1');
  await picker(page, 'Move 1', 'Flamethrower');
  await page.getByLabel('HP stat points', { exact: true }).fill('0');
  await page.getByLabel('Spe stat points', { exact: true }).fill('0');
  await page.getByLabel('SpA stat points', { exact: true }).fill('0');
  await page.getByText('Advanced state · stages & PP', { exact: true }).click();
  await page.getByLabel('Flamethrower PP', { exact: true }).fill('1');
  await page.getByLabel('Attack stage', { exact: true }).fill('-1');
  await page.getByRole('button', { name: 'Apply changes' }).click();
  await expect(page.getByText('Mega Evolved', { exact: true })).toBeVisible();
  await expect(page.getByText('Protect ×1', { exact: true })).toBeVisible();
  const cat = await (await request.get('/api/catalog')).json();
  const six = ['Incineroar', 'Rillaboom', 'Garchomp', 'Gardevoir', 'Charizard', 'Whimsicott'].map(
    (n) => cat.species.find((s: any) => s.name === n).presets[0].set,
  );
  const text = six
    .map(
      (p) =>
        `${p.species}${p.item ? ' @ ' + p.item : ''}\nAbility: ${p.ability}\nLevel: 50\n${p.nature} Nature\nSPs: ${p.points.map((n: number, i: number) => n + ' ' + ['HP', 'Atk', 'Def', 'SpA', 'SpD', 'Spe'][i]).join(' / ')}\n${p.moves.map((m: string) => '- ' + m).join('\n')}`,
    )
    .join('\n\n');
  await page.getByRole('button', { name: 'Import team', exact: true }).first().click();
  await page.getByLabel('Team import text').fill(text);
  await page.getByRole('button', { name: 'Validate import' }).click();
  await expect(page.locator('.roster button')).toHaveCount(6);
  await page.getByRole('button', { name: 'Place selected Pokémon' }).click();
  await page.getByLabel('Weather', { exact: true }).selectOption('raindance');
  await page.getByLabel('Terrain', { exact: true }).selectOption('electricterrain');
  await page.getByLabel('P1 tailwind turns', { exact: true }).fill('2');
  await page.getByLabel('Terrain turns', { exact: true }).fill('4');
  await expect(page.getByRole('button', { name: 'Solve position' })).toBeEnabled();
  await solve(page);
  await expect(page.getByRole('heading', { name: 'Solution' })).toBeVisible();
  await expect(page.locator('.strategy-row')).not.toHaveCount(0);
  await page.locator('.strategy-row .action-move').first().click();
  await expect(page.getByRole('region', { name: 'Turn explorer' })).toBeFocused();
  await page.screenshot({ path: 'docs/screenshots/strategy-desktop.png', fullPage: true });
  await page.getByRole('button', { name: 'Player 2', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Node locking', exact: true })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Payoff matrix', exact: true })).toHaveCount(0);
  const topCount = await page.locator('.strategy-row').count();
  await page.getByRole('button', { name: 'Show all actions', exact: true }).click();
  expect(await page.locator('.strategy-row').count()).toBeGreaterThan(topCount);
  await expect(page.locator('.strategy-row .sprite').first()).toBeVisible();
  await expect(page.getByText('Worst case', { exact: true })).toBeVisible();
  const setup = JSON.parse(
    await page.evaluate(() => localStorage.getItem('vgc-gto-solver.workspace.v2')!),
  );
  await page.getByRole('button', { name: 'Advance', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Undo', exact: true })).toBeEnabled();
  await expect(page.locator('.battle-log p').first()).toBeVisible();
  await expect(page.getByLabel('Weather turns', { exact: true })).toHaveValue('4');
  await expect(page.getByLabel('Weather turns', { exact: true })).toBeDisabled();
  await expect(page.getByLabel('P1 tailwind turns', { exact: true })).toHaveValue('1');
  await solve(page);
  await page.getByRole('button', { name: 'Undo', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Undo', exact: true })).toBeDisabled();
  expect(
    JSON.parse(await page.evaluate(() => localStorage.getItem('vgc-gto-solver.workspace.v2')!)),
  ).toEqual(setup);
  await page.getByLabel('Weather', { exact: true }).selectOption('sunnyday');
  await expect(page.getByRole('region', { name: 'Solver results' })).toHaveCount(0);
  await solve(page);
  expect(errors).toEqual([]);
});
test('30-second timeout, cancellation, validation, persistence, share and mobile layout', async ({
  page,
  request,
}) => {
  await ready(page);
  await expect(page.getByText('Solve budget', { exact: true })).toHaveCount(0);
  await page.clock.install();
  let release: () => void = () => {};
  await page.route('**/api/solve-stream', async (route) => {
    await new Promise<void>((resolve) => {
      release = resolve;
    });
    await route.abort().catch(() => {});
  });
  const requestStarted = page.waitForRequest('**/api/solve-stream');
  await page.getByRole('button', { name: 'Solve position' }).click();
  expect((await requestStarted).postDataJSON().config).toMatchObject({
    budget_ms: 30000,
    sampling: { samples_per_cell: 1 },
  });
  await page.clock.fastForward(31000);
  await expect(page.getByRole('alert')).toContainText('Solve timed out after 30 seconds.');
  release();
  await page.unroute('**/api/solve-stream');
  await page.getByText('Advanced solver settings', { exact: false }).click();
  await page.getByLabel('Samples per action pair', { exact: true }).fill('4096');
  await page.getByRole('button', { name: 'Solve position' }).click();
  await expect(page.getByRole('button', { name: 'Cancel solve' })).toBeEnabled();
  await page.getByRole('button', { name: 'Cancel solve' }).click();
  await expect(page.getByText('Solve cancelled', { exact: true })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Solve position' })).toBeEnabled();
  await page.getByRole('button', { name: 'Import team', exact: true }).first().click();
  await page.getByLabel('Team import text').fill('not a set');
  await page.getByRole('button', { name: 'Validate import' }).click();
  await expect(page.getByRole('alert')).toContainText('Showdown set');
  await page.getByRole('button', { name: 'Close', exact: true }).click();
  await page.getByRole('button', { name: 'Edit Player 1 Incineroar', exact: true }).click();
  await page.getByLabel('HP stat points', { exact: true }).fill('32');
  await page.getByLabel('Atk stat points', { exact: true }).fill('32');
  await page.getByLabel('Spe stat points', { exact: true }).fill('32');
  await expect(page.getByRole('alert')).toContainText('66 total');
  await expect(page.getByRole('button', { name: 'Apply changes' })).toBeDisabled();
  await page.getByRole('button', { name: 'Close editor' }).click();
  await page.getByRole('button', { name: 'Positions', exact: true }).click();
  await page.getByLabel('Position name').fill('Rain test');
  await page.getByRole('button', { name: 'Save', exact: true }).click();
  await page.getByRole('button', { name: 'Close', exact: true }).click();
  await page.getByLabel('Weather', { exact: true }).selectOption('raindance');
  await page.reload();
  await expect(page.getByLabel('Weather', { exact: true })).toHaveValue('raindance');
  await page.getByRole('button', { name: 'Positions', exact: true }).click();
  await page.getByRole('button', { name: 'Load', exact: true }).click();
  await expect(page.getByLabel('Weather', { exact: true })).toHaveValue('');
  await expect(page.getByRole('button', { name: 'Solve position' })).toBeEnabled();
  await page.setViewportSize({ width: 390, height: 844 });
  await page.screenshot({ path: 'docs/screenshots/mobile.png', fullPage: true });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
  await page.getByRole('button', { name: 'Edit Player 1 Incineroar', exact: true }).click();
  await page.screenshot({ path: 'docs/screenshots/editor-mobile.png', fullPage: true });
  await expect(page.getByRole('dialog', { name: 'Pokémon editor' })).toBeVisible();
  await page.getByRole('button', { name: 'Close editor' }).click();
  const refused = await request.post('/api/import', { data: { url: 'https://127.0.0.1/secrets' } });
  expect(refused.status()).toBe(422);
  const origin = await request.post('/api/inspect', {
    headers: { Origin: 'https://evil.example' },
    data: {},
  });
  expect(origin.status()).toBe(403);
});

const manualPosition: Position = {
  teams: [
    [
      {
        species: 'Incineroar',
        ability: 'Intimidate',
        moves: ['Fake Out'],
        nature: 'Hardy',
        points: [0, 0, 0, 0, 0, 0],
        item: null,
      },
      {
        species: 'Garchomp',
        ability: 'Rough Skin',
        moves: ['Rock Slide'],
        nature: 'Hardy',
        points: [0, 0, 0, 0, 0, 0],
        item: null,
      },
    ],
    [
      {
        species: 'Tyranitar',
        ability: 'Sand Stream',
        moves: ['Rock Slide'],
        nature: 'Hardy',
        points: [0, 0, 0, 0, 0, 0],
        item: null,
      },
      {
        species: 'Gardevoir',
        ability: 'Trace',
        moves: ['Moonblast'],
        nature: 'Hardy',
        points: [0, 0, 0, 0, 0, 0],
        item: null,
      },
    ],
  ],
  seed: 1,
};

async function useSmallBoard(page: Page) {
  await startFrom(page, manualPosition);
}

test('weighted Player 2 reserve pairs solve and load a concrete replay on a phone', async ({
  page,
}) => {
  test.setTimeout(90000);
  await useSmallBoard(page);
  const board = page.getByRole('region', { name: 'Battle board' });
  await expect(board.getByRole('button', { name: 'Solve position' })).toBeVisible();
  await board.getByRole('button', { name: 'Unknown reserves?' }).click();
  for (const [i, name] of ['Pelipper', 'Rillaboom', 'Clefable', 'Lucario'].entries()) {
    await page.getByRole('button', { name: 'Add candidate ' + (i + 1) }).click();
    await picker(page, 'Species', name);
    await picker(page, 'Held item', 'No item');
    await page.getByRole('button', { name: 'Apply changes' }).click();
  }
  const editor = page.locator('dialog[open]');
  await expect(editor.getByText('16.7%', { exact: true })).toHaveCount(6);
  await editor.getByLabel('Pelipper + Rillaboom weight').fill('5');
  await expect(editor.getByText('50.0%', { exact: true })).toBeVisible();
  await editor.getByRole('button', { name: 'Use unknown reserves' }).click();
  await expect(board.getByText('6 possible pairs', { exact: true })).toBeVisible();
  await expect(board.getByRole('button', { name: 'Solve position' })).toBeEnabled();
  await solve(page);
  await expect(page.getByRole('heading', { name: 'Solution', exact: true })).toBeVisible();
  const results = page.getByRole('region', { name: 'Solver results' });
  await results.getByRole('button', { name: 'Player 2', exact: true }).click();
  await expect(results.getByRole('option', { name: 'Pelipper + Rillaboom · 50.0%' })).toHaveCount(
    1,
  );
  await results
    .getByRole('combobox', { name: 'Player 2 reserves' })
    .selectOption({ label: 'Clefable + Lucario · 10.0%' });
  await results.locator('.strategy-row').first().click();
  const explorer = page.getByRole('region', { name: 'Turn explorer' });
  await expect(explorer).toBeFocused();
  await expect(
    explorer.getByRole('combobox', { name: 'Player 2 reserves for replay' }),
  ).toHaveValue('5');
  await explorer.getByRole('button', { name: 'Use pair and load actions' }).click();
  await expect(board.getByRole('button', { name: 'Edit Player 2 reserve Clefable' })).toBeVisible();
  await expect(explorer.getByRole('button', { name: 'Advance', exact: true })).toBeEnabled();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});

test('manual outcomes replay Fake Out and a one-target Rock Slide miss', async ({ page }) => {
  await useSmallBoard(page);
  await solve(page);
  const results = page.getByRole('region', { name: 'Solver results' });
  await expect(results.getByRole('heading', { name: 'Solution', exact: true })).toBeVisible();
  const summary = await results.locator('.value-summary').innerText();
  const strategies = await results.locator('.strategy-row').allTextContents();
  const explorer = page.getByRole('region', { name: 'Turn explorer' });
  const p1 = explorer.getByLabel('Player 1 slot A action');
  await expect(p1.getByRole('option', { name: /Fake Out \(Player 2 slot A\)/ })).toHaveCount(1);
  await p1.selectOption('move 1 1');
  await explorer.getByLabel('Player 1 slot B action').selectOption('move 1 1, move 1');
  await explorer.getByLabel('Player 2 slot A action').selectOption('move 1');
  await explorer.getByLabel('Player 2 slot B action').selectOption('move 1, move 1 2');
  await explorer.getByLabel('Turn outcomes').selectOption('manual');
  await expect(explorer.getByLabel('Turn RNG seed')).toHaveCount(0);
  await explorer.getByLabel('First move').selectOption('0');
  await explorer.getByLabel('Second move').selectOption('1');
  await explorer.getByLabel('Player 2 slot A move outcome').selectOption('flinched');
  await explorer.getByLabel('Player 1 slot B Rock Slide vs Player 2 slot A').selectOption('hit');
  await explorer.getByLabel('Player 1 slot B Rock Slide vs Player 2 slot B').selectOption('miss');
  await explorer.getByRole('button', { name: 'Advance', exact: true }).click();
  const flinch = page.getByText(/cant · p2a: Tyranitar · flinch/);
  const miss = page.getByText(/-miss · p1b: Garchomp · p2b: Gardevoir/);
  await expect(flinch).toBeVisible();
  await expect(miss).toBeVisible();
  await explorer.getByLabel('Turn outcomes').selectOption('seeded');
  await explorer.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(results.locator('.value-summary')).toHaveText(summary, { useInnerText: true });
  expect(await results.locator('.strategy-row').allTextContents()).toEqual(strategies);
  await expect(explorer.getByLabel('Turn outcomes')).toHaveValue('manual');
  await expect(explorer.getByLabel('Player 1 slot A action')).toHaveValue('move 1 1');
  await expect(explorer.getByLabel('Player 1 slot B action')).toHaveValue('move 1 1, move 1');
  await expect(explorer.getByLabel('Player 2 slot B action')).toHaveValue('move 1, move 1 2');
  await expect(explorer.getByLabel('First move')).toHaveValue('0');
  await expect(explorer.getByLabel('Second move')).toHaveValue('1');
  await expect(explorer.getByLabel('Player 2 slot A move outcome')).toHaveValue('flinched');
  await expect(explorer.getByLabel('Player 1 slot B Rock Slide vs Player 2 slot A')).toHaveValue(
    'hit',
  );
  await expect(explorer.getByLabel('Player 1 slot B Rock Slide vs Player 2 slot B')).toHaveValue(
    'miss',
  );
  await expect(flinch).toHaveCount(0);
  await expect(miss).toHaveCount(0);
  await explorer.getByRole('button', { name: 'Advance', exact: true }).click();
  await expect(flinch).toBeVisible();
  await expect(miss).toBeVisible();
  await page.reload();
  await expect(flinch).toBeVisible();
  await expect(miss).toBeVisible();
  await explorer.getByRole('button', { name: 'Undo', exact: true }).click();
  await expect(flinch).toHaveCount(0);
});

test('turn Back restores the previous seed and actions', async ({ page }) => {
  await useSmallBoard(page);
  const explorer = page.getByRole('region', { name: 'Turn explorer' });
  const navigation = explorer.getByRole('group', { name: 'Turn navigation' });
  const back = navigation.getByRole('button', { name: 'Back', exact: true });
  const advance = navigation.getByRole('button', { name: 'Advance', exact: true });
  const seed = explorer.getByLabel('Turn RNG seed');
  const slotA = explorer.getByLabel('Player 1 slot A action');
  const slotB = explorer.getByLabel('Player 1 slot B action');
  await expect(back).toBeDisabled();
  await seed.fill('17');
  await slotA.selectOption('move 1 2');
  await slotB.selectOption('move 1 2, move 1');
  await advance.click();
  await expect(back).toBeEnabled();
  await seed.fill('77');
  await explorer.getByLabel('Turn outcomes').selectOption('manual');
  await back.click();
  await expect(back).toBeDisabled();
  await expect(explorer.getByLabel('Turn outcomes')).toHaveValue('seeded');
  await expect(seed).toHaveValue('17');
  await expect(slotA).toHaveValue('move 1 2');
  await expect(slotB).toHaveValue('move 1 2, move 1');
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});

test('short reserve solve covers all six lineups and survives a later transport timeout', async ({
  page,
}) => {
  const fixtures = 'benchmarks/decision-evaluation/fixtures/';
  const position = JSON.parse(readFileSync(fixtures + 'rain-sand.json', 'utf8'));
  const extra = JSON.parse(readFileSync(fixtures + 'gengar-snow.json', 'utf8')).teams[1];
  const candidates = [...position.teams[1].splice(2), extra[0], extra[2]];
  await page.addInitScript(
    (b) => localStorage.setItem('vgc-gto-solver.workspace.v2', JSON.stringify(b)),
    {
      position,
      history: [],
      unknown_reserves: { candidates, weights: [1, 1, 1, 1, 1, 1] },
    },
  );
  await page.setViewportSize({ width: 390, height: 844 });
  await ready(page);
  await page.getByText('Advanced solver settings', { exact: false }).click();
  await page.getByLabel('Solve timeout (seconds)').fill('3');
  await page.evaluate(() => {
    const original = window.fetch;
    window.fetch = async (input, options) => {
      const response = await original(input, options);
      if (String(input).endsWith('/api/solve-stream')) {
        // Retain complete frames from a cloned reader even when the browser
        // deadline aborts the original HTTP response.
        const target = window as Window & { recordedSolve?: Promise<string> };
        const reader = response.clone().body!.pipeThrough(new TextDecoderStream()).getReader();
        target.recordedSolve = (async () => {
          let transcript = '';
          try {
            while (true) {
              const { value, done } = await reader.read();
              if (done) return transcript;
              transcript += value;
            }
          } catch (error) {
            if (options?.signal?.aborted) return transcript;
            throw error;
          } finally {
            reader.releaseLock();
          }
        })();
      }
      return response;
    };
  });
  await solve(page);
  const raw = await page.evaluate(() => {
    const target = window as Window & { recordedSolve?: Promise<string> };
    if (!target.recordedSolve) throw new Error('The solve stream was not recorded');
    return target.recordedSolve;
  });
  const events = raw
    .split('\n\n')
    .slice(0, -1)
    .filter((l) => l.startsWith('data: '))
    .map((l) => JSON.parse(l.slice(6)));
  const checkpoints = events.filter((event) => event.checkpoint);
  const checkpoint = checkpoints[0];
  const result = events.find((event) => event.result)?.result;
  const lastCheckpoint = checkpoints.at(-1)?.checkpoint;
  const progress = [...events]
    .reverse()
    .find((event) => event.progress?.groups?.length === 6)?.progress;
  expect(checkpoint).toBeTruthy();
  const coverage = result?.coverage ?? progress ?? lastCheckpoint.coverage;
  const provisional = result?.provisional ?? lastCheckpoint.provisional;
  if (result) {
    expect(result.solution).toBeNull();
  } else {
    await expect(
      page.getByText('Time limit reached. Showing the latest provisional strategy.'),
    ).toBeVisible();
  }
  expect(provisional.lineups).toHaveLength(6);
  expect(coverage.groups.every((group: { sampled_pairs: number }) => group.sampled_pairs > 0)).toBe(
    true,
  );
  expect(coverage.sampled_pairs ?? coverage.covered).toBeGreaterThan(
    checkpoint.checkpoint.coverage.sampled_pairs,
  );
  expect(provisional.actions[0].length).toBeGreaterThanOrEqual(
    checkpoint.checkpoint.provisional.actions[0].length,
  );
  const results = page.getByRole('region', { name: 'Solver results' });
  await expect(
    results.getByRole('heading', { name: 'Provisional solution', exact: true }),
  ).toBeVisible();
  await expect(
    results.getByRole('combobox', { name: 'Preview reply with reserves' }).getByRole('option'),
  ).toHaveCount(6);
  await results.getByText('Interpretation & uncertainty').click();
  await expect(results.locator('.lineup-coverage li')).toHaveCount(6);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);

  await page.evaluate((event) => {
    const original = window.fetch;
    window.fetch = (input, options) => {
      if (!String(input).endsWith('/api/solve-stream')) return original(input, options);
      const stream = new ReadableStream({
        start(controller) {
          controller.enqueue(new TextEncoder().encode('data: ' + event + '\n\n'));
          options?.signal?.addEventListener('abort', () =>
            controller.error(new DOMException('Stopped', 'AbortError')),
          );
        },
      });
      return Promise.resolve(
        new Response(stream, { headers: { 'Content-Type': 'text/event-stream' } }),
      );
    };
  }, JSON.stringify(checkpoint));
  await page.clock.install();
  await page.getByRole('button', { name: 'Solve position' }).click();
  await expect(
    results.getByRole('heading', { name: 'Provisional solution', exact: true }),
  ).toBeVisible();
  await page.clock.fastForward(3100);
  await expect(page.getByRole('button', { name: 'Solve position' })).toBeEnabled();
  await expect(
    results.getByRole('heading', { name: 'Provisional solution', exact: true }),
  ).toBeVisible();
  await expect(
    page.getByText('Time limit reached. Showing the latest provisional strategy.'),
  ).toBeVisible();
});

test('draft accepts two six-Pokémon rosters and recommends leads and reserves on a phone', async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('/vgc-draft');
  await expect(page).toHaveTitle('VGC Draft');
  const p1 = page.getByRole('region', { name: 'Player 1 roster' });
  const p2 = page.getByRole('region', { name: 'Player 2 roster' });
  for (const roster of [p1, p2])
    await expect(roster.getByRole('button', { name: /^Edit Player/ })).toHaveCount(6);
  await p1.getByRole('button', { name: 'Edit Player 1 Pelipper' }).click();
  await expect(page.getByRole('dialog', { name: 'Pokémon editor' })).toBeVisible();
  await expect(page.getByText('Already Mega Evolved')).toHaveCount(0);
  await page.getByRole('button', { name: 'Apply changes' }).click();
  const response = page.waitForResponse((r) => r.url().endsWith('/api/draft'));
  await page.getByRole('button', { name: 'Solve draft' }).click();
  const raw = await response;
  expect(raw.ok(), await raw.text()).toBe(true);
  const result = await raw.json();
  expect(result.coverage.total_pairs).toBe(8100);
  expect(result.coverage.sampled_pairs).toBeGreaterThan(0);
  const recommendations = page.getByRole('region', { name: 'Draft recommendations' });
  await expect(recommendations).toBeVisible();
  for (const player of [1, 2]) {
    const side = recommendations.getByRole('region', {
      name: 'Player ' + player + ' recommendations',
    });
    await expect(side.getByText('Leads', { exact: true }).first()).toBeVisible();
    await expect(side.getByText('Reserves', { exact: true }).first()).toBeVisible();
    for (const row of result.strategies[player - 1]) {
      expect(new Set([...row.selection.leads, ...row.selection.reserves]).size).toBe(4);
    }
  }
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
});

test('switches Champions regulations, scopes sets and restores each board', async ({
  page,
  request,
}) => {
  const getCatalog = async (regulation: string) => {
    const response = await request.get('/api/catalog?regulation=' + regulation);
    expect(response.ok()).toBe(true);
    return response.json();
  };
  const [ma, mb, mc, md] = await Promise.all(['m-a', 'm-b', 'm-c', 'm-d'].map(getCatalog));
  expect([ma, mb, mc, md].map((cat) => cat.format.id.slice(-2))).toEqual(['ma', 'mb', 'mc', 'md']);
  for (const cat of [ma, mb, mc, md]) {
    const steelix = cat.species.find((sp: { id: string }) => sp.id === 'steelix');
    expect(steelix.presets.length).toBeGreaterThan(0);
    expect(steelix.presets.length).toBeLessThanOrEqual(5);
  }
  expect(ma.species.some((sp: { id: string }) => sp.id === 'rillaboom')).toBe(false);
  expect(mc.species.some((sp: { id: string }) => sp.id === 'rillaboom')).toBe(true);
  expect(md.species.some((sp: { id: string }) => sp.id === 'dondozo')).toBe(true);
  const steelix = md.species.find((sp: { id: string }) => sp.id === 'steelix').presets[0].set;
  const vestSet = { ...steelix, item: 'Assault Vest' };
  expect((await request.post('/api/validate?regulation=m-d', { data: vestSet })).ok()).toBe(true);
  expect((await request.post('/api/validate?regulation=m-c', { data: vestSet })).status()).toBe(
    422,
  );

  await page.setViewportSize({ width: 390, height: 844 });
  await ready(page);
  const selector = page.getByRole('combobox', { name: 'Regulation' });
  await expect(selector).toHaveValue('m-d');
  await page.getByRole('button', { name: 'Edit Player 1 Incineroar', exact: true }).click();
  await picker(page, 'Species', 'Steelix');
  await expect(page.getByRole('combobox', { name: 'Competitive preset' })).not.toHaveValue(
    'custom',
  );
  await page.getByRole('button', { name: 'Apply changes' }).click();
  const edited = page.getByRole('button', { name: 'Edit Player 1 Steelix', exact: true });
  await expect(edited).toBeVisible();

  await selector.selectOption('m-a');
  await expect(page.getByRole('button', { name: 'Solve position' })).toBeEnabled();
  await expect(edited).toHaveCount(0);
  await selector.selectOption('m-d');
  await expect(edited).toBeVisible();
  await page.reload();
  await expect(edited).toBeVisible();

  const legacy = { position: fourOnFour(), history: [] };
  await page.goto('/?regulation=m-d#position=' + encodeURIComponent(JSON.stringify(legacy)));
  await expect(selector).toHaveValue('m-c');
  await expect(
    page.getByRole('button', { name: 'Edit Player 1 Rotom-Wash', exact: true }),
  ).toBeVisible();
  await expect(page.getByRole('button', { name: 'Solve position' })).toBeEnabled();
  await selector.selectOption('m-b');
  await page.getByRole('link', { name: 'VGC Draft', exact: true }).click();
  await expect(page).toHaveTitle('VGC Draft');
  await expect(selector).toHaveValue('m-b');
});
