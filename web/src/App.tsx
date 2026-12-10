import {
  catalogPath,
  initialRegulation,
  isRegulation,
  regulationStorage,
  RegulationLoadError,
  RegulationSelect,
  selectRegulation,
  useRegulationCatalog,
} from './regulations';
import type { Regulation } from './types';
import { useCallback, useEffect, useRef, useState } from 'react';
import {
  ArrowLeft,
  ArrowRight,
  Check,
  Copy,
  Download,
  FolderOpen,
  GitBranch,
  Import,
  Info,
  LoaderCircle,
  Pencil,
  Play,
  Plus,
  RotateCcw,
  Save,
  Settings2,
  Share2,
  Square,
  Swords,
  Undo2,
  Upload,
} from 'lucide-react';
import { api, solveStream } from './api';
import {
  clone,
  emptyOutcomes,
  id,
  reservePairs,
  type Action,
  type Board,
  type Position,
  type Catalog,
  type Checkpoint,
  type Config,
  type Field,
  type Inspection,
  type ManualOutcomes,
  type MonView,
  type Pokemon,
  type Progress,
  type SearchResult,
  type Step,
  type Conditions,
} from './types';
import { ItemIcon, Modal, Num, Sprite, TypeBadge } from './ui';
import Editor, { startingSet } from './Editor';
import BattleReplay from './BattleReplay';
import type { ReplayRequest } from './replayTimeline';
import Results, { retainResult } from './Results';
import TurnOutcomes, { formatTurnAction } from './turnOutcomes';
import UnknownReserveDialog from './UnknownReserves';
import { exportTeam, importTeam } from './imports';
const emptyConditions = (): Conditions => ({
  tailwind: 0,
  reflect: 0,
  light_screen: 0,
  aurora_veil: 0,
});
const replacementSamples = 128;
const defaultConfig: Config = {
  budget_ms: 30_000,
  sampling: {
    samples_per_cell: 1,
    max_turns: 256,
    seed: 1,
    threads: 0,
    policies: ['greedy', 'greedy'],
    confidence: 0.95,
  },
  solver: { iterations: 50000, tolerance: 0.001, algorithm: 'alternating_rm_plus' },
};
const storageKey = 'vgc-gto-solver.workspace.v2';
const lastFourKey = 'vgc-gto-solver.last-player-one-four.v1';
function startingTeam(team: Pokemon[]): Pokemon[] {
  return team.map(({ species, ability, item, moves, nature, points }) => ({
    species,
    ability,
    item,
    moves,
    nature,
    points,
  }));
}
function validTeam(team: Pokemon[], cat: Catalog) {
  return (
    Array.isArray(team) &&
    team.length <= 4 &&
    team.every(
      (p) =>
        p &&
        cat.species.some((s) => s.id === id(p.species || '')) &&
        typeof p.ability === 'string' &&
        Array.isArray(p.moves) &&
        p.moves.every((m) => typeof m === 'string') &&
        Array.isArray(p.points) &&
        p.points.length === 6 &&
        p.points.every((v) => Number.isFinite(v)),
    )
  );
}
function loadLastFour(cat: Catalog): Pokemon[] | null {
  try {
    const team = JSON.parse(
      localStorage.getItem(regulationStorage(lastFourKey, cat.regulation)) ?? 'null',
    );
    return validTeam(team, cat) && team.length === 4 ? startingTeam(team) : null;
  } catch {
    return null;
  }
}
function example(cat: Catalog): Board {
  const pick = (name: string) =>
    startingSet(
      cat.species.find((s) => s.name === name) ?? cat.species.find((s) => s.id === 'whimsicott')!,
      cat,
    );
  const teams: Position['teams'] = [
    [pick('Incineroar'), pick('Rillaboom')],
    [
      { ...pick('Garchomp'), hp: 100 },
      { ...pick('Gardevoir'), hp: 100 },
    ],
  ];
  for (const team of teams) {
    if (team[1].item && id(team[1].item) === id(team[0].item || '')) team[1].item = null;
  }
  return {
    position: {
      regulation: cat.regulation,
      teams,
      seed: 1,
    },
    history: [],
  };
}
function normalizeBoard(board: Board): Board {
  return {
    ...board,
    position: { regulation: 'm-c', ...board.position },
    ...(board.unknown_reserves && !board.unknown_reserves.weights
      ? { unknown_reserves: { ...board.unknown_reserves, weights: reservePairs.map(() => 1) } }
      : {}),
  };
}
function sharedBoard(): Board | undefined {
  try {
    if (location.hash.startsWith('#position=')) {
      const value = JSON.parse(decodeURIComponent(location.hash.slice(10)));
      if (value?.position) return normalizeBoard(value);
    }
  } catch {
    // An unreadable link falls back to the saved workspace.
  }
}
function loadInitial(cat: Catalog, incoming?: Board): Board {
  try {
    const raw = localStorage.getItem(regulationStorage(storageKey, cat.regulation));
    const b = incoming ?? (raw ? (JSON.parse(raw) as Board) : undefined);
    if (
      !b?.position ||
      (b.position.regulation ?? 'm-c') !== cat.regulation ||
      !Array.isArray(b.history) ||
      b.history.length > 80 ||
      !Array.isArray(b.position.teams) ||
      b.position.teams.length !== 2
    )
      return example(cat);
    const unknown = b.unknown_reserves;
    if (
      unknown &&
      (!Array.isArray(unknown.candidates) ||
        unknown.candidates.length !== 4 ||
        (unknown.weights &&
          (!Array.isArray(unknown.weights) ||
            unknown.weights.length !== 6 ||
            unknown.weights.some((w) => typeof w !== 'number' || w < 0 || w > 100))))
    )
      return example(cat);
    const teams = unknown ? [...b.position.teams, unknown.candidates] : b.position.teams;
    if (!teams.every((team) => validTeam(team, cat))) return example(cat);
    return normalizeBoard(b);
  } catch {
    return example(cat);
  }
}

