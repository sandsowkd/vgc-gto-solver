#!/usr/bin/env node
// Finite, case-specific support proof using arithmetic from pinned Showdown.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { Battle, check, counterState, getRecord, handle, project, showdownPin, simulatorPin, turn } from './check_reference.mjs';

const fixture = process.argv[2] ?? 'research/endgames/fixtures/batch-005/interrupt-the-coil.json';
const position = JSON.parse(fs.readFileSync(fixture, 'utf8'));
const history = check(fixture);
assert.equal(history.result, 'matched', history.detail);
const id = 'interrupt-the-coil';
handle({ cmd: 'start', id, format: 'gen9championsvgc2026regmc', seed: position.reference_seed,
  p1: { name: 'p1', team: position.packed_teams[0] }, p2: { name: 'p2', team: position.packed_teams[1] } });
const root = getRecord(id).battle;
turn(root, ['team 1234', 'team 1234']);
for (const pair of position.replay) turn(root, pair);

const snapshot = JSON.stringify(root.toJSON());
function copy(state = snapshot) {
  const battle = Battle.fromJSON(JSON.parse(state));
  battle.send = () => {};
  return battle;
}

const [[milotic, rillaboom], [indeedee, foeMilotic]] = root.sides.map((s) => s.active);
const mons = [milotic, rillaboom, indeedee, foeMilotic];
assert.deepEqual(mons.map((m) => m.species.id), ['milotic', 'rillaboom', 'indeedeef', 'milotic']);
assert.deepEqual(mons.map((m) => m.item), ['leftovers', 'miracleseed', 'colburberry', 'leftovers']);
assert.deepEqual(mons.map((m) => m.ability), ['competitive', 'grassysurge', 'psychicsurge', 'competitive']);
assert(mons.every((m) => m.isGrounded() && !m.fainted && !m.status && Object.keys(m.volatiles).length === 0));
assert.deepEqual(mons.map((m) => Object.entries(m.boosts).filter(([, v]) => v !== 0)),
  [[], [], [], [['atk', -1], ['spa', 2]]]);
assert(root.sides.every((s) => s.pokemonLeft === 2 && !root.canSwitch(s) && Object.keys(s.sideConditions).length === 0));
assert(root.sides.every((s) => s.choice.actions.length === 0));
assert.equal(root.field.terrain, 'grassyterrain');
assert(root.field.terrainState.duration >= 2);
assert(!root.field.weather && Object.keys(root.field.pseudoWeather).length === 0);
assert.equal(rillaboom.activeTurns, 1);
assert(rillaboom.getStat('spe') > foeMilotic.getStat('spe'));

const move = (name) => root.dex.moves.get(name);
const assertOrder = (m, priority, accuracy) => {
  assert.equal(move(m).priority, priority);
  assert.equal(move(m).accuracy, accuracy);
};
assertOrder('fakeout', 3, 100);
assertOrder('followme', 2, true);
assertOrder('scald', 0, 100);
assertOrder('woodhammer', 0, 100);
assertOrder('trickroom', -7, true);
assert.deepEqual(move('fakeout').secondaries, [{ chance: 100, volatileStatus: 'flinch' }]);
assert.deepEqual(move('mysticalfire').secondaries, [{ chance: 100, boosts: { spa: -1 } }]);
assert.deepEqual(move('woodhammer').recoil, [33, 100]);
for (const name of ['muddywater', 'coil', 'recover', 'hypnosis']) assert(move(name).priority <= 0);

function legalOpposingChoices() {
  const side = root.sides[1];
  const active = side.activeRequest?.active;
  assert(active && !side.activeRequest.forceSwitch && !side.activeRequest.teamPreview);
  assert.deepEqual(active.map((slot) => slot.moves.map((m) => m.id)),
    [['psychic', 'followme', 'mysticalfire', 'trickroom'], ['muddywater', 'coil', 'recover', 'hypnosis']]);
  const options = active.map((slot, i) => {
    assert(!slot.canMegaEvo && !slot.canTerastallize && !slot.canDynamax);
    return slot.moves.flatMap((m, index) => {
      assert(!m.disabled && m.pp > 0);
      const targets = root.actions.targetTypeChoices(m.target)
        ? [-2, -1, 1, 2].filter((loc) => root.validTargetLoc(loc, side.active[i], m.target))
        : [0];
      return targets.map((loc) => loc ? `move ${index + 1} ${loc}` : `move ${index + 1}`);
    });
  });
  const replies = options[0].flatMap((a) => options[1].map((b) => `${a}, ${b}`));
  assert.equal(replies.length, 48);
  for (const command of replies) assert(copy().choose('p2', command), command);
  return replies;
}

