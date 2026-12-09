// Usage: node scripts/build-regulation-catalogs.mjs <input directory> <M-A Showdown> <M-C Showdown> <M-B/M-D Showdown>
// See docs/ui-research-and-data.md for pinned inputs and native support reports.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';

const [inputs, ma, mc, modern] = process.argv.slice(2);
const require = createRequire(import.meta.url);
const id = (value = '') => value.toLowerCase().replace(/[^a-z0-9]/g, '');
const indexed = (entries) => new Map(entries.map((entry) => [entry.id, entry]));
const read = (file) => JSON.parse(readFileSync(file, 'utf8'));
const stats = ['hp', 'atk', 'def', 'spa', 'spd', 'spe'];
const archive =
  'https://github.com/pizzacatz/vgcpastes-site/tree/c8f9730f39fafb6cc4f42e938584ee6242b848e4/data/regs';
const legacy = JSON.parse(
  execFileSync('git', ['show', '0afa5f0:data/web-catalog.json'], {
    maxBuffer: 4 * 1024 * 1024,
  }),
);
const oldSpecies = indexed(legacy.species);
const archiveHashes = {
  ma: '7a11b6906102d109ef38018410a65c63fe55328eecf7785ce89c87dc2e4e2632',
  mb: 'bb94032565830d283d888fceb1d77c5c0c7d9d5223d05eb2515b0013ed3bdb0f',
  mc: 'e6e64070d57e65a1fd9a7cca239751c8d8aefffa19604bb25aff7e0821cc3147',
  md: '783e8471af622a77794446cbec8f3fdce1308891adb0f283922ef2dfed916ea2',
};
const pastes = new Map(
  Object.entries(archiveHashes).map(([reg, expected]) => {
    const raw = readFileSync(join(inputs, 'pastes-' + reg + '.json'));
    if (createHash('sha256').update(raw).digest('hex') !== expected)
      throw Error('Incorrect archive snapshot ' + reg);
    return [reg, JSON.parse(raw)];
  }),
);

const utility = {
  fakeout: 20,
  followme: 23,
  ragepowder: 23,
  spore: 23,
  tailwind: 22,
  trickroom: 22,
  wideguard: 20,
  icywind: 14,
  electroweb: 14,
  snarl: 12,
  pollenpuff: 18,
  helpinghand: 14,
  encore: 18,
  taunt: 16,
  coaching: 17,
  willowoisp: 17,
  thunderwave: 15,
  partingshot: 20,
  weatherball: 2,
  yawn: 15,
  disable: 12,
  haze: 16,
  lightscreen: 17,
  reflect: 17,
  auroraveil: 22,
  perishsong: 13,
  afteryou: 12,
  quash: 14,
  quickguard: 12,
  swordsdance: 14,
  dragondance: 16,
  irondefense: 14,
  nastyplot: 14,
};
const spreadFoe = new Set(['allAdjacentFoes', 'foeSide']);
const setup = new Set([
  'swordsdance',
  'dragondance',
  'irondefense',
  'nastyplot',
  'bulkup',
  'calmmind',
  'quiverdance',
  'shellsmash',
]);
const trap = new Set(['shadowtag', 'arenatrap']);
const unreliable = new Set([
  'solarbeam',
  'solarblade',
  'gigaimpact',
  'hyperbeam',
  'frenzyplant',
  'blastburn',
  'hydrocannon',
  'razorwind',
  'skullbash',
  'dig',
  'dive',
  'fly',
  'bounce',
  'focuspunch',
  'explosion',
  'selfdestruct',
  'belch',
  'synchronoise',
  'dreameater',
  'present',
  'psywave',
  'beatup',
  'counter',
  'mirrorcoat',
  'bide',
  'fling',
  'round',
  'echoedvoice',
]);
const preferredAbilities = {
  intimidate: 5,
  prankster: 5,
  drought: 5,
  drizzle: 5,
  sandstream: 5,
  snowwarning: 5,
  friendguard: 5,
  hospitality: 5,
  grassysurge: 5,
  psychicsurge: 5,
  tabletsofruin: 5,
  goodasgold: 5,
  levitate: 4,
  sturdy: 4,
  technician: 4,
  adaptability: 4,
  stormdrain: 4,
  lightningrod: 4,
  flashfire: 4,
  speedboost: 4,
  regenerator: 4,
  unaware: 4,
  unburden: 4,
  magicbounce: 4,
  moldbreaker: 3,
  defiant: 4,
  competitive: 4,
  multiscale: 4,
  rockhead: 3,
  flamebody: 3,
  roughskin: 3,
  overgrow: 2,
  blaze: 2,
  torrent: 2,
  swarm: 2,
  slowstart: -5,
  defeatist: -5,
  truant: -5,
  normalize: -3,
  klutz: -3,
};