function displayName(
  cat: Catalog,
  kind: 'items' | 'abilities' | 'moves',
  v: string | null | undefined,
) {
  return v ? cat[kind].find((x) => x.id === id(v))?.name || v : 'None';
}
function Card({
  p,
  mon,
  side,
  slot,
  cat,
  onEdit,
  locked,
}: {
  p?: Pokemon;
  mon?: MonView;
  side: number;
  slot: number;
  cat: Catalog;
  onEdit: () => void;
  locked: boolean;
}) {
  const sp = p ? cat.species.find((s) => s.id === id(p.species)) : undefined;
  const name = mon?.species || p?.species;
  const hp = mon?.hp ?? p?.hp ?? 0,
    max = mon?.maxhp || 0;
  const types = mon?.types || sp?.types || [];
  const moves = mon?.moves.map((m) => m.id) || p?.moves || [];
  const boosted = Object.entries(mon?.boosts || {}).filter(([, v]) => v !== 0);
  return (
    <button
      className={
        'pokemon-card side-' +
        side +
        (!p ? ' empty-card' : '') +
        (hp === 0 && mon ? ' fainted' : '')
      }
      aria-label={
        p ? `Edit Player ${side + 1} ${p.species}` : `Add Player ${side + 1} slot ${slot + 1}`
      }
      onClick={onEdit}
      disabled={locked}
    >
      {!p ? (
        <>
          <Plus size={25} />
          <strong>Empty slot {slot === 0 ? 'A' : 'B'}</strong>
          <span>Add Pokémon</span>
        </>
      ) : (
        <>
          <div className="card-top">
            <span className="slot-id">
              P{side + 1}
              {slot === 0 ? 'A' : 'B'}
            </span>
            <span className="card-species">{name}</span>
            <Pencil size={13} />
          </div>
          <div className="card-main">
            <Sprite name={name!} />
            <div className="card-info">
              <div className="types">
                {types.map((t) => (
                  <TypeBadge key={t} type={t} />
                ))}
                {mon?.status && <span className="status-badge">{mon.status}</span>}
              </div>
              <strong className="ability-name">
                {displayName(cat, 'abilities', mon?.ability || p.ability)}
              </strong>
              <div className="item-name">
                {(mon ? mon.item : p.item) && (
                  <ItemIcon name={displayName(cat, 'items', mon ? mon.item : p.item)} />
                )}
                <span>{displayName(cat, 'items', mon ? mon.item : p.item)}</span>
              </div>
              <small>{p.nature} · Lv. 50</small>
            </div>
          </div>
          <div className="health">
            <div>
              <span>{hp === 0 && mon ? 'FAINTED' : 'HP'}</span>
              <b>
                {mon ? hp : '—'} <small>/ {max || '—'}</small>
              </b>
              <span>{max ? Math.round((hp / max) * 100) : 100}%</span>
            </div>
            <i>
              <span
                className={hp / max < 0.21 ? 'low' : hp / max < 0.51 ? 'mid' : ''}
                style={{ width: `${max ? (hp / max) * 100 : 100}%` }}
              />
            </i>
          </div>
          <div className="card-moves">
            {moves.map((m, i) => {
              const mv = cat.moves.find((x) => x.id === id(m));
              return (
                <span
                  key={i}
                  title={`${mv?.description || ''}${mon ? ` · ${mon.moves[i].pp}/${mon.moves[i].maxpp} PP` : ''}`}
                >
                  <i className={'move-dot ' + (mv?.type || 'Normal').toLowerCase()} />
                  {mv?.name || m}
                </span>
              );
            })}
          </div>
          {(boosted.length > 0 ||
            (mon?.mega_evolved ?? p.mega_evolved) ||
            (mon?.protect_streak ?? p.protect_streak ?? 0) > 0) && (
            <div className="card-bottom">
              {boosted.length > 0 && (
                <span>
                  {boosted
                    .map(([k, v]) => `${v > 0 ? '+' : ''}${v} ${k.toUpperCase()}`)
                    .join(' · ')}
                </span>
              )}
              {(mon?.mega_evolved ?? p.mega_evolved) && (
                <span className="mon-state-tag">Mega Evolved</span>
              )}
              {(mon?.protect_streak ?? p.protect_streak ?? 0) > 0 && (
                <span className="mon-state-tag">
                  Protect ×{mon?.protect_streak ?? p.protect_streak}
                </span>
              )}
            </div>
          )}
        </>
      )}
    </button>
  );
}
export function ImportDialog({
  side,
  cat,
  onClose,
  onApply,
  draft = false,
}: {
  side: number;
  cat: Catalog;
  onClose: () => void;
  onApply: (p: Pokemon[]) => void;
  draft?: boolean;
}) {
  const [text, setText] = useState(''),
    [error, setError] = useState(''),
    [busy, setBusy] = useState(false),
    [confirm, setConfirm] = useState(false),
    [roster, setRoster] = useState<Pokemon[]>([]),
    [chosen, setChosen] = useState<number[]>([]);
  async function parse() {
    setBusy(true);
    setError('');
    try {
      let source = text;
      if (/^https?:\/\//i.test(text.trim())) {
        source = (await api<{ text: string }>('import', { url: text.trim() })).text;
        setText(source);
      }
      const mons = importTeam(source, cat, confirm);
      if (draft && mons.length !== 6)
        throw new Error('VGC Draft requires a roster of exactly six Pokémon.');
      await Promise.all(mons.map((p) => api(catalogPath('validate', cat.regulation), p)));
      setRoster(mons);
      setChosen(mons.slice(0, draft ? 6 : 2).map((_, i) => i));
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setBusy(false);
    }
  }
  return (
    <Modal title={`Import Player ${side + 1} team`} onClose={onClose} wide>
      <div className="modal-body">
        <p className="muted">
          Paste a Showdown export, a Champions set with <code>SPs:</code>, or a{' '}
          <code>https://pokepast.es/…</code> link. Imports are validated by the pinned Champions
          engine.
        </p>
        <textarea
          aria-label="Team import text"
          rows={10}
          placeholder={
            'Garchomp @ Clear Amulet\nAbility: Rough Skin\nLevel: 50\nSPs: 32 Atk / 2 SpD / 32 Spe\nJolly Nature\n- Earthquake\n- Dragon Claw\n- Rock Slide\n- Protect'
          }
          value={text}
          onChange={(e) => {
            setText(e.target.value);
            setRoster([]);
          }}
        />
        <label className="check import-confirm">
          <input type="checkbox" checked={confirm} onChange={(e) => setConfirm(e.target.checked)} />
          I confirm any “EVs” numbers are already Champions stat points.
        </label>
        <small className="muted">
          No EV-to-SP conversion. Limits remain 32 per stat / 66 total. Custom IVs and Tera fields
          are rejected.
        </small>
        {error && (
          <div className="error" role="alert">
            {error}
          </div>
        )}
        {roster.length > 0 && (
          <>
            <h3>
              {draft ? 'Roster' : 'Select up to four Pokémon'}{' '}
              <span>
                {chosen.length} / {draft ? 6 : 4}
              </span>
            </h3>
            {!draft && (
              <p className="muted">The first two selected lead. Change leads on the board.</p>
            )}
            <div className="roster">
              {roster.map((p, i) => (
                <button
                  aria-pressed={chosen.includes(i)}
                  disabled={draft}
                  key={i}
                  className={chosen.includes(i) ? 'selected' : ''}
                  onClick={() =>
                    setChosen(
                      chosen.includes(i)
                        ? chosen.filter((x) => x !== i)
                        : chosen.length < 4
                          ? [...chosen, i]
                          : chosen,
                    )
                  }
                >
                  <Sprite name={p.species} />
                  <span>
                    {p.species}
                    <small>
                      {!draft &&
                        chosen.includes(i) &&
                        (chosen.indexOf(i) < 2 ? 'Lead · ' : 'Reserve · ')}
                      {p.item || 'No item'}
                    </small>
                  </span>
                  {chosen.includes(i) && <Check size={16} />}
                </button>
              ))}
            </div>
          </>
        )}
      </div>
      <footer>
        <button onClick={onClose}>Cancel</button>
        {roster.length ? (
          <button
            className="primary"
            disabled={!chosen.length}
            onClick={() => onApply(chosen.map((i) => roster[i]))}
          >
            {draft ? 'Use roster' : 'Place selected Pokémon'} <ArrowRight size={15} />
          </button>
        ) : (
          <button className="primary" disabled={busy || !text.trim()} onClick={parse}>
            {busy ? <LoaderCircle className="spin" size={15} /> : <Import size={15} />} Validate
            import
          </button>
        )}
      </footer>
    </Modal>
  );
}
function SavedDialog({
  board,
  onLoad,
  onClose,
  notify,
}: {
  board: Board;
  onLoad: (b: Board) => void;
  onClose: () => void;
  notify: (s: string) => void;
}) {
  const [name, setName] = useState(''),
    [saved, setSaved] = useState<Record<string, Board>>(() => {
      try {
        return JSON.parse(localStorage.getItem('vgc-gto-solver.saved.v1') || '{}');
      } catch {
        return {};
      }
    }),
    [error, setError] = useState('');
  function update(v: Record<string, Board>) {
    setSaved(v);
    localStorage.setItem('vgc-gto-solver.saved.v1', JSON.stringify(v));
  }
  return (
    <Modal title="Saved positions" onClose={onClose}>
      <div className="modal-body">
        <div className="inline">
          <input
            aria-label="Position name"
            placeholder="Name this position…"
            value={name}
            onChange={(e) => setName(e.target.value)}
            maxLength={80}
          />
          <button
            className="primary"
            disabled={!name.trim()}
            onClick={() => {
              update({ ...saved, [name.trim()]: clone(board) });
              setName('');
              notify('Position saved locally');
            }}
          >
            <Save size={15} />
            Save
          </button>
        </div>
        <p className="muted">Positions and seeded turn history stay in this browser.</p>
        {Object.entries(saved).map(([n, b]) => (
          <div className="saved-row" key={n}>
            <span>
              <strong>{n}</strong>
              <small>
                {(b.position.regulation ?? 'm-c').toUpperCase()} ·{' '}
                {b.position.teams
                  .flat()
                  .map((p) => p.species)
                  .join(' · ')}
              </small>
            </span>
            <button
              onClick={() => {
                onLoad(clone(b));
                onClose();
              }}
            >
              Load
            </button>
            <button
              className="icon danger"
              aria-label={`Delete ${n}`}
              onClick={() => {
                const v = { ...saved };
                delete v[n];
                update(v);
              }}
            >
              ×
            </button>
          </div>
        ))}
        <label className="file-button">
          <Upload size={15} />
          Import position JSON
          <input
            type="file"
            accept="application/json,.json"
            onChange={async (e) => {
              try {
                const f = e.target.files?.[0];
                if (!f) return;
                if (f.size > 1048576) throw new Error('Position exceeds 1 MiB');
                const b = JSON.parse(await f.text());
                await api('inspect', b);
                onLoad(b);
                onClose();
              } catch (e) {
                setError((e as Error).message);
              }
            }}
          />
        </label>
        {error && (
          <p role="alert" className="error">
            {error}
          </p>
        )}
      </div>
    </Modal>
  );
}
function download(board: Board) {
  const url = URL.createObjectURL(
    new Blob([JSON.stringify(board, null, 2)], { type: 'application/json' }),
  );
  const a = document.createElement('a');
  a.href = url;
  a.download = 'vgc-gto-solver-position.json';
  a.click();
  URL.revokeObjectURL(url);
}
function SlotChoices({
  actions,
  choice,
  side,
  onChange,
}: {
  actions: Action[];
  choice: string;
  side: number;
  onChange: (choice: string) => void;
}) {
  const parts = actions.map((a) => ({ ...a, commands: a.choice.split(', ') }));
  const selected = parts.find((a) => a.choice === choice) || parts[0];
  const first = new Map(parts.map((a) => [a.commands[0], a.description[0]]));
  const second = parts.filter((a) => a.commands[0] === selected?.commands[0]);
  return (
    <div className={'slot-choices p' + side}>
      <label>
        PLAYER {side + 1} · SLOT A
        <select
          aria-label={`Player ${side + 1} slot A action`}
          value={selected?.commands[0] || ''}
          onChange={(e) => {
            const compatible = parts.filter((a) => a.commands[0] === e.target.value);
            const next = compatible.find((a) => a.commands[1] === selected?.commands[1]);
            onChange((next || compatible[0]).choice);
          }}
        >
          {[...first].map(([command, label]) => (
            <option key={command} value={command}>
              {formatTurnAction(label, side)}
            </option>
          ))}
        </select>
      </label>
      <label>
        PLAYER {side + 1} · SLOT B
        <select
          aria-label={`Player ${side + 1} slot B action`}
          value={selected?.choice || ''}
          onChange={(e) => onChange(e.target.value)}
        >
          {second.map((a) => (
            <option key={a.choice} value={a.choice}>
              {formatTurnAction(a.description[1], side)}
            </option>
          ))}
        </select>
      </label>
    </div>
  );
}

