// Usage: node scripts/export-regulation.mjs <Ninjask checkout> <built Showdown checkout> <ma|mb|md>
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const [engine, showdown, regulation] = process.argv.slice(2);
const pins = {
  ma: '81c39fb3facd0c82bc6753295b2b079190fa3e6f',
  mb: '59d1ddf8aa3d01bb54ad3a5a0721b8543f5ceeb4',
  md: '59d1ddf8aa3d01bb54ad3a5a0721b8543f5ceeb4',
};
const commit = (dir) =>
  execFileSync('git', ['-C', dir, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
if (!pins[regulation] || commit(showdown) !== pins[regulation])
  throw Error('Use the pinned Showdown checkout');
if (commit(engine) !== '8a59175f3915771285cd16fce5d7f788610ff242')
  throw Error('Use the pinned Ninjask exporter');
const format = 'gen9championsvgc2026reg' + regulation;
const dex = JSON.parse(
  execFileSync(process.execPath, [resolve(engine, 'refsim/export_format.js'), format], {
    env: { ...process.env, NINJASK_SHOWDOWN: resolve(showdown) },
    maxBuffer: 10 * 1024 * 1024,
  }),
);
dex.format.showdownCommit = pins[regulation];
const file = 'data/' + format + '.json';
const json = JSON.stringify(dex) + '\n';
mkdirSync('data', { recursive: true });
writeFileSync(file, json);
console.log(createHash('sha256').update(json).digest('hex'), file);
