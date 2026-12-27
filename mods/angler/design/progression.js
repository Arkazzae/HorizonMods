// Album milestones are cumulative. A caught species counts once in its dimension.
// Capacity limits equipped levels, not the number of parts a player may own.
const stages = [
  { name: 'Pierwszy rzut', gate: 'Start', requires: [0, 0, 0], cap: 0, max: 0, rod: [0, 6] },
  { name: 'Warsztat', gate: '3 gatunki z Overworldu', requires: [3, 0, 0], cap: 2, max: 1, rod: [0, 1] },
  { name: 'Nether', gate: '7 gatunków z Overworldu', requires: [7, 0, 0], cap: 4, max: 2, rod: [1, 0] },
  { name: 'Woda Endu', gate: '3 gatunki z Netheru', requires: [7, 3, 0], cap: 5, max: 3, rod: [2, 1] },
  { name: 'Pustka', gate: '2 gatunki z wody Endu', requires: [7, 3, 2], cap: 6, max: 3, rod: [2, 0] },
];
function albumStage(counts) {
  return stages.findLastIndex((step) => step.requires.every((n, i) => counts[i] >= n));
}
const upgrades = [
  {
    name: 'Żyłka',
    label: 'Czas w czerwieni',
    base: 0.55,
    rate: 0.22,
    unit: ' s',
    cost: [
      { Nić: 3, Miedź: 1 },
      { Nić: 6, Złoto: 1 },
      { Nić: 8, Kwarc: 4, 'Łza ghasta': 1 },
    ],
  },
  {
    name: 'Haczyk',
    label: 'Czas na luzie',
    base: 1,
    rate: 0.22,
    unit: ' s',
    cost: [{ Żelazo: 2 }, { Żelazo: 3, Krzemień: 2 }, { Złoto: 2, Obsydian: 2, Kwarc: 4 }],
  },
  {
    name: 'Kołowrotek',
    label: 'Tempo zwijania',
    base: 100,
    rate: 0.08,
    unit: '%',
    cost: [
      { Miedź: 3, Żelazo: 1 },
      { Miedź: 4, Redstone: 4 },
      { Złoto: 3, Redstone: 6, 'Pręt płomyka': 1 },
    ],
  },
];
const rodPlans = [
  [
    [0, '3 bambusy, 2 nici', 'Branie 10% szybciej, żyłka wytrzymuje o 10% krócej.', { wait: -0.1, line: -0.1 }],
    [1, '2 sztabki miedzi, 1 sztabka żelaza', 'Żyłka +12%, zwijanie −4%.', { line: 0.12, reel: -0.04 }],
    [1, '1 skóra, 1 sztabka żelaza', 'Równe tempo i pełna wytrzymałość w każdej wodzie Overworldu.', {}],
    [
      1,
      '2 sztabki złota, 3 lazuryty',
      'W rzece, na bagnach i w gaju masz o 0,15 s więcej na zacięcie.',
      { strike: 0.15, where: [0, 4, 9] },
    ],
    [
      1,
      '4 odłamki pryzmarynu, 2 sztabki żelaza',
      'W oceanach zwijasz o 10% szybciej.',
      { reel: 0.1, where: [3, 8, 10, 11] },
    ],
    [
      1,
      '2 bloki zbitego lodu, 2 sztabki żelaza',
      'Na zamarzniętej wodzie haczyk trzyma o 20% dłużej.',
      { hook: 0.2, where: [2, 3] },
    ],
    [0, '3 patyki, 2 nici', 'Prosty nawój. Zwijanie o 8% wolniejsze niż z kołowrotkiem MCC.', { reel: -0.08 }],
  ],
  [
    [2, '2 szkarłatne trzony, 1 sztabka złota, 2 bloki bazaltu', 'Hol w lawie. Żyłka +10%.', { line: 0.1 }],
    [
      2,
      '2 spaczone trzony, 1 sztabka złota, 2 bloki bazaltu',
      'Hol w lawie. Branie 10% szybciej, haczyk −8%.',
      { wait: -0.1, hook: -0.08 },
    ],
    [
      3,
      '1 odłamek netherytu, 2 bloki bazaltu, 1 sztabka złota',
      'Hol w lawie. Żyłka +18%, zwijanie −5%.',
      { line: 0.18, reel: -0.05 },
    ],
  ],
  [
    [4, '2 bloki purpuru, 2 perły Endu, 1 pręt Endu', 'Rzut za krawędź wyspy. Haczyk +10%.', { hook: 0.1 }],
    [
      3,
      '2 bloki kamienia Endu, 1 perła Endu, 4 kryształy kwarcu',
      'Łowienie w wodzie na wyspach. Na zacięcie masz o 0,15 s więcej.',
      { strike: 0.15 },
    ],
  ],
];
function planFor(rod) {
  const d = lists.findIndex((groups) => groups[1].includes(rod));
  const [stage, cost, perk, bonus] = rodPlans[d][rod.i];
  const places = waters[d].map((_, i) => i).filter((i) => d !== 2 || i < 2 === (rod.i === 1));
  return { d, stage, cost, perk, bonus, places };
}
function validBuild(stage, rod, levels) {
  const step = stages[stage];
  return (
    !!step &&
    planFor(rod).stage <= stage &&
    levels.length === 3 &&
    levels.every((n) => Number.isInteger(n) && n >= 0 && n <= step.max) &&
    levels.reduce((a, b) => a + b, 0) <= step.cap
  );
}
function buildCost(levels) {
  const total = {};
  upgrades.forEach((part, i) => {
    for (const bill of part.cost.slice(0, levels[i]))
      for (const [k, n] of Object.entries(bill)) total[k] = (total[k] ?? 0) + n;
  });
  return total;
}
// MCC fight constants. Sum modifiers before applying to the base to avoid compounding.
function rodStats(rod, levels, place, baited, lureLevel = 0) {
  const { bonus, places } = planFor(rod);
  if (!places.includes(place)) throw Error('Rod incompatible with habitat');
  const active = !bonus.where || bonus.where.includes(place) ? bonus : {};
  const stats = upgrades.map(
    ({ base, rate }, i) => base * (1 + rate * levels[i] + (active[['line', 'hook', 'reel'][i]] ?? 0)),
  );
  return {
    stats,
    wait: Math.max(1.8, 4.4 * (baited ? 0.55 : 1) * (1 + (active.wait ?? 0)) * (1 - 0.08 * lureLevel)),
    strike: 0.95 + (active.strike ?? 0),
  };
}
// Reserve the existing 20% loot pool. Bait changes only the relative species weights.
function catchTable(d, place, lure = -1, target = '') {
  const pool = fish[d].filter((f) => f.locations.includes(place));
  const weight = (f) => [48, 24, 8, 1][f.r] * (f.b === lure ? 2 : 1) * (f.id === target ? 1.5 : 1);
  const total = pool.reduce((a, f) => a + weight(f), 0);
  const loot = lists[d][4].reduce((a, item) => a + item.chance, 0);
  return [...pool.map((f) => [f.name, ((100 - loot) * weight(f)) / total]), ['Łupy', loot]];
}

function treasureTable(d, level) {
  // Replace some common materials with treasure, never consume the fish share.
  const shifts = [-0.5, 0, 0, 0.4, 0.1];
  return lists[d][4].map((o, i) => [o.name, o.chance + level * shifts[i]]);
}