function ReplacementChoices({
  actions,
  choice,
  side,
  onChange,
}: {
  actions: Action[];
  choice: string;
  side: number;
  onChange: (choice: string) => void;
}) {
  return (
    <fieldset className={`replacement-choices p${side}`}>
      <legend>Player {side + 1} replacements</legend>
      {actions.map((action) => (
        <button
          type="button"
          key={action.choice}
          aria-pressed={action.choice === choice}
          onClick={() => onChange(action.choice)}
        >
          {action.description.map(
            (label, slot) =>
              label !== 'No replacement' && (
                <span key={slot}>
                  <small>Slot {slot === 0 ? 'A' : 'B'}</small> {label}
                </span>
              ),
          )}
          {action.description.every((label) => label === 'No replacement') && 'Pass'}
        </button>
      ))}
    </fieldset>
  );
}

function checkpointResult(checkpoint: Checkpoint, config: Config): SearchResult {
  const { coverage, provisional } = checkpoint;
  const columns = provisional.actions[1].length;
  return {
    coverage,
    provisional,
    actions: provisional.actions,
    matrix: {
      rows: provisional.actions[0].length,
      columns,
      cells: [],
      payoff: null,
      samples: coverage.samples,
      truncations: coverage.censored_rollouts,
      coverage_complete: false,
      requested_samples_complete: false,
    },
    solution: null,
    runtime: { total_ms: 0 },
    strategy_utility_interval: null,
    nash_gap_upper_confidence_bound: null,
    warnings: [],
    config,
  };
}

