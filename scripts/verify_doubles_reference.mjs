#!/usr/bin/env node
// Differential check of the authored fixture against the pinned Showdown engine.
// Run scripts/setup-reference.sh first. The reference stays outside production.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { createRequire } from 'node:module';
import { execFileSync } from 'node:child_process';

const root = process.cwd();
const referenceRoot = path.join(root, '.cache/reference');
const engine = path.join(referenceRoot, 'ninjask');
const showdown = path.join(referenceRoot, 'showdown');
for (const [repo, pin] of [[engine,'8a59175f3915771285cd16fce5d7f788610ff242'],[showdown,'3a766f2cfb5e51c1e428cfe87d0dba91a8f01640']]) {
  assert.equal(execFileSync('git',['-C',repo,'rev-parse','HEAD'],{encoding:'utf8'}).trim(),pin);
}
process.env.NINJASK_SHOWDOWN = showdown;
// Reuse upstream's projection and command handlers without its stdin loop.
const server = path.join(engine,'refsim/server.js');
let source = fs.readFileSync(server,'utf8');
const loop = source.indexOf('const rl = readline.createInterface(');
assert(loop > 0);
source = source.slice(0,loop).replace(/^#![^\n]*\n/, '') + '\nmodule.exports = {handle, getRecord, project, PRNG};\n';
const module = {exports:{}};
new Function('require','module','exports','__dirname','__filename',source)(createRequire(server),module,module.exports,path.dirname(server),server);
const {handle,getRecord,project,PRNG} = module.exports;
const fixture = JSON.parse(fs.readFileSync('examples/doubles-sand-trick-room.json','utf8'));
const temp = fs.mkdtempSync(path.join(os.tmpdir(),'vgc-doubles-reference-'));
const input = path.join(temp,'position.json');
const binary = path.join(root,'target/release/vgc-gto-solver');
function native(command, position) {
  fs.writeFileSync(input,JSON.stringify(position));
  return JSON.parse(execFileSync(binary,[command,input],{encoding:'utf8',maxBuffer:16*1024*1024}));
}
function packed(team) {
  return team.map(p=>[p.species,'',p.item,p.ability,p.moves.join(','),p.nature,p.points.join(','),'','','','50',''].join('|')).join(']');
}
function thin(p) {
  return {
    ended:p.ended,winner:p.winner,
    weather:p.field.weather,weatherTurns:p.field.weatherState.duration??0,
    trickRoom:p.field.pseudoWeather.trickroom?.duration??0,
    sides:p.sides.map(s=>s.pokemon.map(m=>({species:m.species,hp:m.hp,maxhp:m.maxhp,item:m.item,ability:m.ability,status:m.status,boosts:m.boosts,stats:m.storedStats,moves:m.moves.map(m=>({id:m.id,pp:m.pp}))}))),
  };
}
let cases=0, comparedBoundaries=0;
const records=[];
try {
 for (let seed=0;seed<4;seed++) {
  const p={...fixture,reference_seed:'sodium,'+seed.toString(16).padStart(64,'0')};
  const initial=native('inspect',p);
  const replies=initial.actions[1].map(a=>a.choice);
  for (let index=0;index<replies.length;index++) {
   const first=replies[index];
   const branch={...p,replay:[['move 4, move 4',first]]};
   const inspected=native('inspect',branch);
   // Every root reply, plus every final reply for the intact Protect/Wide Guard
   // board. First/middle/last final choices cover altered friendly-target boards.
   const choices=inspected.projection.ended?['']:inspected.actions[1].map(a=>a.choice);
   const selected=first==='move 4, move 1'?choices:[...new Set([choices[0],choices[Math.floor(choices.length/2)],choices.at(-1)])];
   for (const last of selected) {
    const id='example';
    handle({cmd:'start',id,format:'gen9championsvgc2026regmc',seed:p.reference_seed,p1:{name:'p1',team:packed(p.teams[0])},p2:{name:'p2',team:packed(p.teams[1])}});
    handle({cmd:'choose',id,side:'p1',choice:'team 12'});
    handle({cmd:'choose',id,side:'p2',choice:'team 12'});
    const b=getRecord(id).battle;
    assert(b.actions.runMegaEvo(b.sides[1].pokemon[1]));
    for (let s=0;s<2;s++) for (let i=0;i<2;i++) b.sides[s].pokemon[i].hp=p.teams[s][i].hp;
    b.field.weatherState.duration=2;
    b.field.addPseudoWeather('trickroom',b.sides[1].pokemon[1]);
    b.field.pseudoWeather.trickroom.duration=1;
    b.makeRequest('move');
    // The authored state overrides are not battle turns. Align the reference
    // generator to native's exact initial boundary after constructing that state.
    b.prng=new PRNG(initial.projection.prng);
    const states=[thin(project(b))];
    for (const [side,choice] of [['p1','move 4, move 4'],['p2',first]]) {
      const result=handle({cmd:'choose',id,side,choice});
      assert(!Object.values(result.errors).some(Boolean),JSON.stringify(result.errors));
    }
    states.push(thin(project(b)));
    const replay=[['move 4, move 4',first]];
    if (!b.ended) {
      const target=b.sides[1].pokemon[0].hp>0?1:2;
      const own=`move 1, move 1 ${target}`;
      replay.push([own,last]);
      for (const [side,choice] of [['p1',own],['p2',last]]) {
       const result=handle({cmd:'choose',id,side,choice});
       assert(!Object.values(result.errors).some(Boolean),JSON.stringify(result.errors));
      }
      states.push(thin(project(b)));
    }
    const actual=native('trace',{...p,replay}).filter((_,i)=>i%2===0).map(thin);
    assert.deepEqual(actual,states,`seed ${seed}, ${first}, ${last}`);
    assert(b.ended && b.winner==='p1');
    comparedBoundaries+=states.length;cases++;
    handle({cmd:'close',id});
   }
  }
  records.push({seed,legalFirstReplies:replies.length});
 }
 console.log(JSON.stringify({simulator_commit:'8a59175f3915771285cd16fce5d7f788610ff242',showdown_commit:'3a766f2cfb5e51c1e428cfe87d0dba91a8f01640',method:'Seeded differential check of HP, stats, boosts, abilities, held items, move PP, weather, Trick Room and terminal outcomes at each full decision boundary. Separate from the damage-bound certificate.',cases,comparedBoundaries,failures:0,records},null,2));
} finally { fs.rmSync(temp,{recursive:true,force:true}); }
