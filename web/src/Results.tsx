import { useMemo, useState } from 'react';
import { ArrowRight, ChevronRight, Info, Play } from 'lucide-react';
import { describeMove, formatTurnAction, slotLabel } from './turnOutcomes';
import { id, pct, type Action, type Catalog, type ReserveLineup, type SearchResult } from './types';
import { Sprite } from './ui';

function coveredPairs(r: SearchResult) {
  return (
    r.coverage?.sampled_pairs ??
    r.reserves?.covered_pairs ??
    r.display_summary?.covered ??
    r.matrix.cells.reduce((sum, row) => sum + row.filter((cell) => cell.samples > 0).length, 0)
  );
}

function outcomeDistribution(r: SearchResult) {
  if (r.provisional && !r.solution) return r.provisional.outcomes;
  if (r.reserves?.outcomes) return r.reserves.outcomes;
  if (r.display_summary) return r.display_summary.outcomes;
  const out = [0, 0, 0];
  const s = r.solution;
  if (s)
    r.matrix.cells.forEach((row, i) =>
      row.forEach((c, j) => {
        const weight = (s.player1[i] * s.player2[j]) / c.samples;
        out[0] += weight * c.wins;
        out[1] += weight * c.draws;
        out[2] += weight * c.losses;
      }),
    );
  return out;
}

function worstUtilities(r: SearchResult, side: number) {
  if (r.reserves?.worst_case) return r.reserves.worst_case[side];
  if (r.display_summary) return r.display_summary.worst_case[side];
  const payoff = r.matrix.payoff ?? [];
  if (side === 0) return payoff.map((row) => row.reduce((lo, v) => Math.min(lo, v), 1));
  const bounds = Array<number>(r.matrix.columns).fill(1);
  for (const row of payoff) row.forEach((v, i) => (bounds[i] = Math.min(bounds[i], 1 - v)));
  return bounds;
}

// Keep what the result panel displays without keeping every dense matrix in a
// long replay. Replacement matrices are small and show their rollout counts.
export function retainResult(r: SearchResult | null, replacement: boolean): SearchResult | null {
  if (!r || replacement || !r.matrix.cells.length) return r;
  return {
    ...r,
    display_summary: {
      covered: coveredPairs(r),
      outcomes: outcomeDistribution(r),
      worst_case: [worstUtilities(r, 0), worstUtilities(r, 1)],
    },
    matrix: { ...r.matrix, cells: [], payoff: null },
  };
}

function ActionText({
  action,
  side,
  cat,
  names,
}: {
  action: Action;
  side: number;
  cat: Catalog;
  names: string[][];
}) {
  return (
    <span className="action-text">
      {action.description.map((description, i) => {
        const info = describeMove(description, side);
        const actor = names[side]?.[i] || info?.actor;
        if (!info) {
          return (
            <span key={i}>
              {actor && description.startsWith('Switch ') && <Sprite name={actor} />}
              <span>{description}</span>
            </span>
          );
        }
        const type = cat.moves.find((m) => m.id === id(info.move))?.type || 'Normal';
        const target =
          info.target === null ? null : names[Math.floor(info.target / 2)]?.[info.target % 2];
        return (
          <span key={i}>
            {actor && <Sprite name={actor} />}
            <span className={'move-dot ' + type.toLowerCase()} />
            <span className="action-move" title={formatTurnAction(description, side)}>
              {info.move}
              {info.mega && <b className="mega">M</b>}
            </span>
            {target && info.target !== null && (
              <>
                <ArrowRight size={11} />
                <span className="target" title={slotLabel(info.target)}>
                  {target}
                </span>
              </>
            )}
          </span>
        );
      })}
    </span>
  );
}

function highest(probabilities: number[], first: number, count: number) {
  let best = first;
  for (let i = first + 1; i < first + count; i++) {
    if (probabilities[i] > probabilities[best]) best = i;
  }
  return best;
}