function damage(id, source, target, { reducedSpecialAttack = false, spread = false } = {}) {
  const ranges = [];
  for (const crit of [false, true]) {
    const rolls = [];
    for (let roll = 0; roll < 16; roll++) {
      const battle = copy();
      const mons = battle.sides.flatMap((s) => s.active);
      const actor = mons[source], defender = mons[target];
      if (reducedSpecialAttack) actor.boosts.spa = -1;
      const active = battle.dex.getActiveMove(id);
      active.willCrit = crit;
      active.spreadHit = spread;
      battle.setActiveMove(active, actor, defender);
      let draws = 0;
      battle.prng.random = (from, to) => {
        assert.equal(from, 16);
        assert.equal(to, undefined);
        draws++;
        return roll;
      };
      const amount = battle.actions.getDamage(actor, defender, active, true);
      assert(Number.isInteger(amount) && amount > 0);
      assert.equal(draws, 1);
      rolls.push(amount);
    }
    ranges.push({ crit, rolls, min: Math.min(...rolls), max: Math.max(...rolls) });
  }
  return { move: id, source, target, reducedSpecialAttack, spread, ranges,
    min: Math.min(...ranges.map((r) => r.min)), max: Math.max(...ranges.map((r) => r.max)) };
}

const fakeOut = damage('fakeout', 1, 3);
const scald = damage('scald', 0, 2);
const weakenedScald = damage('scald', 0, 2, { reducedSpecialAttack: true });
const woodHammer = damage('woodhammer', 1, 3);
const indeedeeDamage = [0, 1].flatMap((i) =>
  ['psychic', 'mysticalfire'].map((id) => damage(id, 2, i)));

const rillaboomLowerBound = rillaboom.hp - Math.max(...indeedeeDamage.filter((d) => d.target === 1).map((d) => d.max));
const miloticLowerBound = milotic.hp - Math.max(...indeedeeDamage.filter((d) => d.target === 0).map((d) => d.max));
const foeMiloticUpperBound = Math.min(foeMilotic.maxhp, foeMilotic.hp - fakeOut.min + 2 * Math.floor(foeMilotic.maxhp / 16));
assert(miloticLowerBound > 0);
assert(Math.min(scald.min, weakenedScald.min) >= indeedee.hp);
assert(woodHammer.min >= foeMiloticUpperBound);
const maxRecoil = Math.ceil(foeMiloticUpperBound * 0.33);
assert(rillaboomLowerBound > maxRecoil);
for (const [m, ids] of [[milotic, ['scald','protect']], [rillaboom, ['fakeout','woodhammer']]]) {
  assert(ids.every((id) => m.getMoveData(id).pp > 0));
}

const opening = 'move 1 1, move 4 2';
const continuation = 'move 4, move 2 2';
const replies = legalOpposingChoices();
// One end-to-end trace per legal opening cross-checks the policy and request
// strings. The certificate relies on the bound and effect checks above.
for (const reply of replies) {
  const b = copy();
  turn(b, [opening, reply]);
  assert(!b.ended && !b.sides[1].active[1].fainted && b.sides[1].active[0].fainted);
  assert(b.sides[1].active[1].hp <= foeMiloticUpperBound);
  assert(b.sides[0].active[1].hp >= rillaboomLowerBound);
  turn(b, [continuation, 'pass, move 1']);
  assert(b.ended && b.winner === 'p1');
}
// An independent mixture of the two root replies gives every losing
// countertree positive probability, regardless of P1's opening.
const sleepReply = 'move 2, move 4 2';
const roomReply = 'move 4, move 1';
assert(replies.includes(sleepReply) && replies.includes(roomReply));

