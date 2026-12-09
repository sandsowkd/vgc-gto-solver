export type Pokemon = {
  species: string;
  ability: string;
  item: string | null;
  moves: string[];
  nature: string;
  points: number[];
  hp?: number | null;
  status?: string | null;
  status_turns?: number;
  toxic_stage?: number;
  boosts?: number[] | null;
  pp?: number[] | null;
  active_turns?: number | null;
  mega_evolved?: boolean;
  protect_streak?: number;
};
export type Field = {
  weather: string | null;
  weather_turns: number;
  terrain: string | null;
  terrain_turns: number;
  trick_room: number;
};
export type Conditions = {
  tailwind: number;
  reflect: number;
  light_screen: number;
  aurora_veil: number;
};
export type Regulation = 'm-a' | 'm-b' | 'm-c' | 'm-d';
export type Position = {
  regulation?: Regulation;
  teams: [Pokemon[], Pokemon[]];
  seed: number;
  field?: Field;
  side_conditions?: [Conditions, Conditions];
  turn?: number;
};
export type Step = { choices: [string, string]; seed: number };
export const reservePairs = [
  [0, 1],
  [0, 2],
  [0, 3],
  [1, 2],
  [1, 3],
  [2, 3],
] as const;
export type UnknownReserves = { candidates: Pokemon[]; weights: number[] };
export type Board = { position: Position; history: Step[]; unknown_reserves?: UnknownReserves };
export type HitOutcome = 'hit' | 'miss' | 'critical';
export type ManualOutcomes = {
  order: number[];
  slots: { action: 'used' | 'flinched' | 'prevented' | null; targets: (HitOutcome | null)[] }[];
};
export const emptyOutcomes = (): ManualOutcomes => ({
  order: [],
  slots: Array.from({ length: 4 }, () => ({ action: null, targets: [null, null, null, null] })),
});
export type Datum = {
  id: string;
  name: string;
  description?: string;
  type?: string;
  category?: string;
  target?: string;
  basePower?: number;
  accuracy?: number | boolean;
  priority?: number;
  pp?: number;
  max_pp?: number;
  noPPBoosts?: boolean;
};
export type Preset = {
  id: string;
  label: string;
  kind: 'published' | 'suggested';
  source: string | null;
  occurrences: number;
  source_regulation?: Regulation;
  set: Pokemon;
};
export type UsageEntry = { id: string; name: string; percent: number };
export type Species = {
  id: string;
  name: string;
  types: string[];
  baseStats: Record<string, number>;
  abilities: Record<string, string>;
  learnset: string[];
  presets: Preset[];
  usage: null | {
    rank: number;
    percent: number;
    moves: UsageEntry[];
    items: UsageEntry[];
    abilities: UsageEntry[];
    spreads: UsageEntry[];
  };
};
export type Catalog = {
  regulation: Regulation;
  version: string;
  species: Species[];
  battle_forms?: { id: string; name: string; baseSpecies: string; requiredItems: string[] }[];
  moves: Datum[];
  items: Datum[];
  abilities: Datum[];
  natures: Record<string, { name: string; plus?: string; minus?: string }>;
  limits: { max_threads: number };
  unsupported?: Record<'species' | 'mega_forms' | 'moves' | 'items' | 'abilities', string[]>;
  provenance: { usage?: { month: string; cutoff: number; battles: number; source: string } };
};
export type Action = { index: number; choice: string; description: string[] };
export type MonView = {
  name: string;
  species: string;
  roster_species: string;
  mega_evolved: boolean;
  protect_streak: number;
  hp: number;
  maxhp: number;
  types: string[];
  item: string | null;
  ability: string;
  status: string | null;
  boosts: Record<string, number>;
  moves: { id: string; pp: number; maxpp: number }[];
  storedStats: Record<string, number>;
  details?: string;
};
export type Inspection = {
  state: {
    turn: number;
    requestState: 'move' | 'switch' | null;
    field: Record<string, unknown>;
    sides: { pokemon: MonView[]; sideConditions?: Record<string, unknown> }[];
  };
  actions: [Action[], Action[]];
  needs_choice: [boolean, boolean];
  events: string[];
  ended: boolean;
  winner: number | null;
};
export type Cell = {
  samples: number;
  wins: number;
  losses: number;
  draws: number;
  truncated: number;
  mean: number | null;
  completed_mean: number | null;
  standard_error: number | null;
  utility_interval: [number, number];
};
export type Solution = {
  player1: number[];
  player2: number[];
  player1_action_values: number[];
  player2_action_values_in_player1_utility: number[];
  value: number;
  lower_value: number;
  upper_value: number;
  nash_gap: number;
  iterations: number;
  converged: boolean;
};
export type ReserveLineup = {
  pair: number;
  names: [string, string];
  probability: number;
  first_action: number;
  action_count: number;
};
export type Coverage = {
  sampled_pairs: number;
  total_pairs: number;
  samples: number;
  censored_rollouts: number;
  groups: { sampled_pairs: number; total_pairs: number }[];
};
export type Provisional = {
  actions: [Action[], Action[]];
  solution: Solution;
  lineups: ReserveLineup[];
  worst_case: [number[], number[]];
  outcomes: [number, number, number];
};
export type Checkpoint = { provisional: Provisional; coverage: Coverage };
export type SearchResult = {
  coverage?: Coverage;
  display_summary?: { covered: number; outcomes: number[]; worst_case: [number[], number[]] };
  provisional?: Provisional;
  reserves?: {
    lineups: ReserveLineup[];
    covered_pairs: number;
    worst_case: [number[], number[]] | null;
    outcomes: [number, number, number] | null;
  };
  actions: [Action[], Action[]];
  matrix: {
    rows: number;
    columns: number;
    cells: Cell[][];
    payoff: number[][] | null;
    samples: number;
    truncations: number;
    coverage_complete: boolean;
    requested_samples_complete: boolean;
  };
  solution: Solution | null;
  runtime: { total_ms: number };
  strategy_utility_interval: [number, number] | null;
  nash_gap_upper_confidence_bound: number | null;
  warnings: string[];
  config: Config;
};
export type Config = {
  budget_ms: number;
  sampling: {
    samples_per_cell: number;
    max_turns: number;
    seed: number;
    threads: number;
    policies: [string, string];
    confidence: number;
  };
  solver: { iterations: number; tolerance: number; algorithm: string };
};
export type Progress = {
  phase: string;
  pairs: number;
  covered: number;
  samples: number;
  iterations: number;
  nash_gap: number | null;
  groups?: Coverage['groups'];
  censored_rollouts?: number;
};
export const id = (s: string) => s.toLowerCase().replace(/[^a-z0-9]/g, '');
export const pct = (v: number, d = 1) => `${(v * 100).toFixed(d)}%`;
export const clone = <T>(v: T): T => structuredClone(v);