function Strategies({
  r,
  cat,
  names,
  replacement,
  onUse,
}: {
  r: SearchResult;
  cat: Catalog;
  names: string[][];
  replacement: boolean;
  onUse: (a: [string, string], pair?: number) => void;
}) {
  const [side, setSide] = useState(replacement && r.actions[0][0]?.choice === '' ? 1 : 0);
  const [all, setAll] = useState(replacement);
  const [sort, setSort] = useState('frequency');
  const [filter, setFilter] = useState('');
  const [lineupIndex, setLineupIndex] = useState(0);
  const s = r.solution!;
  const lineup = r.reserves?.lineups[lineupIndex];
  const first = side === 1 ? (lineup?.first_action ?? 0) : 0;
  const count = side === 1 && lineup ? lineup.action_count : r.actions[side].length;
  const probs = side === 0 ? s.player1 : s.player2;
  const values =
    side === 0
      ? s.player1_action_values
      : s.player2_action_values_in_player1_utility.map((v) => 1 - v);
  const mass = side === 1 && lineup ? lineup.probability : 1;
  const actions = r.actions[side].slice(first, first + count);
  const mix = actions.reduce((sum, a) => sum + (probs[a.index] / mass) * values[a.index], 0);
  const waitingOpponent =
    replacement && r.actions[1 - side].length === 1 && r.actions[1 - side][0].choice === '';
  const reply =
    side === 0
      ? highest(s.player2, lineup?.first_action ?? 0, lineup?.action_count ?? s.player2.length)
      : highest(s.player1, 0, s.player1.length);
  const worst = useMemo(() => worstUtilities(r, side), [r, side]);
  const search = filter.trim().toLowerCase();
  const rows = actions
    .map((a) => ({ a, p: probs[a.index] / mass, ev: values[a.index] }))
    .filter(
      (x) => (all || x.p > 0.00001) && x.a.description.join(' ').toLowerCase().includes(search),
    )
    .sort((a, b) => (sort === 'ev' ? b.ev - a.ev : b.p - a.p));
  const visible = all ? rows : rows.slice(0, 12);

  return (
    <section className="joint-strategies" aria-label="Joint strategies">
      <div className="result-toolbar">
        <h3>Joint strategies</h3>
        <div className="segmented" aria-label="Strategy player">
          {[0, 1].map((player) => (
            <button
              className={side === player ? 'selected' : ''}
              key={player}
              aria-pressed={side === player}
              onClick={() => {
                setSide(player);
                setAll(replacement);
              }}
            >
              Player {player + 1}
            </button>
          ))}
        </div>
        {Boolean(r.reserves?.lineups.length) && (
          <label className="strategy-lineup">
            {side === 0 ? 'Preview reply with reserves' : 'Player 2 reserves'}
            <select value={lineupIndex} onChange={(e) => setLineupIndex(Number(e.target.value))}>
              {r.reserves!.lineups.map((lineup, i) => (
                <option key={lineup.pair} value={i}>
                  {lineup.names.join(' + ')} · {pct(lineup.probability)}
                </option>
              ))}
            </select>
          </label>
        )}
        <div className="row-tools">
          <input
            aria-label="Filter actions"
            placeholder="Filter actions…"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
          />
          <select aria-label="Sort strategy" value={sort} onChange={(e) => setSort(e.target.value)}>
            <option value="frequency">Frequency ↓</option>
            <option value="ev">Utility ↓</option>
          </select>
        </div>
      </div>
      <div className="strategy-head">
        <span>Action</span>
        <span>Frequency</span>
        <span>Utility</span>
        <span
          title={
            r.provisional
              ? 'Utility against the strongest evaluated counter'
              : 'Utility against the strongest legal counter, averaged over the reserve prior when applicable'
          }
        >
          Worst case
        </span>
        <span title="Utility change from the recommended mix, in percentage points">EV change</span>
        <span />
      </div>
      <div className="strategy-list">
        {visible.map(({ a, p, ev }) => {
          const cell =
            waitingOpponent &&
            (side === 0 ? r.matrix.cells[a.index]?.[0] : r.matrix.cells[0]?.[a.index]);
          const delta = Math.round((ev - mix) * 10000) / 100;
          return (
            <button
              type="button"
              className="strategy-row"
              key={a.index}
              aria-label={
                'Explore ' +
                a.description.map((d) => formatTurnAction(d, side)).join(' + ') +
                ' in Turn explorer'
              }
              title="Load this action and the opponent’s most frequent reply"
              onClick={() =>
                onUse(
                  side === 0
                    ? [a.choice, r.actions[1][reply].choice]
                    : [r.actions[0][reply].choice, a.choice],
                  lineup?.pair,
                )
              }
            >
              <span className="strategy-choice">
                <ActionText action={a} side={side} cat={cat} names={names} />
                {cell && (
                  <small>
                    {side === 0 ? cell.wins : cell.losses} wins · {cell.draws} draws ·{' '}
                    {cell.samples} rollouts
                  </small>
                )}
              </span>
              <span className="frequency">
                <b>{pct(p)}</b>
                <span>
                  <i className={'p' + side} style={{ width: pct(p) }} />
                </span>
              </span>
              <strong className="ev">{pct(ev)}</strong>
              <span className="strategy-worst">{pct(worst[a.index])}</span>
              <span className={'ev-loss ' + (delta > 0 ? 'gain' : delta < 0 ? 'loss' : '')}>
                {delta > 0 ? '+' : delta < 0 ? '−' : ''}
                {Math.abs(delta).toFixed(2)} pp
              </span>
              <ChevronRight className="strategy-arrow" size={16} aria-hidden="true" />
            </button>
          );
        })}
        {!visible.length && <p className="empty">No actions match this filter.</p>}
      </div>
      {(actions.length > visible.length || (all && !replacement)) && (
        <div className="all-actions">
          <button
            type="button"
            className="subtle"
            aria-expanded={all}
            onClick={() => {
              if (!all) setFilter('');
              setAll(!all);
            }}
          >
            {all
              ? 'Show top actions'
              : r.provisional
                ? 'Show all evaluated actions'
                : 'Show all actions'}
          </button>
        </div>
      )}
    </section>
  );
}