function ownChoices(battle) {
  const side = battle.sides[0];
  const request = side.activeRequest;
  assert(request.active && !request.forceSwitch && !request.teamPreview && !battle.canSwitch(side));
  const options = request.active.map((slot, i) => {
    const actor = side.active[i];
    if (actor.fainted) return ['pass'];
    assert(!slot.canMegaEvo && !slot.canTerastallize && !slot.canDynamax);
    return slot.moves.flatMap((m, index) => {
      if (m.disabled) return [];
      const targets = battle.actions.targetTypeChoices(m.target)
        ? [-2, -1, 1, 2].filter((loc) => battle.validTargetLoc(loc, actor, m.target))
        : [0];
      return targets.map((loc) => loc ? `move ${index + 1} ${loc}` : `move ${index + 1}`);
    });
  });
  const state = JSON.stringify(battle.toJSON());
  return options[0].flatMap((a) => options[1].map((b) => `${a}, ${b}`))
    .filter((choice) => copy(state).choose('p1', choice));
}

function witnessTurn(state, p1, p2, tie) {
  const battle = copy(state);
  const draws = [];
  battle.prng.random = (from, to) => {
    const low = to === undefined ? 0 : from;
    const width = (to ?? from) - low;
    assert(Number.isInteger(width) && width > 0 && width <= 2 ** 32);
    const actor = battle.activePokemon?.side.n;
    let digit = 0;
    if (width === 2) digit = tie;
    if (width === 3 || (actor === 0 && [100, 24, 16].includes(width))) digit = width - 1;
    draws.push({ low, width, value: low + digit });
    return low + digit;
  };
  battle.prng.rng.next = () => { throw new Error('Unexpected untracked PRNG call'); };
  turn(battle, [p1, p2]);
  return { battle, draws };
}

const rillaMuddy = damage('muddywater', 3, 1, { spread: true });
const soloMuddy = damage('muddywater', 3, 0);
const scaldIntoFoeMilotic = damage('scald', 0, 3);
assert(move('muddywater').secondaries.some((s) => s.chance === 30 && s.boosts?.accuracy === -1));
assertOrder('protect', 4, true);
assert.equal(move('icywind').accuracy, 95);
for (const m of [milotic, rillaboom]) {
  assert(m.moveSlots.every(({ id }) => move(id).category === 'Status' || move(id).accuracy <= 100));
}
assert(!rillaboom.moveSlots.some((m) => ['protect', 'detect', 'endure', 'sleeptalk'].includes(m.id)));
assert(foeMilotic.getMoveData('coil').pp >= 9);
const grassHeal = Math.floor(rillaboom.maxhp / 16);
const rillaDamage = rillaMuddy.ranges[1].max;
const rillaHits = Math.ceil(rillaboom.maxhp / (rillaDamage - grassHeal));
assert.equal(rillaHits, 4);
const leftoversHeal = Math.floor(milotic.maxhp / 16);
const soloDamage = soloMuddy.ranges[1].max;
const soloHits = Math.ceil(milotic.maxhp / (soloDamage - 2 * leftoversHeal));
assert.equal(soloHits, 5);
// At most four grass turns can remain. Scald is the only attacking move
// that needs to land before a Muddy Water accuracy drop. Its normal minimum
// is covered by Grass + Leftovers while waiting, and the last such hit is
// survivable even after the terrain expires.
assert(scaldIntoFoeMilotic.ranges[0].min <= 2 * Math.floor(foeMilotic.maxhp / 16));