function attackScore(move, sp, mode, ability) {
  const { id: moveId, category, basePower, type, target, accuracy } = move;
  if (category === 'Status' || unreliable.has(moveId)) return 0;
  const variable = {
    heavyslam: 94,
    heatcrash: 90,
    grassknot: 72,
    lowkick: 72,
    gyroball: sp.baseStats.spe <= 45 ? 95 : 35,
    electroball: sp.baseStats.spe >= 100 ? 78 : 36,
    facade: 65,
    storedpower: 35,
    lastrespects: 90,
    ragefist: 75,
    knockoff: 90,
    foulplay: 90,
    return: 95,
    tripleaxel: 85,
  };
  const power =
    variable[moveId] ?? basePower * (Array.isArray(move.multihit) ? 3 : move.multihit || 1);
  if (power < 30) return 0;
  const categoryScore = mode === category ? 17 : -18;
  const bodyPress = moveId === 'bodypress' && sp.baseStats.def >= 110;
  const abilityBonus =
    (ability === 'rockhead' && move.recoil ? 15 : 0) +
    (ability === 'technician' && basePower <= 60 ? 12 : 0);
  return (
    power * (typeof accuracy === 'number' ? accuracy / 100 : 1) * 0.5 +
    (sp.types.includes(type) ? 23 : 0) +
    (bodyPress ? 31 : categoryScore) +
    (spreadFoe.has(target) ? 13 : 0) +
    (move.priority > 0 ? 18 : 0) +
    (['uturn', 'voltswitch', 'flipturn'].includes(moveId) ? 12 : 0) +
    abilityBonus -
    (target === 'allAdjacent' ? 16 : 0) -
    (move.recoil ? 8 : 0)
  );
}