export default function Results({
  r,
  cat,
  names,
  replacement,
  onUse,
  onWatch,
}: {
  r: SearchResult;
  cat: Catalog;
  names: string[][];
  replacement: boolean;
  onUse: (a: [string, string], pair?: number) => void;
  onWatch?: (a: [string, string], pair?: number) => void;
}) {
  const partial = !r.solution ? r.provisional : undefined;
  const s = r.solution ?? partial?.solution;
  const display = partial
    ? {
        ...r,
        actions: partial.actions,
        solution: partial.solution,
        reserves: {
          lineups: partial.lineups,
          worst_case: partial.worst_case,
          outcomes: partial.outcomes,
          covered_pairs: r.coverage?.sampled_pairs ?? 0,
        },
      }
    : r;
  const wld = useMemo(() => outcomeDistribution(r), [r]);
  const covered = coveredPairs(r);
  const total = r.coverage?.total_pairs ?? r.matrix.rows * r.matrix.columns;
  const censored = r.coverage?.censored_rollouts ?? r.matrix.truncations;
  const totalLabel =
    covered.toLocaleString() +
    ' / ' +
    total.toLocaleString() +
    ' pairs sampled · ' +
    censored.toLocaleString() +
    ' censored rollouts';
  const lineup = display.reserves?.lineups.reduce<ReserveLineup | undefined>(
    (best, entry) => (!best || entry.probability > best.probability ? entry : best),
    undefined,
  );
  const firstColumn = lineup?.first_action ?? 0;
  const columnCount = lineup?.action_count ?? display.actions[1].length;
  const firstAction = s && display.actions[0][highest(s.player1, 0, display.actions[0].length)];
  const secondAction = s && display.actions[1][highest(s.player2, firstColumn, columnCount)];
  return (
    <section className="results" aria-label="Solver results">
      <div className="results-title">
        <h2>{partial ? 'Provisional solution' : s ? 'Solution' : 'Sampling diagnostics'}</h2>
        {onWatch && firstAction && secondAction && (
          <button
            type="button"
            onClick={() => onWatch([firstAction.choice, secondAction.choice], lineup?.pair)}
          >
            <Play size={14} /> Watch sample battle
          </button>
        )}
      </div>
      {s ? (
        <>
          {partial && (
            <div className="provisional-note">
              <strong>{totalLabel}</strong>
              <p>The strategy uses completed comparisons. More actions may change it.</p>
            </div>
          )}
          <div className="value-summary">
            <div className="player-value p0">
              <span>PLAYER 1 UTILITY</span>
              <strong>{pct(s.value)}</strong>
            </div>
            <div className="value-center">
              <div className="outcome-bar">
                {wld.map((outcome, i) => (
                  <i key={i} style={{ width: pct(outcome) }} />
                ))}
              </div>
              <div className="outcome-labels">
                <span>P1 wins {pct(wld[0])}</span>
                <span>Draws {pct(wld[1])}</span>
                <span>P2 wins {pct(wld[2])}</span>
              </div>
            </div>
            <div className="player-value p1">
              <span>PLAYER 2 UTILITY</span>
              <strong>{pct(1 - s.value)}</strong>
            </div>
          </div>
          <Strategies r={display} cat={cat} names={names} replacement={replacement} onUse={onUse} />
        </>
      ) : (
        <div className="diagnostic">
          <Info size={24} />
          <div>
            <h3>No strategy is available for this sample matrix</h3>
            <p>
              {!r.matrix.coverage_complete
                ? 'The solve reached its time limit before all action pairs were sampled.'
                : 'At least one rollout reached its turn cap. Try increasing the turn cap.'}
            </p>
            <span>{totalLabel}</span>
          </div>
        </div>
      )}
      <details className="interpretation">
        <summary>
          <Info size={13} /> Interpretation & uncertainty
        </summary>
        <p>
          Utility is win plus half a draw after one joint action pair, followed by fixed{' '}
          {r.config.sampling.policies.join(' / ')} policies. The equilibrium applies to this
          estimated root game.
        </p>
        {display.reserves?.lineups.length ? (
          <p>
            Player 1 commits to a shared strategy across the weighted reserve pairs. Player 2 can
            respond based on the pair they brought.
          </p>
        ) : null}
        {r.coverage?.groups.length && (r.reserves?.lineups ?? partial?.lineups)?.length ? (
          <ul className="lineup-coverage">
            {(r.reserves?.lineups ?? partial?.lineups)?.map((lineup, i) => {
              const group = r.coverage?.groups[i];
              return (
                group && (
                  <li key={lineup.pair}>
                    {lineup.names.join(' + ')} · {group.sampled_pairs.toLocaleString()} /{' '}
                    {group.total_pairs.toLocaleString()} pairs
                  </li>
                )
              );
            })}
          </ul>
        ) : null}
        {s && (
          <p>
            {partial ? 'Evaluated-action' : 'Matrix'} Nash gap {s.nash_gap.toFixed(5)} ·{' '}
            {s.iterations.toLocaleString()} iterations
            {!partial && r.strategy_utility_interval && (
              <>
                {' '}
                · 95% utility interval {r.strategy_utility_interval.map((v) => pct(v, 0)).join('–')}
              </>
            )}
          </p>
        )}
        {r.warnings.map((warning) => (
          <p key={warning}>{warning}</p>
        ))}
      </details>
    </section>
  );
}