function trap(battle) {
  if (battle.ended) return battle.winner === 'p2';
  const [[ourMilo, rilla], [redirector, foe]] = battle.sides.map((s) => s.active);
  if (foe.fainted || foe.status || (!rilla.fainted && (rilla.status !== 'slp' || rilla.statusState.time < 2))) return false;
  assert(foe.boosts.spa >= 2 && foe.boosts.accuracy >= 0);
  assert(!battle.field.weather);
  assert(battle.field.terrain === 'grassyterrain' && battle.field.terrainState.duration <= 4);
  assert(foe.hp > scaldIntoFoeMilotic.ranges[0].min);
  assert(ourMilo.fainted || (ourMilo.boosts.spa === 0 && ourMilo.boosts.accuracy === 0));
  assert(foe.item === 'leftovers');
  assert(ourMilo.fainted || ourMilo.item === 'leftovers');
  for (const m of [ourMilo, rilla].filter((m) => !m.fainted)) {
    assert(m.moveSlots.reduce((total, slot) => total + slot.pp, 0) > 18);
    assert.equal(m.boosts.spd, 0);
  }
  assert.equal(foe.boosts.spd, 0);
  assert(foe.getMoveData('muddywater').pp >= rillaHits + soloHits);
  assert(foe.getMoveData('coil').pp >= 4 + soloHits);
  assert(redirector.fainted || redirector.getMoveData('followme').pp >= rillaHits + 4 + 2 * soloHits);
  return true;
}

const alternatives = [];
let roomContinuations = 0;
const roots = ownChoices(root);
assert.equal(roots.length, 72);
assert(roots.includes(opening));
for (const row of roots.filter((c) => c !== opening)) {
  const protectionFromSleep = row.endsWith(', move 4 2');
  const opponent = protectionFromSleep ? roomReply : sleepReply;
  const first = witnessTurn(snapshot, row, opponent, 0);
  const after = first.battle;
  if (!protectionFromSleep) {
    assert(trap(after), `No losing tail after ${row} / ${opponent}`);
    alternatives.push({ row, opponent, draws: first.draws, after: counterState(after), tail: 'sleep-and-accuracy' });
    continue;
  }
  assert(!after.ended && after.field.pseudoWeather.trickroom);
  assert(after.sides[1].active.every((m) => !m.fainted));
  const branch = JSON.stringify(after.toJSON());
  const continuationProofs = ownChoices(after).map((choice) => {
    for (const tie of [0, 1]) {
      const resolution = witnessTurn(branch, choice, sleepReply, tie);
      if (trap(resolution.battle)) return { choice, opponent: sleepReply, draws: resolution.draws, after: counterState(resolution.battle) };
    }
    throw new Error(`No losing tail after ${row}, then ${choice}`);
  });
  assert(continuationProofs.length > 0);
  roomContinuations += continuationProofs.length;
  alternatives.push({ row, opponent, draws: first.draws, after: counterState(after), continuationProofs, tail: 'sleep-and-accuracy' });
}

const temptingRow = 'move 1 1, move 2 2';
let branch = witnessTurn(snapshot, temptingRow, sleepReply, 0).battle;
const exampleLoss = [];
while (!branch.ended) {
  assert(exampleLoss.length < 18);
  const [ourMilo, grass] = branch.sides[0].active;
  const canProtect = grass.fainted && !ourMilo.fainted && !ourMilo.volatiles.stall;
  const ourSlot = ourMilo.fainted ? 'pass' : canProtect ? 'move 4' : 'move 1 2';
  const choice = `${ourSlot}, ${grass.fainted ? 'pass' : 'move 2 2'}`;
  const opponent = canProtect ? 'pass, move 2' : 'pass, move 1';
  const next = witnessTurn(JSON.stringify(branch.toJSON()), choice, opponent, 0);
  branch = next.battle;
  exampleLoss.push({ choice, opponent, draws: next.draws, after: counterState(branch) });
}
assert.equal(branch.winner, 'p2');

console.log(JSON.stringify({
  simulatorPin, showdownPin, fixture, turn: project(root).turn, historyStates: history.history_states,
  opening, continuation, opposingRootChoices: replies,
  damage: [fakeOut, scald, weakenedScald, woodHammer, ...indeedeeDamage, rillaMuddy, soloMuddy, scaldIntoFoeMilotic],
  bounds: { rillaboomLowerBound, miloticLowerBound, foeMiloticUpperBound, maxRecoil },
  tail: { rillaDamage, rillaHits, grassHeal, soloDamage, soloHits, leftoversHeal, roomContinuations },
  alternatives, exampleLoss, exactWinningSupport: true, uniqueOpeningVerified: true,
}, null, 2));
