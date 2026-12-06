#!/usr/bin/env node
// Compare replayed histories and explicit sampled rollouts with pinned Showdown.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { isDeepStrictEqual } from 'node:util';
import { pathToFileURL } from 'node:url';
import { gunzipSync } from 'node:zlib';

const engine = path.resolve('.cache/reference/ninjask');
const showdown = path.resolve('.cache/reference/showdown');
const simulatorPin = '8a59175f3915771285cd16fce5d7f788610ff242';
const showdownPin = '3a766f2cfb5e51c1e428cfe87d0dba91a8f01640';
for (const [repo, pin] of [[engine, simulatorPin], [showdown, showdownPin]]) {
  assert.equal(execFileSync('git', ['-C', repo, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(), pin);
}
process.env.NINJASK_SHOWDOWN = showdown;

const server = path.join(engine, 'refsim/server.js');
const harness = fs.readFileSync(server, 'utf8');
const loop = harness.indexOf('const rl = readline.createInterface(');
assert(loop > 0, 'Pinned harness entry point is missing');
const api = { exports: {} };
const moduleSource = harness.slice(0, loop).replace(/^#![^\n]*\n/, '') +
  '\nmodule.exports = {handle, getRecord, project, Battle};';
new Function('require', 'module', 'exports', '__dirname', '__filename', moduleSource)(
  createRequire(server), api, api.exports, path.dirname(server), server,
);
const { handle, getRecord, project, Battle } = api.exports;

function difference(native, reference, key = '') {
  if (isDeepStrictEqual(native, reference)) return null;
  if (native !== null && reference !== null && typeof native === 'object' &&
    typeof reference === 'object' && Array.isArray(native) === Array.isArray(reference)) {
    for (const field of new Set([...Object.keys(native), ...Object.keys(reference)])) {
      const result = difference(native[field], reference[field], `${key}/${field}`);
      if (result) return result;
    }
  }
  return { key, native, reference };
}

function turn(battle, [p1, p2]) {
  for (const [index, command] of [p1, p2].entries()) {
    if (command) assert(battle.choose(`p${index + 1}`, command), `Illegal reference choice ${command}`);
  }
}

function forcedDraws(battle, strings) {
  const draws = strings.map((line) => {
    const match = /^random\((\d+)\) = (\d+)$/.exec(line);
    assert(match, `Unrecognized native draw ${line}`);
    return { range: Number(match[1]), value: Number(match[2]) };
  });
  let cursor = 0;
  battle.prng.random = (from, to) => {
    const draw = draws[cursor++];
    assert(draw, 'Reference requested an additional random draw');
    const low = to === undefined ? 0 : from;
    assert.equal(to === undefined ? from : to - low, draw.range, `Range of draw ${cursor}`);
    assert(0 <= draw.value && draw.value < draw.range);
    return low + draw.value;
  };
  return () => assert.equal(cursor, draws.length, 'Reference consumed fewer random draws');
}

function counterState(battle) {
  const p = project(battle);
  return {
    turn: p.turn,
    ended: p.ended,
    winner: p.winner === 'p1' ? 0 : p.winner === 'p2' ? 1 : null,
    field: p.field,
    sides: p.sides.map((side) => ({
      pokemon_left: side.pokemonLeft,
      conditions: side.sideConditions,
      pokemon: side.pokemon.map((m) => ({
        species: m.species, hp: m.hp, maxhp: m.maxhp, item: m.item, ability: m.ability,
        status: m.status, boosts: m.boosts, volatiles: m.volatiles,
        moves: m.moves.map(({ id, pp }) => ({ id, pp })),
      })),
    })),
  };
}

function checkCountertree(snapshot, branch, record) {
  const b = Battle.fromJSON(JSON.parse(snapshot));
  b.send = () => {};
  const finish = forcedDraws(b, branch.draws);
  turn(b, [branch.player_one, branch.player_two]);
  finish();
  const diff = difference(branch.after, counterState(b));
  if (diff) throw new Error(JSON.stringify(diff));
  record.countertree_turns++;
  record.draws += branch.draws.length;
  if (branch.next.length === 0) {
    assert(b.ended && b.winner === 'p2', 'Expected a terminal player-two win');
    record.loss_leaves++;
  } else {
    assert(!b.ended);
    const next = JSON.stringify(b.toJSON());
    for (const child of branch.next) checkCountertree(next, child, record);
  }
}

function check(fixture, tracePath) {
  const position = JSON.parse(fs.readFileSync(fixture, 'utf8'));
  const native = JSON.parse(execFileSync('target/release/vgc-gto-solver', ['trace', fixture], {
    encoding: 'utf8',
    maxBuffer: 8 * 1024 * 1024,
  }));
  const record = {
    fixture, trace: tracePath ?? null, history_states: 0, sampled_turns: 0,
    countertree_turns: 0, countertree_roots: 0, loss_leaves: 0, draws: 0,
  };
  const id = 'case';
  try {
    handle({
      cmd: 'start', id, format: 'gen9championsvgc2026regmc', seed: position.reference_seed,
      p1: { name: 'p1', team: position.packed_teams[0] },
      p2: { name: 'p2', team: position.packed_teams[1] },
    });
    const battle = getRecord(id).battle;
    turn(battle, ['team 1234', 'team 1234']);
    const checkState = () => {
      const diff = difference(native[record.history_states], project(battle));
      if (diff) throw new Error(JSON.stringify(diff));
      record.history_states++;
    };
    checkState();
    for (const pair of position.replay) {
      for (const [index, command] of pair.entries()) {
        if (!command) continue;
        turn(battle, index === 0 ? [command, ''] : ['', command]);
        checkState();
      }
    }
    assert.equal(record.history_states, native.length);
    for (const side of battle.sides) {
      assert.equal(side.pokemonLeft, 2);
      assert.equal(side.pokemon.filter((m) => m.hp > 0 && !m.fainted).length, 2);
      assert(side.active.every((m) => m && m.hp > 0 && !m.fainted));
    }
    if (tracePath) {
      const bytes = fs.readFileSync(tracePath);
      const trace = JSON.parse(tracePath.endsWith('.gz') ? gunzipSync(bytes) : bytes);
      if (trace.loss_witnesses) {
        const snapshot = JSON.stringify(battle.toJSON());
        for (const branch of trace.loss_witnesses) {
          checkCountertree(snapshot, branch, record);
          record.countertree_roots++;
        }
      } else {
        const ignorePrng = ({ prng, ...rest }) => rest;
        const initialDifference = difference(ignorePrng(trace.initial), ignorePrng(project(battle)));
        if (initialDifference) throw new Error(JSON.stringify(initialDifference));
        for (const step of trace.history) {
          const finish = forcedDraws(battle, step.draws);
          turn(battle, step.choices);
          finish();
          const diff = difference(ignorePrng(step.after), ignorePrng(project(battle)));
          if (diff) throw new Error(JSON.stringify(diff));
          record.sampled_turns++;
          record.draws += step.draws.length;
        }
      }
    }
    record.result = 'matched';
  } catch (error) {
    record.result = 'mismatch';
    record.detail = error.message;
  } finally {
    handle({ cmd: 'close', id });
  }
  return record;
}

export { Battle, check, counterState, getRecord, handle, project, showdownPin, simulatorPin, turn };

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const inputs = process.argv.slice(2).map((arg) => arg.split('='));
  assert(inputs.length > 0, 'Pass fixture.json or fixture.json=sampled-trace.json');
  const records = inputs.map(([fixture, trace]) => check(fixture, trace));
  console.log(JSON.stringify({
    simulator_commit: simulatorPin,
    showdown_commit: showdownPin,
    records,
  }, null, 2));
  if (records.some((record) => record.result !== 'matched')) process.exitCode = 1;
}