type TurnDraft = {
  choices: [string, string];
  seed: number;
  manual: boolean;
  outcomes: ManualOutcomes;
};
type UndoFrame = {
  inspection: Inspection;
  result: SearchResult | null;
  draft: TurnDraft;
};
type BoardTransition = {
  inspection?: Inspection;
  result?: SearchResult | null;
  draft?: TurnDraft;
  choices?: [string, string];
};
function legalChoices(view: Inspection, preferred?: [string, string]): [string, string] {
  const choose = (side: number) => {
    const actions = view.actions[side];
    const requested = preferred?.[side];
    if (requested !== undefined && actions.some((action) => action.choice === requested))
      return requested;
    return view.state.requestState === 'switch' && actions.length > 1
      ? ''
      : (actions[0]?.choice ?? '');
  };
  return [choose(0), choose(1)];
}
function Workspace({
  cat,
  incoming,
  onRegulation,
  onLoad,
}: {
  cat: Catalog;
  incoming?: Board;
  onRegulation: (regulation: Regulation) => void;
  onLoad: (board: Board) => void;
}) {
  const [board, setBoard] = useState<Board>(() => loadInitial(cat, incoming)),
    [inspection, setInspection] = useState<Inspection | null>(null),
    [inspectBusy, setInspectBusy] = useState(false),
    [error, setError] = useState(''),
    [toast, setToast] = useState(''),
    [editor, setEditor] = useState<[number, number] | null>(null),
    [importSide, setImportSide] = useState<number | null>(null),
    [modal, setModal] = useState(''),
    [config, setConfig] = useState<Config>(defaultConfig),
    [result, setResult] = useState<SearchResult | null>(null),
    [busy, setBusy] = useState(false),
    [progress, setProgress] = useState<Progress | null>(null),
    [elapsed, setElapsed] = useState(0),
    [choices, setChoices] = useState<[string, string]>(['', '']),
    [turnSeed, setTurnSeed] = useState(1),
    [manualMode, setManualMode] = useState(false),
    [manualOutcomes, setManualOutcomes] = useState(emptyOutcomes),
    [lineupChoice, setLineupChoice] = useState<number | null>(null),
    [lineupActions, setLineupActions] = useState<{
      pair: number;
      choices: [string, string];
    } | null>(null),
    [advanceBusy, setAdvanceBusy] = useState(false),
    [replay, setReplay] = useState<ReplayRequest | null>(null);
  const version = useRef(0),
    solveRef = useRef<AbortController | null>(null),
    turnRef = useRef<HTMLElement>(null),
    pendingInspection = useRef<{ board: Board; ready: boolean; choices?: [string, string] } | null>(
      null,
    ),
    undoFrames = useRef(new Map<number, UndoFrame>()),
    lastFourTeam = useRef<Pokemon[] | null>(null);
  const notify = useCallback((s: string) => {
    setToast(s);
    setTimeout(() => setToast(''), 3500);
  }, []);
  const applyBoard = useCallback((b: Board, next: BoardTransition = {}) => {
    version.current++;
    solveRef.current?.abort();
    solveRef.current = null;
    const incoming = normalizeBoard(b);
    const preferred = next.draft?.choices ?? next.choices;
    pendingInspection.current = {
      board: incoming,
      ready: Boolean(next.inspection),
      choices: preferred,
    };
    setBusy(false);
    setBoard(incoming);
    setInspection(next.inspection ?? null);
    setInspectBusy(!next.inspection);
    setChoices(next.inspection ? legalChoices(next.inspection, preferred) : ['', '']);
    setResult(next.result ?? null);
    setProgress(null);
    setError('');
    setLineupChoice(null);
    setLineupActions(null);
    setManualOutcomes(next.draft?.outcomes ?? emptyOutcomes());
    if (next.draft) {
      setTurnSeed(next.draft.seed);
      setManualMode(next.draft.manual);
    }
  }, []);
  const change = useCallback(
    (b: Board, preferred?: [string, string]) => {
      undoFrames.current.clear();
      applyBoard(b, { choices: preferred });
    },
    [applyBoard],
  );
  useEffect(() => {
    try {
      localStorage.setItem(regulationStorage(storageKey, cat.regulation), JSON.stringify(board));
    } catch {
      notify('Browser storage is full; export this position to keep it.');
    }
    function rememberTeam() {
      if (board.position.teams[0].length !== 4) return;
      const team = startingTeam(board.position.teams[0]);
      const encoded = JSON.stringify(team);
      if (encoded === JSON.stringify(lastFourTeam.current)) return;
      lastFourTeam.current = team;
      try {
        localStorage.setItem(regulationStorage(lastFourKey, cat.regulation), encoded);
      } catch {
        // Restart can still reuse the team in this workspace.
      }
    }
    const pending = pendingInspection.current;
    if (pending?.board === board && pending.ready) {
      rememberTeam();
      return;
    }
    const controller = new AbortController();
    const isCurrent = () =>
      !controller.signal.aborted &&
      (!pendingInspection.current || pendingInspection.current.board === board);
    setInspectBusy(true);
    const timer = setTimeout(
      () =>
        api<Inspection>('inspect', board, controller.signal)
          .then((v) => {
            if (!isCurrent()) return;
            setInspection(v);
            setChoices(legalChoices(v, pending?.board === board ? pending.choices : undefined));
            setError('');
            rememberTeam();
          })
          .catch((e) => {
            if (isCurrent()) setError(e.message);
          })
          .finally(() => {
            if (isCurrent()) setInspectBusy(false);
          }),
      60,
    );
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [board, cat.regulation, notify]);
  useEffect(() => () => solveRef.current?.abort(), []);
  async function solve() {
    const controller = new AbortController();
    solveRef.current = controller;
    setBusy(true);
    setError('');
    setResult(null);
    setProgress(null);
    setElapsed(0);
    const start = performance.now();
    let checkpoint: Checkpoint | undefined;
    let latestProgress: Progress | undefined;
    const tick = setInterval(() => setElapsed(performance.now() - start), 100);
    const timeout = setTimeout(() => {
      if (solveRef.current !== controller) return;
      controller.abort();
      solveRef.current = null;
      setBusy(false);
      if (checkpoint) {
        const coverage = checkpoint.coverage;
        if (latestProgress && latestProgress.covered > coverage.sampled_pairs) {
          setResult(
            checkpointResult(
              {
                ...checkpoint,
                coverage: {
                  ...coverage,
                  sampled_pairs: latestProgress.covered,
                  total_pairs: latestProgress.pairs,
                  samples: latestProgress.samples,
                  groups: latestProgress.groups ?? coverage.groups,
                  censored_rollouts: latestProgress.censored_rollouts ?? coverage.censored_rollouts,
                },
              },
              config,
            ),
          );
        }
        notify('Time limit reached. Showing the latest provisional strategy.');
      } else {
        const seconds = config.budget_ms / 1000;
        const sampled = latestProgress?.pairs
          ? ' ' +
            latestProgress.covered.toLocaleString() +
            ' / ' +
            latestProgress.pairs.toLocaleString() +
            ' pairs sampled.'
          : '';
        setError(
          'Solve timed out after ' + seconds + (seconds === 1 ? ' second.' : ' seconds.') + sampled,
        );
      }
    }, config.budget_ms);
    controller.signal.addEventListener(
      'abort',
      () => {
        clearTimeout(timeout);
        clearInterval(tick);
      },
      { once: true },
    );
    try {
      const effectiveConfig =
        replacement && config.sampling.samples_per_cell === 1
          ? { ...config, sampling: { ...config.sampling, samples_per_cell: replacementSamples } }
          : config;
      const data = await solveStream(
        { board, config: effectiveConfig, anytime: true },
        controller.signal,
        (value) => {
          latestProgress = value;
          setProgress(value);
        },
        (value) => {
          checkpoint = value;
          setResult(checkpointResult(value, effectiveConfig));
        },
      );
      if (!controller.signal.aborted) {
        setResult(data);
        if (data.provisional) {
          notify('Showing the best completed comparisons.');
        } else if (data.solution) {
          notify('Solve complete');
        }
      }
    } catch (e) {
      if (!controller.signal.aborted) setError((e as Error).message);
    } finally {
      clearTimeout(timeout);
      clearInterval(tick);
      if (solveRef.current === controller) {
        solveRef.current = null;
        setBusy(false);
      }
    }
  }
  function cancel() {
    solveRef.current?.abort();
    solveRef.current = null;
    setBusy(false);
    setProgress(null);
    notify('Solve cancelled');
  }
  function updatePokemon(side: number, slot: number, p: Pokemon | null) {
    const b = clone(board);
    if (p) b.position.teams[side][slot] = p;
    else b.position.teams[side].splice(slot, 1);
    b.position.teams[side] = b.position.teams[side].filter(Boolean);
    if (side === 1 && b.position.teams[1].length < 2) delete b.unknown_reserves;
    b.history = [];
    change(b);
    setEditor(null);
  }
  function setLead(side: number, reserve: number, lead: number) {
    const b = clone(board);
    const team = b.position.teams[side];
    // A Protect streak ends when a Pokémon leaves the field.
    delete team[lead].protect_streak;
    [team[lead], team[reserve]] = [team[reserve], team[lead]];
    change(b);
  }
  const locked = board.history.length > 0;
  const unknown = board.unknown_reserves;
  const candidatePairs = unknown
    ? reservePairs.flatMap(([a, b], i) =>
        unknown.weights[i] > 0
          ? [{ i, names: [unknown.candidates[a].species, unknown.candidates[b].species] }]
          : [],
      )
    : [];
  function confirmLineup() {
    if (!unknown || lineupChoice === null) return;
    const next = clone(board);
    next.position.teams[1] = [
      ...next.position.teams[1].slice(0, 2),
      ...reservePairs[lineupChoice].map((i) => unknown.candidates[i]),
    ];
    delete next.unknown_reserves;
    change(next, lineupActions?.pair === lineupChoice ? lineupActions.choices : undefined);
  }
  const replacement = inspection?.state.requestState === 'switch';
  const awaitingReplacement =
    replacement &&
    inspection.actions.some(
      (actions, side) =>
        inspection.needs_choice[side] && !actions.some((a) => a.choice === choices[side]),
    );
  function setSideChoice(side: number, choice: string) {
    setChoices((current) => (side === 0 ? [choice, current[1]] : [current[0], choice]));
    setManualOutcomes(emptyOutcomes());
  }
  const names = inspection
    ? inspection.state.sides.map((s) => s.pokemon.map((p) => p.species))
    : board.position.teams.map((t) => t.map((p) => p.species));
  function actualField(): Field {
    const f = inspection?.state.field as
      | {
          weather?: string | null;
          terrain?: string | null;
          weatherState?: { duration?: number };
          terrainState?: { duration?: number };
          pseudoWeather?: Record<string, { duration?: number }>;
        }
      | undefined;
    if (!locked && board.position.field) {
      const setup = board.position.field;
      return setup.weather === 'snow' ? { ...setup, weather: 'snowscape' } : setup;
    }
    return {
      weather: f?.weather || null,
      weather_turns: f?.weatherState?.duration || 0,
      terrain: f?.terrain || null,
      terrain_turns: f?.terrainState?.duration || 0,
      trick_room: f?.pseudoWeather?.trickroom?.duration || 0,
    };
  }
  const field = actualField();
  const liveConditions = inspection?.state.sides.map((side) => {
    const get = (key: string) =>
      (side.sideConditions?.[key] as { duration?: number } | undefined)?.duration || 0;
    return {
      tailwind: get('tailwind'),
      reflect: get('reflect'),
      light_screen: get('lightscreen'),
      aurora_veil: get('auroraveil'),
    };
  }) as [Conditions, Conditions] | undefined;
  const conditions = locked
    ? liveConditions || [emptyConditions(), emptyConditions()]
    : board.position.side_conditions || liveConditions || [emptyConditions(), emptyConditions()];
  function updateField(v: Partial<Field>) {
    const b = clone(board);
    b.position.field = { ...actualField(), ...v };
    change(b);
  }
  function goToTurnExplorer() {
    const explorer = turnRef.current;
    explorer?.focus({ preventScroll: true });
    explorer?.scrollIntoView({
      behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth',
      block: 'start',
    });
  }
  async function advance() {
    if (!inspection || advanceBusy) return;
    const currentVersion = version.current;
    setAdvanceBusy(true);
    setError('');
    try {
      let step: Step = { choices, seed: turnSeed };
      let next: Inspection;
      if (manualMode && !replacement) {
        const matched = await api<{ step: Step; inspection: Inspection }>('advance-manual', {
          board,
          choices,
          outcomes: manualOutcomes,
        });
        step = matched.step;
        next = matched.inspection;
      } else {
        next = await api<Inspection>('advance', { board, step });
      }
      if (currentVersion !== version.current) return;
      const b = clone(board);
      b.history.push(step);
      undoFrames.current.set(board.history.length, {
        inspection,
        result: retainResult(result, Boolean(replacement)),
        draft: { choices, seed: turnSeed, manual: manualMode, outcomes: manualOutcomes },
      });
      applyBoard(b, { inspection: next });
      notify(
        next.state.requestState === 'switch'
          ? 'Choose a replacement in Turn explorer'
          : replacement
            ? 'Replacement sent in'
            : 'Battle advanced',
      );
      if (next.state.requestState === 'switch') goToTurnExplorer();
    } catch (e) {
      if (currentVersion === version.current) setError((e as Error).message);
    } finally {
      setAdvanceBusy(false);
    }
  }
  function undoTurn() {
    const next = clone(board);
    const step = next.history.pop();
    if (!step) return;
    const frame = undoFrames.current.get(next.history.length);
    undoFrames.current.delete(next.history.length);
    applyBoard(
      next,
      frame ?? {
        draft: { choices: step.choices, seed: step.seed, manual: false, outcomes: emptyOutcomes() },
      },
    );
  }
  function restartWorkspace() {
    const next = example(cat);
    const roster = lastFourTeam.current ?? loadLastFour(cat) ?? board.position.teams[0];
    if (roster.length) next.position.teams[0] = startingTeam(roster);
    change(next);
    location.hash = '';
    notify('Battle restarted');
  }
  function setSettings(c: Config) {
    version.current++;
    setConfig(c);
    setResult(null);
  }
  const backButton = (
    <button
      type="button"
      className="turn-back-button"
      disabled={!locked || advanceBusy}
      onClick={undoTurn}
    >
      <ArrowLeft size={14} />
      Back
    </button>
  );
  return (
    <>
      <header className="app-header">
        <a href={import.meta.env.BASE_URL} className="brand">
          <img src={`${import.meta.env.BASE_URL}favicon.png`} alt="" />
          <h1>VGC GTO Solver</h1>
        </a>
        <RegulationSelect regulation={cat.regulation} onChange={onRegulation} />
        <div className="workspace-actions">
          <a className="draft-link" href={'/vgc-draft?regulation=' + cat.regulation}>
            VGC Draft
          </a>
          <button onClick={() => setModal('saved')} aria-label="Positions" title="Positions">
            <FolderOpen size={15} />
            Positions
          </button>
          <button
            className="icon"
            aria-label="Export position JSON"
            title="Export position JSON"
            onClick={() => download(board)}
          >
            <Download size={16} />
          </button>
          <button
            aria-label="Copy share link"
            onClick={async () => {
              const link =
                location.origin +
                location.pathname +
                '#position=' +
                encodeURIComponent(JSON.stringify(board));
              if (link.length > 16000) {
                notify('History is too long for a share link. Export JSON instead.');
                return;
              }
              try {
                await navigator.clipboard.writeText(link);
                notify('Position link copied');
              } catch {
                notify('Clipboard unavailable. Export JSON instead.');
              }
            }}
          >
            <Share2 size={14} />
            <span>Share</span>
          </button>
          <button
            className="icon"
            aria-label="Restart workspace"
            title="Restart with your last Player 1 team"
            onClick={restartWorkspace}
          >
            <RotateCcw size={16} />
          </button>
        </div>
      </header>
      <main>
        <section className="battle-board" aria-label="Battle board">
          <div className="board-cards">
            {board.position.teams.map((team, side) => {
              const live = inspection?.state.sides[side]?.pokemon;
              return (
                <section
                  className={`team-cards team-${side}`}
                  key={side}
                  aria-label={`Player ${side + 1}`}
                >
                  <header className={`side-label p${side}`}>
                    <h2>Player {side + 1}</h2>
                    <button
                      onClick={() => setImportSide(side)}
                      disabled={locked}
                      aria-label="Import team"
                      title="Import team"
                    >
                      <Import size={14} /> Import team
                    </button>
                    <button
                      className="icon"
                      title={`Export Player ${side + 1} team`}
                      aria-label={`Export Player ${side + 1} team`}
                      onClick={() => setModal(`export${side}`)}
                    >
                      <Copy size={14} />
                    </button>
                  </header>
                  {[0, 1].map((slot) => {
                    const mon = live?.[slot];
                    const set = mon
                      ? team.find((p) => id(p.species) === id(mon.roster_species))
                      : team[slot];
                    return (
                      <Card
                        key={slot}
                        p={set}
                        mon={mon}
                        side={side}
                        slot={slot}
                        cat={cat}
                        locked={locked}
                        onEdit={() => setEditor([side, slot])}
                      />
                    );
                  })}
                  {team.length >= 2 && (!locked || team.length > 2) && (
                    <section className="reserves" aria-label={`Player ${side + 1} reserves`}>
                      <div className="reserves-heading">
                        <h3>Reserves</h3>
                        {side === 1 && !locked && (
                          <button
                            type="button"
                            className="subtle"
                            onClick={() => setModal('unknown-reserves')}
                          >
                            {unknown ? 'Edit unknown reserves' : 'Unknown reserves?'}
                          </button>
                        )}
                      </div>
                      {side === 1 && unknown ? (
                        <div className="reserve-prior">
                          <div className="reserve-prior-candidates">
                            {unknown.candidates.map((p) => (
                              <span key={p.species}>
                                <Sprite name={p.species} />
                                {p.species}
                              </span>
                            ))}
                          </div>
                          <small className="muted">{candidatePairs.length} possible pairs</small>
                          <button
                            type="button"
                            className="subtle"
                            onClick={() => {
                              const next = clone(board);
                              delete next.unknown_reserves;
                              change(next);
                            }}
                          >
                            Use known reserves
                          </button>
                        </div>
                      ) : (
                        <div className="reserve-list">
                          {team.slice(2).map((initialSet, i) => {
                            const mon = live?.[i + 2];
                            const set =
                              (mon && team.find((p) => id(p.species) === id(mon.roster_species))) ??
                              initialSet;
                            const name = mon?.species || set.species;
                            const hp = mon ? `${mon.hp}/${mon.maxhp} HP` : `${set.hp ?? '—'} HP`;
                            const moves = mon?.moves.map((move) => move.id) ?? set.moves;
                            const identity = (
                              <>
                                <div className="reserve-identity">
                                  <Sprite name={name} />
                                  <div>
                                    <strong>{name}</strong>
                                    <small>
                                      Lv. 50 · {set.nature} · {hp}
                                    </small>
                                    {mon?.hp === 0 && <small>Fainted</small>}
                                    {mon?.hp !== 0 && mon?.status && (
                                      <small>{mon.status.toUpperCase()}</small>
                                    )}
                                  </div>
                                </div>
                                <div className="reserve-moves">
                                  {moves.map((move) => (
                                    <span key={move}>{displayName(cat, 'moves', move)}</span>
                                  ))}
                                </div>
                              </>
                            );
                            if (locked && mon) {
                              return (
                                <details
                                  className="reserve reserve-details"
                                  key={mon.roster_species}
                                >
                                  <summary
                                    aria-label={`Inspect Player ${side + 1} reserve ${name}`}
                                  >
                                    {identity}
                                  </summary>
                                  <small>{displayName(cat, 'items', mon.item)}</small>
                                  <ul>
                                    {mon.moves.map((move) => (
                                      <li key={move.id}>
                                        {displayName(cat, 'moves', move.id)} · {move.pp}/
                                        {move.maxpp} PP
                                      </li>
                                    ))}
                                  </ul>
                                </details>
                              );
                            }
                            return (
                              <div className="reserve" key={i}>
                                <button
                                  type="button"
                                  className="reserve-set"
                                  disabled={locked}
                                  aria-label={`Edit Player ${side + 1} reserve ${name}`}
                                  onClick={() => setEditor([side, i + 2])}
                                >
                                  {identity}
                                </button>
                                {!locked && (
                                  <div className="reserve-leads">
                                    {['A', 'B'].map((letter, lead) => (
                                      <button
                                        type="button"
                                        key={letter}
                                        aria-label={`Swap Player ${side + 1} ${name} to lead ${letter}`}
                                        onClick={() => setLead(side, i + 2, lead)}
                                      >
                                        Swap to lead {letter}
                                      </button>
                                    ))}
                                  </div>
                                )}
                              </div>
                            );
                          })}
                          {!locked && team.length < 4 && (
                            <button
                              type="button"
                              className="add-reserve"
                              aria-label={`Add Player ${side + 1} reserve`}
                              onClick={() => setEditor([side, team.length])}
                            >
                              <Plus size={14} /> Add reserve
                            </button>
                          )}
                        </div>
                      )}
                    </section>
                  )}
                  <fieldset className="team-conditions" disabled={locked}>
                    <legend>
                      Side conditions <small>Turns left</small>
                    </legend>
                    <div className="side-durations">
                      {(
                        [
                          ['tailwind', 'Tailwind'],
                          ['reflect', 'Reflect'],
                          ['light_screen', 'Light Screen'],
                          ['aurora_veil', 'Aurora Veil'],
                        ] as const
                      ).map(([key, label]) => (
                        <Num
                          key={key}
                          label={label}
                          ariaLabel={`P${side + 1} ${label.toLowerCase()} turns`}
                          max={key === 'tailwind' ? 4 : 8}
                          value={conditions[side][key]}
                          onChange={(v) => {
                            const b = clone(board);
                            b.position.side_conditions = clone(conditions) as [
                              Conditions,
                              Conditions,
                            ];
                            b.position.side_conditions[side][key] = v;
                            change(b);
                          }}
                        />
                      ))}
                    </div>
                  </fieldset>
                </section>
              );
            })}
          </div>
          <div className="field-and-solve">
            <fieldset className="field-controls" disabled={locked}>
              <legend>
                Field <small>Turns left</small>
              </legend>
              <div className="field-effects">
                {(
                  [
                    [
                      'weather',
                      'Weather',
                      'Clear',
                      [
                        ['sunnyday', 'Sun'],
                        ['raindance', 'Rain'],
                        ['sandstorm', 'Sandstorm'],
                        ['snowscape', 'Snow'],
                      ],
                    ],
                    [
                      'terrain',
                      'Terrain',
                      'None',
                      [
                        ['grassyterrain', 'Grassy'],
                        ['electricterrain', 'Electric'],
                        ['psychicterrain', 'Psychic'],
                        ['mistyterrain', 'Misty'],
                      ],
                    ],
                  ] as const
                ).map(([key, label, empty, options]) => (
                  <div className="field-effect" key={key}>
                    <label>
                      {label}
                      <select
                        aria-label={label}
                        value={field[key] || ''}
                        onChange={(e) =>
                          updateField({
                            [key]: e.target.value || null,
                            [`${key}_turns`]: e.target.value ? 5 : 0,
                          })
                        }
                      >
                        <option value="">{empty}</option>
                        {options.map(([value, name]) => (
                          <option key={value} value={value}>
                            {name}
                          </option>
                        ))}
                      </select>
                    </label>
                    <Num
                      label="Turns left"
                      ariaLabel={`${label} turns`}
                      value={field[`${key}_turns`]}
                      max={8}
                      disabled={locked || !field[key]}
                      onChange={(v) =>
                        updateField({ [`${key}_turns`]: v, [key]: v ? field[key] : null })
                      }
                    />
                  </div>
                ))}
                <Num
                  label="Trick Room"
                  ariaLabel="Trick Room turns"
                  value={field.trick_room}
                  max={5}
                  onChange={(v) => updateField({ trick_room: v })}
                />
              </div>
            </fieldset>
            <div className="solve-panel">
              <div className="solve-main">
                {busy ? (
                  <button className="cancel-button" onClick={cancel}>
                    <Square size={15} />
                    Cancel solve
                  </button>
                ) : (
                  <button
                    className="primary solve-button"
                    onClick={solve}
                    disabled={inspectBusy || !inspection || inspection.ended || advanceBusy}
                  >
                    <Play size={16} fill="currentColor" />
                    Solve position
                  </button>
                )}
              </div>
              <details className="solver-settings">
                <summary>
                  <Settings2 size={13} /> Advanced solver settings
                </summary>
                <fieldset disabled={busy}>
                  <div className="settings-grid">
                    <Num
                      label="Solve timeout (seconds)"
                      value={config.budget_ms / 1000}
                      min={1}
                      max={60}
                      onChange={(v) => setSettings({ ...config, budget_ms: v * 1000 })}
                    />
                    <Num
                      label="Samples per action pair"
                      value={config.sampling.samples_per_cell}
                      min={1}
                      max={4096}
                      onChange={(v) =>
                        setSettings({
                          ...config,
                          sampling: { ...config.sampling, samples_per_cell: v },
                        })
                      }
                    />
                    <Num
                      label="Simulation seed"
                      value={config.sampling.seed}
                      max={4294967295}
                      onChange={(v) =>
                        setSettings({ ...config, sampling: { ...config.sampling, seed: v } })
                      }
                    />
                    <Num
                      label="Threads (0 = auto)"
                      value={config.sampling.threads}
                      max={cat.limits.max_threads}
                      onChange={(v) =>
                        setSettings({ ...config, sampling: { ...config.sampling, threads: v } })
                      }
                    />
                    <Num
                      label="Rollout turn cap"
                      value={config.sampling.max_turns}
                      min={1}
                      max={512}
                      onChange={(v) =>
                        setSettings({ ...config, sampling: { ...config.sampling, max_turns: v } })
                      }
                    />
                    {[0, 1].map((side) => (
                      <label key={side}>
                        Player {side + 1} continuation
                        <select
                          aria-label={`Player ${side + 1} continuation`}
                          value={config.sampling.policies[side]}
                          onChange={(e) => {
                            const policies = [...config.sampling.policies] as [string, string];
                            policies[side] = e.target.value;
                            setSettings({ ...config, sampling: { ...config.sampling, policies } });
                          }}
                        >
                          <option value="greedy">Greedy damage baseline</option>
                          <option value="tactical">Tactical heuristic</option>
                          <option value="random">Uniform random</option>
                        </select>
                      </label>
                    ))}
                    <label>
                      Algorithm
                      <select
                        aria-label="Solver algorithm"
                        value={config.solver.algorithm}
                        onChange={(e) =>
                          setSettings({
                            ...config,
                            solver: { ...config.solver, algorithm: e.target.value },
                          })
                        }
                      >
                        <option value="alternating_rm_plus">
                          Alternating regret matching+ (weighted)
                        </option>
                        <option value="regret_matching_plus">Regret matching+</option>
                        <option value="regret_matching">Regret matching</option>
                      </select>
                    </label>
                    <Num
                      label="Matrix iterations"
                      value={config.solver.iterations}
                      min={100}
                      max={500000}
                      onChange={(v) =>
                        setSettings({ ...config, solver: { ...config.solver, iterations: v } })
                      }
                    />
                    <Num
                      label="Nash gap tolerance"
                      value={config.solver.tolerance}
                      min={0}
                      max={1}
                      step={0.0001}
                      onChange={(v) =>
                        setSettings({ ...config, solver: { ...config.solver, tolerance: v } })
                      }
                    />
                  </div>
                  <p className="muted">
                    The default runs one rollout per action pair, or {replacementSamples} at a
                    replacement decision. Increase samples for a steadier estimate. Each request has
                    a configured time limit.
                  </p>
                </fieldset>
              </details>
              {busy && (
                <div className="solve-progress" role="status">
                  <div>
                    <LoaderCircle size={16} className="spin" />
                    <strong>
                      {!progress || progress.phase === 'initializing'
                        ? 'Starting native solve…'
                        : progress?.phase === 'solving'
                          ? 'Minimizing matrix regret…'
                          : 'Simulating complete battles…'}
                    </strong>
                    <span>{(elapsed / 1000).toFixed(1)}s elapsed</span>
                  </div>
                  <progress max={progress?.pairs || 1} value={progress?.covered || 0} />
                  <small>
                    {progress?.covered.toLocaleString() || 0} /{' '}
                    {progress?.pairs.toLocaleString() || '—'} pairs covered ·{' '}
                    {progress?.samples.toLocaleString() || 0} simulations
                    {progress?.iterations
                      ? ` · ${progress.iterations.toLocaleString()} iterations · gap ${progress.nash_gap?.toFixed(5)}`
                      : ''}
                  </small>
                </div>
              )}
            </div>
          </div>
          {locked && (
            <div className="history-notice">
              <GitBranch size={14} />
              <span>
                Exploring engine history · {board.history.length} decision
                {board.history.length === 1 ? '' : 's'}. Return to setup to edit the starting teams
                and field.
              </span>
              <button
                onClick={() => {
                  const b = clone(board);
                  b.history = [];
                  change(b);
                }}
              >
                Return to setup
              </button>
            </div>
          )}
        </section>
        {replacement && (
          <div className="replacement-notice">
            <span>A replacement is required before play can continue.</span>
            <button type="button" onClick={goToTurnExplorer}>
              Choose replacement <ArrowRight size={14} />
            </button>
          </div>
        )}
        {error && (
          <div className="error main-error" role="alert">
            <Info size={17} />
            <span>{error}</span>
            <button className="subtle" onClick={() => setError('')}>
              Dismiss
            </button>
          </div>
        )}
        {result ? (
          <Results
            r={result}
            cat={cat}
            names={names}
            replacement={replacement}
            onWatch={
              busy
                ? undefined
                : (opening, pair) => {
                    const { policies, seed, max_turns } = result.config.sampling;
                    setReplay({
                      board,
                      preview: { choices: opening, policies, seed, max_turns, pair },
                    });
                  }
            }
            onUse={(a, pair) => {
              setManualOutcomes(emptyOutcomes());
              if (pair === undefined) {
                setChoices(a);
                notify('Joint actions loaded in Turn explorer');
              } else {
                setLineupChoice(pair);
                setLineupActions({ pair, choices: a });
              }
              goToTurnExplorer();
            }}
          />
        ) : null}
        <section className="turn-explorer" ref={turnRef} tabIndex={-1} aria-label="Turn explorer">
          <header>
            <h2>Turn explorer</h2>
            <div className="inline">
              {locked && !unknown && (
                <button type="button" onClick={() => setReplay({ board })}>
                  <Play size={14} /> Watch replay
                </button>
              )}
              <button disabled={!locked || advanceBusy} onClick={undoTurn}>
                <Undo2 size={14} />
                Undo
              </button>
              <button
                disabled={!locked}
                onClick={() => {
                  const b = clone(board);
                  b.history = [];
                  change(b);
                }}
              >
                <RotateCcw size={14} />
                Restart
              </button>
            </div>
          </header>
          {unknown ? (
            <div className="lineup-confirm">
              <label>
                Player 2 reserves for replay
                <select
                  value={lineupChoice ?? ''}
                  onChange={(e) => {
                    setLineupChoice(e.target.value === '' ? null : Number(e.target.value));
                  }}
                >
                  <option value="">Choose the revealed pair</option>
                  {candidatePairs.map(({ i, names }) => (
                    <option key={i} value={i}>
                      {names.join(' + ')}
                    </option>
                  ))}
                </select>
              </label>
              <button
                type="button"
                className="advance-button"
                disabled={lineupChoice === null || advanceBusy}
                onClick={confirmLineup}
              >
                {lineupActions?.pair === lineupChoice && lineupActions
                  ? 'Use pair and load actions'
                  : 'Use this pair for replay'}
              </button>
            </div>
          ) : inspection?.ended ? (
            <div className="battle-ended">
              <span>
                {inspection.winner === null
                  ? 'Battle ended in a draw'
                  : `Player ${inspection.winner + 1} wins`}
              </span>
              {backButton}
            </div>
          ) : (
            <div className="turn-controls">
              {[0, 1].map((side) =>
                inspection && !inspection.needs_choice[side] ? (
                  <div className="turn-waiting muted" key={side}>
                    Player {side + 1} · Waiting
                  </div>
                ) : replacement && inspection ? (
                  <ReplacementChoices
                    key={side}
                    side={side}
                    actions={inspection.actions[side]}
                    choice={choices[side]}
                    onChange={(choice) => setSideChoice(side, choice)}
                  />
                ) : inspection?.actions[side].some((a) => a.description.length === 2) ? (
                  <SlotChoices
                    key={side}
                    actions={inspection.actions[side]}
                    choice={choices[side]}
                    side={side}
                    onChange={(choice) => setSideChoice(side, choice)}
                  />
                ) : (
                  <label key={side} className={'p' + side}>
                    PLAYER {side + 1} JOINT ACTION
                    <select
                      aria-label={`Player ${side + 1} turn action`}
                      value={choices[side]}
                      disabled={!inspection}
                      onChange={(e) => setSideChoice(side, e.target.value)}
                    >
                      {inspection?.actions[side].map((a) => (
                        <option key={a.index} value={a.choice}>
                          {a.description.map((d) => formatTurnAction(d, side)).join(' + ')}
                        </option>
                      ))}
                    </select>
                  </label>
                ),
              )}
              {!replacement && (
                <label>
                  Turn outcomes
                  <select
                    aria-label="Turn outcomes"
                    value={manualMode ? 'manual' : 'seeded'}
                    onChange={(e) => setManualMode(e.target.value === 'manual')}
                  >
                    <option value="seeded">Seeded simulation</option>
                    <option value="manual">Manual outcomes</option>
                  </select>
                </label>
              )}
              {(!manualMode || replacement) && (
                <Num
                  label="Turn RNG seed"
                  value={turnSeed}
                  max={4294967295}
                  onChange={setTurnSeed}
                />
              )}
              {manualMode && !replacement && inspection && (
                <TurnOutcomes
                  cat={cat}
                  inspection={inspection}
                  actions={choices.map((choice, side) =>
                    inspection.actions[side].find((a) => a.choice === choice),
                  )}
                  outcomes={manualOutcomes}
                  onChange={setManualOutcomes}
                  disabled={advanceBusy || busy}
                />
              )}
              <div className="inline turn-navigation" role="group" aria-label="Turn navigation">
                {backButton}
                <button
                  type="button"
                  className="advance-button"
                  disabled={!inspection || advanceBusy || busy || awaitingReplacement}
                  onClick={advance}
                >
                  {advanceBusy ? <LoaderCircle size={15} className="spin" /> : <Swords size={15} />}
                  {replacement ? 'Send replacements' : 'Advance'}
                  <ArrowRight size={14} />
                </button>
              </div>
            </div>
          )}
          {!locked && (
            <details className="turn-setup">
              <summary>Turn setup</summary>
              <Num
                label="Current turn"
                value={board.position.turn || 1}
                min={1}
                max={10000}
                onChange={(v) => {
                  const b = clone(board);
                  b.position.turn = v;
                  change(b);
                }}
              />
            </details>
          )}
          {!unknown && inspection?.events.length ? (
            <details className="battle-log" open>
              <summary>Battle events</summary>
              <div>
                {inspection.events
                  .filter(
                    (l) => l.split('|').some((part) => part.trim()) && !l.startsWith('|request'),
                  )
                  .map((l, i) => (
                    <p key={i}>{l.split('|').filter(Boolean).join(' · ')}</p>
                  ))}
              </div>
            </details>
          ) : null}
        </section>
      </main>
      {replay && <BattleReplay request={replay} onClose={() => setReplay(null)} />}
      {editor && (
        <Editor
          key={editor.join('-')}
          cat={cat}
          side={editor[0]}
          slot={editor[1]}
          snapshot={inspection?.state.sides[editor[0]]?.pokemon[editor[1]]}
          otherMega={board.position.teams[editor[0]].some(
            (mon, slot) => slot !== editor[1] && mon.mega_evolved,
          )}
          pokemon={
            board.position.teams[editor[0]][editor[1]] ||
            startingSet(
              cat.species.find((s) => s.name === 'Garchomp')!,
              cat,
            )
          }
          onClose={() => setEditor(null)}
          onSave={(p) => updatePokemon(editor[0], editor[1], p)}
          onRemove={() => updatePokemon(editor[0], editor[1], null)}
        />
      )}
      {importSide !== null && (
        <ImportDialog
          cat={cat}
          side={importSide}
          onClose={() => setImportSide(null)}
          onApply={(p) => {
            const b = clone(board);
            b.position.teams[importSide] = p;
            if (importSide === 1) delete b.unknown_reserves;
            b.history = [];
            change(b);
            setImportSide(null);
            notify('Team imported and validated');
          }}
        />
      )}
      {modal === 'saved' && (
        <SavedDialog
          board={board}
          onLoad={(value) => {
            const next = normalizeBoard(value);
            if (next.position.regulation === cat.regulation) {
              location.hash = '';
              change(next);
            } else {
              onLoad(next);
            }
          }}
          onClose={() => setModal('')}
          notify={notify}
        />
      )}
      {modal.startsWith('export') && (
        <Modal
          title={`Export Player ${Number(modal.slice(-1)) + 1} team`}
          onClose={() => setModal('')}
        >
          <div className="modal-body">
            <p className="muted">
              Champions SPs are exported explicitly. This exports the starting sets; use JSON to
              preserve battle state and turn history.
            </p>
            <textarea
              aria-label="Team export text"
              rows={16}
              readOnly
              value={exportTeam(board.position.teams[Number(modal.slice(-1))])}
            />
            <button
              className="primary"
              onClick={async () => {
                await navigator.clipboard.writeText(
                  exportTeam(board.position.teams[Number(modal.slice(-1))]),
                );
                notify('Team export copied');
              }}
            >
              <Copy size={14} />
              Copy team
            </button>
          </div>
        </Modal>
      )}
      {modal === 'unknown-reserves' && (
        <UnknownReserveDialog
          board={board}
          cat={cat}
          onClose={() => setModal('')}
          onApply={(next) => {
            change(next);
            setModal('');
          }}
        />
      )}
      {toast && (
        <div className="toast" role="status">
          <Check size={15} />
          {toast}
        </div>
      )}
    </>
  );
}
export default function App() {
  const [selection, setSelection] = useState(() => {
    const incoming = sharedBoard();
    const fromLink = incoming?.position.regulation;
    return {
      regulation: isRegulation(fromLink) ? fromLink : initialRegulation(storageKey),
      incoming,
      revision: 0,
    };
  });
  const { regulation, incoming, revision } = selection;
  const { cat, error } = useRegulationCatalog(regulation);

  useEffect(() => {
    function openSharedBoard() {
      const board = sharedBoard();
      const next = board?.position.regulation;
      if (board && isRegulation(next)) {
        setSelection((previous) => ({
          regulation: next,
          incoming: board,
          revision: previous.revision + 1,
        }));
      }
    }
    window.addEventListener('hashchange', openSharedBoard);
    return () => window.removeEventListener('hashchange', openSharedBoard);
  }, []);

  function choose(next: Regulation, board?: Board) {
    selectRegulation(next);
    setSelection((previous) => ({
      regulation: next,
      incoming: board,
      revision: previous.revision + 1,
    }));
  }

  if (!cat) {
    return error ? (
      <RegulationLoadError error={error} regulation={regulation} onChange={choose} />
    ) : null;
  }
  return (
    <Workspace
      key={regulation + '-' + revision}
      cat={cat}
      incoming={incoming}
      onRegulation={choose}
      onLoad={(board) => choose(board.position.regulation ?? 'm-c', board)}
    />
  );
}
