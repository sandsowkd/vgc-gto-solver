import { useEffect, useMemo, useRef, useState } from 'react';
import { LoaderCircle, Pause, Play, RotateCcw, StepBack, StepForward } from 'lucide-react';
import { api } from './api';
import {
  outcome,
  statuses,
  timeline,
  type Beat,
  type Replay,
  type ReplayRequest,
} from './replayTimeline';
import { Modal, Sprite } from './ui';
import './replay.css';

const fieldNames: Record<string, string> = {
  raindance: 'Rain',
  sunnyday: 'Sun',
  sandstorm: 'Sandstorm',
  snowscape: 'Snow',
  hail: 'Hail',
  electricterrain: 'Electric Terrain',
  grassyterrain: 'Grassy Terrain',
  psychicterrain: 'Psychic Terrain',
  mistyterrain: 'Misty Terrain',
};

function Arena({ beat, index }: { beat: Beat; index: number }) {
  const { frame, cue, turn } = beat;
  const field = [frame.weather, frame.terrain].flatMap((key) =>
    key ? [fieldNames[key] ?? key] : [],
  );
  if (frame.trick_room) field.push('Trick Room');
  return (
    <section className="replay-arena" aria-label="Battlefield">
      <div className="replay-field">
        <strong>Turn {turn}</strong>
        {frame.replacement && <span>Replacement</span>}
        {field.map((item) => (
          <span key={item}>{item}</span>
        ))}
      </div>
      {[1, 0].map((side) => (
        <section
          className={'replay-team replay-team-' + side}
          key={side}
          aria-label={'Player ' + (side + 1)}
        >
          <div className="replay-team-label">
            <strong>Player {side + 1}</strong>
            <span>{frame.remaining[side]} left</span>
          </div>
          <div className="replay-slots">
            {frame.active[side].map((mon, slot) => {
              if (!mon) return null;
              const attacking = cue?.actor.side === side && cue.actor.slot === slot;
              const targeted =
                !attacking && cue?.impacts.some((hit) => hit.side === side && hit.slot === slot);
              const health = mon.max_hp ? (100 * mon.hp) / mon.max_hp : 0;
              const tone = health > 50 ? 'healthy' : health > 20 ? 'low' : 'critical';
              const status = mon.hp === 0 ? 'Fainted' : statuses[mon.status];
              return (
                <div key={slot} className={'replay-combatant' + (mon.hp === 0 ? ' fainted' : '')}>
                  <div className="replay-hud" aria-label={mon.species + ' status'}>
                    <div>
                      <strong>{mon.species}</strong>
                      {status && <span>{status}</span>}
                    </div>
                    <div
                      className="replay-hp"
                      role="meter"
                      aria-label={mon.species + ' HP'}
                      aria-valuemin={0}
                      aria-valuemax={100}
                      aria-valuenow={Math.round(health)}
                      aria-valuetext={mon.hp + ' of ' + mon.max_hp + ' HP'}
                    >
                      <i className={tone} style={{ width: health + '%' }} />
                    </div>
                    <small>
                      {mon.hp} / {mon.max_hp} HP
                    </small>
                  </div>
                  <div className="replay-portrait">
                    <span
                      key={attacking || targeted ? index : 'idle'}
                      className={attacking ? 'attacking' : targeted ? 'targeted' : undefined}
                    >
                      <Sprite name={mon.species} side={side === 0 ? 'p1' : 'p2'} />
                    </span>
                  </div>
                </div>
              );
            })}
          </div>
        </section>
      ))}
      {frame.ended && (
        <div className="replay-result" role="status">
          {outcome(frame)}
        </div>
      )}
    </section>
  );
}

