# Browser replay of solver streams

The archived bodies came from the production solver at `a94cc33` through
site revision `0557c3b`. Both inputs used seed 1 and zero censored rollouts.
`gengar-snow.sse.gz` contains the time-limited 214×306 opening. `complete.sse.gz`
contains a complete 60×96 doubles solve. The adjacent JSON files record the
SHA-256 of the raw streams and request fixtures.

Run from the repository root at the commit that adds these records. The parser
sources are pinned by the hashes in the reports. Use Node 24 and Chromium,
and run `npm ci` first. Set `CHROMIUM_PATH` if Chromium is installed elsewhere.

```sh
results=benchmarks/decision-evaluation/solve-stream-parser
mkdir -p .cache
scratch=$(mktemp -d .cache/solve-stream-replay.XXXXXX)
git show "$(cat "$results/baseline-revision.txt"):web/src/api.ts" > "$scratch/baseline.ts"
cp web/src/api.ts "$scratch/candidate.ts"
gzip -dc "$results/gengar-snow.sse.gz" > "$scratch/gengar-snow.sse"
gzip -dc "$results/complete.sse.gz" > "$scratch/complete.sse"
node "$results/benchmark.mjs" "$scratch" "$scratch/gengar-snow.sse" \
  benchmarks/decision-evaluation/fixtures/gengar-snow.json "$scratch/gengar-snow.json"
node "$results/benchmark.mjs" "$scratch" "$scratch/complete.sse" \
  examples/doubles.json "$scratch/complete.json"
```

The browser replays bytes already in memory. Timings include stream decoding,
frame handling, and JSON parsing. The digest check runs after each timed parse.
The results measure browser work separately from server compute and transfer.
