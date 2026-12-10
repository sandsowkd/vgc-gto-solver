# Interactive application

## Run and deploy

Use Rust 1.100.0 and Node 24 LTS (Node 23.6 was also used locally). From the repository root:

```sh
npm ci
npm run dev
```

Open http://127.0.0.1:5173. The command starts Vite with an `/api` proxy and the **release-mode** native Axum backend on 127.0.0.1:8787. The first Rust build can take several minutes. Ctrl-C stops both children. The CLI remains `cargo run --release -- solve examples/doubles.json`.

Production, on one machine:

```sh
npm ci
npm run build
cargo build --locked --release --bin server
./target/release/server
```

Open http://127.0.0.1:8787. Ship `web/dist/`, the native binary and third-party notices together; run with the repository/package root as working directory. Axum serves the Vite build and its API from the same origin. No Node process, database or network data API is needed in production. Fonts and sprite artwork currently load externally with system-font/text fallbacks.

`VGC_BIND` changes the listen address (default loopback). `VGC_THREADS` caps native solve threads (1 through min(8, logical CPUs)); default requests use at most four. `VGC_APP_ORIGIN=https://solver.example` permits a separately hosted frontend. Public deployment needs a TLS reverse proxy, authentication/rate limiting and per-user job ownership before sharing a single service with untrusted users. The current job IDs and one-job admission limit suit a personal local workspace, not multi-tenant hosting. Do not expose the local service directly to the Internet.