function Playback({ replay }: { replay: Replay }) {
  const beats = useMemo(() => timeline(replay), [replay]);
  const [index, setIndex] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [speed, setSpeed] = useState(1);
  const log = useRef<HTMLDivElement>(null);
  const last = beats.length - 1;
  const beat = beats[index];

  useEffect(() => {
    if (!playing || index >= last) return;
    const timer = setTimeout(() => {
      setIndex(index + 1);
      if (index + 1 === last) setPlaying(false);
    }, 850 / speed);
    return () => clearTimeout(timer);
  }, [playing, index, last, speed]);

  useEffect(() => {
    if (log.current) log.current.scrollTop = log.current.scrollHeight;
  }, [index]);

  function seek(next: number) {
    setPlaying(false);
    setIndex(next);
  }

  if (!beat) return <p className="modal-body">This replay contains no frames.</p>;
  const counts = replay.sample_counts;
  return (
    <div className="replay-content">
      {counts && (
        <div className="replay-sample">
          <p>
            {replay.frames.at(-1)?.ended
              ? 'One run from the most frequent completed result for the top openings.'
              : 'The preview reached its time or turn limit.'}
          </p>
          <div>
            <span>
              P1 wins <b>{counts[0]}</b>
            </span>
            <span>
              P2 wins <b>{counts[1]}</b>
            </span>
            <span>
              Draws <b>{counts[2]}</b>
            </span>
            {counts[3] > 0 && (
              <span>
                Unfinished <b>{counts[3]}</b>
              </span>
            )}
          </div>
        </div>
      )}
      <div className="replay-layout">
        <Arena beat={beat} index={index} />
        <aside className="replay-events" aria-label="Replay battle log">
          <h3>Battle log</h3>
          <div className="replay-event-scroll" ref={log}>
            {beats.slice(0, index + 1).map((entry, i) => (
              <div className={index === i ? 'current' : undefined} key={i}>
                {(i === 0 || beats[i - 1].turn !== entry.turn) && (
                  <strong>Turn {entry.turn}</strong>
                )}
                {entry.messages.map((message, j) => (
                  <p key={j}>{message}</p>
                ))}
              </div>
            ))}
          </div>
          {index === last && !beat.frame.ended && (
            <p className="replay-end-note">
              {counts ? 'Sample ended before the battle finished.' : 'End of the recorded turns.'}
            </p>
          )}
        </aside>
      </div>
      <div className="replay-controls">
        <div className="replay-buttons">
          <button
            type="button"
            aria-label="Restart replay"
            title="Restart"
            disabled={index === 0}
            onClick={() => seek(0)}
          >
            <RotateCcw size={16} />
          </button>
          <button
            type="button"
            aria-label="Previous replay step"
            title="Previous step"
            disabled={index === 0}
            onClick={() => seek(index - 1)}
          >
            <StepBack size={16} />
          </button>
          <button
            type="button"
            className="primary"
            disabled={last === 0}
            onClick={() => {
              if (playing) setPlaying(false);
              else {
                if (index === last) setIndex(0);
                setPlaying(true);
              }
            }}
          >
            {playing ? <Pause size={16} /> : <Play size={16} />}
            {playing ? 'Pause' : 'Play'}
          </button>
          <button
            type="button"
            aria-label="Next replay step"
            title="Next step"
            disabled={index === last}
            onClick={() => seek(index + 1)}
          >
            <StepForward size={16} />
          </button>
        </div>
        <label className="replay-seek">
          <input
            type="range"
            aria-label="Replay position"
            min={0}
            max={last}
            value={index}
            aria-valuetext={'Step ' + (index + 1) + ' of ' + beats.length}
            onChange={(e) => seek(Number(e.target.value))}
          />
          <span>
            {index + 1} / {beats.length}
          </span>
        </label>
        <select
          aria-label="Playback speed"
          value={speed}
          onChange={(e) => setSpeed(Number(e.target.value))}
        >
          <option value={0.5}>0.5×</option>
          <option value={1}>1×</option>
          <option value={2}>2×</option>
          <option value={4}>4×</option>
        </select>
      </div>
    </div>
  );
}

export default function BattleReplay({
  request,
  onClose,
}: {
  request: ReplayRequest;
  onClose: () => void;
}) {
  const [replay, setReplay] = useState<Replay>();
  const [error, setError] = useState('');
  useEffect(() => {
    const controller = new AbortController();
    // Let Strict Mode clean up its test mount before starting native work.
    queueMicrotask(() => {
      if (controller.signal.aborted) return;
      api<Replay>('replay', request, controller.signal)
        .then((loaded) => {
          if (!controller.signal.aborted) setReplay(loaded);
        })
        .catch((e: Error) => {
          if (!controller.signal.aborted) setError(e.message);
        });
    });
    return () => controller.abort();
  }, [request]);
  return (
    <Modal
      title={request.preview ? 'Sample battle' : 'Battle replay'}
      className="replay-modal"
      onClose={onClose}
    >
      {error ? (
        <p className="modal-body error" role="alert">
          {error}
        </p>
      ) : replay ? (
        <Playback replay={replay} />
      ) : (
        <p className="modal-body replay-loading" role="status">
          <LoaderCircle className="spin" size={17} />{' '}
          {request.preview ? 'Simulating a sample battle…' : 'Preparing replay…'}
        </p>
      )}
    </Modal>
  );
}
