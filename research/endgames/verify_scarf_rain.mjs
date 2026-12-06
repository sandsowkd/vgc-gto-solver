#!/usr/bin/env node
// Exhaustive, case-specific Showdown support enumeration for the two rain rows.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { Battle, check, getRecord, handle, project, showdownPin, simulatorPin, turn } from './check_reference.mjs';

const fixture = process.argv[2] ?? 'research/endgames/fixtures/batch-003/scarf-rain-window.json';
const position = JSON.parse(fs.readFileSync(fixture, 'utf8'));
const actionsFile = path.resolve('.cache/reference/showdown/dist/sim/battle-actions.js');
const actionSource = fs.readFileSync(actionsFile, 'utf8').split('\n');
const secondariesStart = actionSource.findIndex((line) => line.trimStart().startsWith('secondaries(targets,'));
const secondaryDrawLine = actionSource.findIndex((line, i) =>
  i > secondariesStart && line.includes('const secondaryRoll = this.battle.random(100);'));
assert(secondariesStart > 0 && secondaryDrawLine > secondariesStart);
const secondaryDrawSite = `${actionsFile}:${secondaryDrawLine + 1}:`;
const history = check(fixture);
assert.equal(history.result, 'matched', history.detail);

const id = 'scarf-rain';
handle({
  cmd: 'start', id, format: 'gen9championsvgc2026regmc', seed: position.reference_seed,
  p1: { name: 'p1', team: position.packed_teams[0] },
  p2: { name: 'p2', team: position.packed_teams[1] },
});
const root = getRecord(id).battle;
turn(root, ['team 1234', 'team 1234']);
for (const pair of position.replay) turn(root, pair);

function restore(snapshot) {
  const battle = Battle.fromJSON(JSON.parse(snapshot));
  battle.send = () => {};
  return battle;
}

function p2Replies(battle) {
  const side = battle.sides[1];
  const request = side.activeRequest;
  assert(!request.forceSwitch && !request.teamPreview);
  assert.equal(side.pokemonLeft, side.active.filter((m) => m && !m.fainted).length);
  const options = request.active.map((slot, i) => {
    if (side.active[i].fainted) return ['pass'];
    assert(!slot.canMegaEvo);
    return slot.moves.flatMap((move, n) => {
      if (move.disabled) return [];
      assert.equal(move.target, 'normal', `Unexpected reply target for ${move.id}`);
      return [1, 2, i === 0 ? -2 : -1].map((loc) => `move ${n + 1} ${loc}`);
    });
  });
  const snapshot = JSON.stringify(battle.toJSON());
  return options[0].flatMap((a) => options[1]
    .map((b) => `${a}, ${b}`)
    .filter((choice) => restore(snapshot).choose('p2', choice)));
}

function exactTurn(snapshot, p1, p2, accept) {
  const decisions = [];
  let paths = 0;
  for (;;) {
    let cursor = 0;
    const choose = (width) => {
      assert(Number.isInteger(width) && width >= 1 && width <= 2 ** 32);
      if (!decisions[cursor]) decisions[cursor] = { width, digit: 0 };
      const decision = decisions[cursor++];
      assert.equal(decision.width, width);
      return decision.digit;
    };
    const battle = restore(snapshot);
    // Classify Boolean predicates because only their truth value enters play.
    // Every integer draw used as a value still gets all its outcomes.
    battle.prng.random = (from, to) => {
      assert(Number.isInteger(from), 'Unexpected noninteger RNG call');
      // On this fixture Flare Blitz is the only move with a secondary roll.
      // Its pinned callback tests only whether that integer is below 10.
      if (from === 100 && to === undefined && new Error().stack.includes(secondaryDrawSite)) {
        assert.equal(battle.activeMove.id, 'flareblitz');
        assert.equal(battle.activeMove.secondaries.length, 1);
        assert.equal(battle.activeMove.secondaries[0].chance, 10);
        return choose(2) === 0 ? 0 : 10;
      }
      const low = to === undefined ? 0 : from;
      return low + choose(to === undefined ? from : to - from);
    };
    battle.prng.randomChance = (num, den) => {
      assert(Number.isFinite(num) && Number.isInteger(den) && den > 0 && den <= 2 ** 32);
      const successes = Math.ceil(num);
      if (successes <= 0) return false;
      if (successes >= den) return true;
      return choose(2) === 0;
    };
    battle.prng.rng.next = () => {
      throw new Error('Unexpected bypass of the enumerated Showdown RNG calls');
    };
    turn(battle, [p1, p2]);
    accept(battle);
    assert(++paths <= 40_000, `Chance path limit for ${p1} / ${p2}`);
    decisions.length = cursor;
    while (decisions.length > 0) {
      const last = decisions.at(-1);
      if (++last.digit < last.width) break;
      decisions.pop();
    }
    if (decisions.length === 0) return paths;
  }
}

function finish(state) {
  const battle = restore(state);
  const p1 = battle.sides[0].active[1].fainted ? 'move 1 1, pass' : 'move 1 1, move 3';
  assert(!battle.sides[0].active[0].fainted);
  assert.equal(battle.field.weather, 'raindance');
  assert(!battle.sides[1].active[0].fainted && battle.sides[1].active[1].fainted);
  const replies = p2Replies(battle);
  assert(replies.length > 0);
  let paths = 0;
  for (const reply of replies) {
    paths += exactTurn(state, p1, reply, (next) => {
      assert(next.ended && next.winner === 'p1', `Continuation failed against ${reply}`);
    });
  }
  return { replies: replies.length, paths };
}

const snapshot = JSON.stringify(root.toJSON());
const p2 = p2Replies(root);
assert.equal(p2.length, 27);
const records = [];
for (const opening of ['move 4, move 2 2', 'move 1 1, move 2 2']) {
  const successors = new Set();
  let openingPaths = 0, immediateWins = 0;
  for (const reply of p2) {
    openingPaths += exactTurn(snapshot, opening, reply, (next) => {
      if (next.ended) {
        assert.equal(next.winner, 'p1');
        immediateWins++;
      } else {
        successors.add(JSON.stringify(next.toJSON()));
      }
    });
  }
  let continuationReplies = 0, continuationPaths = 0;
  console.error(`${opening}: ${openingPaths} first-turn paths, ${successors.size} continuation states`);
  for (const state of successors) {
    const end = finish(state);
    continuationReplies += end.replies;
    continuationPaths += end.paths;
  }
  records.push({
    opening,
    openingReplies: p2.length,
    openingPaths,
    immediateWins,
    distinctContinuationSnapshots: successors.size,
    continuationReplies,
    continuationPaths,
    maxDecisions: successors.size ? 2 : 1,
  });
}
assert(records.every((r) => r.openingPaths > 0 && r.immediateWins <= r.openingPaths));
console.log(JSON.stringify({
  fixture, simulatorPin, showdownPin, historyStates: history.history_states,
  turn: project(root).turn, opposingRootChoices: p2, records,
}, null, 2));
