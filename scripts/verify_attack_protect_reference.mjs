#!/usr/bin/env node
// Replay every recorded countertree branch and the winning reply coverage in
// pinned Pokémon Showdown. Supply the same legal integer chance draws to both
// engines, verify their ranges, and compare the resulting mechanics state.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import {createRequire} from 'node:module';
import {execFileSync} from 'node:child_process';
const root=process.cwd();
const engine=path.join(root,'.cache/reference/ninjask');
const showdown=path.join(root,'.cache/reference/showdown');
for (const [repo,pin] of [[engine,'8a59175f3915771285cd16fce5d7f788610ff242'],[showdown,'3a766f2cfb5e51c1e428cfe87d0dba91a8f01640']]) {
 assert.equal(execFileSync('git',['-C',repo,'rev-parse','HEAD'],{encoding:'utf8'}).trim(),pin);
}
process.env.NINJASK_SHOWDOWN=showdown;
const server=path.join(engine,'refsim/server.js');
let source=fs.readFileSync(server,'utf8');
const loop=source.indexOf('const rl = readline.createInterface(');assert(loop>0);
source=source.slice(0,loop).replace(/^#![^\n]*\n/,'')+'\nmodule.exports={handle,getRecord,project,Battle};\n';
const mod={exports:{}};
new Function('require','module','exports','__dirname','__filename',source)(createRequire(server),mod,mod.exports,path.dirname(server),server);
const {handle,getRecord,project,Battle}=mod.exports;
const fixture=JSON.parse(fs.readFileSync('examples/attack-and-protect.json','utf8'));
const certificatePath=process.argv[2]??'benchmarks/project-notes/attack-and-protect-certificate.json.gz';
let bytes=fs.readFileSync(certificatePath);
if(certificatePath.endsWith('.gz'))bytes=zlib.gunzipSync(bytes);
const cert=JSON.parse(bytes.toString('utf8'));
function packed(team) {
 return team.map(p=>[p.species,'',p.item,p.ability,p.moves.join(','),p.nature,p.points.join(','),'','','','50',''].join('|')).join(']');
}
handle({cmd:'start',id:'initial',format:cert.format,seed:'sodium,'+'0'.repeat(64),p1:{name:'p1',team:packed(fixture.teams[0])},p2:{name:'p2',team:packed(fixture.teams[1])}});
for(const side of ['p1','p2'])handle({cmd:'choose',id:'initial',side,choice:'team 12'});
const initial=getRecord('initial').battle;
for(let s=0;s<2;s++)for(let i=0;i<2;i++)initial.sides[s].pokemon[i].hp=fixture.teams[s][i].hp;
initial.field.weatherState.duration=1;
initial.field.addPseudoWeather('trickroom',initial.sides[1].pokemon[0]);
initial.field.pseudoWeather.trickroom.duration=1;
initial.makeRequest('move');
const initialSnapshot=JSON.stringify(initial.toJSON());
function clone(snapshot) {
 const b=Battle.fromJSON(JSON.parse(snapshot));b.send=()=>{};return b;
}
function thin(b) {
 const p=project(b);
 return {ended:p.ended,winner:p.winner,field:p.field,sides:p.sides.map(s=>s.pokemon.map(m=>({species:m.species,hp:m.hp,maxhp:m.maxhp,item:m.item,ability:m.ability,status:m.status,boosts:m.boosts,stats:m.storedStats,volatiles:m.volatiles,moves:m.moves.map(m=>({id:m.id,pp:m.pp}))})))};
}
let comparedTurns=0,comparedDraws=0,lossLeaves=0;
function play(b,own,opponent,drawStrings,expected) {
 const draws=drawStrings.map(line=>{
  const m=/^random\((\d+)\) = (\d+)$/.exec(line);assert(m,`Unknown native draw: ${line}`);
  const n=Number(m[1]),value=Number(m[2]);assert(n>0&&value>=0&&value<n);return {n,value};
 });
 let cursor=0;
 b.prng.random=(from,to)=>{
  assert.notEqual(from,undefined,'Unexpected noninteger reference draw');
  const low=to===undefined?0:from;
  const n=to===undefined?from:to-from;
  const draw=draws[cursor++];assert(draw,'Reference requested an extra draw');assert.equal(n,draw.n,`Draw ${cursor} range`);
  return low+draw.value;
 };
 assert(b.choose('p1',own),`Reference rejected P1 ${own}`);
 assert(b.choose('p2',opponent),`Reference rejected P2 ${opponent}`);
 assert.equal(cursor,draws.length,'Reference consumed fewer draws');
 assert.deepEqual(thin(b),expected,`${own} / ${opponent}`);
 comparedTurns++;comparedDraws+=cursor;
}
function walk(snapshot,node) {
 if(node.kind==='loss') {
  const b=clone(snapshot);assert(b.ended&&b.winner==='p2');lossLeaves++;return;
 }
 assert.equal(node.kind,'node');assert(node.player_one_choices.length>0);
 for(const branch of node.player_one_choices) {
  const b=clone(snapshot);
  play(b,branch.own_choice,node.opponent_choice,branch.random_draws,branch.after);
  walk(JSON.stringify(b.toJSON()),branch.next);
 }
}
for(const c of cert.countertrees) {
 const b=clone(initialSnapshot);
 play(b,c.own_choice,c.opponent_choice,c.random_draws,c.after);
 walk(JSON.stringify(b.toJSON()),c.continuation_countertree);
}
for(const record of cert.winning_playthroughs) {
 const b=clone(initialSnapshot);
 for(const phase of ['opening','finish']) {
  const step=record[phase];play(b,step.own_choice,step.opponent_choice,step.random_draws,step.after);
 }
 assert(b.ended&&b.winner==='p1');
}
{
 const b=clone(initialSnapshot);
 for(const phase of ['opening','finish']) {
  const step=cert.iron_head_counterexample[phase];play(b,step.own_choice,step.opponent_choice,step.random_draws,step.after);
 }
 assert(b.ended&&b.winner==='p2');
}
console.log(JSON.stringify({simulator_commit:cert.simulator_commit,showdown_commit:'3a766f2cfb5e51c1e428cfe87d0dba91a8f01640',method:'Pinned Showdown replay of every recorded native integer chance draw, with range validation and matching HP, items, abilities, statuses, boosts, stats, PP, volatiles, field and terminal outcomes.',alternative_roots:cert.countertrees.length,lossLeaves,winning_playthroughs:cert.winning_playthroughs.length,comparedTurns,comparedDraws,iron_head_counterexample:true,failures:0},null,2));
