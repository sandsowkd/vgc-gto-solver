import { StrictMode, useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { Import, LoaderCircle, Play, Square } from 'lucide-react';
import { ImportDialog } from './App';
import { api } from './api';
import {
  initialRegulation,
  regulationStorage,
  RegulationSelect,
  selectRegulation,
  useRegulationCatalog,
} from './regulations';
import Editor, { startingSet } from './Editor';
import { Sprite } from './ui';
import { id, pct, type Catalog, type Coverage, type Pokemon, type Regulation } from './types';
import './style.css';
import './draft.css';

type Rosters = [Pokemon[], Pokemon[]];
type Recommendation = {
  selection: { leads: [number, number]; reserves: [number, number] };
  frequency: number;
  utility: number;
  worst_case: number;
};
type DraftReport = {
  coverage: Coverage;
  provisional: boolean;
  evaluated_choices: [number, number];
  strategies: [Recommendation[], Recommendation[]];
};

const draftKey = 'vgc-draft.rosters.v1';
const exampleTeams = [
  ['Pelipper', 'Archaludon', 'Incineroar', 'Rillaboom', 'Garchomp', 'Gardevoir'],
  ['Tyranitar', 'Excadrill', 'Gengar', 'Dragonite', 'Scrafty', 'Mimikyu'],
];

function defaultRosters(cat: Catalog): Rosters {
  return exampleTeams.map((team) => {
    const preferred = team.flatMap((name) => cat.species.find((s) => s.name === name) ?? []);
    const species = [...preferred, ...cat.species.filter((s) => !preferred.includes(s))].slice(
      0,
      6,
    );
    const items = new Set<string>();
    return species.map((sp) => {
      let set = startingSet(sp, cat);
      if (set.item && items.has(id(set.item))) {
        const available = sp.presets.find((p) => !p.set.item || !items.has(id(p.set.item)));
        set = available ? structuredClone(available.set) : { ...set, item: null };
      }
      if (set.item) items.add(id(set.item));
      return set;
    });
  }) as Rosters;
}

function loadRosters(cat: Catalog): Rosters {
  try {
    const saved = JSON.parse(
      localStorage.getItem(regulationStorage(draftKey, cat.regulation)) ?? 'null',
    ) as Rosters | null;
    if (
      saved?.length === 2 &&
      saved.every(
        (team) =>
          Array.isArray(team) &&
          team.length === 6 &&
          team.every((mon) => mon && typeof mon.species === 'string' && Array.isArray(mon.moves)),
      )
    )
      return saved;
  } catch {
    // An unavailable or invalid save can be replaced with the example rosters.
  }
  return defaultRosters(cat);
}

function DraftWorkspace({
  cat,
  onRegulation,
}: {
  cat: Catalog;
  onRegulation: (r: Regulation) => void;
}) {
  const [rosters, setRosters] = useState(() => loadRosters(cat));
  const [editor, setEditor] = useState<[number, number] | null>(null);
  const [importSide, setImportSide] = useState<number | null>(null);
  const [report, setReport] = useState<DraftReport | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [elapsed, setElapsed] = useState(0);
  const request = useRef<AbortController | null>(null);

  useEffect(() => () => request.current?.abort(), []);
  function change(next: Rosters) {
    request.current?.abort();
    request.current = null;
    setBusy(false);
    setError('');
    setReport(null);
    setRosters(next);
    try {
      localStorage.setItem(regulationStorage(draftKey, cat.regulation), JSON.stringify(next));
    } catch {
      // The current board stays usable without storage.
    }
  }
  function updateRoster(side: number, team: Pokemon[]) {
    const next: Rosters = [...rosters];
    next[side] = team;
    change(next);
  }
  async function solve() {
    const controller = new AbortController();
    request.current = controller;
    setBusy(true);
    setElapsed(0);
    setError('');
    setReport(null);
    const start = performance.now();
    const clock = setInterval(() => setElapsed((performance.now() - start) / 1000), 150);
    const timeout = setTimeout(() => {
      controller.abort();
      setError('The draft did not arrive within 30 seconds.');
    }, 30_000);
    try {
      const result = await api<DraftReport>(
        'draft',
        {
          regulation: cat.regulation,
          rosters: rosters.map((team) =>
            team.map(({ species, item, ability, moves, points, nature }) => ({
              species,
              item,
              ability,
              moves,
              points,
              nature,
            })),
          ),
        },
        controller.signal,
      );
      if (!controller.signal.aborted) setReport(result);
    } catch (e) {
      if (!controller.signal.aborted) setError((e as Error).message);
    } finally {
      clearTimeout(timeout);
      clearInterval(clock);
      if (request.current === controller) {
        request.current = null;
        setBusy(false);
      }
    }
  }
  return (
    <>
      <header className="app-header">
        <a href="/vgc-draft" className="brand">
          <img src={import.meta.env.BASE_URL + 'favicon.png'} alt="" />
          <h1>VGC Draft</h1>
        </a>
        <div className="workspace-actions">
          <RegulationSelect regulation={cat.regulation} onChange={onRegulation} />
          <a
            className="draft-link"
            href={import.meta.env.BASE_URL + '?regulation=' + cat.regulation}
          >
            VGC Solver
          </a>
        </div>
      </header>
      <main className="draft-workspace">
        <div className="draft-intro">
          <h2>Pick four, lead two</h2>
          <button className="primary" onClick={busy ? () => request.current?.abort() : solve}>
            {busy ? <Square size={15} /> : <Play size={15} fill="currentColor" />}
            {busy ? 'Cancel draft' : 'Solve draft'}
          </button>
        </div>
        <div className="draft-rosters">
          {rosters.map((team, side) => (
            <section
              className="draft-roster"
              key={side}
              aria-label={'Player ' + (side + 1) + ' roster'}
            >
              <header>
                <h2 className={'p' + side}>Player {side + 1}</h2>
                <button onClick={() => setImportSide(side)} disabled={busy}>
                  <Import size={14} /> Import roster
                </button>
              </header>
              {team.map((mon, slot) => (
                <button
                  type="button"
                  className="draft-mon"
                  key={slot}
                  disabled={busy}
                  aria-label={'Edit Player ' + (side + 1) + ' ' + mon.species}
                  onClick={() => setEditor([side, slot])}
                >
                  <Sprite name={mon.species} />
                  <span>
                    <strong>{mon.species}</strong>
                    <small>{mon.item || 'No item'}</small>
                  </span>
                  <small className="draft-moves">{mon.moves.join(' · ')}</small>
                </button>
              ))}
            </section>
          ))}
        </div>
        {busy && (
          <p className="draft-status" role="status">
            <LoaderCircle size={16} className="spin" /> Evaluating lineups · {elapsed.toFixed(1)}s
          </p>
        )}
        {error && (
          <p className="error main-error" role="alert">
            {error}
          </p>
        )}
        {report && <DraftResults rosters={rosters} report={report} />}
      </main>
      {editor && (
        <Editor
          cat={cat}
          side={editor[0]}
          slot={editor[1]}
          draft
          pokemon={rosters[editor[0]][editor[1]]}
          otherMega={false}
          onClose={() => setEditor(null)}
          onSave={(mon) => {
            updateRoster(
              editor[0],
              rosters[editor[0]].map((current, slot) => (slot === editor[1] ? mon : current)),
            );
            setEditor(null);
          }}
        />
      )}
      {importSide !== null && (
        <ImportDialog
          draft
          side={importSide}
          cat={cat}
          onClose={() => setImportSide(null)}
          onApply={(team) => {
            updateRoster(importSide, team);
            setImportSide(null);
          }}
        />
      )}
    </>
  );
}

function DraftResults({ report, rosters }: { report: DraftReport; rosters: Rosters }) {
  const [all, setAll] = useState(false);
  return (
    <section className="draft-results" aria-label="Draft recommendations">
      <header>
        <h2>{report.provisional ? 'Provisional draft' : 'Draft solution'}</h2>
        <p>
          {report.coverage.sampled_pairs.toLocaleString()} /{' '}
          {report.coverage.total_pairs.toLocaleString()} lineup matchups sampled ·{' '}
          {report.coverage.samples.toLocaleString()} rollouts
        </p>
      </header>
      {report.strategies[0].length > 0 ? (
        <div className="draft-rosters draft-strategies">
          {report.strategies.map((side, i) => (
            <section key={i} aria-label={'Player ' + (i + 1) + ' recommendations'}>
              <h3 className={'p' + i}>Player {i + 1}</h3>
              {(all ? side : side.slice(0, 4)).map((line) => (
                <article
                  className="draft-line"
                  key={[...line.selection.leads, ...line.selection.reserves].join('-')}
                >
                  <div>
                    <span>Leads</span>
                    <strong>
                      {line.selection.leads.map((j) => rosters[i][j].species).join(' + ')}
                    </strong>
                  </div>
                  <div>
                    <span>Reserves</span>
                    <strong>
                      {line.selection.reserves.map((j) => rosters[i][j].species).join(' + ')}
                    </strong>
                  </div>
                  <small>
                    {pct(line.frequency)} mix · {pct(line.utility)} utility · {pct(line.worst_case)}{' '}
                    worst case
                  </small>
                </article>
              ))}
            </section>
          ))}
          {report.strategies.some((side) => side.length > 4) && (
            <button type="button" className="subtle" onClick={() => setAll(!all)}>
              {all ? 'Show top lineups' : 'Show all evaluated lineups'}
            </button>
          )}
        </div>
      ) : (
        <p>The time limit arrived before a lineup comparison completed.</p>
      )}
      <details className="interpretation">
        <summary>How this is estimated</summary>
        <p>
          Each side has 90 lineups. The solver estimates a mixed strategy from native battle
          rollouts with fixed Greedy continuation. Utility is a win plus half a draw. Worst case is
          measured across the evaluated replies.
        </p>
        {report.provisional && (
          <p>
            This draft covers {report.evaluated_choices[0]} Player 1 and{' '}
            {report.evaluated_choices[1]} Player 2 lineups. More comparisons may change the
            recommendation.
          </p>
        )}
        <p>
          {report.coverage.censored_rollouts.toLocaleString()} censored rollouts. The game model
          covers team selection followed by the chosen continuation policy.
        </p>
      </details>
    </section>
  );
}

function Draft() {
  const [regulation, setRegulation] = useState(() => initialRegulation(draftKey));
  const { cat, error } = useRegulationCatalog(regulation);
  function change(next: Regulation) {
    selectRegulation(next);
    setRegulation(next);
  }
  if (cat) return <DraftWorkspace key={regulation} cat={cat} onRegulation={change} />;
  return (
    <main>
      <h1>VGC Draft</h1>
      <RegulationSelect regulation={regulation} onChange={change} />
      {error ? (
        <p className="error" role="alert">
          {error}
        </p>
      ) : (
        <p role="status">Loading rosters…</p>
      )}
    </main>
  );
}

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Draft />
  </StrictMode>,
);
