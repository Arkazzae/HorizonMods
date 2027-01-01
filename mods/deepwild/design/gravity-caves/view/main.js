// The page. `#{"view":"hall","way":"up","t":8}` stops it for a picture; `act` presses a button first, `signal` sets the dial.
const WAYS_TEXT = { auto: 'Przypływ', down: 'Lekka', still: 'Zero G', up: 'Odwrócona' };
const VIEWS = {
  hall: { name: 'Sala', eye: [57, 21.5, 52], at: [57, 23.4, 28], fov: 70, way: 'auto', text: 'Wielka sala tuż nad bedrockiem. Kurz pokazuje, w którą stronę się spada: rdzawy opada, srebrny stoi, niebieski leci w górę. Kolce obcej skały z podłogi, sufitu i ścian wskazują środek sali, a Przypływ co chwilę odwraca grawitację.' },
  walk: { name: 'Przejdź się', eye: [0, 0, 0], at: [0, 0, 1], fov: 74, way: 'down', text: 'Chodzisz klawiszami WASD, skaczesz spacją, a patrzysz, przeciągając myszą. W zero G odpychasz się od skały i lecisz, a przy odwróconej grawitacji spadasz na sufit i chodzisz po nim.' },
  cut: { name: 'Przekrój', eye: [56, 35, 170], at: [56, 33, 28], fov: 27, way: 'auto', text: 'Zwykła jaskinia wyżej, szczelina i sala, której dno to już bedrock. Wejście zdradzają kamyki lecące szczeliną do góry. Z prawej kopalnia, która dokopała się za głęboko.' },
  ring: { name: 'Pęknięty Pierścień', eye: [46, 29.5, 50], at: [58, 26, 27], fov: 62, way: 'still', text: 'Dwa kręgi z obcej skały, rozerwane na kawałki, które nadal wiszą obok swoich miejsc. Pył w zagłębieniach leży zawsze po tej stronie, w którą się spada.' },
  spider: { name: 'Pająk', eye: [15, 9, 33], at: [11.6, 7.7, 5], fov: 31, way: 'down', text: 'Strażnik Pierścienia. Kliknij podłogę, ścianę albo sufit, a tam pójdzie. To nie nagrana animacja: każda noga sama szuka oparcia, a segmenty się nie stykają, bo trzyma je grawitacja.', acts: { 'Rozzłość': 'angry', 'Rozbij': 'break' } },
  shard: { name: 'Okruch', eye: [7.4, 4.9, 17.5], at: [7.2, 3.9, 4], fov: 30, way: 'down', text: 'Kawałek obcej skały, który się obudził. Dwie skorupy wiszą wokół ciemnego środka, z którego patrzą oczy. Wyciąga Lotyt ze ściany bez kilofa, a oswojony nosi Twoje rzeczy na orbicie razem ze swoimi kamykami.', acts: { 'Daj mu rzeczy': 1.4, 'Niech wyciągnie rudę': 7.6 } },
  tardi: { name: 'Niesporczak', eye: [8.2, 7.4, 22], at: [8.4, 6, 4], fov: 34, way: 'still', text: 'Wiosłuje w powietrzu ośmioma nóżkami, więc zmiana grawitacji mu nie przeszkadza. Na smyczy Cię holuje. Uderzony zwija się w beczułkę i na chwilę nic mu nie robi.', acts: { 'Uderz': 'hit' } },
  ore: { name: 'Ruda Lotytu', eye: [7.3, 5.6, 17.5], at: [7.2, 4.3, 3], fov: 33, text: 'Wykopany Lotyt leci do góry. Bez daszku odlatuje pod sufit sali, a z daszkiem czeka tuż nad głową. To diament nad lawą, tylko do góry nogami.', acts: { 'Kop bez daszku': 0.2, 'Kop z daszkiem': 5.4 } },
  lift: { name: 'Winda', eye: [7.6, 7.6, 25], at: [7.4, 6, 3], fov: 33, text: 'Blok z Lotytu unosi graczy, moby i przedmioty słupem powietrza nad sobą. Grudki w rozpadlinie zbierają się po stronie, w którą niesie. Sygnał redstone odwraca kierunek i wtedy łagodnie opuszcza.', acts: { 'Dźwignia': 'lever' } },
  potion: { name: 'Mikstura', eye: [7.3, 5.6, 19], at: [7.3, 4.4, 4], fov: 34, text: 'Mikstura nieważkości. Wypita pozwala dryfować, miotana odrywa mobka od ziemi, a na strzałach działa tak samo z daleka. Gdy się kończy, trzeba mieć na czym wylądować.', acts: { 'Rzuć': 'throw', 'Wypij': 'drink' } },
  heart: { name: 'Serce w bazie', eye: [7.5, 5.4, 19.5], at: [7.5, 4.5, 4], fov: 34, dial: true, text: 'Główny skarb. Postawione w bazie zmienia grawitację wokół siebie, a siła sygnału redstone ją ustawia: od zwykłej, przez coraz lżejszą i zero, do odwróconej.' },
  mine: { name: 'Dryfująca kopalnia', eye: [85, 28.5, 24.5], at: [95, 24.6, 28.5], fov: 66, way: 'still', text: 'Mała struktura. Ktoś dokopał się za głęboko i koniec kopalni się rozsypał. Tory, deski i skrzynia wiszą tam, gdzie zastała je nieważkość. Drewno powoli się przemienia: w głębi szybu to jeszcze dąb, a najdalsze kawałki są już prawie skałą.' },
  blocks: { name: 'Bloki', eye: [8.9, 8.2, 20.5], at: [8.6, 5.7, 3], fov: 33, way: 'auto', text: 'Skała to Nocyt, z pyłem i w przejściu do łupku. Niżej Umbryt, obca skała, a dalej winda i Serce. Na dole drewno: w tej jaskini przemienia się jak miedź, od dębu aż do desek z samego Nocytu.' },
};
(async () => {
  const canvas = document.getElementById('c');
  const stage = new Stage(canvas);
  const asked = decodeURIComponent(location.hash.slice(1));
  const fixed = asked.startsWith('{') ? JSON.parse(asked) : null;
  await new Promise((done) => setTimeout(done, 30));
  const [atlas, ...animals] = await Promise.all([paint(stage), ...DATA.mobs.map((m) => new Mob(stage, m).load())]);
  const MOB = Object.fromEntries(animals.map((a) => [a.model.id, a]));
  const { ring_keeper, shardling, tardigrade, ring_heart, explorer, zombie, chest, minecart } = MOB;
  // The engine keeps the horizon level. Here the viewer can turn over.
  let roll = 0;
  const level = M.look;
  M.look = (eye, at) => M.mul(M.bone([0, 0, 0], [0, 0, roll], [1, 1, 1]), level(eye, at));

  /* ---- the places ---- */
  const big = ['hall', 'walk', 'cut', 'ring', 'mine'];
  const room = (w) => {
    w.fill([0, 0, 0], [14, 1, 8], KIND.TURNED);
    w.fill([0, 2, 0], [14, 8, 0], KIND.BRICKS);
    w.fill([0, 2, 0], [0, 8, 6], KIND.BRICKS);
    w.fill([14, 2, 0], [14, 8, 6], KIND.BRICKS);
    w.fill([0, 8, 0], [14, 9, 6], KIND.TILES);
    for (const x of [0, 14]) w.fill([x, 2, 7], [x, 9, 7], KIND.TURNING_LOG);
    w.set(7, 2, 3, KIND.POLISHED);
    for (const x of [3, 11]) { w.things.push(['lantern_hanging', x, 7, 1, 0]); w.seeds.warm.push([x, 7, 1, 15]); }
  };
  const WORLDS = {
    caves: () => new Caves(),
    spider: arena,
    shard: () => new Stand({ W: 15, H: 10, L: 9, roof: 8, wall: 2, set: (w) => { w.rock([12, 2, 2], [13, 2, 2], [13, 3, 2], [13, 2, 3]); w.set(11, 2, 3, KIND.ORE); w.tufts.push([1, 2, 4, 0], [13, 2, 6, 0], [5, 2, 2, 0], [9, 7, 4, 1], [3, 7, 3, 1]); } }),
    shard_dug: () => new Stand({ W: 15, H: 10, L: 9, roof: 8, wall: 2, set: (w) => { w.rock([12, 2, 2], [13, 2, 2], [13, 3, 2], [13, 2, 3]); w.tufts.push([1, 2, 4, 0], [13, 2, 6, 0], [5, 2, 2, 0], [9, 7, 4, 1], [3, 7, 3, 1]); } }),
    tardi: () => new Stand({ W: 18, H: 13, L: 9, set: (w) => { w.fill([0, 0, 0], [17, 12, 8], AIR); for (const [cx, cy, cz, r] of [[2, 3, 2, 2.6], [15.5, 9, 2, 2.4], [9, 1, 3, 2.2], [5, 11.4, 1, 1.8]]) for (let x = 0; x < 18; x++) for (let y = 0; y < 13; y++) for (let z = 0; z < 9; z++) if (Math.hypot((x - cx) / r, (y - cy) / (r * 0.55), (z - cz) / r) + (noise(x / 2, y / 2, z / 2, 51) - 0.5) * 0.5 < 1) w.rock([x, y, z]); w.set(15, 8, 3, KIND.ORE); w.set(3, 3, 4, KIND.ORE); w.tufts.push([9, 3, 3, 0], [2, 5, 2, 0], [3, 5, 3, 0], [15, 7, 2, 1]); } }),
    ...Object.fromEntries([0, 1, 2].map((n) => ['ore_' + n, () => new Stand({ W: 15, H: 12, L: 8, set: (w) => {
      w.rock([3, 2, 1], [5, 2, 1], [5, 3, 1], [10, 2, 1], [9, 2, 1], [11, 3, 1]);
      if (n < 1) w.set(4, 2, 2, KIND.ORE);
      if (n < 2) w.set(10, 2, 2, KIND.ORE);
      w.fill([9, 5, 1], [11, 5, 3], KIND.TURNING);
      w.set(13, 4, 0, KIND.SLATE_ORE);
      w.tufts.push([1, 2, 3, 0], [7, 2, 2, 0], [13, 2, 4, 0]);
    } })])),
    ...Object.fromEntries([0, 15].map((n) => ['lift_' + n, () => new Stand({ W: 15, H: 14, L: 8, set: (w) => {
      w.set(5, 1, 3, KIND.LIFT);
      w.fill([5, 1, 4], [5, 1, 7], AIR);
      for (let x = 8; x < 15; x++) for (let z = 0; z < 5; z++) { w.rock([x, 8, z]); if (noise(x / 2, 3, z / 2, 52) > 0.4) w.rock([x, 7, z]); }
      w.things.push([n ? 'lever_on' : 'lever', 3, 2, 3, 0], ['dust_' + n, 4, 2, 3, 90]);
      w.tufts.push([1, 2, 2, 0], [10, 2, 2, 0], [12, 9, 1, 0], [11, 6, 3, 1]);
    } })])),
    potion: () => new Stand({ W: 15, H: 11, L: 9, roof: 9, set: (w) => w.tufts.push([1, 2, 2, 0], [7, 2, 2, 0], [13, 2, 3, 0], [6, 8, 3, 1]) }),
    ...Object.fromEntries(Array.from({ length: 16 }, (_, n) => ['heart_' + n, () => new Stand({ W: 15, H: 10, L: 9, rough: false, set: (w) => { room(w); w.seeds.core.push([7, 3, 3, 12]); w.things.push(['lever' + (n ? '_on' : ''), 2, 2, 3, 0]); for (let x = 3; x < 7; x++) w.things.push(['dust_' + n, x, 2, 3, 90]); } })])),
    blocks: () => new Stand({ W: 18, H: 11, L: 7, set: (w) => {
      w.fill([0, 0, 0], [17, 10, 6], AIR);
      ['ROCK', 'FOLDS', 'DUST', 'EDGE', 'ORE', 'SLATE_ORE', 'LOFT'].forEach((k, i) => w.set(2 + i * 2, 8, 2, KIND[k]));
      ['UMBRITE', 'HOLLOW', 'RIFT', 'FRESH', 'LIFT'].forEach((k, i) => w.set(2 + i * 2, 5, 2, KIND[k]));
      ['PLANKS', 'FADING', 'TURNING', 'TURNED', 'FADING_LOG', 'TURNING_LOG', 'TURNED_LOG'].forEach((k, i) => w.set(2 + i * 2, 2, 2, KIND[k]));
    } }),
  };
  const worlds = {};
  const worldOf = (key) => (worlds[key] ??= WORLDS[key]());
  const made = {};
  const mesh = (key, cut) => (made[key + (cut ?? '')] ??= Object.fromEntries(Object.entries(build(worldOf(key), cut ? { cut } : {})).map(([k, v]) => [k, stage.mesh(v)])));
  let world = null;

  /* ---- light and air ---- */
  const fx = particles(stage, atlas);
  const { air, glow, speck } = fx;
  const pull = { way: fixed?.way ?? VIEWS[fixed?.view]?.way ?? 'auto', now: 'down', g: 1, fallen: 0 };
  let light = { sky: [0.5, 0.5, 0.56], lamp: [0.5, 0.64, 0.86], core: [1, 1, 1] };
  const lit = (p, more = 0) => {
    const [lamp, core, warm] = world.shine([p.map(Math.floor)]);
    return [0, 1, 2].map((i) => Math.min(1.25, more + light.sky[i] * 0.86 + light.lamp[i] * lamp + light.core[i] * core * 0.8 + FIRE[i] * warm));
  };
  let clock = 0;
  const item = (name, [x, y, z], size = 4.4) => speck([x * 16, y * 16, z * 16], size, [...lit([x, y, z], 0.14).map((v) => Math.min(1.05, v)), 1], name);
  /** A loose mob: standing, or rowing with its arms while nothing holds it. */
  const figure = (mob, q, yaw, clip, t = clock, tilt = 0) => mob.draw(mob.pose(clip, t, q.place(yaw, tilt)), 0, lit([q.x, q.y + 0.6, q.z]));
  const cord = (a, b, sag) => {
    const n = 12;
    const at = (f) => { const p = mix(a, b, f); p[1] -= sag * Math.sin(Math.PI * f); return p.map((v) => v * 16); };
    for (let i = 0; i < n; i++) { const [p, q] = [at(i / n), at((i + 1) / n)]; air.quad([add(p, [0, 0.45, 0]), add(q, [0, 0.45, 0]), add(q, [0, -0.45, 0]), add(p, [0, -0.45, 0])], uvOf('blank'), [...(i % 2 ? [0.5, 0.38, 0.24] : [0.38, 0.28, 0.18]), 1]); }
  };
  /** The heart: nothing, in a cage. The air around it is darker, and dust circles into it. */
  const heart = ([x, y, z], time, g, halo = 0.13) => {
    const size = 1;
    const way = wayOf(g);
    const at = [(x + 0.5) * 16, y * 16 + 8 * (1 - size), (z + 0.5) * 16];
    ring_heart.draw(ring_heart.pose(way, time, place(at, 0, size)), { down: 1, still: 0, up: 2 }[way], lit([x, y, z], 0.25));
    const c = [at[0], (y + 0.5) * 16, at[2]];
    const tone = toneOf(g);
    for (let i = 0; i < 46; i++) {
      const f = (rnd(i, 1, 71) + time * (0.06 + rnd(i, 2, 71) * 0.05)) % 1;
      const r = (1 - f) * 34 + 7;
      const a = rnd(i, 3, 71) * 6.28 + time * 0.5 + f * 5;
      const b = (rnd(i, 4, 71) - 0.5) * 1.3;
      speck([c[0] + Math.cos(a) * r * Math.cos(b), c[1] + Math.sin(b) * r * 0.8 - g * f * 3, c[2] + Math.sin(a) * r * Math.cos(b)], 0.36, [...tone, Math.sin(Math.PI * f) * 0.85]);
    }
    speck(c, 26, [...tone, halo], 'puff', glow);
  };
  const pebble = (q) => fx.cube([q.x * 16, (q.y + q.high / 2) * 16, q.z * 16], q.high * 8, [q.turn * 50 * (q.seed - 0.3), q.turn * 70 + q.seed * 360, q.turn * 30], q.seed > 0.86 ? 'noctite_dust' : q.seed > 0.5 ? 'noctite_folds' : 'noctite', world.shine([[q.x, q.y + q.high / 2, q.z].map(Math.floor)]));

  /* ---- what happens in each place ---- */
  const GIFTS = ['item_diamond', 'item_raw_iron', 'item_bread', 'item_gold_ingot'];
  /** The spider on the nearest place of the Ring where it can stand. */
  const perch = (a, b, c) => {
    const w = worldOf('caves');
    let best = [99, [58, 39, 28]];
    for (let x = a - 7; x < a + 8; x++) for (let y = b - 5; y < b + 6; y++) for (let z = c - 4; z < c + 5; z++) {
      const d = Math.hypot(x - a, y - b, z - c);
      if (d < best[0] && w.open(x, y, z) && w.open(x, y + 1, z) && !w.open(x, y - 1, z)) best = [d, [x, y, z]];
    }
    return new Keeper(w, ring_keeper, best[1]);
  };
  const inHall = () => {
    const w = worldOf('caves');
    const s = { pebbles: [], items: [], swim: 0 };
    for (let i = 0; i < 900 && s.pebbles.length < 110; i++) {
      const p = [26 + rnd(i, 1, 61) * 76, 8 + rnd(i, 2, 61) * 30, 6 + rnd(i, 3, 61) * 42];
      if (w.open(...p.map(Math.floor)) && w.roof(...p) - w.floor(...p) > 3 && w.floor(...p) > 1) s.pebbles.push(new Loose(w, p, 0.12 + rnd(i, 4, 61) ** 2 * 0.36));
    }
    s.explorer = new Loose(w, [51.5, 21, 42.5], 1.9);
    s.shard = new Loose(w, [49.3, 21, 41.5], 0.7);
    s.items = [[50.4, 21, 43.5], [60.5, 9, 41.5], [64.5, 9, 36.5]].map((p, i) => Object.assign(new Loose(w, p, 0.45), { name: GIFTS[i] }));
    s.keeper = perch(58, 40, 28);
    return s;
  };
  const swimmers = [[50, 26, 38, 6, 0], [68, 19, 39, 5, 2], [61, 33, 41, 7, 4]];
  const MAKE = {
    hall: inHall,
    walk: () => { const s = inHall(); const w = worldOf('caves');
      // It starts where there is most room, both up and towards the Ring.
      let [best, x, z] = [0, 58.5, 46.5];
      for (let a = 44; a < 74; a++) for (let c = 38; c < 52; c++) { const f = w.floor(a + 0.5, 14, c + 0.5); if (!w.open(a, 14, c) || f < 3) continue; const from = [a + 0.5, f + 1.6, c + 0.5]; const way = unit(add([58.5, 24, 28], from, -1)); const far = w.ray(from, way, 24)?.far ?? 24; const level = w.ray(from, unit([way[0], 0, way[2]]), 12)?.far ?? 12; const high = Math.min(28, w.roof(a + 0.5, 14, c + 0.5) - f); const score = far + level * 2 + high * 1.5; if (score > best) [best, x, z] = [score, a + 0.5, c + 0.5]; }
      s.walker = new Walker(w, [x, w.floor(x, 14, z) + 0.01, z], Math.atan2(58.5 - x, 28 - z));
      s.walker.pitch = 0.3; s.walker.home = [...s.walker.p]; return s; },
    cut: inHall,
    ring: () => { const s = inHall(); s.keeper = perch(46, 31, 28); return s; },
    mine: () => ({ ...inHall(), loot: [[88, 26, 31], [91, 26, 33], [96, 27, 27], [93, 27, 26]].map((p, i) => Object.assign(new Loose(worldOf('caves'), p, 0.4), { name: ['item_raw_iron', 'item_apple', 'item_gold_ingot', 'item_iron_pickaxe'][i], y: p[1] })), cart: Object.assign(new Loose(worldOf('caves'), [88.5, 25, 34.2], 0.7), { y: 25.2 }) }),
    spider: () => ({ keeper: new Keeper(worldOf('spider'), ring_keeper, [7, 2, 5]), explorer: new Loose(worldOf('spider'), [18.5, 3, 11.5], 1.9), idle: 0.4, n: 0, pebbles: Array.from({ length: 16 }, (_, i) => new Loose(worldOf('spider'), [2 + rnd(i, 1, 62) * 20, 3, 4 + rnd(i, 2, 62) * 9], 0.14 + rnd(i, 3, 62) * 0.22)) }),
    shard: () => ({ t: 0, shard: new Loose(worldOf('shard'), [8.2, 3, 4.6], 0.7), explorer: new Loose(worldOf('shard'), [3.4, 3, 5], 1.9), held: [] }),
    tardi: () => ({ t: 0, hit: 9 }),
    ore: () => ({ t: 0, up: 0 }),
    lift: () => ({ t: 0, on: false }),
    potion: () => ({ t: 0, act: 'throw', zombie: new Loose(worldOf('potion'), [10.6, 3, 4.5], 1.95), explorer: new Loose(worldOf('potion'), [3.6, 3, 5], 1.9) }),
    heart: () => { const w = worldOf('heart_0'); const put = (x, z, high, more) => Object.assign(new Loose(w, [x, 3, z], high), more); return { explorer: put(4.3, 5.4, 1.9), shard: put(10.8, 5, 0.7), items: GIFTS.map((name, i) => put([2.4, 8.7, 12.3, 6][i], [5.8, 5.9, 3.2, 6.4][i], 0.45, { name })) }; },
    blocks: () => ({}),
  };
  let signal = fixed?.signal ?? 8;
  const pullOf = (n) => (n < 9 ? 1 - n / 8 : -(n - 8) / 7);
  const loose = (s, dt, g, strong) => { for (const list of [s.pebbles, s.items, s.loot]) for (const q of list ?? []) q.step(dt, g, strong); for (const q of [s.explorer, s.shard, s.cart]) q?.step(dt, g, strong); };
  const wander = (s, dt, g, every = 1.4) => {
    const { keeper: k } = s;
    k.update(dt, { pace: 2.1, g });
    if (k.path.length && k.along < k.path.length - 1) { s.rest = 0; return; }
    s.rest = (s.rest ?? every) + dt;
    if (s.rest > every) { s.rest = 0; s.n = (s.n ?? 0) + 1; k.walk(null, rnd(s.n, 5, 63)); }
  };
  const STEP = {
    hall(s, dt, g) { loose(s, dt, g); wander(s, dt, g); },
    walk(s, dt, g) { STEP.hall(s, dt, g); s.walker.update(dt, g); },
    spider(s, dt, g) {
      const { keeper: k, explorer: e } = s;
      loose(s, dt, g);
      const feet = [e.x, e.y + 0.9, e.z];
      if (k.angry && !k.loose) {
        // It comes to where he stands, and stops two blocks before him.
        const near = Math.hypot(...add(k.pos, feet, -1));
        s.hunt = (s.hunt ?? 0) - dt;
        if (near > 3.4 && s.hunt <= 0) { s.hunt = 0.6; const side = e.flip > 0.5 ? 0 : 1; for (const [dx, dz] of [[-2, 0], [-2, -1], [-1, -2], [0, -2], [-3, 0], [2, 0]]) { const q = [Math.floor(e.x) + dx, side ? k.world.floor(e.x + dx, e.y + 0.5, e.z + dz) : k.world.roof(e.x + dx, e.y + 0.5, e.z + dz) - 1, Math.floor(e.z) + dz, side]; if (k.fits(q) && k.walk(q)) break; } }
        if (near < 3.2) { k.along = Math.max(k.along, k.path.length - 1); s.bite = (s.bite ?? 0.8) - dt; if (s.bite < 0) { s.bite = 1.3; k.strike = 0.35; } }
      } else if (!k.loose) { const done = !k.path.length || k.along >= k.path.length - 1; s.idle = done ? s.idle - dt : 1.6; if (s.idle < 0) { s.idle = 1.6; s.n++; k.walk(null, rnd(s.n, 9, 64)); } }
      k.update(dt, { pace: k.angry ? 4.6 : 2.3, g, look: feet });
      if (k.loose && k.loose.back === undefined && k.loose.t > 7) k.mend();
    },
    shard(s, dt, g) { s.t += dt; if (s.t > 16) s.t = 0; loose(s, dt, g); },
    tardi(s, dt) { s.t += dt; s.hit += dt; },
    ore(s, dt) { s.t += dt; if (s.t > 12.5) s.t = 0; },
    lift(s, dt) { s.t += dt; },
    potion(s, dt) {
      s.t += dt;
      if (s.t > 13) s.t = 0;
      const floats = s.t > 2.3 && s.t < 8.6;
      const who = s.act === 'drink' ? s.explorer : s.zombie;
      for (const q of [s.zombie, s.explorer]) {
        q.step(dt, q === who && floats ? (s.t < 3.2 ? -0.5 : 0) : 2.2, 6);
        if (q === who && floats) q.flip = 0;
      }
    },
    heart(s, dt) { const g = pullOf(signal); loose(s, dt, g, 5.5 + 5 * Math.abs(g)); },
  };
  Object.assign(STEP, { cut: STEP.hall, ring: STEP.hall, mine: STEP.hall });

  const moods = (q, g) => (q.rest ? 'idle' : 'float');
  const DRAW = {
    hall(s, time, g) {
      s.pebbles.forEach(pebble);
      s.items.forEach((q) => item(q.name, [q.x, q.y + 0.3, q.z]));
      figure(explorer, s.explorer, 140, moods(s.explorer), time, s.explorer.rest ? 0 : 10 * Math.sin(time * 0.7));
      figure(shardling, s.shard, 120, s.shard.rest ? 'idle' : 'float', time);
      s.keeper.draw(lit(s.keeper.pos, 0.1));
      heart(RING, time, g);
      swimmers.forEach(([x, y, z, r, late], i) => {
        const a = time * 0.16 + late;
        const p = [x + Math.cos(a) * r, y + Math.sin(a * 1.7) * 1.4, z + Math.sin(a) * r * 0.5];
        const yaw = Math.atan2(-Math.sin(a) * r, Math.cos(a) * r * 0.5) / RAD;
        tardigrade.draw(tardigrade.pose('swim', time + i, M.mul(M.bone(p.map((v) => v * 16), [0, yaw, 14 * Math.sin(a * 2)], [1, 1, 1]), M.bone([0, -7, 0], [0, 0, 0], [1, 1, 1]))), 0, lit(p, 0.06));
      });
    },
    walk(s, time, g) { const { explorer: e } = s; s.explorer = Object.assign(Object.create(Loose.prototype), e, { x: 62.5 }); DRAW.hall(s, time, g); s.explorer = e; },
    cut(s, time, g) {
      const all = s.pebbles;
      s.pebbles = all.filter((q) => q.z < CUT - 0.5);
      s.pebbles.forEach(pebble);
      s.pebbles = all;
      s.keeper.draw(lit(s.keeper.pos, 0.2));
      heart(RING, time, g);
      // Pebbles on their way up the crack, whatever the hour.
      const way = [[41, 31, 28], [39, 36, 28], [34, 41, 27.5], [30, 46, 28], [26, 50, 27.5], [24, 55, 27]];
      for (let i = 0; i < 22; i++) {
        const f = ((time * 0.045 + i / 22) % 1) * (way.length - 1);
        const p = add(mix(way[Math.floor(f)], way[Math.min(way.length - 1, Math.floor(f) + 1)], f % 1), [(rnd(i, 1, 66) - 0.5) * 1.6, 0, (rnd(i, 2, 66) - 0.5) * 1.4]);
        const size = (0.13 + rnd(i, 3, 66) * 0.16) * Math.min(1, f * 3, (way.length - 1 - f) * 2);
        fx.cube(p.map((v) => v * 16), size * 16, [time * 40 * rnd(i, 4), i * 50, 0], 'noctite_dust', [0.5, 0.3, 0]);
      }
    },
    mine(s, time, g) {
      DRAW.hall(s, time, g);
      const w = worldOf('caves');
      const [x, y, z] = w.chest;
      chest.draw(chest.pose('still', 0, place([x * 16, y * 16, z * 16], 150)), 0, lit([x, y, z], 0.08));
      s.loot.forEach((q) => item(q.name, [q.x, q.y + 0.2, q.z], 5));
      const c = s.cart;
      minecart.draw(minecart.pose('still', 0, M.bone([c.x * 16, (c.y + 0.35) * 16, c.z * 16], [c.turn * 9 - 12, 40 + c.turn * 7, 18 + c.turn * 5], [1, 1, 1])), 0, lit([c.x, c.y, c.z], 0.08));
    },
    spider(s, time) {
      s.pebbles.forEach(pebble);
      const { keeper: k, explorer: e } = s;
      const yaw = Math.atan2(k.pos[0] - e.x, k.pos[2] - e.z) / RAD;
      figure(explorer, e, e.flip > 0.5 ? 180 - yaw : yaw, moods(e), time);
      k.draw(lit(k.pos, 0.12));
      if (s.mark) { s.mark.t += 0.02; const f = s.mark.t; if (f < 1) for (let i = 0; i < 14; i++) { const a = i * 0.449; const [u, v] = Math.abs(s.mark.n[1]) > 0.5 ? [[1, 0, 0], [0, 0, 1]] : Math.abs(s.mark.n[0]) > 0.5 ? [[0, 1, 0], [0, 0, 1]] : [[1, 0, 0], [0, 1, 0]]; speck(add(add(add(s.mark.at, s.mark.n, 0.06), u, Math.cos(a) * (0.25 + f * 0.4)), v, Math.sin(a) * (0.25 + f * 0.4)).map((c) => c * 16), 0.7, [...STILL, 1 - f]); } }
    },
    shard(s, time, g) {
      const { t, shard: m, explorer: e } = s;
      const digs = t > 8.4 && t < 11;
      const far = between(t, 7.6, 8.4) - between(t, 13, 14);
      m.x = 8.2 + far * 1.9;
      m.z = 4.6 - far * 0.9;
      const moving = (t > 7.6 && t < 8.4) || (t > 13 && t < 14);
      const yaw = t > 7.6 && t < 13.2 ? 130 : -72;
      figure(shardling, m, m.flip > 0.5 ? -yaw : yaw, !m.rest ? 'float' : digs ? 'dig' : moving ? 'walk' : 'idle', time);
      const gives = [1.5, 2.2, 2.9, 3.6];
      const throwing = gives.find((b) => t > b - 0.15 && t < b + 0.45);
      figure(explorer, e, e.flip > 0.5 ? -84 : 84, throwing && e.rest ? 'throw' : moods(e), throwing && e.rest ? t - throwing + 0.15 : time);
      const middle = [m.x, m.y + 0.5, m.z];
      const hand = [e.x + 0.6, e.y + (e.flip > 0.5 ? 0.5 : 1.4), e.z];
      [...GIFTS, 'item_loftite'].forEach((name, i) => {
        const from = i < 4 ? gives[i] : 11;
        if (t < from) return;
        const f = Math.min(1, (t - from) / 0.9);
        const a = time * 1.15 + (i / 5) * 6.283;
        const orbit = [middle[0] + Math.cos(a) * 1.6, middle[1] + 0.45 + Math.sin(a * 2 + i) * 0.14, middle[2] + Math.sin(a) * 1.4];
        const start = i < 4 ? hand : [11.5, 2.5, 3.5];
        item(name, add(mix(start, orbit, ease(f)), [0, Math.sin(Math.PI * f) * 0.8, 0]), 4);
      });
      if (digs) { crack([11, 2, 3], (t - 8.4) / 2.6); for (let i = 0; i < 10; i++) { const k = (time * 2.2 + i / 10) % 1; fx.cube([(11 - k * 0.7 + rnd(i, 1)) * 16, (2.5 + k * 0.9 - g * k * k * 1.2) * 16, (4.1 + rnd(i, 2) * 0.6) * 16], 0.9 * (1 - k * 0.5), [k * 300, i * 40, 0], 'noctite', [0.2, 0.2, 0]); } }
    },
    tardi(s, time, g) {
      const lap = (u) => [8.6 + Math.cos(u) * 4.6, 6.6 + Math.sin(u * 2) * 1.3, 4.6 + Math.sin(u) * 1.9];
      const body = (p, yaw, clip, t, size = 1, tilt = 0) => tardigrade.draw(tardigrade.pose(clip, t, M.mul(M.bone(p.map((v) => v * 16), [tilt, yaw, 0], [size, size, size]), M.bone([0, -7, 0], [0, 0, 0], [1, 1, 1]))), 0, lit(p, 0.1));
      const u = s.t * 0.34 + 3.7;
      const [a, b] = [lap(u), lap(u + 0.05)];
      const yaw = Math.atan2(b[0] - a[0], b[2] - a[2]) / RAD;
      body(a, yaw, 'swim', time, 1.15);
      const back = lap(u - 0.62);
      const q = lap(u - 0.57);
      const turn = Math.atan2(q[0] - back[0], q[2] - back[2]) / RAD;
      explorer.draw(explorer.pose('tow', time, M.mul(M.bone(back.map((v) => v * 16), [36, turn, 0], [1, 1, 1]), M.bone([0, -16, 0], [0, 0, 0], [1, 1, 1]))), 0, lit(back, 0.1));
      const hands = [0, 1, 2].map((i) => (explorer.point('arm_r', [-6, 12, 0])[i] + explorer.point('arm_l', [6, 12, 0])[i]) / 32);
      cord(hands, tardigrade.last ? add(a, [0, -0.1, 0]) : a, 0.12 + g * 0.16);
      // Whoever is hit rolls up, spins away and comes back.
      const h = s.hit;
      const off = h < 6 ? Math.sin(Math.PI * Math.min(1, h / 6)) : 0;
      const p = [12.9 + off * 1.6, 4.1 + Math.sin(time * 0.6) * 0.25 + off * 0.9, 5.6];
      body(p, h < 4.4 ? -40 + h * 150 : -40, h < 4 ? 'curl' : h < 5.2 ? 'uncurl' : 'idle', h < 4 ? h : h < 5.2 ? h - 4 : time, 1.15, h < 4 ? h * 110 * (1 - h / 5) : 0);
      body([3.4 + Math.sin(time * 0.3) * 0.5, 8.6 + Math.sin(time * 0.5) * 0.3, 5], 70 + 20 * Math.sin(time * 0.3), 'swim', time + 1, 0.62);
      body([4.9 + Math.sin(time * 0.3 + 1) * 0.5, 8.1 + Math.sin(time * 0.5 + 1) * 0.3, 5.5], 60 + 20 * Math.sin(time * 0.3), 'swim', time + 1.9, 0.5);
    },
    ore(s, time) {
      const { t } = s;
      const [first, second] = [t > 0.2 && t < 2.6, t > 5.4 && t < 7.8];
      const x = 4.5 + 6 * between(t, 4.2, 5.4) - 6 * between(t, 11.2, 12.4);
      const walks = (t > 4.2 && t < 5.4) || t > 11.2;
      const e = { ...new Loose(worldOf('ore_0'), [x, 3, 4.6], 1.9), place: Loose.prototype.place, y: 2, x, flip: 0 };
      const looks = t > 2.6 && t < 4.2;
      figure(explorer, e, walks ? (t > 11 ? -90 : 90) : 180, walks ? 'walk' : first || second ? 'dig' : 'idle', time);
      held(explorer);
      if (first) crack([4, 2, 2], (t - 0.2) / 2.4);
      if (second) crack([10, 2, 2], (t - 5.4) / 2.4);
      const rise = (from) => { const a = t - from; return a < 0 ? -1 : 0.9 * a * a + 0.3 * a; };
      const [a, b] = [rise(2.6), rise(7.8)];
      if (a >= 0 && t < 11.2) for (let i = 0; i < 2; i++) item('item_loftite', [4.35 + i * 0.35 + Math.sin(time + i) * 0.1, 2.4 + a + i * 0.25, 2.8 + i * 0.2], 4.2);
      if (b >= 0 && t < 10.6) for (let i = 0; i < 2; i++) { const f = between(t, 9.7, 10.5); item('item_loftite', mix([10.3 + i * 0.45, Math.min(4.7, 2.4 + b), 2.9 + i * 0.25], [10.5, 3.3, 4.4], f), 4.2 * (1 - f * 0.6)); }
      if (looks) for (let i = 0; i < 5; i++) speck([(4.5 + (rnd(i, 1) - 0.5) * 0.6) * 16, (2.5 + ((time * 1.2 + i / 5) % 1) * 3) * 16, 2.9 * 16], 0.4, [...LIFT, 0.7]);
    },
    lift(s, time) {
      const top = 8.9;
      const way = s.on ? -1 : 1;
      for (let i = 0; i < 90; i++) {
        const f = (rnd(i, 1, 67) + time * way * (0.12 + rnd(i, 2, 67) * 0.1) + 50) % 1;
        const a = rnd(i, 3, 67) * 6.28 + time * 0.6 * way;
        const r = 0.16 + rnd(i, 4, 67) * 0.3;
        speck([(5.5 + Math.cos(a) * r) * 16, (2 + f * top) * 16, (3.5 + Math.sin(a) * r) * 16], 0.3 + rnd(i, 5, 67) * 0.3, [...(s.on ? SINK : LIFT), 0.75 * Math.sin(Math.PI * Math.min(1, f * 1.02))]);
      }
      for (let i = 0; i < 9; i++) speck([88, (2.4 + i * 1.05) * 16, 56], 15, [...(s.on ? SINK : LIFT), 0.035], 'puff', glow);
      // One after the other: through the shaft, and out at the other end.
      const trip = 11;
      const ride = (late) => {
        const t = (s.t + late) % trip;
        const f = s.on ? 1 - t / trip : t / trip;
        const t2 = f * trip;
        const p = t2 < 3 ? [mix([-1], [5.5], t2 / 3)[0], 2, 'walk'] : t2 < 7 ? [5.5, 2 + 7.1 * ease((t2 - 3) / 4), 'float'] : [mix([5.5], [16], (t2 - 7) / 4)[0], 9 + 0.1 * (1 - Math.min(1, t2 - 7)), 'walk'];
        return [...p, s.on ? -90 : 90];
      };
      const body = (mob, late, high, clips) => { const [x, y, clip, yaw] = ride(late); const e = { x, y, z: 3.5, high, flip: 0, place: Loose.prototype.place }; figure(mob, e, yaw, clips?.[clip] ?? clip, time); };
      body(explorer, 2, 1.9);
      body(shardling, 6.6, 0.7);
      GIFTS.slice(0, 2).forEach((name, i) => { const f = (((s.t * way) / 9 + i * 0.5) % 1 + 1) % 1; item(name, [5.5 + Math.sin(time + i * 3) * 0.2, 2.4 + f * 8, 3.6], 4 * Math.min(1, f * 8, (1 - f) * 8)); });
    },
    potion(s, time) {
      const { t, act, zombie: z, explorer: e } = s;
      const float = t > 2.3 && t < 8.6;
      const throws = act === 'throw' && t > 1.1 && t < 1.9;
      const drinks = act === 'drink' && t > 0.6 && t < 2.2;
      const flies = (q) => act === (q === z ? 'throw' : 'drink') && t > 2.3 && !q.rest;
      figure(zombie, z, flies(z) ? -90 + t * 11 : -90, flies(z) ? 'float' : t < 2 ? 'idle' : 'shamble', time, flies(z) ? 16 * Math.sin(time * 0.8) : 0);
      figure(explorer, e, 90, flies(e) ? 'float' : throws ? 'throw' : drinks ? 'drink' : 'idle', throws ? t - 1.1 : drinks ? t - 0.6 : time, flies(e) ? -14 * Math.sin(time * 0.7) : 0);
      if (drinks) item('drink', explorer.point('arm_r', [-6, 11, 3]).map((v) => v / 16), 4);
      const f = (t - 1.4) / 0.85;
      if (act === 'throw' && f > 0 && f < 1) item('splash', [4.3 + (z.x - 4.3) * f, 3.5 + 3.6 * f * (1 - f), 4.9], 4.4);
      const burst = t - 2.25;
      const who = act === 'throw' ? z : e;
      if (burst > 0 && burst < 1.3) for (let i = 0; i < 60; i++) { const a = rnd(i, 1, 68) * 6.28; const r = (0.3 + rnd(i, 2, 68)) * 1.7 * ease(burst * 1.4); speck([(who.x + Math.cos(a) * r) * 16, (2.6 + rnd(i, 3, 68) * 1.6 + burst * 0.8) * 16, (who.z + Math.sin(a) * r) * 16], 0.9, [...LIFT, 0.85 * (1 - burst / 1.3)]); }
      if (float) for (let i = 0; i < 12; i++) { const k = (time * 0.5 + i / 12) % 1; speck([(who.x + (rnd(i, 4) - 0.5) * 1) * 16, (who.y + 0.2 + k * 1.9) * 16, (who.z + 0.5) * 16], 0.55, [...LIFT, Math.sin(Math.PI * k) * 0.8]); }
      ['drink', 'splash', 'arrow'].forEach((name, i) => item(name, [5.9 + i * 1.6, 2.5 + 0.05 * Math.sin(time * 2 + i), 7.4], 5));
    },
    heart(s, time) {
      const g = pullOf(signal);
      s.items.forEach((q) => item(q.name, [q.x, q.y + 0.25, q.z], 4.6));
      figure(explorer, s.explorer, 60, moods(s.explorer), time, s.explorer.rest ? 0 : 9 * Math.sin(time * 0.7));
      figure(shardling, s.shard, -60, s.shard.rest ? 'idle' : 'float', time);
      heart([7, 3, 3], time, g);
    },
    blocks(s, time, g) { heart([12, 5, 2], time, g, 0); item('item_loftite', [14.5, 5.5, 2.5], 7); },
  };
  DRAW.ring = DRAW.hall;
  const between = (t, a, b) => ease((t - a) / (b - a));
  /** The cracks of a block that somebody digs at. */
  const crack = ([x, y, z], f) => { const name = 'destroy_stage_' + (f < 0.34 ? 2 : f < 0.7 ? 5 : 8); SIX.forEach((n, side) => { if (side !== 1) air.quad(cubeOf(x, y, z, side).map((c) => add(c, n, 0.08)), uvOf(name), [0.4, 0.4, 0.4, 0.8]); }); };
  const held = (mob) => air.quad([[-6, 23, 0], [-6, 23, 13], [-6, 10, 13], [-6, 10, 0]].map((p) => mob.point('arm_r', p)), uvOf('item_iron_pickaxe'), [0.95, 0.95, 0.95, 1]);

  const LABELS = {
    cut: [['Zwykła jaskinia', 19, 62.5, 30], ['Szczelina', 31, 48.5, 30], ['Sala z Pierścieniem', 58, 43.5, 30], ['Kopalnia', 98, 34.5, 30], ['Bedrock', 58, 1.2, 30]],
    blocks: [...['Nocyt', 'druga wersja', 'z pyłem', 'na granicy', 'Ruda Lotytu', 'w łupku', 'Blok Lotytu'].map((n, i) => [n, 2.5 + i * 2, 9.25, 2.5]), ...['Umbryt', 'zagłębienie', 'z pyłem', 'odłam', 'Winda', 'Serce', 'Lotyt'].map((n, i) => [n, 2.5 + i * 2, 6.3, 2.5]), ...['Dąb', 'blednie', 'w połowie', 'na koniec', 'Pień', 'w połowie', 'na koniec'].map((n, i) => [n, 2.5 + i * 2, 3.25, 2.5])],
    potion: [['do picia', 5.9, 3.05, 7.4], ['miotana', 7.5, 3.05, 7.4], ['strzała', 9.1, 3.05, 7.4]],
  };

  /* ---- the camera ---- */
  const cam = { yaw: 0, pitch: 0, dist: 0, at: [0, 0, 0], fov: 50 };
  let view = VIEWS[fixed?.view] ? fixed.view : 'hall';
  let state = null;
  const aim = ({ eye, at, fov }) => {
    const d = add(eye, at, -1);
    const dist = Math.hypot(...d);
    Object.assign(cam, { dist: dist * 16, yaw: Math.atan2(d[0], d[2]), pitch: Math.asin(d[1] / dist), at: at.map((c) => c * 16), fov });
  };
  const keyOf = () => big.includes(view) ? 'caves' : view === 'ore' ? 'ore_' + (state.t < 2.6 ? 0 : state.t < 7.8 ? 1 : 2) : view === 'lift' ? 'lift_' + (state.on ? 15 : 0) : view === 'heart' ? 'heart_' + signal : view === 'shard' ? (state.t > 11 ? 'shard_dug' : 'shard') : view;
  const begin = (key) => { view = key; world = worldOf(key === 'ore' ? 'ore_0' : key === 'lift' ? 'lift_0' : key === 'heart' ? 'heart_0' : big.includes(key) ? 'caves' : key); state = MAKE[key](); aim({ ...VIEWS[key], ...fixed?.cam }); };
  begin(view);
  const tags = Object.fromEntries(Object.entries(LABELS).map(([key, list]) => [key, list.map(([text]) => { const e = Object.assign(document.createElement('span'), { className: 'label', textContent: text, hidden: true }); canvas.parentElement.append(e); return e; })]));
  const act = (what) => {
    const k = state.keeper;
    if (what === 'angry') k.angry = !k.angry;
    else if (what === 'break') { if (k.loose) k.mend(); else k.shatter(); }
    else if (what === 'hit') state.hit = 0;
    else if (what === 'lever') state.on = !state.on;
    else if (what === 'throw' || what === 'drink') Object.assign(state, { act: what, t: 0.5 });
    else state.t = what;
  };

  /** Moves everything on by a moment. */
  function advance(time, dt) {
    clock = time;
    const way = VIEWS[view].dial ? null : pull.way === 'auto' ? tideAt(time) : pull.way;
    const aimed = way === null ? pullOf(signal) : GRAVITY[VIEWS[view].way || fixed?.way ? way : 'down'];
    pull.g += (aimed - pull.g) * (1 - Math.exp(-dt * 1.7));
    if (Math.abs(aimed - pull.g) < 0.01) pull.g = aimed;
    pull.fallen += pull.g * 1.25 * dt;
    STEP[view]?.(state, dt, pull.g);
  }
  function draw(time) {
    world = worldOf(keyOf());
    const g = pull.g;
    const ratio = fixed ? 1 : Math.min(2, devicePixelRatio);
    const [w, h] = [Math.round(canvas.clientWidth * ratio), Math.round(canvas.clientHeight * ratio)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    let eye = add(cam.at, [Math.sin(cam.yaw) * Math.cos(cam.pitch), Math.sin(cam.pitch), Math.cos(cam.yaw) * Math.cos(cam.pitch)], cam.dist);
    let { at } = cam;
    roll = 0;
    if (view === 'walk') {
      const k = state.walker;
      eye = k.eye.map((v) => v * 16);
      at = add(eye, k.ahead, 80);
      roll = k.roll;
    }
    const wide = 1.7;
    const fov = w / h > wide || view === 'walk' ? cam.fov : Math.min(100, (2 * Math.atan((Math.tan((cam.fov * RAD) / 2) * wide * h) / w)) / RAD);
    const inside = big.includes(view) && view !== 'cut';
    const pale = mix([1, 1, 1], toneOf(g), 0.55);
    light = { sky: view === 'cut' ? [1.15, 1.15, 1.2] : inside ? [0.92, 0.92, 0.99] : view === 'heart' ? [0.62, 0.61, 0.62] : [1.12, 1.12, 1.17], lamp: [0.5, 0.58, 0.72], core: pale.map((v) => v * 1.05) };
    const back = inside ? [0.265, 0.265, 0.3] : view === 'cut' ? [0.25, 0.25, 0.285] : view === 'blocks' ? [0.3, 0.3, 0.335] : [0.09, 0.09, 0.115];
    stage.begin({ eye, at, fov, time, fog: back, far: inside ? [170, 720] : view === 'cut' ? [Math.abs(eye[2]) - CUT * 16, Math.abs(eye[2]) - CUT * 16 + 560] : [1e5, 2e5] });
    stage.lights(light);
    fx.face(eye, at, roll);
    const lens = M.mul(M.lens(fov, w / h, 2, 4000), M.look(eye, at));
    draw.lens = { eye, lens };
    for (const [key, list] of Object.entries(tags)) {
      const taken = [];
      list.forEach((e, i) => {
        e.hidden = key !== view;
        if (e.hidden) return;
        const p = [...LABELS[key][i].slice(1).map((v) => v * 16), 1];
        const c = [0, 1, 3].map((r) => lens[r] * p[0] + lens[4 + r] * p[1] + lens[8 + r] * p[2] + lens[12 + r]);
        const [x, y] = [((c[0] / c[2] + 1) / 2) * canvas.clientWidth, ((1 - c[1] / c[2]) / 2) * canvas.clientHeight];
        // Where there is no room for a label it waits until somebody comes closer.
        const half = (e.half ??= e.offsetWidth / 2) + 2;
        const free = taken.every(([u, v, w]) => Math.abs(u - x) > w + half || Math.abs(v - y) > 26);
        if (free) taken.push([x, y, half]);
        e.style.visibility = free ? 'visible' : 'hidden';
        e.style.transform = `translate(${x}px,${y}px) translate(-50%,-100%)`;
      });
    }
    const shape = mesh(keyOf(), view === 'cut' ? CUT : undefined);
    const way = view === 'lift' ? (state.on ? 'down' : 'up') : wayOf(g);
    for (const part of ['solid', way]) stage.draw(shape[part], 1, atlas, { open: inside && view !== 'walk' });
    DRAW[view](state, time, g);
    const middle = view === 'walk' ? state.walker.p : inside ? mix(eye, at, 0.5).map((v) => v / 16) : at.map((v) => v / 16);
    if (view !== 'cut' && view !== 'lift' && view !== 'heart') dust(fx, world, middle, inside ? [44, 26, 40] : [world.W + 2, 14, 12], inside ? 2300 : 420, pull.fallen, time, g);
    if (view === 'heart') dust(fx, world, [7.5, 5, 4.5], [14, 7, 9], 520, pull.fallen * (0.6 + Math.abs(g)), time, g);
    if (view === 'cut') dust(fx, world, [58, 24, 20], [90, 42, 18], 900, pull.fallen, time, g);
    threads(fx, world, eye.map((v) => v / 16), view === 'lift' || view === 'ore' ? 1 : view === 'potion' ? 1 : g, time, view === 'cut' ? 0 : 34);
    fx.rocks.draw();
    glow.draw({ add: true });
    air.draw();
  }
  if (fixed) {
    if (!fixed.bare) panel();
    if (fixed.act !== undefined) act(fixed.act);
    if (fixed.goal) state.keeper.walk(fixed.goal);
    if (view === 'walk') Object.assign(state.walker, fixed.walk);
    const [end, dt] = [fixed.t ?? 3, 1 / 30];
    for (let t = 0; t < end; t += dt) { if (fixed.later && t >= fixed.later[0]) { act(fixed.later[1]); fixed.later = null; } advance(t, dt); }
    if (view === 'walk' && fixed.look) [state.walker.yaw, state.walker.pitch] = fixed.look;
    draw(end);
    document.querySelector('.wait').remove();
    document.title = 'ready';
    return;
  }

  /* ---- hands on ---- */
  let time = 0;
  function panel() {
    const make = (tag, props, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
    const group = (className, label, ...kids) => { const e = make('div', { className }, ...kids); e.setAttribute('role', 'group'); e.setAttribute('aria-label', label); return e; };
    const button = (textContent, onclick) => make('button', { type: 'button', textContent, onclick });
    const press = (list, key) => Object.entries(list).forEach(([k, b]) => b.setAttribute('aria-pressed', k === key));
    const text = make('p', {});
    const acts = make('div', { className: 'row acts' });
    const pulls = Object.fromEntries(Object.entries(WAYS_TEXT).map(([key, label]) => { const b = button(label, () => ((pull.way = key), press(pulls, key))); b.dataset.way = key; return [key, b]; }));
    const pulling = group('row pull', 'Grawitacja', ...Object.values(pulls));
    const number = make('output', {});
    const range = make('input', { type: 'range', min: 0, max: 15, step: 1, value: signal, id: 'signal' });
    const say = () => (number.textContent = `${signal}: ${signal === 0 ? 'zwykła' : signal < 7 ? 'lżejsza' : signal < 8 ? 'prawie zero' : signal === 8 ? 'zero G' : 'odwrócona'}`);
    range.oninput = () => ((signal = +range.value), say());
    say();
    const dial = make('div', { className: 'dial' }, Object.assign(make('label', { textContent: 'Sygnał redstone' }), { htmlFor: 'signal' }), range, number);
    const pad = document.querySelector('.pad');
    const show = (key, keep) => {
      const v = VIEWS[key];
      if (!keep) { begin(key); pull.way = v.way ?? 'down'; }
      press(pulls, pull.way);
      press(tabs, key);
      text.textContent = v.text;
      pulling.hidden = !v.way;
      dial.hidden = !v.dial;
      pad.hidden = key !== 'walk';
      acts.replaceChildren(...Object.entries(v.acts ?? {}).map(([label, what]) => button(label, () => act(what))));
      acts.hidden = !v.acts;
    };
    const tabs = Object.fromEntries(Object.entries(VIEWS).map(([key, v]) => [key, button(v.name, () => show(key))]));
    document.body.append(make('div', { className: 'panel' }, group('row', 'Widok', ...Object.values(tabs)), make('div', { className: 'about' }, text, acts, pulling, dial)));
    show(view, true);
  }
  panel();
  draw(0);
  document.querySelector('.wait').remove();
  const hold = new Map();
  let [pinch, moved] = [0, 0];
  canvas.onpointerdown = (e) => (canvas.setPointerCapture(e.pointerId), hold.set(e.pointerId, [e.clientX, e.clientY]), (moved = 0));
  const zoom = (by) => (cam.dist = Math.min(view === 'cut' ? 3200 : big.includes(view) ? 480 : 700, Math.max(50, cam.dist * by)));
  /** Sends the spider to the place under the pointer. */
  const send = (e) => {
    const box = canvas.getBoundingClientRect();
    const [x, y] = [((e.clientX - box.left) / box.width) * 2 - 1, 1 - ((e.clientY - box.top) / box.height) * 2];
    const { eye, lens } = draw.lens;
    // Solves for the two points that the lens puts there, one near and one far.
    const inverse = new DOMMatrix([...lens]).inverse();
    const far = inverse.transformPoint(new DOMPoint(x, y, 1, 1));
    const way = unit(add([far.x / far.w, far.y / far.w, far.z / far.w], eye, -1));
    const hit = world.ray(eye.map((v) => v / 16), way, 120);
    if (!hit) return;
    const side = SIX.findIndex((n) => n.every((v, i) => v === 0 - hit.normal[i]));
    const k = state.keeper;
    state.mark = { at: hit.at, n: hit.normal, t: 0 };
    k.angry = false;
    const cell = add(hit.cell, hit.normal);
    for (const d of [[0, 0, 0], ...SIX]) if (k.fits([...add(cell, d), side]) && k.walk([...add(cell, d), side])) { state.idle = 5; break; }
  };
  canvas.onpointerup = canvas.onpointercancel = (e) => { if (e.type === 'pointerup' && hold.size === 1 && moved < 6 && view === 'spider') send(e); hold.delete(e.pointerId); pinch = 0; };
  canvas.onpointermove = (e) => {
    const was = hold.get(e.pointerId);
    if (!was) return;
    hold.set(e.pointerId, [e.clientX, e.clientY]);
    const [dx, dy] = [e.clientX - was[0], e.clientY - was[1]];
    moved += Math.abs(dx) + Math.abs(dy);
    if (hold.size === 2) {
      const [a, b] = [...hold.values()];
      const gap = Math.hypot(a[0] - b[0], a[1] - b[1]);
      if (pinch) zoom(pinch / gap);
      pinch = gap;
      return;
    }
    if (view === 'walk') { state.walker.turn(dx * 0.0052, dy * 0.0052); return; }
    cam.yaw -= dx * 0.006;
    cam.pitch = Math.min(1.35, Math.max(-1.2, cam.pitch + dy * 0.006));
  };
  canvas.addEventListener('wheel', (e) => (e.preventDefault(), zoom(Math.exp(e.deltaY * 0.001))), { passive: false });
  const keys = (on) => (e) => {
    if (view !== 'walk' || e.target.matches?.('input')) return;
    const { walker } = state;
    if (on && /^(Key[WASD]|Arrow|Space|Shift)/.test(e.code)) { walker.keys.add(e.code); if (e.code === 'Space' || e.code.startsWith('Arrow')) { e.preventDefault(); document.activeElement?.blur?.(); } } else walker.keys.delete(e.code);
  };
  addEventListener('keydown', keys(true));
  addEventListener('keyup', keys(false));
  addEventListener('blur', () => state.walker?.keys.clear());
  for (const b of document.querySelectorAll('.pad button')) { b.onpointerdown = (e) => (b.setPointerCapture(e.pointerId), state.walker?.keys.add(b.dataset.key)); b.onpointerup = b.onpointercancel = () => state.walker?.keys.delete(b.dataset.key); }
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  let last = performance.now();
  const loop = (at) => {
    const dt = Math.min(0.05, Math.max(0, (at - last) / 1000)) * (calm.matches ? 0.5 : 1);
    last = at;
    time += dt;
    advance(time, dt);
    draw(time);
    requestAnimationFrame(loop);
  };
  requestAnimationFrame(loop);
  setTimeout(() => (document.body.dataset.ready = 'yes'), 1500);
})();