The personal site's Vercel project builds the frontend with `npm run build -- --base=/vgc/`
and serves it at [huangjeremy.com/vgc](https://huangjeremy.com/vgc). The site rewrites
`/vgc/api/*` to the Rust function in `api/vgc.rs`. This function runs the same
Axum API and native solver. A streaming solve stays in one invocation for its entire
lifetime. It emits progress and a terminal result or error as server-sent events.
Closing the stream requests cooperative cancellation. An interrupted connection can
be retried from the same board and configuration.


## Integration and resource limits

The React/TypeScript app calls the Rust library through Axum; it never starts a CLI subprocess per solve and contains no second damage engine. API routes:

| Route | Purpose |
| --- | --- |
| `GET /api/health` | Native readiness and pinned format |
| `GET /api/catalog?regulation=m-d` | Locally bundled rules, presets, usage where available, supported selections, and limits |
| `POST /api/validate?regulation=m-d` | One Pokémon set; returns native Champions stats |
| `POST /api/inspect` | Board plus history → engine state, complete legal joint actions, events |
| `POST /api/solve-stream` | `{board, config, anytime?}` → progress and optional checkpoint events and final result or error |
| `POST /api/solve` | Local job ID. On Vercel this also serves the streaming API. |
| `GET /api/jobs/:id` | Phase, coverage, actual samples, numerical convergence, result/error |
| `POST /api/jobs/:id/cancel` | Cooperative cancellation |
| `POST /api/advance` | `{board, step}` → replayed native next state and event log |
| `POST /api/advance-manual` | `{board, choices, outcomes}` → matching replay step and inspection |
| `POST /api/replay` | `{board, preview?}` → active Pokémon, HP and field frames with native battle events |
| `POST /api/draft` | `{rosters}` → bring-four and lead-two strategies for two six-Pokémon rosters |
| `POST /api/import` | Validated PokePaste URL → raw team text |

The workspace starts with one rollout per legal action pair on normal turns and
128 per pair at replacement decisions. It solves the complete estimated matrix
with the selected regret-matching algorithm. The timeout defaults to 30 seconds
and ranges from 1 to 60 seconds in advanced settings.

The workspace opts into a shorter response with the `VGC-Result-Format: display-v1`
request header. On a complete ordinary move decision the stream's final result
includes `display_summary` with sampled-pair count, win/draw/loss distribution
and worst-case utility by action for each side. This response carries empty
`matrix.cells` and null `matrix.payoff`. Requests without the header keep their
existing response, and replacement results include per-choice rollout counts.

With interactive sampling enabled, the first stage tests a small rectangle of
legal moves, support plays and switches. It cycles through every active reserve
pair before widening the rectangle. The ranking changes sampling order only.
Payoffs remain terminal win/loss/draw averages. The stream carries progressively wider checkpoints and a final result. A deadline can leave the full matrix unavailable,
in which case the UI shows a provisional strategy over a completely observed
subset, plus coverage by reserve pair. The standard solution
remains empty when the full action matrix is unavailable. Unseen and
censored outcomes retain their original status.

VGC Draft is a separate workspace at /vgc-draft with its own roster save.
Import or edit six Pokémon per player. Each side has 90 bring-four, lead-two
choices, with the order within the lead pair taken from the roster. Draft uses
native battles with a fixed Greedy continuation for up to three independent
rollouts per matchup. The 30-second budget prioritizes breadth, and the displayed
mix and worst case use the evaluated lineups. Draft and the battle app share the
same hosted API.

A board is `{position: <explicit-teams Position>, history: [{choices: [p1, p2], seed}]}`. History replays from its original setup with the native RNG reset to each recorded decision seed. This preserves hidden engine counters/volatiles without treating the state projection as a lossless save. The **Back** button beside **Advance** and the header’s **Undo** both roll back one decision and restore the solution and turn inputs from before it in the current playthrough. You can edit the same manual outcomes or replay the same seeded turn. **Restart** in Turn explorer clears history for the same starting position. Battle end is inspectable. A forced replacement can pause within a turn, and a waiting side sends an empty choice. The solver models that side with one no-op action. The UI uses engine choice strings and labels the incoming reserve, move targets and Mega choices. At a replacement request, Turn explorer shows legal send-in choices as
buttons. A player with multiple choices must pick one before continuing. The strategy rows
load the selected joint choice and the opponent’s highest-frequency reply, then focus Turn
explorer. For a replacement against a waiting opponent, the rows show per-choice rollout counts.

One solve per process at a time. Excess requests to a busy process receive 429. CPU work runs in `spawn_blocking`, with Rayon threads bounded by the service cap. Web solves require a 1–60000 ms soft budget, 1–4096 samples/pair, 1–512 rollout turns, at most 500000 matrix iterations, and at most 65536 root action pairs. Request bodies are limited to 1 MiB and history to 80 decisions. The local polling API retains at most 16 jobs and prunes completed jobs after 15 minutes on submission. Cancellation is checked within rollout decisions and matrix iterations. A started rollout finishes after a budget deadline to avoid length-biased censoring, but explicit cancellation interrupts it and discards the job result. Board edits invalidate results and abort the active solve stream.

PokePaste imports accept only HTTPS `pokepast.es` and a 16-hex-digit path, with no credentials, explicit nondefault port, query or fragment. The service constructs the upstream URL itself, follows no redirects, uses an eight-second timeout, and stops downloads above 512 KiB. It cannot fetch arbitrary supplied hosts/paths. Application validation errors use `{error: {message}}`; malformed JSON/schema failures additionally use Axum's 4xx rejection text, which the client displays.

Use the header selector in either app to switch rules and restore the board or
draft rosters for that regulation. Fresh visits default to M-D. Saved positions
and shared links carry `position.regulation`, and draft requests carry
`regulation` at the top level. Both use `m-a`, `m-b`, `m-c`, or `m-d`.
Legacy inputs and API calls without a regulation continue to use M-C.

## Interaction and interpretation

The board starts with editable published sets. Click a Pokémon to search supported species, select a source-attributed preset, then edit its legal set and battle state. Add up to two reserves per side and use **Lead A** or **Lead B** to change starting leads. A missing slot supports 1v1/2v1. Set up living leads or replay into a knockout when a living reserve can replace them. Field and side-condition durations are visible on the board. Field edits preserve other visible field properties and explicitly override entry effects. Leaving them untouched preserves native entry abilities.
With the matching stone, the editor can start a Pokémon already Mega Evolved. This uses its Mega stats, types and ability, with one Mega slot per side. Active Pokémon can start with the previous turn's Protect streak, which updates the engine's consecutive-use odds.

Showdown imports use MIT `@pkmn/sets`. Explicit `SPs:` and `Stat Points:` mean Champions points. `EVs:` requires explicit confirmation that the numbers already represent SP; values above 32/stat or 66 total are rejected even when confirmed. No conversion is performed. Custom IVs, Tera/Dynamax fields and non-level-50 sets are rejected. Mega species labels normalize to the base species only with a matching stone and
a valid pre-Mega ability; imports with a post-Mega-only ability must explicitly choose the base
ability in the editable paste text. Import up to six, then choose up to four to bring. The first two selected lead. Export uses `SPs:`. Separate sides have separate imports. JSON exports retain seeded history. Text exports retain starting sets.

Strategy rows always describe **correlated joint actions**. Player 2 EVs are converted to Player 2 utility. Win/draw/loss bars weight each cell's observed proportions by the solved strategy pair; they are estimates under the continuation policies, not empirical head-to-head tournament results. Utility is win + half draw. It is not strictly win probability.

The joint strategy table starts with the most frequent actions. **Show all actions**
expands the selected player's legal actions. **Worst case** reports the utility against
the strongest counter, averaged across reserve pairs for Player 1 when applicable.
**EV change** compares the action's utility with the current player's mix in percentage
points. The interpretation panel retains the sampling and numerical diagnostics.

**Watch replay** in Turn explorer plays your recorded decisions on a doubles
field. Move, switch, damage, and faint events come from the native battle log,
with HP reconciled at each engine decision. Play, pause, step, scrub, or change
speed. The board and recorded seeds stay available for continued exploration.

**Watch sample battle** in Solver results uses the highest-frequency opening
for each player. When reserves are unresolved, it uses the highest-weight
lineup in those results. The optional replay API `preview` contains `choices`,
`policies`, `seed`, `max_turns`, and an optional reserve `pair`. It runs up to
16 continuations with a 32-turn cap and a separate time budget, and displays one
run from the most frequent completed outcome, with counts for each outcome and
any unfinished runs. These runs are separate from the payoff matrix and may
end at the preview limit.

Browser storage keeps the active board, named saves, and Player 1's last complete four-Pokémon team. The top-right **Restart** begins a fresh battle with those sets in their original lead and reserve order. JSON download/upload and position links are available. Links contain the entire starting position and seeded history in the fragment (no server save). Use JSON for long histories. Solutions and editable manual outcome selections are kept in the current playthrough. Undo on reloaded or imported history restores the recorded actions and replay seed.

## Unknown reserves and manual turns

Player 2 can retain two known leads and enter four candidate reserve sets. The six
pairs start equally weighted. Relative weights are normalized and zero-weight
pairs are excluded. Player 1 uses one root strategy across the prior. Player 2
knows its pair and has a conditional strategy with the native legal actions for
each pair. The continuation policies see each full simulated lineup. Turn explorer
requires choosing a concrete pair before replay; a selected strategy row carries
its joint actions into that replay. The prior is preserved in board saves, JSON,
and position links. Full coverage still requires sampling every action pair in each enabled lineup
within the chosen time limit.

Manual outcomes match a prefix of move order, inability to act, or per-target
hits, misses and critical hits against a bounded search of native engine results.
The matching result retains the engine's HP, effects, PP, and action queue. The
workspace stores the internal replay step for undo and reload. The search can
return no match for an inconsistent or sufficiently rare request. Seeded turns
and native forced replacements are also available.

## Current limits and WASM investigation

- Regulations M-A, M-B, M-C, and M-D each allow up to four brought Pokémon per side. Unknown reserves are modeled at setup for Player 2 with a user-specified prior.
- Root-matrix equilibrium under fixed continuation policies, not exact full-game GTO. Uncertainty can remain very wide at useful interactive budgets. An incomplete action matrix can produce a separate provisional strategy over completed comparisons.
- Setup editing is separate from replay exploration. Return to setup before editing teams/field. Native turn progression preserves additional battle state, including arbitrary current-state volatiles and consumed-item ability flags. No universal projection checkpoint is promised.
- Native engine legality is authoritative for in-battle moves, voluntary switching, pivot moves and forced changes. Web board validation also checks duplicate species and held items within a side.
- The native simulator's core is a plausible WASM target, but this application has no working WASM build. Axum/reqwest remain server-side, native Rayon threading must be replaced or configured with wasm-bindgen-rayon/SharedArrayBuffer and cross-origin isolation, clocks/cancellation and payload size need profiling. Native deployment preserves current performance and avoids blocking this usable release on that work.

## Verification

`npm run build`, `npm run test:unit`, and `npm run test:e2e` (first `npx playwright install chromium`) check imports and actual Chromium interactions. Tests start both services unless compatible local instances are running. Rust checks remain `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked --release`. See PROGRESS.md for the final executed results and `docs/screenshots/` for actual browser captures.
