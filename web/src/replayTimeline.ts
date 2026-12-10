export type ReplayRequest = {
  board: import('./types').Board;
  preview?: {
    choices: [string, string];
    policies: [string, string];
    seed: number;
    max_turns: number;
    pair?: number;
  };
};

type Combatant = { species: string; hp: number; max_hp: number; status: string };

type Frame = {
  turn: number;
  active: (Combatant | null)[][];
  remaining: number[];
  weather: string | null;
  terrain: string | null;
  trick_room: number;
  replacement: boolean;
  ended: boolean;
  winner: number | null;
  events: string[];
};

export type Replay = { frames: Frame[]; sample_counts: [number, number, number, number] | null };
type Actor = { side: number; slot: number; name: string };
type Cue = { actor: Actor; impacts: Actor[] };
export type Beat = { frame: Frame; turn: number; messages: string[]; cue: Cue | null };

function actor(value = ''): Actor | null {
  const match = /^p([12])([ab]):\s*(.+)$/.exec(value);
  return match
    ? { side: Number(match[1]) - 1, slot: match[2] === 'a' ? 0 : 1, name: match[3] }
    : null;
}

function update(frame: Frame, combatant: Actor, changes: Partial<Combatant>): Frame {
  const active = frame.active.map((team) => team.slice());
  const old = active[combatant.side][combatant.slot];
  active[combatant.side][combatant.slot] = old
    ? { ...old, ...changes }
    : { species: combatant.name, hp: 0, max_hp: 0, status: '', ...changes };
  return { ...frame, active };
}

function health(value = ''): Partial<Combatant> {
  const parts = /^(\d+)(?:\/(\d+))?(?: (\w+))?$/.exec(value);
  if (!parts) return {};
  return {
    hp: Number(parts[1]),
    ...(parts[2] && { max_hp: Number(parts[2]) }),
    status: parts[3] ?? '',
  };
}

export function outcome(frame: Frame) {
  return frame.winner === null ? 'Draw' : 'Player ' + (frame.winner + 1) + ' wins';
}

export function timeline(replay: Replay): Beat[] {
  const [start, ...frames] = replay.frames;
  if (!start) return [];
  const beats: Beat[] = [
    { frame: start, turn: start.turn, messages: ['Starting position'], cue: null },
  ];
  let state = start;
  for (const boundary of frames) {
    const turn = state.turn;
    let messages: string[] = [];
    let cue: Cue | null = null;
    const initialBeatCount = beats.length;
    const flush = () => {
      if (!messages.length) return;
      beats.push({ frame: state, turn, messages, cue });
      messages = [];
      cue = null;
    };
    for (const line of boundary.events) {
      const [, event, who, detail, extra] = line.split('|');
      const subject = actor(who);
      const species = subject && state.active[subject.side][subject.slot]?.species;
      const mirror =
        subject &&
        species &&
        state.active[1 - subject.side].some((other) => other?.species === species);
      const name =
        mirror && subject ? 'Player ' + (subject.side + 1) + '’s ' + subject.name : subject?.name;

      switch (event) {
        case 'move':
          if (subject && detail) {
            flush();
            cue = { actor: subject, impacts: [] };
            messages.push(name + ' used ' + detail + '!');
          }
          break;
        case 'switch':
        case 'drag':
        case 'replace':
          if (subject && detail) {
            flush();
            const species = detail.split(',')[0];
            state = update(state, subject, {
              species,
              hp: 0,
              max_hp: 0,
              status: '',
              ...health(extra),
            });
            messages.push('Player ' + (subject.side + 1) + ' sent in ' + species + '.');
          }
          break;
        case '-damage':
        case '-heal':
          if (subject) {
            const before = state.active[subject.side][subject.slot]?.hp;
            const change = health(detail);
            if (change.hp === undefined) break;
            state = update(state, subject, change);
            const amount = before === undefined ? 0 : Math.abs(change.hp - before);
            if (event === '-damage' && amount > 0) cue?.impacts.push(subject);
            const cause = extra?.match(/^\[from\] (?:item: |ability: |move: )?(.+)$/)?.[1];
            messages.push(
              name +
                (event === '-damage' ? ' lost' : ' restored') +
                (amount ? ' ' + amount : '') +
                ' HP' +
                (cause ? ' from ' + cause : '') +
                '.',
            );
          }
          break;
        case '-status':
        case '-curestatus':
          if (subject) {
            state = update(state, subject, { status: event === '-status' ? detail : '' });
            messages.push(
              name +
                (event === '-status'
                  ? ' is now ' + (statuses[detail] ?? detail) + '.'
                  : ' recovered from its status.'),
            );
          }
          break;
        case 'detailschange':
        case '-formechange':
          if (subject && detail) {
            const species = detail.split(',')[0];
            state = update(state, subject, { species });
            messages.push(name + ' became ' + species + '.');
          }
          break;
        case 'faint':
          if (subject) {
            state = update(state, subject, { hp: 0, status: 'fnt' });
            const remaining = state.remaining.map((count, side) =>
              side === subject.side ? Math.max(0, count - 1) : count,
            );
            state = { ...state, remaining };
            messages.push(name + ' fainted.');
          }
          break;
        case '-miss':
          if (subject) messages.push(name + ' missed.');
          break;
        case '-crit':
          messages.push('A critical hit!');
          break;
        case '-supereffective':
          messages.push('It’s super effective!');
          break;
        case '-resisted':
          messages.push('It’s not very effective.');
          break;
        case '-immune':
          if (subject) messages.push(name + ' was immune.');
          break;
        case '-fail':
          if (subject) messages.push(name + '’s move failed.');
          break;
        case 'cant':
          if (subject) messages.push(name + ' couldn’t move.');
          break;
        case '-weather':
          if (who && !detail?.includes('upkeep'))
            messages.push(
              who === 'none' ? 'The weather cleared.' : 'Weather changed to ' + who + '.',
            );
          break;
        case '-ability':
          if (subject && detail) messages.push(name + '’s ' + detail + ' activated.');
          break;
        case '-fieldstart':
        case '-fieldend':
          if (who)
            messages.push(
              who.replace(/^move: /, '') + (event === '-fieldstart' ? ' began.' : ' ended.'),
            );
          break;
        case '-sidestart':
        case '-sideend':
          if (detail)
            messages.push(
              detail.replace(/^move: /, '') +
                (event === '-sidestart' ? ' took effect for ' : ' ended for ') +
                (who?.startsWith('p1') ? 'Player 1.' : 'Player 2.'),
            );
          break;
        case '-activate':
          if (subject && detail === 'move: Protect') messages.push(name + ' protected itself.');
          break;
      }
    }
    flush();
    const last = beats.at(-1)!;
    if (beats.length === initialBeatCount) {
      beats.push({
        frame: boundary,
        turn,
        cue: null,
        messages: ['Players completed their choices.'],
      });
    } else {
      last.frame = boundary;
    }
    state = boundary;
  }
  return beats;
}

export const statuses: Record<string, string> = {
  brn: 'burned',
  frz: 'frozen',
  par: 'paralyzed',
  psn: 'poisoned',
  slp: 'asleep',
  tox: 'badly poisoned',
};
