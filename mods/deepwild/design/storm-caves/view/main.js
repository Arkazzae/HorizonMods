// The page: a cave, the network, a stage for every mob, the plants, the lights and what lightning does to sand.
// `#{"view":"cave","mode":"day","t":3}` stops it for a picture.
const VIEWS = {
  cave: { name: 'Jaskinia', eye: [41.8, 31.6, 37.5], at: [41.2, 29.9, 20], fov: 56, text: 'Kręte korytarze w piaskowcu. Fulguryt przebija strop i wpuszcza światło dnia, więc od plamy do plamy idzie się bez pochodni. Odnoga w głębi nie ma szkła i tam ktoś czeka.' },
  walk: { name: 'Żyły w skale', eye: [0, 0, 0], at: [0, 0, 1], fov: 66, text: 'Idziesz korytarzem, a w ścianie obok coś pulsuje i przechodzi na sufit. Światło biegnie żyłą z powierzchni w głąb, więc wskazuje drogę: idź pod prąd, a trafisz do wyjścia. Przeciągnij, żeby się rozejrzeć.', acts: { 'Stań / idź': 'walk' } },
  blocks: { name: 'Warianty bloków', eye: [12.5, 7.4, 22], at: [12.5, 6.8, 1], fov: 38, text: 'Fulguryt w sześciu skałach i trzech odmianach: cienkiej, zwykłej i bogatej. Szkło siedzi w pęknięciu grudkami, jak ruda, a pęknięcie ma odcienie swojej skały. W dzień puls jest ciepły, w nocy zimny i słaby.' },
  cut: { name: 'Sieć korytarzy', eye: [49, 34, 150], at: [49, 33, 22], fov: 31, mode: 'day', text: 'Przekrój przez pustynię. Korytarze same się rozgałęziają i łączą. Żyły szkła schodzą do nich z powierzchni, a ich końcówki wystają z piasku i zdradzają, że pod spodem coś jest.' },
  frizzle: { name: 'Najeżek', eye: [6.2, 4.5, 14.5], at: [6.2, 3.55, 3], fov: 27, text: 'Łagodny. Ociera się o piasek, aż futro staje mu dęba, a na ogonie siada iskra. Potem dotyka ciemnego szkła i zapala je na chwilę. Zwabisz go żywymi kamykami, a szczotką zbierzesz naelektryzowany puch.', acts: { 'Naelektryzuj': 0 } },
  hermit: { name: 'Pustelnik', eye: [6.8, 4.4, 14.5], at: [6.8, 3.4, 3], fov: 27, text: 'Neutralny. Mieszka w ozdobnym dzbanie i przy ludziach udaje, że jest tylko dzbanem. Daj mu nowy, a przeprowadzi się i zostawi stary z tym, co w nim chował.', acts: { 'Obserwuj': 2.6, 'Daj nowy dzban': 12.4 } },
  sandman: { name: 'Piaskun', eye: [6.2, 4.6, 14.8], at: [6.2, 3.6, 3], fov: 28, text: 'Wrogi. W ciemności leży jak kupka piasku, z której wystają odłamki szkła. Wstaje, sypie piaskiem w twarz i spowalnia, ale nie wejdzie w światło. Piorun z butelki zamienia go w szklany posąg.', acts: { 'Obudź': 3.3, 'Rzuć piorun': 10.6 } },
  plants: { name: 'Rośliny', eye: [5.7, 4.6, 12.6], at: [5.7, 2.95, 4], fov: 31, text: 'Burzanka zwiesza pąk przy pogodzie i otwiera się w deszczu, więc działa jak czujnik pogody. Żywe kamyki wyglądają jak otoczaki, dopóki po deszczu nie zakwitną.' },
  lights: { name: 'Światełka', eye: [6.3, 4.7, 14.6], at: [6.3, 4, 2], fov: 34, mode: 'night', text: 'Świetlik jest jasny w dzień i słaby w nocy. Lampa dzienna odwrotnie: w dzień zbiera światło, a nocą je oddaje. Kinkiet z odłamka świeci słabo, ale zawsze. Przełącz porę, żeby zobaczyć różnicę.' },
  mirrors: { name: 'Lustra', eye: [5.6, 6.6, 19.5], at: [7.5, 3.6, 4], fov: 33, text: 'Lustro skręca promień, a kliknięcie je obraca. Łapacz światła zamienia promień w sygnał redstone: 15 w dzień, 4 przy księżycu, a w burzy 3 i skok do 15 przy każdym piorunie.', acts: { 'Obróć lustro': () => 'turn' } },
  sender: { name: 'Nadajnik', eye: [30.5, 19.5, 77], at: [66, 16, 64], fov: 51, mode: 'night', text: 'Nadajnik wysyła sygnał redstone promieniem. Każdy blok szkła nad nim daje 10 bloków zasięgu, więc 10 bloków niesie na 100. Ściana przerywa promień, a lustra go skręcają.', acts: { '3 bloki': () => 3, '6 bloków': () => 6, '10 bloków': () => 10 } },
  strike: { name: 'Piorun w piasek', eye: [7.5, 10.4, 26], at: [7.5, 9.2, 3], fov: 36, mode: 'storm', text: 'Tak powstaje nowy fulguryt: piorun wbija się w piasek i zostawia w nim gałązkę szkła. Możesz poczekać na burzę albo rzucić piorun w butelce.', acts: { 'Uderz': 1.6 } },
};
(async () => {
  const canvas = document.getElementById('c');
  const stage = new Stage(canvas, BEATS);
  const asked = decodeURIComponent(location.hash.slice(1));
  const fixed = asked.startsWith('{') ? JSON.parse(asked) : null;
  await new Promise((done) => setTimeout(done, 30));
  const [atlas, ...animals] = await Promise.all([paint(stage), ...DATA.mobs.map((m) => new Mob(stage, m).load())]);
  const [frizzle, hermit, hermitSun, sandman] = animals;

  /* ---- the places ---- */
  const GLASS = line([9, 11, 2], [9, 9, 2], [8, 9, 2], [8, 8, 2], [9, 8, 2], [9, 4, 2]);
  const put = (...list) => (w) => w.things.push(...list.map(([name, x, z, yaw = 0, y = 2]) => [name, x, y, z, yaw]));
  const WORLDS = {
    cave: () => new Caves(),
    walk: () => new Corridor(),
    blocks: () => new Samples(),
    frizzle_dark: () => new Stand({ W: 13, roof: 7, glass: GLASS, dark: true, set: put(['short_dry_grass', 1, 1, 45], ['living_stones_shut', 5, 2, 0], ['dead_bush', 0, 4, 45], ['tall_dry_grass', 11, 3, 45]) }),
    frizzle_lit: () => new Stand({ W: 13, roof: 7, glass: GLASS, set: put(['short_dry_grass', 1, 1, 45], ['living_stones_shut', 5, 2, 0], ['dead_bush', 0, 4, 45], ['tall_dry_grass', 11, 3, 45]) }),
    hermit: () => new Stand({ W: 13, set: put(['dead_bush', 1, 1, 45], ['short_dry_grass', 11, 2, 45], ['living_stones_shut', 1, 5, 90], ['tall_dry_grass', 6, 1, 0]) }),
    sandman: () => new Stand({ W: 13, roof: 6, set: put(['short_dry_grass', 1, 1, 45], ['dead_bush', 11, 1, 45]) }),
    plants: () => new Stand({ W: 13, H: 8, set: put(['storm_flower_shut', 2, 4, 25], ['storm_flower_open', 4, 4, 10], ['living_stones_shut', 6, 4, 0], ['living_stones_open', 8, 4, 0]) }),
    ...Object.fromEntries(['day', 'night'].map((m) => ['lights_' + m, () => new Stand({ W: 13, L: 8, roof: 0, glass: line([2, 11, 3], [2, 9, 3], [1, 9, 3], [1, 8, 3], [2, 8, 3], [2, 6, 3]), set: (w) => {
      for (let x = 0; x < 13; x++) for (let z = 6; z < 8; z++) for (let y = 7; y < 10; y++) w.set(x, y, z, KIND.STONE_SAND);
      for (let y = 2; y < 8; y++) for (let x = 9; x < 13; x++) w.set(x, y, 2, y % 3 ? KIND.SMOOTH : KIND.STONE_SAND);
      w.things.push([m === 'day' ? 'day_lamp' : 'day_lamp_full', 5, 2, 3, 20], ['shard_sconce', 10, 3.2, 3, 0]);
    } })])),
    ...Object.fromEntries([0, 3, 4, 15].map((n) => ['mirrors_' + n, () => mirrors(n)])),
    sender: () => new Desert(),
    ...Object.fromEntries([3, 6, 10].map((n) => ['near_' + n, () => tower({ long: n })])),
    far_on: () => tower({ lit: true }),
    far_off: () => tower({}),
    strike_before: () => bed(false),
    strike_after: () => bed(true),
  };
  const worlds = {};
  const worldOf = (key) => (worlds[key] ??= WORLDS[key]());
  const made = {};
  const mesh = (key, cut) => (made[key + (cut ?? '')] ??= stage.mesh(build(worldOf(key), { ...(cut && { cut }), ...(/^(near|far)_/.test(key) && { origin: [(key[0] === 'n' ? SENDER.x : SENDER.far) - 2, 0, SENDER.z - 2].map((v) => v * 16) }) }).solid));
  let world = null;
  const blooms = (state) => (made['blooms_' + state] ??= (() => {
    const out = [];
    for (const [name, x, y, z] of worldOf('cave').flowers) thing(out, name + '_' + state, [x * 16, y * 16, z * 16], worldOf('cave').shine([[x, y, z]]), Math.floor(rnd(x, 9, z) * 8) * 45);
    return stage.mesh(out);
  })());

  /* ---- light and air ---- */
  const { now, daytime } = sunlight(fixed?.mode ?? VIEWS[fixed?.view]?.mode, !!fixed);
  let light = daytime(0, 0);
  let boom = 0;
  const litBy = ([s, l, g = 0]) => BASE.map((v, i) => Math.min(1.3, v * 1.5 + g * light.core[i] + s * light.sky[i] * 1.05 + l * light.lamp[i] + boom * 0.5));
  const lit = (p) => litBy(world.shine([p.map((v) => Math.floor(v / 16 + 0.01))]));
  const fx = particles(stage, atlas);
  const { air, glow, speck } = fx;
  const power = () => (now.mode === 'day' ? 1 : now.mode === 'night' ? 0.5 : 0.25 + now.flash * 1.6);
  const heading = (dx, dz) => Math.atan2(dx, dz) / RAD;
  /** `at` is x and z in blocks. The mob stands on the ground there. */
  const draw = (mob, clip, t, [x, z, y], yaw, { size = 1, skin = 0, tint } = {}) => {
    const feet = [x * 16, (y ?? 2) * 16, z * 16];
    mob.draw(mob.pose(clip, t, place(feet, yaw, size)), skin, tint ?? lit([feet[0], feet[1] + 8, feet[2]]));
  };
  /** A picture that always faces the viewer, as a thing on the ground does. */
  const item = (name, [x, y, z], size = 4.2) => speck([x * 16, y * 16 + 5 + Math.sin(x * 9 + clock * 2.2) * 0.8, z * 16], size, [...lit([x * 16, y * 16 + 4, z * 16]).map((v) => Math.min(1.1, v + 0.12)), 1], name);
  const sparks = ([x, y, z], count, wide, seed = 0) => {
    for (let i = 0; i < count; i++) {
      const k = Math.floor(clock * 14 + i * 0.37);
      if (rnd(k, i, seed) > 0.45) continue;
      const a = [0, 1, 2].map((j) => (rnd(k, i, seed + j + 5) - 0.5) * 2 * wide);
      speck([x * 16 + a[0], y * 16 + a[1], z * 16 + a[2]], 0.45, [0.82, 0.92, 1, 1], 'blank', glow);
    }
  };
  /** Lightning in straight pieces, from the sky down to a point. */
  function lightning([x, y, z], age, seed = 1) {
    if (age < 0 || age > 0.5) return;
    boom = Math.exp(-age / 0.12) + (age > 0.18 ? 0.7 * Math.exp(-(age - 0.18) / 0.1) : 0);
    const right = fx.side();
    const k = Math.floor(age / 0.09) + seed;
    let [a, b] = [0, y * 16];
    for (let i = 0; i < 14; i++) {
      const next = [a + (rnd(k, i, 3) - 0.5) * 26, b + 14 + rnd(k, i, 4) * 8];
      for (const [wide, tint] of [[1.1, [1, 1, 1, 0.95]], [3.4, [0.62, 0.76, 1, 0.35]]]) {
        const c = ([s, h], o) => [x * 16 + right[0] * (s + o), h, z * 16 + right[2] * (s + o)];
        glow.quad([c(next, -wide), c(next, wide), c([a, b], wide), c([a, b], -wide)], uvOf('blank'), [...tint.slice(0, 3), tint[3] * Math.min(1, boom * 1.4)]);
      }
      [a, b] = next;
    }
    speck([x * 16, y * 16 + 6, z * 16], 34, [0.75, 0.86, 1, 0.6 * Math.min(1, boom)], 'puff', glow);
  }
  const between = (t, a, b) => ease((t - a) / (b - a));
  const straight = (t, a, b) => Math.min(1, Math.max(0, (t - a) / (b - a)));
  const sand = (p, count, spread, up, age, seed) => {
    const c = lit(p.map((v) => v * 16)).map((v, i) => Math.min(0.86, v) * [0.88, 0.8, 0.62][i] + 0.03);
    for (let i = 0; i < count; i++) {
      const s = age - rnd(i, 1, seed) * 0.12;
      if (s < 0 || s > 0.9) continue;
      const v = spread(i);
      const y = p[1] * 16 + (v[1] + rnd(i, 4, seed) * up) * s - 260 * s * s;
      if (y > 32) speck([p[0] * 16 + v[0] * s, y, p[2] * 16 + v[2] * s], 0.38 + rnd(i, 5, seed) * 0.42, [...c.map((n) => n * (0.85 + rnd(i, 6, seed) * 0.3)), 1]);
    }
  };

  // What the buttons of the mirrors and of the sender change.
  const gear = { turned: fixed?.turned ?? true, long: fixed?.long ?? 10 };
  const signal = () => (!gear.turned ? 0 : now.mode === 'day' || now.flash > 0.12 ? 15 : now.mode === 'night' ? 4 : 3);
  /** The beam sets out at once and gets 8 blocks further in every tick, up to what its glass can carry. */
  const reach = (t) => Math.min(gear.long * 10, t * 160);
  const walk = { x: fixed?.x ?? 4, going: true };
  const FAR = 76;

  /* ---- what happens on the stages ---- */
  let clock = 0;
  let since = 0;
  const STAGES = {
    walk(time) {
      const at = (x, by) => { const z = LANE.z(x) + by; return [x, z, world.ground(x, 4, z)]; };
      draw(hermit, 'peek', time, at(31, -1.5), -60);
      draw(frizzle, now.mode === 'storm' ? 'charged' : 'idle', time, at(23, -1.4), -70, { skin: now.mode === 'storm' ? 1 : 0 });
      draw(frizzle, now.mode === 'storm' ? 'charged' : 'idle', time + 2, at(57, 1.3), -110, { skin: now.mode === 'storm' ? 1 : 0 });
      draw(sandman, walk.x > 68 ? 'idle' : 'lurk', time, at(80, 0), -90);
    },
    cave(time) {
      const g = (x, z, y = HOLLOW.y - 1) => [x, z, world.ground(x, y, z)];
      const storm = now.mode === 'storm';
      const a = time * 0.55;
      const p = [42.6 + Math.sin(a) * 2.6, 27 + Math.cos(a) * 1.7];
      draw(frizzle, storm ? 'dash' : 'walk', time, g(...p), heading(Math.cos(a) * 2.6, -Math.sin(a) * 1.7), { skin: storm ? 1 : 0 });
      draw(frizzle, storm ? 'charged' : 'idle', time + 1.3, g(46.6, 24.6), -25, { skin: storm ? 1 : 0 });
      draw(hermit, 'peek', time, g(36.4, 26.6), 25);
      draw(hermitSun, 'hide', 0, g(34.6, 25), -10);
      const t = time % 16;
      draw(sandman, t < 6 ? 'lurk' : t < 8.4 ? 'rise' : 'idle', t < 6 ? t : t < 8.4 ? t - 6 : t - 8.4, g(41.6, 13.4), 0);
      if (storm) for (const [i, [x, y, z]] of world.ends.entries()) sparks([x, y - 0.1, z], 16, 8, i);
    },
    frizzle(t) {
      t %= 17;
      const [from, to] = [[3.2, 4.9], [8.6, 3.5]];
      const way = heading(to[0] - from[0], to[1] - from[1]);
      const f = t < 3 ? 0 : t < 5.6 ? straight(t, 3, 5.6) : t < 13 ? 1 : 1 - straight(t, 13, 16.6);
      const at = mix(from, to, f);
      const charged = t > 1.75 && t < 5.7;
      const [clip, s, yaw] = t < 3 ? ['rub', t, 30] : t < 5.6 ? ['dash', t, way] : t < 13 ? ['idle', t, 10 + 60 * (1 - between(t, 5.8, 6.4))] : t < 16.6 ? ['walk', t, way + 180] : ['idle', t, 30];
      draw(frizzle, clip, s, at, yaw, { skin: charged ? 1 : 0 });
      const tip = frizzle.point('tuft', [0, 17, -5.5]).map((v) => v / 16);
      if (charged) sparks(tip, 18, 6);
      if (t > 5.5 && t < 6.3) sparks([9.5, 3.9, 2.5], 60, 11);
      if (t < 1.8) sand([at[0], 2.1, at[1]], 26, (i) => [(rnd(i, 11) - 0.5) * 60, 20, -30 - rnd(i, 12) * 40], 50, (t * 1.6) % 0.9, Math.floor((t * 1.6) / 0.9));
      draw(frizzle, 'idle', clock + 2, [6.4, 2.3], 25);
    },
    hermit(t) {
      t %= 21;
      const [a, b, c] = [[3.4, 3.8], [5.8, 4.2], [8.4, 3.8]];
      if (t < 12.4) {
        const [clip, s] = t < 2.6 ? ['hide', 0] : t < 7.6 ? ['peek', t - 2.6] : t < 8.3 ? ['stand', t - 7.6] : t < 9.4 ? ['idle', t] : t < 12 ? ['walk', t] : ['idle', t];
        draw(hermit, clip, s, mix(a, b, straight(t, 9.4, 12)), 12 + (t > 9.4 && t < 12 ? 62 : 0));
        return;
      }
      draw(hermit, t < 14 ? 'duck' : 'hide', t < 14 ? t - 12.4 : 0, b, 12);
      if (t < 13.4) return;
      const drop = Math.max(0, 1 - (t - 13.4) / 0.25);
      const [clip, s] = t < 15.2 ? ['hide', 0] : t < 17.4 ? ['peek', t - 15.2 + 1.2] : t < 18 ? ['stand', t - 17.4] : t < 20.4 ? ['walk', t] : ['idle', t];
      const at = mix(c, [10.8, 4.6], straight(t, 18, 20.4));
      draw(hermitSun, clip, s, [...at, 2 + drop * 1.4], t > 18 && t < 20.4 ? 76 : -8);
      // The move takes a moment, and nobody sees it.
      if (t > 14.6 && t < 15.6) for (const p of [b, c]) sand([p[0], 2.3, p[1]], 30, (i) => [(rnd(i, 21) - 0.5) * 120, 10, (rnd(i, 22) - 0.5) * 80], 40, t - 14.6, 3);
      if (t > 15.8) [['item_fulgurite_shard', -1.1, 1.3], ['gold_nugget', 0.1, 1.9], ['item_static_fluff', 1.2, 1.3]].forEach(([name, x, z], i) => {
        const f = straight(t, 15.8 + i * 0.2, 16.5 + i * 0.2);
        if (f > 0) item(name, [b[0] + x * f, 2 + (1.3 + 3 * f) * (1 - f) , b[1] + z * f]);
      });
    },
    sandman(t) {
      t %= 18;
      const [home, edge] = [[9.9, 2.9], [7.4, 3.9]];
      const yaw = heading(edge[0] - home[0] - 1, edge[1] - home[1] + 2.4);
      draw(frizzle, 'idle', clock, [3, 2.9], 40);
      if (t < 15.4) {
        const [clip, s] = t < 3.3 ? ['lurk', t] : t < 5.7 ? ['rise', t - 3.3] : t < 8 ? ['walk', t] : t < 9.6 ? ['throw', t - 8] : t < 11.4 ? ['idle', t - 9.6] : ['idle', 1.8];
        const at = mix(home, edge, straight(t, 5.7, 8));
        const glass = t > 11.4;
        draw(sandman, clip, s, at, yaw, { skin: glass ? 2 : 0, tint: glass ? lit([at[0] * 16, 40, at[1] * 16]).map((v) => Math.min(1.25, v * 1.1 + 0.16)) : undefined });
        if (t > 8.7 && t < 9.9) sand([edge[0] - 0.6, 3.6, edge[1] + 0.6], 240, (i) => [-150 - rnd(i, 31) * 90, 30, 60 + (rnd(i, 32) - 0.5) * 100], 70, t - 8.72, 5);
        if (glass) for (let i = 0; i < 6; i++) speck([at[0] * 16 + (rnd(i, 41) - 0.5) * 18, 40 + rnd(i, 42) * 20, at[1] * 16 + 7], 0.6, [1, 1, 1, Math.max(0, Math.sin(t * 2.4 + i * 1.9)) ** 6]);
        if (t < 5.7 && t > 3.3) sand([home[0], 3, home[1]], 50, (i) => [(rnd(i, 33) - 0.5) * 70, 0, (rnd(i, 34) - 0.5) * 70], 30, (t * 1.2) % 0.9, 6);
      } else {
        const age = t - 15.4;
        for (let i = 0; i < 110; i++) {
          const [vx, vz] = [(rnd(i, 51) - 0.5) * 110, (rnd(i, 52) - 0.5) * 90];
          const y = Math.max(32.6, 36 + rnd(i, 53) * 26 + 40 * age - 260 * age * age);
          if (age < 1.6) speck([edge[0] * 16 + vx * Math.min(age, 0.4), y, edge[1] * 16 + vz * Math.min(age, 0.4)], 0.6 + rnd(i, 54), [0.92, 0.95, 0.92, 1 - age / 1.6]);
        }
        [[-0.7, 0.8], [0.4, 1.3], [1, 0.3]].forEach(([x, z]) => item('item_fulgurite_shard', [edge[0] + x, 2, edge[1] + z]));
      }
      const fly = (t - 10.7) / 0.7;
      if (fly > 0 && fly < 1) item('item_bottled_lightning', [0.5 + (edge[0] - 0.5) * fly, 3.4 + 3.4 * fly * (1 - fly) * 1.4, 6 - 1.6 * fly], 5);
      lightning([edge[0], 2.2, edge[1]], t - 11.4, 7);
    },
    plants() { sparks([4.5, 3, 4.5], 4, 4); },
    mirrors(time) {
      const mid = ([x, y, z], up = 9 / 16) => [x + 0.5, y + up, z + 0.5];
      const [a, b] = [mid(MIRRORS.first), mid(MIRRORS.second)];
      const c = [b[0], b[1], MIRRORS.catcher[2] + 1.02];
      const way = [[a[0], MIRRORS.fall[1] + 0.4, a[2]], a, ...(gear.turned ? [b, c] : [[1.02, a[1], a[2]]])];
      const strong = power() * (now.mode === 'day' ? 1 : 1.3);
      ray(way, fx, light, strong, time);
      const tone = light.core.map((v) => Math.min(1, v / 1.45));
      for (const p of way) speck(p.map((v) => v * 16), 9, [...tone, 0.22 * strong], 'puff', glow);
      if (now.flash > 0.15) way.forEach((p, i) => sparks(p, 14, 7, i));
      if (gear.turned) speck([(MIRRORS.catcher[0] - 3.5) * 16, 40, 56], 24, [1, 0.8, 0.5, 0.2], 'puff', glow);
      draw(hermitSun, gear.turned ? 'peek' : 'hide', time, [MIRRORS.door[0] + 0.55, 1.42], 0, { size: 0.86 });
      draw(frizzle, now.mode === 'storm' ? 'charged' : 'idle', time, [12.7, 4.7], -25, { skin: now.mode === 'storm' ? 1 : 0 });
      LABELS.mirrors[2][0] = 'Sygnał ' + signal();
    },
    sender(t) {
      const { x, y, z, far } = SENDER;
      const from = [x + 1.2, y + 7 / 16, z + 0.5];
      const end = Math.min(x + 1.2 + reach(t), far);
      // Its light comes from the charge in the glass, so it has the same colour at any hour.
      const tone = [1, 0.92, 0.76];
      ray([from, [end, from[1], from[2]]], fx, { core: tone.map((v) => v * 1.45) }, now.mode === 'day' ? 2 : 1.7, clock, 1.5);
      speck(from.map((v) => v * 16), 22, [...tone, 0.4], 'puff', glow);
      const arrived = end >= far;
      if (arrived) speck([(far + 0.5) * 16, (y + 1.5) * 16, (z + 0.5) * 16], 54, [1, 0.8, 0.5, 0.42], 'puff', glow);
      LABELS.sender[1] = arrived ? ['100 bloków: lampa świeci', far, y + 3.6, z] : [`${gear.long * 10} bloków: za krótko`, end, y - 1.8, z];
      LABELS.sender[0] = [`Szkło: ${gear.long}`, x, y + gear.long + 1.7, z];
      LABELS.sender[2][0] = arrived ? '' : 'Łapacz';
    },
    lights(time) {
      const warm = now.mode === 'day' ? 0.12 : 0.34;
      if (now.mode !== 'day') speck([5.5 * 16, 2.4 * 16, 3.5 * 16], 22, [1, 0.86, 0.55, warm], 'puff', glow);
      speck([10.5 * 16, 4 * 16, 3.5 * 16], 12, [1, 0.95, 0.8, 0.22], 'puff', glow);
      ['item_fulgurite_shard', 'item_static_fluff', 'item_bottled_lightning'].forEach((name, i) => item(name, [7.2 + i * 1.6, 2, 5.3], 4.6));
    },
    strike(t) {
      t %= 10;
      const { top } = worldOf('strike_before');
      const age = t - 1.6;
      // The glass cools down from white over orange.
      if (age > 0 && age < 3) for (const [id] of worldOf('strike_after').pipes) {
        const [x, y, z] = world.where(id);
        speck([(x + 0.5) * 16, (y + 0.5) * 16, (z + 1.1) * 16], 13, [1, 0.75 - age * 0.15, 0.4 - age * 0.12, 0.42 * (1 - age / 3)], 'puff', glow);
      }
      lightning([7.5, top + 0.1, 3.5], age, 3);
      if (age > 0) sand([7.5, top, 3.5], 60, (i) => [(rnd(i, 61) - 0.5) * 130, 60, (rnd(i, 62) - 0.5) * 60], 80, age, 8);
      // Rain
      for (let i = 0; i < 260; i++) {
        const f = (clock * (1.5 + rnd(i, 71) * 0.4) + rnd(i, 72)) % 1;
        const [x, z] = [(rnd(i, 73) * 19 - 2) * 16, rnd(i, 74) * 60];
        const y = 340 - f * 200;
        air.quad([[x, y + 9, z], [x + 0.6, y + 9, z], [x + 0.6, y, z], [x, y, z]], uvOf('blank'), [0.55, 0.65, 0.85, 0.5]);
      }
    },
  };
  const keyOf = (view, t) => view === 'cut' ? 'cave' : view === 'frizzle' ? (t % 17 > 5.6 && t % 17 < 12.6 ? 'frizzle_lit' : 'frizzle_dark') : view === 'lights' ? (now.mode === 'day' ? 'lights_day' : 'lights_night') : view === 'mirrors' ? 'mirrors_' + signal() : view === 'strike' ? (t % 10 < 1.6 ? 'strike_before' : 'strike_after') : view;

  const LABELS = {
    cut: [['Zejście z pustyni', 15, 63, 23], ['Grota', 41, 38.5, 23], ['Fulguryt', 50.5, 47, 23]],
    plants: [['Burzanka przy pogodzie', 2.5, 3.35, 4.5], ['w deszczu', 4.5, 3.45, 4.5], ['Żywe kamyki', 6.5, 2.6, 4.5], ['po deszczu', 8.5, 2.75, 4.5]],
    blocks: ['Piaskowiec', 'Terakota', 'Kamień', 'Granit', 'Tuf', 'Łupek'].map((name, i) => [name, 2.5 + i * 4, 12.5, 2]),
    mirrors: [['Lustro', 4.5, 3.1, 6.5], ['Łapacz światła', 10.3, 4.3, 3], ['Sygnał 15', 8.4, 2.35, 3.4]],
    sender: [['', 0, 0, 0], ['', 0, 0, 0], ['Łapacz', SENDER.far, SENDER.y + 3.6, SENDER.z]],
    lights: [['Świetlik', 2.5, 7.15, 5], ['Lampa dzienna', 5.5, 3.2, 3.5], ['Kinkiet z odłamka', 10.5, 4.95, 3.5], ['Odłamek', 7.2, 2.72, 5.3], ['Puch', 8.8, 2.72, 5.3], ['Piorun w butelce', 10.4, 2.72, 5.3]],
  };

  /* ---- the camera ---- */
  const cam = { yaw: 0, pitch: 0, dist: 0, at: [0, 0, 0], fov: 50 };
  let view = VIEWS[fixed?.view] ? fixed.view : 'cave';
  const aim = ({ eye, at, fov }) => {
    if (view === 'walk') { Object.assign(cam, { yaw: fixed?.look ?? 0, pitch: 0, dist: 80, fov }); return; }
    const d = eye.map((c, i) => c - at[i]);
    cam.dist = Math.hypot(...d) * 16;
    cam.yaw = Math.atan2(d[0], d[2]);
    cam.pitch = Math.asin(d[1] / Math.hypot(...d));
    cam.at = at.map((c) => c * 16);
    cam.fov = fov;
  };
  aim({ ...VIEWS[view], ...fixed?.cam });
  const tags = Object.fromEntries(Object.entries(LABELS).map(([key, list]) => [key, list.map(([text]) => { const e = Object.assign(document.createElement('span'), { className: 'label', textContent: text, hidden: true }); canvas.parentElement.append(e); return e; })]));

  function frame(time, dt = 0) {
    clock = time;
    boom = 0;
    const t = Math.max(0, time - since);
    // What strikes on a stage lights it in the same frame.
    const hit = { sandman: (t % 18) - 11.4, strike: (t % 10) - 1.6 }[view] ?? -1;
    if (hit >= 0 && hit < 0.5) boom = Math.exp(-hit / 0.12);
    light = daytime(time, dt);
    // Redstone lamps burn at any hour.
    if (view === 'mirrors' || view === 'sender') light.lamp = now.mode === 'day' ? [0.5, 0.4, 0.26] : [0.95, 0.75, 0.5];
    if (view === 'blocks') light.sky = light.sky.map((v) => v * 0.6);
    if (boom) for (const k of ['sky', 'core']) light[k] = light[k].map((v, i) => v + boom * [0.7, 0.8, 1][i]);
    const ratio = fixed ? 1 : Math.min(2, devicePixelRatio);
    const [w, h] = [Math.round(canvas.clientWidth * ratio), Math.round(canvas.clientHeight * ratio)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    let eye = [cam.at[0] + Math.sin(cam.yaw) * Math.cos(cam.pitch) * cam.dist, cam.at[1] + Math.sin(cam.pitch) * cam.dist, cam.at[2] + Math.cos(cam.yaw) * Math.cos(cam.pitch) * cam.dist];
    let { at } = cam;
    if (view === 'walk') {
      if (walk.going && !fixed) walk.x += dt * 2.1;
      if (walk.x > FAR) walk.x = 4;
      const { x } = walk;
      const step = walk.going ? Math.sin(x * 2.4) * 0.05 : 0;
      const floor = [-1, 0, 1, 2].reduce((sum, k) => sum + worldOf('walk').ground(x + k, 4, LANE.z(x + k)), 0) / 4;
      eye = [x * 16, (floor + 1.62 + step) * 16, LANE.z(x) * 16];
      const yaw = Math.atan2(5, LANE.z(x + 5) - LANE.z(x)) + cam.yaw;
      at = [eye[0] + Math.sin(yaw) * Math.cos(cam.pitch) * 80, eye[1] - Math.sin(cam.pitch) * 80 + 6, eye[2] + Math.cos(yaw) * Math.cos(cam.pitch) * 80];
      canvas.style.opacity = Math.min(1, ease((x - 3.9) / 1.2), ease((FAR - x) / 1.2)) || 0.01;
    } else canvas.style.opacity = 1;
    const wide = 1.7;
    const fov = w / h > wide ? cam.fov : Math.min(100, (2 * Math.atan((Math.tan((cam.fov * RAD) / 2) * wide * h) / w)) / RAD);
    const inside = view === 'cave' || view === 'walk';
    const plain = view === 'cut' || view === 'strike' || view === 'sender' ? now.air : { day: [0.33, 0.29, 0.24], night: [0.075, 0.08, 0.115], storm: [0.15, 0.155, 0.19] }[now.mode];
    const back = (inside ? now.fog.map((v) => v * (view === 'walk' ? 0.7 : 1)) : plain).map((v, i) => v + Math.max(now.flash * (view === 'lights' ? 0 : 1), boom) * [0.14, 0.16, 0.22][i]);
    stage.begin({ eye, at, fov, time, fog: back, far: view === 'sender' ? [500, 2700] : view === 'walk' ? [120, 520] : inside ? [240, 760] : [1e5, 2e5] });
    stage.lights(light);
    fx.face(eye, at);
    const key = keyOf(view, t);
    world = worldOf(key);
    stage.draw(mesh(key, view === 'cut' ? CUT : view === 'strike' ? 4 : undefined), 1, atlas, { open: view === 'cave' });
    if (view === 'sender') for (const part of ['near_' + gear.long, SENDER.x + 1.2 + reach(t) >= SENDER.far ? 'far_on' : 'far_off']) stage.draw(mesh(part), 1, atlas);
    if (view === 'cave') stage.draw(blooms(now.mode === 'storm' ? 'open' : 'shut'), 1, atlas);
    STAGES[view]?.(inside || view === 'mirrors' ? time : t);
    if (world.ends && view !== 'strike' && view !== 'mirrors') sunbeams(world.ends, fx, light, power(), time, view === 'cave' ? 260 : 40);
    glow.draw({ add: true });
    air.draw();
    const lens = M.mul(M.lens(fov, w / h, 2, 4000), M.look(eye, at));
    for (const [key, list] of Object.entries(tags)) list.forEach((e, i) => {
      e.hidden = key !== view;
      const [words] = LABELS[key][i];
      if (e.hidden || (e.hidden = !words)) return;
      if (e.textContent !== words) e.textContent = words;
      const p = [...LABELS[key][i].slice(1).map((v) => v * 16), 1];
      const c = [0, 1, 3].map((r) => lens[r] * p[0] + lens[4 + r] * p[1] + lens[8 + r] * p[2] + lens[12 + r]);
      e.style.transform = `translate(${((c[0] / c[2] + 1) / 2) * canvas.clientWidth}px,${((1 - c[1] / c[2]) / 2) * canvas.clientHeight}px) translate(-50%,-100%)`;
    });
  }
  if (fixed) {
    if (!fixed.bare) panel();
    frame(fixed.t ?? 3);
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
    const times = Object.fromEntries(Object.entries(TIMES).map(([key, label]) => [key, button(label, () => ((now.mode = key), press(times, key)))]));
    const act = (from) => {
      const what = typeof from === 'function' ? from() : from;
      if (what === 'walk') walk.going = !walk.going;
      else if (what === 'turn') gear.turned = !gear.turned;
      else if (typeof from === 'function') [gear.long, since] = [what, time];
      else since = time - from;
    };
    const show = (key, keep) => {
      view = key;
      const v = VIEWS[key];
      if (!keep) { aim(v); since = time; now.mode = v.mode ?? 'day'; }
      press(times, now.mode);
      press(tabs, key);
      text.textContent = v.text;
      acts.replaceChildren(...Object.entries(v.acts ?? {}).map(([label, from]) => button(label, () => act(from))));
    };
    const tabs = Object.fromEntries(Object.entries(VIEWS).map(([key, v]) => [key, button(v.name, () => show(key))]));
    document.body.append(make('div', { className: 'panel' }, group('row', 'Widok', ...Object.values(tabs)), make('div', { className: 'about' }, text, acts, group('row time', 'Pora', ...Object.values(times)))));
    show(view, true);
  }
  panel();
  frame(0);
  document.querySelector('.wait').remove();
  const held = new Map();
  let pinch = 0;
  canvas.onpointerdown = (e) => (canvas.setPointerCapture(e.pointerId), held.set(e.pointerId, [e.clientX, e.clientY]));
  canvas.onpointerup = canvas.onpointercancel = (e) => (held.delete(e.pointerId), (pinch = 0));
  const zoom = (by) => (cam.dist = Math.min(view === 'cut' ? 3000 : view === 'cave' ? 260 : 600, Math.max(40, cam.dist * by)));
  canvas.onpointermove = (e) => {
    const was = held.get(e.pointerId);
    if (!was) return;
    held.set(e.pointerId, [e.clientX, e.clientY]);
    if (held.size === 2) {
      const [a, b] = [...held.values()];
      const gap = Math.hypot(a[0] - b[0], a[1] - b[1]);
      if (pinch) zoom(pinch / gap);
      pinch = gap;
      return;
    }
    cam.yaw -= (e.clientX - was[0]) * 0.006;
    cam.pitch = Math.min(1.35, Math.max(-0.5, cam.pitch + (e.clientY - was[1]) * 0.006));
  };
  canvas.addEventListener('wheel', (e) => (e.preventDefault(), zoom(Math.exp(e.deltaY * 0.001))), { passive: false });
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  let last = performance.now();
  const loop = (at) => {
    const dt = Math.min(0.1, Math.max(0, (at - last) / 1000)) * (calm.matches ? 0.35 : 1);
    last = at;
    time += dt;
    frame(time, dt);
    requestAnimationFrame(loop);
  };
  requestAnimationFrame(loop);
  setTimeout(() => (document.body.dataset.ready = 'yes'), 1500);
})();
