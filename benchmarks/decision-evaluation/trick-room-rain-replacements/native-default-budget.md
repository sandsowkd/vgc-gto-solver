# Native 96-sample gate through the interactive solver

Freeze `45d7d65650bf83e773937a84746388a3aab21d14` and the 71 fixture
hashes, three candidate seeds and 516/336-tail tables from the existing
96/128 replay. Use two threads, Greedy continuation, 128 samples per
action, a 256-turn cap and the app's 30-second wall budget.
[Frozen 96/128 comparison](default-budget-staged.md)

The app sends `anytime: true`, so this prototype exercises the existing
interactive breadth sampler, including `Control` and the initial
provisional-solution callback. The fixed arm traverses the same path
with its gate disabled. Eligible states are unilateral completed-turn
replacements. Both cells must reach 96 uncensored samples and have
strictly separated exact intervals at the completed round. Later
rounds keep the same seed and counter semantics. The experiment uses
the archived matrix algorithm for comparison and checks the app's
alternating solver on each sampled matrix after the timer stops.

Run both timing orders for each fixture and seed and alternate which
order comes first. Verify exact outcome cells, strategies, progress
counts and coverage. Measure native time after replay setup. Use the
same collection-seed grouped bootstrap and execution-order breakdown
as the 128/256 native run. Check modal actions with the app's matrix
algorithm separately. No HTTP, browser or hosted time is included.
[Prior timing methodology](native-staged.md)

Freeze the controls on Trick Room–rain replay 602360043 with solver
seed 47 and Gengar–snow replay 602364001 with solver seed 11, both
from the Greedy–Tactical assignment. Test a one-turn cap, an already
expired budget, deadline expiry after the first streamed checkpoint,
and cancellation after that checkpoint. Compare the fixed and staged
responses and progress. A focused sampler test rejects an incomplete
96-sample batch, a capped rollout and a deadline-cancelled rollout.

## Results

All 426 paired timings matched the prior cells and strategies under the
archived matrix solver. Coverage and progress always agreed with the
attempted samples, and every timed solve emitted its initial checkpoint.
The app's alternating solver changed one mixture on Gengar–snow and
kept every modal action. All 214,400 timed rollouts resolved.

| Matchup | Fixed-first fixed / staged | Staged-first fixed / staged | Native time saved [descriptive 95% interval] | Rollouts saved |
| --- | ---: | ---: | ---: | ---: |
| Trick Room–rain | 7.22 / 7.08 s | 7.18 / 7.26 s | 0.37% [−2.29%, +3.07%] | 128 of 66,048 (0.19%) |
| Gengar–snow | 5.06 / 4.43 s | 5.05 / 4.61 s | 10.54% [+5.31%, +15.57%] | 3,584 of 43,008 (8.33%) |

On both control fixtures, each one-turn-cap arm processed 256 censored
rollouts and returned coverage without a point solution. Expiry at
start returned no samples or recommendation. Expiry after the first
checkpoint kept the two observed cells and the incomplete-sample
warning. Cancellation at that checkpoint returned `Solve cancelled`
with two samples recorded. The staged and fixed responses agreed in
all eight control comparisons. A planned early stop records the
actual sample count and uses its own diagnostic.
[Native timings and control results](native-default-budget.json.gz)

The prototype stays experimental. The suite-specific tables are
research settings. The [shared-threshold audit](shared-default-gate.md)
tests a single configurable threshold and a third published opening.

## Reproduction

Apply the [experiment patch](native-default-budget.patch.gz) to the
frozen revision and build the Rust example in release mode.

```sh
cargo build --locked --release --example bench_replacement_control
archive=benchmarks/decision-evaluation/trick-room-rain-replacements
python3 "$archive/native_default_budget.py" \
  target/release/examples/bench_replacement_control TRICK_POSITIONS OUTPUT
```

The runner verifies the fixture manifests and materializes Gengar–snow
from the existing collection. [Binary fingerprint](native-default-budget-binary.sha256)
