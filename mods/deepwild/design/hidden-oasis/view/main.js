// The page: the way from the desert to the oasis, who lives there, and two tables. `#{"view":"oasis","mode":"day","t":3}`
// stops it for a picture; `act` presses a button first.
const CUT = 35;
const VIEWS = {
  oasis: { name: 'Oaza', eye: [47, -20, 58.5], at: [40, -21.5, 32], fov: 60, text: 'Oaza żyje w rytmie słońca na górze. Światło wpada przez fulguryty: w dzień jest złote, w nocy niebieskie, a w burzę błyska.' },
  cut: { name: 'Przekrój', eye: [47, 21, 226], at: [47, 20, 35], fov: 34, text: 'Od pustyni po dno oazy. Schodzi się kanionem, a na jego końcu zsuwa na kopiec piasku w hali.' },
  desert: { name: 'Pustynia', eye: [55, 74.5, 46], at: [45, 68, 28], fov: 50, text: 'Po tym poznasz, że pod spodem jest oaza: z piasku wystaje szkło, które zostawił piorun. Jezioro w oddali to fatamorgana: znika, gdy podejdziesz.' },
  canyon: { name: 'Kanion', follow: true, fov: 66, text: 'Stepówka niesie wodę w piórach na brzuchu i kapie po drodze. Mokre ślady na suchym piasku prowadzą do oazy.' },
  pit: { name: 'Mrówkolew', eye: [58.9, -16.4, 51.4], at: [64.7, -26.4, 41], fov: 50, text: 'Jedyne zagrożenie. Siedzi pod piaskiem na dnie leja, a piach osuwa się razem z tobą. Lej widać z daleka, więc da się go obejść.', acts: { enter: 'Wejdź w lej' } },
  rooms: { name: 'Światło w bazie', eye: [13.5, 9.6, 30], at: [13.5, 7.6, 6], fov: 38, far: true, text: 'Nagroda z biomu. Fulguryt niesie światło w dół jak światłowód: z prawej baza z nim, z lewej bez. Przerwij żyłę, a odrośnie do zgaszonego końca. W burzę zrasta się od razu.', acts: { heal: 'Przerwij żyłę' } },
  mobs: { name: 'Moby', table: true, eye: [4.7, 2.9, 8.6], at: [4.7, 0.85, 0.4], fov: 36, text: 'Trzy zwierzaki i jeden drapieżnik. Mrówkolew po przemianie jest spokojny i w nocy lata nad wodą.', acts: { idle: 'Stoją', move: 'W ruchu', act: 'Co robią' } },
  herbs: { name: 'Rośliny i bloki', table: true, eye: [9, 4.4, 14.6], at: [9, 1.6, 0.6], fov: 38, text: 'Królowa nocy zakwita dopiero po zmroku. Mokry piasek robi się przy wodzie i tylko na nim wyrastają rośliny.' },
};
(async () => {
  const canvas = document.getElementById('c');
  const grit = document.querySelector('.grit');
  const stage = new Stage(canvas);
  const asked = decodeURIComponent(location.hash.slice(1));
  const fixed = asked.startsWith('{') ? JSON.parse(asked) : null;
  // Let the page show that it is working before the heavy part.
  await new Promise((done) => setTimeout(done, 30));

  /* ---- pictures ---- */
  const [atlas, ...animals] = await Promise.all([paint(stage), ...DATA.mobs.map((m) => new Mob(stage, m).load())]);
  const [grouse, jerboa, antlion, lacewing] = animals;

  /* ---- the places ---- */
  const FAR = [0, 0, -6000];
  const world = new Oasis();
  const made = {};
  const meshes = ({ solid, water }) => ({ solid: stage.mesh(solid), water: water.length ? stage.mesh(water) : null });
  const place3d = (key) => (made[key] ??= meshes(key === 'cut' ? build(world, { cut: CUT }) : key.startsWith('rooms') ? build(new Rooms(+key.slice(5)), { origin: FAR, cut: 8 }) : build(world)));
  const queens = Object.fromEntries(['shut', 'open'].map((state) => {
    const out = [];
    for (const [x, y, z] of world.queens) thing(out, 'night_queen_' + state, [x * 16, y * 16, z * 16], world.shine([[x, y, z]]), Math.floor(rnd(x, 9, z) * 8) * 45);
    return [state, stage.mesh(out)];
  }));

  /* ---- the light of the day ---- */
  const { now, daytime } = sunlight(fixed?.mode, !!fixed);
  let light = daytime(0, 0);
  const litBy = ([s, l]) => BASE.map((v, i) => Math.min(1.3, v * 1.5 + s * light.sky[i] * 1.05 + l * light.lamp[i]));
  const lit = (p) => litBy(world.shine([p.map((v) => Math.floor(v / 16 + 0.01))]));

  /* ---- things in the air ---- */
  const fx = particles(stage, atlas);
  const { air, glow, speck } = fx;

  // Every open end above the hall, and how far its light falls.
  const ends = [...world.pipes].filter(([, p]) => p.ends).map(([id]) => world.where(id)).filter(([, y]) => y < DEEP + 8).map(([x, y, z]) => { let low = y; while (world.open(x, low - 1, z) && low > 1) low--; return [x + 0.5, y, z + 0.5, low]; }).filter(([, y, , low]) => y - low > 4);
  const beams = (time) => sunbeams(ends, fx, light, now.mode === 'day' ? 1 : now.mode === 'night' ? 0.55 : 0.2 + now.flash * 1.6, time);
  const pouring = (time) => sandfalls(world, world.falls, fx, litBy, time);

  /* ---- who lives here ---- */
  const draw = (mob, clip, t, feet, yaw, { size = 1, skin = 0, tint, hidden } = {}) => mob.draw(mob.pose(clip, t, place(feet, yaw, size), { hidden }), skin, tint ?? lit([feet[0], feet[1] + 6, feet[2]]));
  const heading = (dx, dz) => Math.atan2(dx, dz) / RAD;
  const level = (x, z) => { let s = 0; for (const a of [-0.5, 0, 0.5]) for (const b of [-0.5, 0, 0.5]) s += world.ground(x + a, z + b); return s / 9; };
  /** The first dry place from the middle of the pool towards an angle. */
  const shore = (degrees, more = 0) => {
    const [dx, dz] = [Math.sin(degrees * RAD), Math.cos(degrees * RAD)];
    let far = 2;
    while (far < 20 && world.pool(Math.floor(POOL.x + 0.5 + dx * far), Math.floor(POOL.z + 0.5 + dz * far)) < 1) far += 0.25;
    far += 0.45 + more;
    return [POOL.x + 0.5 + dx * far, POOL.z + 0.5 + dz * far];
  };
  const FLOCK = [[8, 'drink', 0, 0], [22, 'idle', 0.9, 1], [-14, 'drink', 0, 1], [38, 'walk', 2.4, 0], [64, 'drink', 0, 0], [-60, 'idle', 0.5, 1], [150, 'drink', 0, 0]].map(([a, clip, more, skin]) => { const [x, z] = shore(a, more); return { at: [x * 16, world.ground(x, z) * 16, z * 16], yaw: clip === 'drink' ? a + 180 : a + 70, clip, skin }; });
  const BATH = [[-2, 1.7, 0], [28, 1.4, 1]].map(([a, back, skin]) => { const [x, z] = shore(a, -back); return { at: [x * 16, (POOL.y + 0.62) * 16, z * 16], yaw: a + 120, skin }; });
  const NIGHTLY = [[31, 47, 3.2, 1], [50.5, 45.5, 2.6, -1], [36, 50, 4, 1]];
  const NAPS = [[34.6, 42.2, 40], [48.6, 42.4, -50]];
  function inhabitants(time) {
    const night = now.dark > 0.5;
    if (!night) {
      for (const { at, yaw, clip, skin } of FLOCK) {
        if (clip !== 'walk') draw(grouse, clip, time + at[0], at, yaw, { skin });
        else { const s = Math.sin(time * 0.35) * 1.3; const side = [Math.cos((yaw - 70) * RAD), -Math.sin((yaw - 70) * RAD)]; const [x, z] = [at[0] / 16 + side[0] * s, at[2] / 16 + side[1] * s]; draw(grouse, 'walk', time, [x * 16, level(x, z) * 16, z * 16], heading(...side) + (Math.cos(time * 0.35) < 0 ? 180 : 0), { skin }); }
      }
      for (const { at, yaw, skin } of BATH) draw(grouse, 'soak', time + yaw, [at[0], at[1] + Math.sin(time * 2 + yaw) * 0.4, at[2]], yaw, { skin });
      for (let i = 0; i < 3; i++) {
        const a = time * 0.42 + i * 0.5;
        const p = [(42 + Math.sin(a) * (15 - i)) * 16, (DEEP - 13 + Math.sin(a * 2 + i) * 1.4 - i * 0.7) * 16, (35 + Math.cos(a) * (11 - i)) * 16];
        draw(grouse, (time + i * 1.7) % 5 < 3.2 ? 'fly' : 'glide', time + i * 0.13, p, heading(Math.cos(a) * 15, -Math.sin(a) * 11), { skin: i % 2 });
      }
      for (const [x, z, yaw] of NAPS) draw(jerboa, 'sleep', time + x, [x * 16, world.ground(x, z) * 16, z * 16], yaw);
      return;
    }
    NIGHTLY.forEach(([x, z, r, way], i) => {
      const a = way * time * (3.2 / r) * 0.9 + i;
      const p = [x + Math.sin(a) * r, z + Math.cos(a) * r];
      draw(jerboa, 'walk', time + i * 0.2, [p[0] * 16, level(...p) * 16, p[1] * 16], heading(way * Math.cos(a), way * -Math.sin(a)), { skin: i === 2 ? 1 : 0 });
    });
    draw(jerboa, 'dig', time, [44.5 * 16, world.ground(44.5, 47.5) * 16, 47.5 * 16], 40);
    draw(jerboa, 'idle', time, [40.6 * 16, world.ground(40.6, 46) * 16, 46 * 16], 15);
    for (let i = 0; i < 9; i++) {
      const s = time * (0.5 + rnd(i, 1) * 0.3) + i * 7;
      const at = (q) => [(POOL.x + Math.sin(q) * (4 + rnd(i, 2) * 7) + Math.sin(q * 2.3 + i) * 1.6) * 16, (POOL.y + 3 + rnd(i, 3) * 5 + Math.sin(q * 1.7) * 1.1) * 16, (POOL.z + 2 + Math.cos(q * 1.1) * (3 + rnd(i, 4) * 6)) * 16];
      const [p, q] = [at(s), at(s + 0.05)];
      draw(lacewing, 'fly', time + i * 0.07, p, heading(q[0] - p[0], q[2] - p[2]), { size: 0.85 });
    }
    // Fireflies stay close to their bushes.
    const bushes = world.things.filter(([name]) => name === 'firefly_bush');
    for (let i = 0; i < 90 && bushes.length; i++) {
      const [, x, y, z] = bushes[i % bushes.length];
      const p = [(x + 0.5) * 16 + Math.sin(time * 0.5 + i * 3) * (8 + rnd(i, 7) * 22), y * 16 + 10 + rnd(i, 8) * 26 + Math.sin(time * 0.9 + i) * 5, (z + 0.5) * 16 + Math.cos(time * 0.43 + i * 5) * (8 + rnd(i, 9) * 22)];
      speck(p, 0.7, [0.95, 1, 0.45, Math.max(0, Math.sin(time * 1.3 + i * 2)) * now.dark]);
    }
  }

  /* ---- the canyon and its messenger ---- */
  const LOOP = 11;
  const lane = (x) => canyonMiddle(x) + Math.sin(x * 0.5) * 0.5;
  const bed = (x) => { const z = Math.floor(lane(x)); return (world.bed.get(z * world.W + Math.floor(x)) ?? canyonFloor(x)) + 1; };
  const slide = (x) => canyonFloor(x) + 1;
  const carrier = (time) => { const f = (time % LOOP) / LOOP; const x = 74 - f * 56; return { f, x, p: [x * 16, (slide(x) + 2.4 + Math.sin(time * 1.6) * 0.35) * 16, lane(x) * 16] }; };
  const drops = Array.from({ length: 24 }, (_, i) => 73 - i * 2.3);
  function messenger(time) {
    const { f, x, p } = carrier(time);
    const q = carrier(time + 0.05).p;
    if (f < 0.97) draw(grouse, time % 3 < 2.2 ? 'fly' : 'glide', time, p, heading(q[0] - p[0], q[2] - p[2]), { size: 1.15 });
    // Wet spots: fresh behind the bird, and the last of the ones before.
    drops.forEach((s, i) => {
      const ago = x < s ? ((s - x) / 56) * LOOP : ((s - x + 56) / 56) * LOOP + 3;
      const fade = Math.max(0.28, 1 - ago / 13);
      const z = lane(s) + (rnd(i, 71) - 0.5) * 0.5;
      const [bx, bz] = [Math.floor(s) + 0.5, Math.floor(z) + 0.5];
      const y = (world.bed.get(Math.floor(bz) * world.W + Math.floor(bx)) ?? canyonFloor(s)) * 16 + 16.35;
      const c = litBy(world.shine([[Math.floor(bx), Math.floor(y / 16 + 0.1), Math.floor(bz)]]));
      const r = 5 + rnd(i, 72) * 2.6;
      air.quad([[bx * 16 - r, y, bz * 16 - r], [bx * 16 + r, y, bz * 16 - r], [bx * 16 + r, y, bz * 16 + r], [bx * 16 - r, y, bz * 16 + r]], uvOf('wet_spot'), [...c.map((v) => v * 0.72), fade]);
    });
    for (let i = 0; i < 26; i++) {
      const s = (time * 1.4 + i / 26) % 1;
      const was = carrier(time - s * 0.7);
      if (was.f > f) continue;
      const y = was.p[1] - 5 * (1 - s) - s * s * 60;
      if (y > slide(was.x) * 16) speck([was.p[0] + (rnd(i, 73) - 0.5) * 7, y, was.p[2] + (rnd(i, 74) - 0.5) * 7], 0.55, [0.55, 0.9, 1, 0.95]);
    }
  }

  /* ---- a lake that is not there ---- */
  const LIE = { x: 33, z: 9 };
  LIE.y = Math.max(...Array.from({ length: 13 * 9 }, (_, i) => DUNES(LIE.x - 6 + (i % 13), LIE.z - 4 + Math.floor(i / 13)))) + 1.1;
  /** Water and palms in the heat over the sand. They fade when somebody comes closer. */
  function mirage(time, eye) {
    const away = Math.hypot(eye[0] / 16 - LIE.x, eye[2] / 16 - LIE.z);
    const strong = ease((away - 14) / 14) * (now.mode === 'day' ? 1 : 0) * (0.86 + 0.14 * Math.sin(time * 1.3));
    if (strong < 0.02) return;
    const shake = (y) => (Math.sin(y * 1.9 + time * 4.2) * 1.5 + Math.sin(y * 0.8 - time * 2.7) * 1.8);
    for (let z = -4; z <= 4; z++) for (let x = -7; x <= 7; x++) {
      const far = Math.hypot(x / 7.2, z / 4.2);
      if (far > 1) continue;
      const at = [(LIE.x + x) * 16 + shake(z * 3), LIE.y * 16, (LIE.z + z) * 16];
      air.quad(sideOf([at[0], at[1] - 1, at[2]], [at[0] + 16, at[1], at[2] + 16], 0), uvOf('water_still'), [0.62, 1, 1.12, strong * 0.95 * ease((1 - far) * 4)]);
    }
    for (const [px, pz, turn] of [[-4, -3, 0], [3, -4, 1], [6, 0, 2]])
      for (const [part, dx, dy, dz] of DATA.palm) {
        const [a, b] = [[dx, dz], [-dz, dx], [-dx, -dz]][turn];
        const y = LIE.y * 16 + dy * 16;
        const [x, z] = [(LIE.x + px + a) * 16 + shake(dy), (LIE.z + pz + b) * 16];
        const tile = { trunk: 'palm_bark', leaves: 'palm_leaves' }[part];
        if (tile) for (const side of [4, 2]) air.quad(sideOf([x, y, z], [x + 16, y + 16, z + 16], side), uvOf(tile), [...[0.92, 0.98, 1].map((v) => v * (side === 4 ? 1.05 : 0.85)), strong * 0.6]);
      }
  }

  /* ---- the funnel ---- */
  const step = { since: -100 };
  // Broken glass: a while of darkness, then a block at a time. Lightning melts it together at once.
  const heal = { grown: 0 };
  const healing = (time, dt) => {
    if (step.since < -50) return 0;
    heal.grown = fixed ? time - step.since : heal.grown + dt * (now.flash > 0.05 ? 20 : 1);
    return Math.min(HEALED, 1 + Math.floor(Math.max(0, heal.grown - 1.4) / 0.9));
  };
  const TOWARDS = [-0.5, 0.866];
  const pitYaw = heading(...TOWARDS);
  const low = PIT.y + 1 - PIT.deep;
  const den = [(PIT.x - TOWARDS[0] * 0.55) * 16, (low + 0.3) * 16, (PIT.z - TOWARDS[1] * 0.55) * 16];
  const slopeAt = (far) => PIT.y + 1 - PIT.deep * Math.min(1, 1.12 * Math.max(0, 1 - far / PIT.r));
  function trap(time) {
    const t = time - step.since;
    const inside = t >= 0 && t < 5.6;
    const calm = (time % 7) - 5;
    const [clip, at] = inside ? (t > 3.5 ? ['bite', t - 3.5] : t > 1.2 && t < 3.2 ? ['toss', t - 1.2] : ['lurk', time]) : calm > 0 ? ['toss', calm % 1] : ['lurk', time];
    draw(antlion, clip, at, den, pitYaw, { size: 1.25, tint: lit([PIT.x * 16, (low + 1) * 16, PIT.z * 16]).map((v) => Math.min(1.25, v * 1.15)) });
    const c = litBy(world.shine([[Math.floor(PIT.x), Math.floor(low) + 1, Math.floor(PIT.z)]]));
    const sand = [0.9 * c[0], 0.83 * c[1], 0.64 * c[2]];
    // Sand creeps down all the time, and runs when somebody is on it.
    for (let i = 0; i < (inside ? 260 : 90); i++) {
      const speed = (inside ? 0.55 : 0.16) * (0.6 + rnd(i, 81));
      const f = (time * speed + rnd(i, 82)) % 1;
      const a = rnd(i, 83) * 6.28 + Math.floor(time * speed + rnd(i, 82)) * 2.1;
      const far = PIT.r * (1 - f * 0.86) * (0.75 + rnd(i, 84) * 0.25);
      speck([(PIT.x + Math.cos(a) * far) * 16, slopeAt(far) * 16 + 2.6, (PIT.z + Math.sin(a) * far) * 16], 0.8 + rnd(i, 85) * 0.7, [...sand.map((v) => v * (0.86 + rnd(i, 86) * 0.24)), Math.sin(f * Math.PI)]);
    }
    const throwing = clip === 'toss' ? (at % 1) - 0.4 : -1;
    if (throwing > 0) for (let i = 0; i < 70; i++) {
      const s = throwing + rnd(i, 87) * 0.12;
      const [vx, vy, vz] = [TOWARDS[0] * 90 + (rnd(i, 88) - 0.5) * 110, 120 + rnd(i, 89) * 80, TOWARDS[1] * 90 + (rnd(i, 90) - 0.5) * 110];
      speck([PIT.x * 16 + vx * s, (low + 1) * 16 + vy * s - 210 * s * s, PIT.z * 16 + vz * s], 0.9 + rnd(i, 91), [...sand, 1]);
    }
    draw(jerboa, 'idle', time + 1.2, [70.4 * 16, world.ground(70.4, 36.6) * 16, 36.6 * 16], heading(-6, 5));
  }
  /** What somebody sees who slides in: the slope pulls, then the jaws shut. */
  function sliding(t) {
    const far = t < 0.6 ? 7.6 - t * 1.4 : Math.max(1.5, 6.76 - 5.3 * ((t - 0.6) / 3) ** 1.35);
    const wobble = Math.sin(t * 9) * 0.05 * Math.min(1, t);
    const eye = [PIT.x + TOWARDS[0] * far + wobble, slopeAt(far) + 1.55 - ease((t - 2) / 1.6) * 0.5, PIT.z + TOWARDS[1] * far];
    const down = [PIT.x - TOWARDS[0] * 0.4, low + 0.7 + ease((t - 3.4) / 0.3) * 0.6, PIT.z - TOWARDS[1] * 0.4];
    return { eye: eye.map((v) => v * 16), at: down.map((v) => v * 16) };
  }

  /* ---- two tables ---- */
  const soft = [1, 0.99, 0.97];
  const benches = { herbs: [], mobs: [] };
  const labels = { herbs: [], mobs: [], cut: [] };
  const cube = (out, x, y, z, look) => SIX.forEach((n, side) => push(out, sideOf([x * 16, y * 16, z * 16 + FAR[2]], [x * 16 + 16, y * 16 + 16, z * 16 + 16 + FAR[2]], side), n, uvOf(look[side === 0 ? 0 : side === 1 ? 2 : 1] ?? look[0]), [...soft.map((v) => v * SHADES[side] * 0.95), 1]));
  for (let x = -3; x < 20; x++) for (let z = -4; z < 5; z++) cube(benches.mobs, x, -1, z, LOOKS.SAND), cube(benches.herbs, x, -1, z, LOOKS.SAND);
  // A table has light of its own, so what is on it takes only the base light, made as bright as day.
  const stand = (name, x, y, z, yaw = 0) => {
    const out = [];
    thing(out, name, [x * 16, y * 16, z * 16 + FAR[2]], [0, 0], yaw);
    for (let i = 0; i < out.length; i += STRIDE) { const k = out[i + 8] / (BASE[0] * 1.15); for (let j = 0; j < 3; j++) out[i + 8 + j] = soft[j] * k; out[i + 13] = out[i + 14] = out[i + 15] = 0; }
    for (const v of out) benches.herbs.push(v);
  };
  const name = (key, text, x, y, z) => labels[key].push([text, [x * 16, y * 16, z * 16 + FAR[2]]]);
  stand('palm_log', 0, 0, 0); stand('palm_log', 0, 1, 0); stand('palm_leaves', 0, 2, 0); stand('palm_leaves', 1, 2, 0); stand('palm_cluster', 1, 1, 0);
  name('herbs', 'Palma daktylowa z Food & Festivities', 1.6, 3.25, 0.5);
  stand('papyrus_stalk', 3.6, 0, 1.4); stand('papyrus_stalk', 3.6, 1, 1.4); stand('papyrus', 3.6, 2, 1.4); name('herbs', 'Papirus', 4.1, 3.05, 1.9);
  stand('prickly_pear', 5.4, 0, 2.2, 15); name('herbs', 'Opuncja', 5.9, 1.65, 2.7);
  stand('night_queen_shut', 7.2, 0, 2.4); name('herbs', 'Królowa nocy w dzień', 7.7, 1.5, 2.9);
  stand('night_queen_open', 9.2, 0, 2.4); name('herbs', 'i po zmroku', 9.7, 1.75, 2.9);
  stand('fulgurite_stub', 11.2, 0, 2.2); name('herbs', 'Fulguryt z pustyni', 11.7, 1.3, 2.7);
  [[13.2, 3, ['core', 'up', 'down', 'twig']], [13.2, 2, ['core', 'up', 'east']], [14.2, 2, ['core', 'west', 'down']], [14.2, 1, ['tip']]].forEach(([x, y, parts]) => parts.forEach((p) => stand('fulgurite_' + p, x, y, 0.6)));
  name('herbs', 'Fulguryt ze stropu', 14, 4.15, 1.1);
  cube(benches.herbs, 15, 0, 1, LOOKS.WET); cube(benches.herbs, 16, 0, 1, LOOKS.SPROUT); cube(benches.herbs, 17, 0, 1, LOOKS.LOOSE);
  name('herbs', 'Mokry, kiełkujący i sypki piasek', 16.4, 1.5, 1.6);
  const tables = { herbs: stage.mesh(benches.herbs), mobs: stage.mesh(benches.mobs) };
  const CAST = [
    [grouse, 'Stepówka', 0, 1.2, 0, 28, { idle: 'idle', move: 'walk', act: 'drink' }],
    [grouse, 'w locie', 1.9, 2.15, 0, 28, { idle: 'fly', move: 'fly', act: 'glide' }],
    [jerboa, 'Skoczek', 3.8, 1.6, 0, 24, { idle: 'idle', move: 'walk', act: 'dig' }],
    [antlion, 'Mrówkolew', 6.7, 1.15, 0, 38, { idle: 'idle', move: 'walk', act: 'bite' }],
    [lacewing, 'Dorosły mrówkolew', 9.4, 1.95, 0, 26, { idle: 'idle', move: 'fly', act: 'fly' }],
  ];
  for (const [, text, x, y] of CAST) name('mobs', text, x, y, 0.5);
  const parade = { act: 'idle', since: 0 };
  function mobTable(time) {
    CAST.forEach(([mob, , x, , skin, yaw, clips], i) => {
      const clip = clips[parade.act];
      const { loop, length } = mob.model.clips[clip];
      const t = time - parade.since;
      const high = i === 1 || (mob === lacewing && clip === 'fly') ? 1 : 0;
      draw(mob, clip, loop ? t + i * 0.2 : t % (length + 0.9), [x * 16, high * 16, FAR[2] + (mob === antlion ? 2 : 10)], yaw, { skin, tint: soft });
    });
  }
  for (const [text, y] of [['Y 64', 64], ['Y 50', 50], ['Y 0', 0], ['Y −30', -30]]) labels.cut.push([text, [-5 * 16, (y + DEEP) * 16 + 14, CUT * 16], y]);
  labels.cut.push(['Pustynia', [22 * 16, (DEEP + 69) * 16, CUT * 16]], ['Kanion', [40 * 16, (DEEP + 42) * 16, CUT * 16]], ['Oaza', [62 * 16, (DEEP - 8) * 16, CUT * 16]]);

  /* ---- the camera ---- */
  const cam = { yaw: 0, pitch: 0, dist: 0, at: [0, 0, 0], fov: 50 };
  let view = VIEWS[fixed?.view] ? fixed.view : 'oasis';
  const aim = (v) => {
    if (v.follow) { const [a, b] = [69, 56]; v = { ...v, eye: [a, slide(a) + 3.6 - DEEP, lane(a)], at: [b, slide(b) + 2.6 - DEEP, lane(b)] }; }
    const { eye, at, fov, table, far } = v;
    const d = eye.map((c, i) => c - at[i]);
    cam.dist = Math.hypot(...d) * 16;
    cam.yaw = Math.atan2(d[0], d[2]);
    cam.pitch = Math.asin(d[1] / Math.hypot(...d));
    cam.at = at.map((c, i) => (c + (i === 1 && !table && !far ? DEEP : 0)) * 16 + (table || far ? FAR[i] : 0));
    cam.fov = fov;
  };
  aim({ ...VIEWS[view], ...fixed?.cam, ...(fixed?.cam && { follow: false }) });
  const tags = Object.fromEntries(Object.entries(labels).map(([key, list]) => [key, list.map(([text]) => { const e = Object.assign(document.createElement('span'), { className: 'label', textContent: text, hidden: true }); canvas.parentElement.append(e); return e; })]));

  function frame(time, dt = 0) {
    light = daytime(time, dt);
    const ratio = fixed ? 1 : Math.min(2, devicePixelRatio);
    const [w, h] = [Math.round(canvas.clientWidth * ratio), Math.round(canvas.clientHeight * ratio)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    let eye = [cam.at[0] + Math.sin(cam.yaw) * Math.cos(cam.pitch) * cam.dist, cam.at[1] + Math.sin(cam.pitch) * cam.dist, cam.at[2] + Math.cos(cam.yaw) * Math.cos(cam.pitch) * cam.dist];
    let { at, fov } = cam;
    const { table } = VIEWS[view];
    const slip = time - step.since;
    const sliding1 = view === 'pit' && slip >= 0 && slip < 4.6;
    if (sliding1) ({ eye, at } = sliding(slip)), (fov = 72);
    // The same width fits on every screen.
    const wide = 1.7;
    fov = w / h > wide ? fov : Math.min(100, (2 * Math.atan((Math.tan((fov * RAD) / 2) * wide * h) / w)) / RAD);
    const outside = ['cut', 'desert', 'rooms'].includes(view);
    const back = now.flash && !table ? (outside ? now.air : now.fog).map((v, i) => v + now.flash * [0.16, 0.18, 0.24][i]) : outside ? now.air : now.fog;
    const reach = { cut: [1e5, 2e5], rooms: [1e5, 2e5], desert: [260, 760], canyon: [300, 1100] }[view] ?? [420, 1700];
    stage.begin({ eye, at, fov, time, fog: table ? [0.3, 0.25, 0.2] : back, far: table ? [1e5, 2e5] : reach });
    stage.lights({ ...light, pools: view === 'oasis' || view === 'pit' ? [[(POOL.x + 0.5) * 16, (POOL.y + 0.9) * 16, (POOL.z + 0.5) * 16, 420]] : [] });
    fx.face(eye, at);
    const lens = M.mul(M.lens(fov, w / h, 2, 4000), M.look(eye, at));
    for (const [key, list] of Object.entries(tags)) list.forEach((e, i) => {
      e.hidden = key !== view;
      if (e.hidden) return;
      const p = [...labels[key][i][1], 1];
      const c = [0, 1, 3].map((r) => lens[r] * p[0] + lens[4 + r] * p[1] + lens[8 + r] * p[2] + lens[12 + r]);
      e.style.transform = `translate(${((c[0] / c[2] + 1) / 2) * canvas.clientWidth}px,${((1 - c[1] / c[2]) / 2) * canvas.clientHeight}px) translate(-50%,-100%)`;
    });
    grit.style.opacity = view === 'pit' && slip > 3.8 && slip < 5.6 ? Math.min(ease((slip - 3.86) / 0.25), 1 - ease((slip - 4.7) / 0.8)) : 0;
    if (table) {
      stage.draw(tables[view], 1, atlas);
      if (view === 'mobs') mobTable(time);
      return;
    }
    const { solid, water } = place3d(view === 'cut' ? 'cut' : view === 'rooms' ? 'rooms' + healing(time, dt) : 'all');
    stage.draw(solid, 1, atlas);
    if (view === 'rooms') return;
    if (view !== 'cut') {
      stage.draw(queens[now.dark > 0.5 ? 'open' : 'shut'], 1, atlas);
      if (view === 'canyon') messenger(time);
      else if (view !== 'desert') inhabitants(time), trap(time);
    } else for (const [, , y] of labels.cut) if (y !== undefined) air.quad([[-8, 0.12], [-0.6, 0.12], [-0.6, -0.12], [-8, -0.12]].map(([x, b]) => [x * 16, (y + DEEP + b) * 16, CUT * 16]), uvOf('blank'), [1, 1, 1, 0.9]);
    if (water) stage.draw(water, 2, atlas);
    if (view === 'desert') mirage(time, eye);
    else beams(time);
    if (view !== 'cut') pouring(time);
    glow.draw({ add: true });
    air.draw();
  }
  const act = (key, time) => {
    if (view === 'mobs') [parade.act, parade.since] = [key, time];
    else (step.since = time), (heal.grown = 0);
  };
  if (fixed) {
    if (fixed.act) act(fixed.act, 0);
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
    const clock = group('row time', 'Pora', ...Object.values(times));
    const show = (key, keep) => {
      view = key;
      const v = VIEWS[key];
      step.since = -100;
      if (!keep) aim(v);
      press(tabs, key);
      text.textContent = v.text;
      clock.hidden = !!v.table;
      clock.style.display = v.table ? 'none' : '';
      acts.replaceChildren(...Object.entries(v.acts ?? {}).map(([k, label]) => button(label, () => act(k, time))));
    };
    const tabs = Object.fromEntries(Object.entries(VIEWS).map(([key, v]) => [key, button(v.name, () => show(key))]));
    document.body.append(make('div', { className: 'panel' }, group('row', 'Miejsce', ...Object.values(tabs)), make('div', { className: 'about' }, text, acts, clock)));
    press(times, now.mode);
    const since = step.since;
    show(view, !!fixed);
    if (fixed) step.since = since;
  }
  panel();
  frame(0);
  document.querySelector('.wait').remove();
  const held = new Map();
  let pinch = 0;
  canvas.onpointerdown = (e) => (canvas.setPointerCapture(e.pointerId), held.set(e.pointerId, [e.clientX, e.clientY]));
  canvas.onpointerup = canvas.onpointercancel = (e) => (held.delete(e.pointerId), (pinch = 0));
  const zoom = (by) => (cam.dist = Math.min(view === 'cut' ? 3400 : 900, Math.max(40, cam.dist * by)));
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