function suggest(species, form, stone, role, moves, items, abilities) {
  const { hp, atk, def, spa, spd, spe } = form.baseStats;
  const mode = spa > atk ? 'Special' : 'Physical';
  const special = mode === 'Special';
  const slow = spe <= 65;
  const bodyPress = moves.has('bodypress') && def >= 115;
  const defensive = def > spd ? 2 : 4;
  const abilityName = abilities[0];
  const ability = id(abilityName);
  const movePool = [...moves.values()];
  const rankedAttacks = movePool
    .filter((m) => attackScore(m, form, mode, ability) > 0)
    .sort((a, b) => attackScore(b, form, mode, ability) - attackScore(a, form, mode, ability));
  const rankedUtility = movePool
    .filter((m) => Object.hasOwn(utility, m.id) && !setup.has(m.id))
    .sort((a, b) => utility[b.id] - utility[a.id]);
  const selected = new Set();
  const add = (moveId) => {
    if (moves.has(moveId) && selected.size < 4) selected.add(moveId);
  };
  const stabs = form.types.map((type) => rankedAttacks.find((m) => m.type === type)?.id);
  let item;
  let nature;
  let points;
  let label;

  if (species.id === 'steelix') {
    const press = role === 'bulk';
    for (const m of press
      ? ['bodypress', 'heavyslam', 'wideguard', 'protect']
      : ['heavyslam', 'highhorsepower', 'wideguard', 'protect'])
      add(m);
    nature = press ? 'Relaxed' : 'Brave';
    points = press ? [32, 0, 20, 0, 14, 0] : [28, 20, 0, 0, 18, 0];
    item = stone ?? (press ? 'leftovers' : 'sitrusberry');
    label = press ? 'Body Press / Wide Guard' : 'Trick Room attacker';
  } else if (role === 'support') {
    for (const m of rankedUtility.slice(0, 2)) add(m.id);
    if (moves.has('protect')) add('protect');
    add(rankedAttacks[0]?.id);
    points = [32, 0, 0, 0, 0, 0];
    const fast =
      spe >= 95 && !rankedUtility.some((m) => m.id === 'trickroom') && !trap.has(ability);
    points[fast ? 5 : def < spd ? 2 : 4] = 32;
    points[defensive] += points[defensive] ? 0 : 2;
    nature = fast
      ? special
        ? 'Timid'
        : 'Jolly'
      : slow && moves.has('trickroom')
        ? def > spd
          ? 'Relaxed'
          : 'Sassy'
        : def < spd
          ? special
            ? 'Bold'
            : 'Impish'
          : special
            ? 'Calm'
            : 'Careful';
    item =
      stone ??
      (fast && hp < 80 ? 'focussash' : moves.has('trickroom') ? 'mentalherb' : 'sitrusberry');
    label = 'Doubles support';
  } else {
    const bulk = role === 'bulk';
    const blindItem =
      !stone && role === 'choice' && items.has(special ? 'choicespecs' : 'choiceband');
    const vest = !stone && role === 'vest' && items.has('assaultvest');
    if (!blindItem && !vest) {
      add('protect');
      if (!selected.size)
        for (const m of [
          'detect',
          'spikyshield',
          'banefulbunker',
          'kingsshield',
          'obstruct',
          'silktrap',
        ])
          add(m);
    }
    if (bulk && bodyPress) add('bodypress');
    for (const stab of stabs) add(stab);
    if (bulk && !blindItem && !vest && selected.size < 4) {
      const boost = bodyPress ? 'irondefense' : special ? 'calmmind' : 'swordsdance';
      if (moves.has(boost)) add(boost);
      else if (rankedUtility.length) add(rankedUtility[0].id);
    }
    const usedTypes = new Set([...selected].map((moveId) => moves.get(moveId).type));
    for (const m of rankedAttacks.filter((m) => !usedTypes.has(m.type))) add(m.id);
    points = [0, 0, 0, 0, 0, 0];
    points[slow || bulk || vest ? 0 : 5] = 32;
    points[bulk && bodyPress ? 2 : special ? 3 : 1] = 32;
    if (points[defensive] === 0) points[defensive] = 2;
    else points[4] += 2;
    nature = slow
      ? special
        ? 'Quiet'
        : 'Brave'
      : bulk || vest
        ? special
          ? 'Modest'
          : 'Adamant'
        : special
          ? 'Timid'
          : 'Jolly';
    item =
      stone ??
      (blindItem
        ? special
          ? 'choicespecs'
          : 'choiceband'
        : vest
          ? 'assaultvest'
          : bulk
            ? 'leftovers'
            : slow
              ? 'sitrusberry'
              : hp < 75
                ? 'focussash'
                : 'lifeorb');
    label = blindItem
      ? 'Choice attacker'
      : vest
        ? 'Assault Vest attacker'
        : bulk
          ? 'Bulky attacker'
          : slow
            ? 'Trick Room attacker'
            : special
              ? 'Special offense'
              : 'Physical offense';
  }

  for (const m of [...rankedAttacks, ...rankedUtility, ...movePool]) add(m.id);
  return {
    id: 'estimated-' + (stone || role) + '-' + species.id,
    label: 'Estimated · ' + (stone ? form.name + ' · ' : '') + label,
    kind: 'suggested',
    source: null,
    occurrences: 0,
    set: {
      species: species.name,
      ability: abilityName,
      item: (items.get(item) || items.get('sitrusberry'))?.name ?? null,
      moves: [...selected].map((moveId) => moves.get(moveId).name),
      nature,
      points,
    },
  };
}

