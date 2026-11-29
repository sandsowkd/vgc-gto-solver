import {
  clone,
  id,
  type Action,
  type Catalog,
  type HitOutcome,
  type Inspection,
  type ManualOutcomes,
} from './types';

const slots = [0, 1, 2, 3];
export const slotLabel = (slot: number) =>
  'Player ' + (Math.floor(slot / 2) + 1) + ' slot ' + (slot % 2 === 0 ? 'A' : 'B');
const targetSlot = (target: number, side: number) =>
  target > 0 ? 2 * (1 - side) + target - 1 : 2 * side - target - 1;
const moveLabel = /^(.+?): (.+?) \(target (-?\d+)\)$/;

export function describeMove(description: string, side: number) {
  const match = moveLabel.exec(description);
  if (!match) return null;
  const target = Number(match[3]);
  return {
    actor: match[1],
    move: match[2].replace(' + Mega Evolution', ''),
    mega: match[2].endsWith(' + Mega Evolution'),
    target: target ? targetSlot(target, side) : null,
  };
}

export function formatTurnAction(description: string, side: number) {
  const info = describeMove(description, side);
  if (!info) return description;
  const move = info.actor + ': ' + info.move + (info.mega ? ' + Mega Evolution' : '');
  return info.target === null ? move : move + ' (' + slotLabel(info.target) + ')';
}

export default function TurnOutcomes({
  cat,
  inspection,
  actions,
  outcomes,
  onChange,
  disabled,
}: {
  cat: Catalog;
  inspection: Inspection;
  actions: (Action | undefined)[];
  outcomes: ManualOutcomes;
  onChange: (outcomes: ManualOutcomes) => void;
  disabled: boolean;
}) {
  const active = slots.map(
    (slot) => inspection.state.sides[Math.floor(slot / 2)]?.pokemon[slot % 2],
  );
  const moves = slots.flatMap((slot) => {
    const side = Math.floor(slot / 2);
    const description = actions[side]?.description[slot % 2];
    const info = description && describeMove(description, side);
    if (!info) return [];
    const move = cat.moves.find((m) => m.id === id(info.move));
    const targets =
      info.target !== null
        ? [info.target]
        : slots.filter((target) => {
            if (target === slot) return false;
            if (move?.target === 'all' || move?.target === 'allAdjacent') return true;
            return (
              ['allAdjacentFoes', 'randomNormal', 'normal', 'adjacentFoe'].includes(
                move?.target ?? '',
              ) && Math.floor(target / 2) !== side
            );
          });
    return [{ slot, info, targets: targets.filter((i) => active[i]?.hp > 0) }];
  });

  return (
    <fieldset className="manual-outcomes" disabled={disabled}>
      <legend>Manual outcomes</legend>
      <div className="manual-order">
        {['First move', 'Second move', 'Third move', 'Fourth move']
          .slice(0, Math.min(moves.length, outcomes.order.length + 1))
          .map((label, i) => {
            const earlier = outcomes.order.slice(0, i);
            return (
              <label key={label}>
                {label}
                <select
                  aria-label={label}
                  value={outcomes.order[i] ?? ''}
                  onChange={(e) =>
                    onChange({
                      ...outcomes,
                      order: e.target.value === '' ? earlier : [...earlier, Number(e.target.value)],
                    })
                  }
                >
                  <option value="">Auto</option>
                  {moves
                    .filter(
                      ({ slot }) =>
                        !earlier.includes(slot) &&
                        !['flinched', 'prevented'].includes(outcomes.slots[slot].action ?? ''),
                    )
                    .map(({ slot, info }) => (
                      <option value={slot} key={slot}>
                        {info.actor} · {info.move}
                      </option>
                    ))}
                </select>
              </label>
            );
          })}
      </div>
      <div className="manual-slots">
        {moves.map(({ slot, info, targets }) => (
          <div key={slot}>
            <strong>
              {info.actor} · {info.move}
            </strong>
            <label>
              Move outcome
              <select
                aria-label={slotLabel(slot) + ' move outcome'}
                value={outcomes.slots[slot].action ?? ''}
                onChange={(e) => {
                  const next = clone(outcomes);
                  next.slots[slot].action = (e.target.value ||
                    null) as ManualOutcomes['slots'][number]['action'];
                  if (
                    next.slots[slot].action === 'flinched' ||
                    next.slots[slot].action === 'prevented'
                  ) {
                    next.slots[slot].targets.fill(null);
                    next.order = next.order.filter((actor) => actor !== slot);
                  }
                  onChange(next);
                }}
              >
                <option value="">Auto</option>
                <option value="used">Used move</option>
                <option value="flinched">Flinched</option>
                <option value="prevented">Couldn’t move</option>
              </select>
            </label>
            {targets.map((target) => (
              <label key={target}>
                {slotLabel(target)}
                {active[target] ? ' · ' + active[target].species : ''}
                <select
                  aria-label={slotLabel(slot) + ' ' + info.move + ' vs ' + slotLabel(target)}
                  value={outcomes.slots[slot].targets[target] ?? ''}
                  disabled={['flinched', 'prevented'].includes(outcomes.slots[slot].action ?? '')}
                  onChange={(e) => {
                    const next = clone(outcomes);
                    next.slots[slot].targets[target] = (e.target.value ||
                      null) as HitOutcome | null;
                    onChange(next);
                  }}
                >
                  <option value="">Auto</option>
                  <option value="hit">Hit</option>
                  <option value="miss">Miss</option>
                  <option value="critical">Critical hit</option>
                </select>
              </label>
            ))}
          </div>
        ))}
      </div>
      <small className="muted">
        The engine matches the outcomes you select and fills in the rest.
      </small>
    </fieldset>
  );
}
