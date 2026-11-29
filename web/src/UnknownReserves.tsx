import { useState } from 'react';
import { Plus } from 'lucide-react';
import { api } from './api';
import Editor, { startingSet } from './Editor';
import { Modal, Sprite } from './ui';
import { clone, pct, reservePairs, type Board, type Catalog, type Pokemon } from './types';

export default function UnknownReserveDialog({
  board,
  cat,
  onApply,
  onClose,
}: {
  board: Board;
  cat: Catalog;
  onApply: (board: Board) => void;
  onClose: () => void;
}) {
  const [sets, setSets] = useState<(Pokemon | null)[]>(() =>
    Array.from(
      { length: 4 },
      (_, i) => board.unknown_reserves?.candidates[i] || board.position.teams[1][i + 2] || null,
    ),
  );
  const [weights, setWeights] = useState(
    board.unknown_reserves?.weights ?? reservePairs.map(() => 1),
  );
  const [editing, setEditing] = useState<number | null>(null);
  const [error, setError] = useState('');
  const [saving, setSaving] = useState(false);
  const total = weights.reduce((sum, w) => sum + w, 0);

  function saveSet(index: number, pokemon: Pokemon | null) {
    setSets((old) => old.map((p, i) => (i === index ? pokemon : p)));
    setEditing(null);
    setError('');
  }
  async function save() {
    const candidates = sets.filter((p): p is Pokemon => p !== null);
    if (candidates.length !== 4 || total <= 0) return;
    const next = clone(board);
    next.unknown_reserves = { candidates, weights };
    setSaving(true);
    setError('');
    try {
      await api('inspect', next);
      onApply(next);
    } catch (e) {
      setError((e as Error).message);
    } finally {
      setSaving(false);
    }
  }

  if (editing !== null) {
    return (
      <Editor
        cat={cat}
        side={1}
        slot={editing + 2}
        otherMega={board.position.teams[1].slice(0, 2).some((p) => p.mega_evolved)}
        pokemon={
          sets[editing] ??
          startingSet(
            cat.species.find((s) => s.id === 'garchomp')!,
            cat,
          )
        }
        onClose={() => setEditing(null)}
        onSave={(pokemon) => saveSet(editing, pokemon)}
        onRemove={() => saveSet(editing, null)}
      />
    );
  }

  return (
    <Modal title="Player 2 unknown reserves" onClose={onClose}>
      <div className="modal-body reserve-dialog">
        <p className="muted">Add four predicted sets. Player 2 brings two of them.</p>
        <div className="candidate-grid">
          {sets.map((pokemon, i) => (
            <button type="button" key={i} disabled={saving} onClick={() => setEditing(i)}>
              {pokemon ? <Sprite name={pokemon.species} /> : <Plus size={15} />}
              {pokemon?.species ?? 'Add candidate ' + (i + 1)}
            </button>
          ))}
        </div>
        <fieldset disabled={saving}>
          <legend>Reserve pair weights</legend>
          <p className="muted">
            Equal weights give each pair a 1 in 6 chance. Use zero to exclude a pair.
          </p>
          {reservePairs.map(([a, b], i) => {
            const label =
              (sets[a]?.species || 'Candidate ' + (a + 1)) +
              ' + ' +
              (sets[b]?.species || 'Candidate ' + (b + 1));
            return (
              <label key={i} className="reserve-weight">
                <span>{label}</span>
                <input
                  type="number"
                  aria-label={label + ' weight'}
                  value={weights[i]}
                  min={0}
                  max={100}
                  step="any"
                  onChange={(e) => {
                    const weight = Math.max(0, Math.min(100, Number(e.target.value)));
                    setWeights((old) => old.map((w, j) => (i === j ? weight : w)));
                  }}
                />
                <span>{pct(total > 0 ? weights[i] / total : 0)}</span>
              </label>
            );
          })}
          <button
            type="button"
            className="subtle"
            onClick={() => setWeights(reservePairs.map(() => 1))}
          >
            Equal weights
          </button>
        </fieldset>
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
        <button
          className="primary"
          type="button"
          onClick={save}
          disabled={saving || sets.some((p) => !p) || total <= 0}
        >
          {saving ? 'Checking sets…' : 'Use unknown reserves'}
        </button>
      </div>
    </Modal>
  );
}