for (const [reg, checkout] of [
  ['ma', ma],
  ['mb', modern],
  ['mc', mc],
  ['md', modern],
]) {
  const file = 'data/gen9championsvgc2026reg' + reg + '.json';
  const dex = read(file);
  const { format } = dex;
  const commit = execFileSync('git', ['-C', checkout, 'rev-parse', 'HEAD'], {
    encoding: 'utf8',
  }).trim();
  if (commit !== format.showdownCommit) throw Error('Incorrect Showdown checkout ' + reg);
  const { TeamValidator } = require(resolve(checkout, 'dist/sim'));
  const validator = TeamValidator.get(format.id);
  const support = read(join(inputs, 'support-' + reg + '.json')).support;
  const unavailable = Object.fromEntries(
    Object.entries(support).map(([kind, { unsupported }]) => [
      kind,
      new Set(unsupported.map(({ id }) => id)),
    ]),
  );
  const moves = indexed(dex.moves);
  const items = indexed(dex.items);
  const abilities = indexed(dex.abilities);
  const species = indexed(dex.species);
  const playMoves = new Map([...moves].filter(([moveId]) => !unavailable.moves.has(moveId)));
  const playItems = new Map([...items].filter(([itemId]) => !unavailable.items.has(itemId)));
  const canUse = (name) => {
    const abilityId = id(name);
    return abilities.has(abilityId) && !unavailable.abilities.has(abilityId);
  };

  const forms = new Map();
  for (const [itemId, item] of playItems) {
    for (const [base, mega] of Object.entries(item.megaStone || {})) {
      const form = species.get(id(mega));
      if (!form?.isMega) continue;
      const matches = forms.get(id(base)) ?? new Map();
      matches.set(itemId, form);
      forms.set(id(base), matches);
    }
  }
  const collection = new Map();
  function acceptable(set) {
    const sp = species.get(id(set.species));
    if (
      !sp ||
      sp.battleOnly ||
      !canUse(set.ability) ||
      !Object.values(sp.abilities).some((ability) => id(ability) === id(set.ability)) ||
      !set.nature ||
      !dex.natures[id(set.nature)] ||
      set.moves.length !== 4 ||
      new Set(set.moves.map(id)).size !== 4 ||
      set.moves.some(
        (move) => !playMoves.has(id(move)) || !dex.learnsets[sp.id]?.includes(id(move)),
      ) ||
      set.points.some((n) => !Number.isInteger(n) || n < 0 || n > 32) ||
      set.points.reduce((total, n) => total + n, 0) > 66
    )
      return false;
    if (set.item) {
      const itemId = id(set.item);
      if (!playItems.has(itemId)) return false;
      const mega = forms.get(sp.id)?.get(itemId);
      if (mega && !Object.values(mega.abilities).every(canUse)) return false;
      if (items.get(itemId).megaStone && !mega) return false;
    }

    const evs = Object.fromEntries(stats.map((name, i) => [name, set.points[i]]));
    return !validator.validateSet(
      {
        species: set.species,
        name: set.species,
        item: set.item ?? '',
        ability: set.ability,
        nature: set.nature,
        evs,
        moves: [...set.moves],
        level: 50,
      },
      {},
    );
  }
  const signature = (set) =>
    JSON.stringify([
      id(set.ability),
      id(set.item || ''),
      set.moves.map(id).sort(),
      set.nature,
      set.points,
    ]);
  const sourceOrder = [reg, 'mc', 'md', 'mb', 'ma'].filter((r, i, all) => all.indexOf(r) === i);
  const checkedTeams = new Set();
  for (const source of sourceOrder) {
    for (const team of pastes.get(source).teams) {
      if (
        !/^https:\/\/pokepast\.es\/[a-f0-9]{16}$/.test(team.pasteUrl || '') ||
        checkedTeams.has(team.pasteUrl) ||
        id(team.pasteNotes || '').match(/gen9championsvgc2026regm[abcd]/)?.[0] !==
          'gen9championsvgc2026reg' + source
      )
        continue;
      checkedTeams.add(team.pasteUrl);
      for (const raw of team.sets ?? []) {
        if (!raw.evs || !raw.nature || !raw.moves || !raw.ability) continue;
        const itemId = id(raw.item || '');
        const form = species.get(id(raw.species));
        if (!form) continue;
        const sp = form.isMega
          ? [
              ...(items.get(itemId)?.megaStone ? Object.entries(items.get(itemId).megaStone) : []),
            ].flatMap(([base, mega]) => (id(mega) === form.id ? [species.get(id(base))] : []))[0]
          : form;
        if (!sp) continue;
        const set = {
          species: sp.name,
          ability: abilities.get(id(raw.ability))?.name ?? raw.ability,
          item: raw.item ? (items.get(itemId)?.name ?? raw.item) : null,
          moves: raw.moves.map((move) => moves.get(id(move))?.name ?? move),
          nature: raw.nature,
          points: stats.map((stat) => raw.evs[stat] ?? 0),
        };
        if (set.points.every((p) => p === 0) || !acceptable(set)) continue;
        const key = signature(set);
        const sets = collection.get(sp.id) ?? new Map();
        const existing = sets.get(key);
        if (existing) {
          existing.occurrences++;
        } else {
          sets.set(key, {
            id: source + '-' + team.id + '-' + sp.id,
            label: (team.player || team.pasteAuthor || 'VGCPastes') + ' · ' + team.id,
            kind: 'published',
            set,
            occurrences: 1,
            source: team.pasteUrl,
            source_regulation: 'm-' + source[1],
          });
        }
        collection.set(sp.id, sets);
      }
    }
  }

  const unavailableSpecies = [];
  const catalogSpecies = [];
  const battleForms = [];
  for (const sp of dex.species) {
    if (sp.battleOnly || !dex.learnsets[sp.id]?.length) continue;
    const availableAbilities = Object.values(sp.abilities)
      .filter(canUse)
      .sort((a, b) => (preferredAbilities[id(b)] ?? 1) - (preferredAbilities[id(a)] ?? 1));
    const learnset = dex.learnsets[sp.id].filter((moveId) => playMoves.has(moveId));
    const speciesMoves = new Map(learnset.map((moveId) => [moveId, playMoves.get(moveId)]));
    if (!availableAbilities.length || !learnset.length) {
      unavailableSpecies.push(sp.name);
      continue;
    }
    const published = [...(collection.get(sp.id)?.values() || [])].sort(
      (a, b) =>
        Number(b.source_regulation === 'm-' + reg[1]) -
          Number(a.source_regulation === 'm-' + reg[1]) || b.occurrences - a.occurrences,
    );
    const presets = [];
    function keep(preset) {
      if (
        preset &&
        presets.length < 5 &&
        !presets.some((p) => signature(p.set) === signature(preset.set))
      ) {
        presets.push(preset);
      }
    }
    if (reg === 'mc' && ['incineroar', 'rillaboom', 'garchomp', 'gardevoir'].includes(sp.id)) {
      const old = oldSpecies
        .get(sp.id)
        ?.presets.find((p) => p.kind === 'published' && p.source && acceptable(p.set));
      if (old) keep({ ...old, source_regulation: 'm-c' });
    }
    keep(published[0]);
    for (const [stone, form] of forms.get(sp.id) ?? []) {
      if (!Object.values(form.abilities).every(canUse)) continue;
      battleForms.push({
        id: form.id,
        name: form.name,
        baseSpecies: sp.name,
        requiredItems: [items.get(stone).name],
      });
      if (presets.some((p) => id(p.set.item || '') === stone)) continue;
      const candidate = suggest(
        sp,
        form,
        stone,
        'offense',
        speciesMoves,
        playItems,
        availableAbilities,
      );
      keep(
        published.find((p) => id(p.set.item || '') === stone) ??
          (acceptable(candidate.set) ? candidate : null),
      );
    }
    if (!presets.length && sp.id === 'steelix') throw Error('Missing Steelix set: ' + reg);
    for (const p of published) keep(p);

    const roles = ['offense', 'bulk'];
    if ([...speciesMoves.keys()].some((move) => utility[move] >= 14 && !setup.has(move)))
      roles.push('support');
    if (playItems.has('choicespecs') && playItems.has('choiceband')) roles.push('choice');
    if (playItems.has('assaultvest') && sp.baseStats.hp + sp.baseStats.spd > 168)
      roles.push('vest');
    for (const role of roles) {
      const candidate = suggest(sp, sp, null, role, speciesMoves, playItems, availableAbilities);
      if (acceptable(candidate.set)) keep(candidate);
    }
    if (!presets.length) {
      // Pokémon with restricted movepools may be perfectly legal with fewer than four moves.
      const emergency = suggest(
        sp,
        sp,
        null,
        'offense',
        speciesMoves,
        playItems,
        availableAbilities,
      );
      if (emergency.set.moves.length < 4 && emergency.set.moves.length > 0) keep(emergency);
    }
    if (!presets.length) throw Error('No native preset for ' + reg + ' ' + sp.name);
    catalogSpecies.push({
      id: sp.id,
      name: sp.name,
      types: sp.types,
      baseStats: sp.baseStats,
      baseSpecies: sp.baseSpecies,
      abilities: Object.fromEntries(
        Object.entries(sp.abilities).filter(([, ability]) => canUse(ability)),
      ),
      learnset,
      presets,
      usage: reg === 'mc' ? (oldSpecies.get(sp.id)?.usage ?? null) : null,
    });
  }
  if (reg === 'mc')
    catalogSpecies.sort((a, b) => (a.usage?.rank ?? Infinity) - (b.usage?.rank ?? Infinity));
  const describe = (kind, key) => {
    const texts = require(resolve(checkout, 'dist/data/text', kind + '.js'))[key];
    return dex[kind]
      .filter((entry) => !unavailable[kind].has(entry.id))
      .map((entry) => ({
        id: entry.id,
        name: entry.name,
        description:
          texts[entry.id]?.champions?.shortDesc ||
          texts[entry.id]?.shortDesc ||
          texts[entry.id]?.desc ||
          '',
        ...(kind === 'moves' &&
          Object.fromEntries(
            ['type', 'category', 'target', 'basePower', 'accuracy', 'priority', 'pp', 'noPPBoosts']
              .filter((field) => field in entry)
              .map((field) => [field, entry[field]]),
          )),
      }));
  };
  const exported = {
    version: '2026-12-09.1',
    format,
    species: catalogSpecies,
    battle_forms: battleForms,
    natures: dex.natures,
    moves: describe('moves', 'MovesText'),
    items: describe('items', 'ItemsText'),
    abilities: describe('abilities', 'AbilitiesText'),
    unsupported: {
      species: unavailableSpecies,
      mega_forms: [...forms.values()].flatMap((variants) =>
        [...variants.values()]
          .filter((form) => !Object.values(form.abilities).every(canUse))
          .map((form) => form.name),
      ),
      moves: dex.moves.filter((move) => unavailable.moves.has(move.id)).map((move) => move.name),
      items: dex.items.filter((item) => unavailable.items.has(item.id)).map((item) => item.name),
      abilities: dex.abilities
        .filter((ability) => unavailable.abilities.has(ability.id))
        .map((ability) => ability.name),
    },
    provenance: {
      ...(reg === 'mc' && { usage: legacy.provenance.usage }),
      presets: {
        source: archive,
        teams_by_regulation: Object.fromEntries(
          sourceOrder.map((r) => ['m-' + r[1], pastes.get(r).teams.length]),
        ),
        note: 'Complete sets retain their original points, moves, nature, ability and item. Estimates are labeled.',
      },
      descriptions: 'Pokémon Showdown pinned text, MIT.',
    },
  };
  const fileName = 'data/web-catalog' + (reg === 'mc' ? '' : '-' + reg) + '.json';
  writeFileSync(fileName, JSON.stringify(exported) + '\n');
  const variants = catalogSpecies.flatMap((sp) => sp.presets);
  console.log(
    reg,
    JSON.stringify({
      species: catalogSpecies.length,
      megas: battleForms.length,
      presets: variants.length,
      published: variants.filter((p) => p.kind === 'published').length,
      unavailableSpecies,
      unsupported: Object.fromEntries(
        Object.entries(unavailable).map(([key, values]) => [key, values.size]),
      ),
    }),
  );
}
