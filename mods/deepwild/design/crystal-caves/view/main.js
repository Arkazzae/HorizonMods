// The page: the hanging forest over its lake, and how a tree of it grows. `#{"view":"hall","t":3}` stops it for a
// picture; `act` presses a button first.
const VIEWS = {
  hall: { name: 'Jaskinia', eye: [72, 13, 104], at: [69, 20, 60], fov: 80, text: 'Las rośnie ze stropu, korzeniami do góry. Spójrz w jezioro: w odbiciu drzewa stoją normalnie.', acts: { flip: 'Stań na głowie' } },
  tree: { name: 'Wielkie drzewo', eye: [88, 12, 92], at: [70, 27, 60], fov: 66, text: 'Największa wiśnia wisi nad środkiem jeziora. Z jej korony cały czas sypią się odłamki, tak jak płatki.', acts: { shower: 'Potrząśnij drzewem' } },
  noon: { name: 'Tęcza w południe', eye: [75, 17.5, 107], at: [66, 25.5, 61], fov: 74, text: 'Raz na dobę słońce zagląda kominem prosto w wielką wiśnię, a drzewo działa jak pryzmat. Na jeziorze staje krąg tęczy, a po ścianach wędrują tęczowe plamki.', acts: { dawn: 'Puść od rana', ring: 'Krąg z góry' } },
  color: { name: 'Kolorowe światło', table: true, eye: [41, 11, 27.5], at: [14.2, 7.2, 6.4], fov: 35, text: 'Kryształy barwią światło lampy. Ułóż z nich obrazek, postaw za nim lampę i masz rzutnik na całą ścianę.', acts: { picture: 'Zmień obrazek', swing: 'Rozhuśtaj lampę', close: 'Przysuń lampę' } },
  sloth: { name: 'Leniwiec', eye: [91.4, 13.2, 69.2], at: [97.1, 15.7, 62.6], fov: 50, text: 'Leniwiec mieszka pod koronami i zjada kryształy. Potem rosną mu na grzbiecie w tym samym kolorze, więc z daleka wygląda jak kawałek drzewa.', acts: { brush: 'Wyczesz pędzlem', feed: 'Nakarm innym kolorem', wave: 'Pomachaj' } },
  near: { name: 'Leniwiec z bliska', table: true, eye: [12.4, 1.5, 11.6], at: [7.6, 1.75, 2.6], fov: 28, text: 'Kryształy na grzbiecie mają kolor drzewa, na którym żeruje. Młode jedzie na brzuchu mamy.', acts: { idle: 'Wisi', climb: 'Idzie', eat: 'Je', brush: 'Wyczesz', wave: 'Macha' } },
  outfit: { name: 'Strój leniwca', table: true, eye: [7.4, 2.75, 13.4], at: [4.35, 2.55, 3.9], fov: 24, text: 'Siedem części do Garderoby. Kolor kryształów zmieniasz odłamkiem. W całym komplecie leniwce biorą cię za swojego i machają.', slots: true, acts: { tint: 'Zmień kolor', back: 'Pokaż plecy', walk: 'Przejdź się' } },
  cookie: { name: 'Ciastko-geoda', table: true, eye: [9.5, 3.75, 10], at: [8.5, 2.24, 7.5], fov: 24, text: 'Z wierzchu piernik z lukrem, w środku cukrowe kryształy w trzech kolorach. Po zjedzeniu przez 10 sekund widzisz rudy przez ściany.', acts: { crack: 'Przełam', eat: 'Zjedz', bake: 'Upiecz nowe' } },
  shelves: { name: 'Tarasy', eye: [84, 33, 84], at: [105, 21, 60], fov: 62, text: 'Miodowe akacje są płaskie od góry. Chodzisz po ich koronach jak po tarasach, wysoko nad wodą.' },
  gems: { name: 'Zatopione', eye: [41.5, 14.2, 92.5], at: [40.5, 12.2, 107], fov: 52, text: 'Przezroczyste kryształy urosły wokół czegoś: rudy, starych kości, czyjejś skrytki. Rozbij i zobacz.', acts: { smash: 'Rozbij kryształ' } },
  tunnel: { name: 'Wejście', eye: [61, 13.4, 138], at: [63, 17, 100], fov: 70, text: 'Idziesz ciasnym fioletowym tunelem, a na końcu otwiera się cała hala.' },
  grow: { name: 'Sadzonki', table: true, eye: [23, 10.5, 43], at: [23, 11.6, 8], fov: 38, text: 'Sadzonkę sadzisz na suficie i drzewo rośnie w dół. Każdy kolor ma swój kształt: świerk, wiśnia, akacja.', acts: { grow: 'Urośnij' } },
};
(async () => {
  const canvas = document.getElementById('c');
  const stage = new Stage(canvas, LIT);
  const { gl } = stage;
  const asked = decodeURIComponent(location.hash.slice(1));
  const fixed = asked.startsWith('{') ? JSON.parse(asked) : null;

  /* ---- pictures ---- */
  const sheet = Object.assign(document.createElement('canvas'), { width: NAMES.length * 32, height: 32 });
  const pen = sheet.getContext('2d');
  pen.imageSmoothingEnabled = false;
  await Promise.all(Object.entries(DATA.tiles).map(async ([name, url]) => {
    const img = new Image();
    img.src = url;
    await img.decode();
    pen.drawImage(img, 0, 0, img.width, img.width, TILE[name] * 32, 0, 32, 32);
  }));
  pen.fillStyle = '#fff';
  pen.fillRect(TILE.blank * 32, 0, 32, 32);
  for (let u = 0; u < 32; u++) for (let v = 0; v < 32; v++) {
    const far = Math.hypot(u - 15.5, v - 15.5) / 16;
    pen.fillStyle = `rgba(255,255,255,${Math.max(0, 1 - far) ** 1.6})`;
    pen.fillRect(TILE.puff * 32 + u, v, 1, 1);
    pen.fillStyle = '#fff';
    // A ring on the water and a chip of crystal, in pixels of the game.
    const step = Math.hypot((u >> 1) - 7.5, (v >> 1) - 7.5);
    if (step > 6 && step < 7.6) pen.fillRect(TILE.ring * 32 + u, v, 1, 1);
    pen.fillStyle = `rgba(255,255,255,${(1 - Math.abs(u - 15.5) / 16) ** 1.7})`;
    pen.fillRect(TILE.beam * 32 + u, v, 1, 1);
    pen.fillStyle = '#fff';
    if (Math.abs((u >> 1) - 7.5) * 1.7 + Math.abs((v >> 1) - 7.5) < 8) pen.fillRect(TILE.shard * 32 + u, v, 1, 1);
  }
  const atlas = await stage.texture(sheet.toDataURL());
  // Far blocks would glitter without smaller pictures. Tiles start at multiples of 32, so four halvings keep them apart.
  gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST_MIPMAP_LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAX_LOD, 4);
  const skin = await stage.texture(DATA.skin);
  const sloth = await new Mob(stage, DATA.sloth).load();

  /* ---- the hall ---- */
  const hall = new Hall();
  const solid = stage.mesh(build(hall, { wet: true }));
  const clear = ({ data, parts }) => ({ ...stage.mesh(data), parts });
  const glass = clear(build(hall, { wet: true, glass: true }));
  const gems = hall.gems.map((g) => ({ ...g, mesh: stage.mesh(shell(g)), since: -100 }));
  const shelf = hall.shelves[0];
  const people = [[58.5, LAKE + 1, 94], [shelf[0] - 2, shelf[1] + 1, shelf[2] + 2], [44.6, LAKE + 1, 105.5]].map(([x, y, z]) => {
    const f = [Math.floor(x), Math.floor(z)];
    let top = y;
    while (!hall.open(f[0], top, f[1])) top++;
    return stage.mesh(person([x, top, z], hall.shine([[f[0], top + 1, f[1]]]).map((v) => Math.min(1.1, v + 0.18))));
  });
  const lake = new Bag();
  for (let x = 0; x < hall.w; x += 4) for (let z = 0; z < hall.l; z += 4) {
    const wet = [0, 1, 2, 3].some((a) => [0, 1, 2, 3].some((b) => hall.open(x + a, LAKE, z + b)));
    if (wet) lake.quad([[x, z], [x + 4, z], [x + 4, z + 4], [x, z + 4]].map(([a, b]) => [a * 16, WATER * 16, b * 16]), SIX[0], uvOf('blank'), [0.05, 0.07, 0.15, 1]);
  }
  const MIRROR = new Float32Array([1, 0, 0, 0, 0, -1, 0, 0, 0, 0, 1, 0, 0, 2 * WATER * 16, 0, 1]);

  /* ---- noon ---- */
  gl.uniform1i(stage.at.grid, 2);
  gl.uniform1i(stage.at.rainbow, 3);
  const cave = gridOf(stage, hall);
  bowOf(stage);
  const shells = stage.mesh(shafts());
  const sky = (() => {
    const [x, z, y] = [SHAFT.x * 16, SHAFT.z * 16, (hall.h - 0.1) * 16];
    const bag = new Bag();
    bag.quad([[x - 56, y, z - 56], [x + 56, y, z - 56], [x + 56, y, z + 56], [x - 56, y, z + 56]], SIX[1], uvOf('blank'), [0.72, 0.9, 1.15, 1]);
    return stage.mesh(bag.full);
  })();
  const ray = stage.mesh(new Float32Array(8 * 4 * STRIDE), true);
  const rayBuffer = new Float32Array(8 * 4 * STRIDE);
  const day = { since: 0, high: false };
  /** Where the sun stands. It comes from the east, and only near noon it looks down the shaft at the tree. */
  const dayAt = (time) => {
    const t = Math.max(0, time - day.since);
    const tilt = t < 10 ? 31 * (1 - ease(t / 10)) : 1.2 * Math.sin((t - 10) * 0.15);
    const sun = [-Math.sin(tilt * RAD), -Math.cos(tilt * RAD), 0];
    // The higher end of the shaft cuts off more of a slanted beam.
    const wide = SHAFT.r - (Math.abs(Math.tan(tilt * RAD)) * (hall.h - SHAFT.low)) / 2;
    const p = [SHAFT.x, SHAFT.low, SHAFT.z];
    for (let i = 0; i < 400 && p[1] > WATER && hall.open(...p.map(Math.floor)); i++) p.forEach((v, k) => (p[k] = v + sun[k] * 0.2));
    return { tilt, sun, wide: Math.max(0, wide), hit: p, bow: ease((8 - Math.abs(tilt)) / 6.5), hour: 12 - tilt / 15 };
  };
  const clock = Object.assign(document.createElement('span'), { className: 'label clock', hidden: true });
  canvas.parentElement.append(clock);

  /* ---- the lamp ---- */
  const DARK = [0.2, 0.19, 0.27];
  const booths = PICTURES.map((rows) => {
    const room = new Booth(rows);
    return { room, grid: gridOf(stage, room), solid: stage.mesh(build(room, { soft: DARK })), panes: clear(build(room, { soft: DARK, glass: true })) };
  });
  const CHAIN = 64;
  const lampMesh = stage.mesh(lantern(CHAIN));
  const watcher = stage.mesh(person([23, 1, 8.5], [0.42, 0.4, 0.5]));
  const cone = stage.mesh(new Float32Array(64 * 16 * STRIDE), true);
  const coneBuffer = new Float32Array(64 * 16 * STRIDE);
  const lampState = { picture: 0, since: -100, close: false, z: 22 };

  /* ---- three small trees ---- */
  const nursery = new Nursery();
  const soft = [0.98, 0.97, 1];
  const roof = stage.mesh(build(nursery, { soft, only: (v) => v < BARK }));
  const layers = Array.from({ length: 22 }, (_, i) => {
    const part = { soft, keep: (y) => y === 21 - i, only: (v) => v >= BARK };
    return [stage.mesh(build(nursery, part)), clear(build(nursery, { ...part, glass: true }))];
  });
  const young = (() => {
    const bag = new Bag();
    nursery.spots.forEach(([x, z], i) => sprout(bag, HUES[i] + '_sapling', [x, 21, z], 0, [1.05, 1.05, 1.05, 1]));
    return stage.mesh(bag.full);
  })();
  const plot = { since: fixed?.act === 'grow' ? 0 : -100 };
  const TAGS = [['Ametystowy świerk', 8], ['Różana wiśnia', 23], ['Miodowa akacja', 38]];
  const tags = TAGS.map(([text]) => { const e = Object.assign(document.createElement('span'), { className: 'label', textContent: text, hidden: true }); canvas.parentElement.append(e); return e; });

  /* ---- the sloths ---- */
  const perch = new Perch();
  const stand3 = [stage.mesh(build(perch, { soft })), clear(build(perch, { soft, glass: true })), stage.mesh(perch.rods(soft))];
  const GEMS = DATA.gems;
  const SECONDS = Object.fromEntries(Object.entries(sloth.model.clips).map(([k, c]) => [k, c.length]));
  const drawSloth = (clip, t, at, yaw, hue, { baby = false, bare = false, light = [1, 1, 1], next } = {}) => {
    const put = place(at, yaw);
    const hidden = [...(baby ? [] : ['baby']), ...(bare ? GEMS : [])];
    if (next !== undefined) sloth.draw(sloth.pose(clip, t, put, { hidden: [...hidden, ...GEMS] }), next, light);
    sloth.draw(sloth.pose(clip, t, put, { hidden: next === undefined ? hidden : [...hidden, 'snack'] }), hue, light);
  };
  /** Runs what a button asks for, step by step: `[clip, seconds, more]`. */
  const PLANS = {
    brush: [['brush', SECONDS.brush], ['idle', 3.2, { bare: true }], ['grow', SECONDS.grow]],
    wave: [['wave', SECONDS.wave]],
    eat: [['eat', SECONDS.eat]],
    feed: [['eat', SECONDS.eat, { feed: true }], ['grow', SECONDS.grow, { fed: true }]],
  };
  const now = (state, time) => {
    let t = time - state.since;
    for (const [clip, long, more = {}] of PLANS[state.act] ?? []) {
      if (t < long) return { clip, t, ...more };
      t -= long;
    }
    return null;
  };
  const wild = { act: '', since: -100, hue: 2, angle: 2.2, last: 0 };
  // Left alone, it looks around, moves on a little, eats and moves on again.
  const DAY = [['idle', 10], ['climb', 9.6], ['eat', 6], ['climb', 9.6]];
  const pops = [];
  const popped = new Set();
  /** Crystals come off the back while it is brushed. */
  const shed = (key, state, t, hue, time) => GEMS.forEach((bone, i) => {
    const id = [key, state.since, i].join();
    if (t < 0.75 + i * 0.28 || popped.has(id)) return;
    popped.add(id);
    const pivot = sloth.model.bones.find((b) => b.name === bone).pivot;
    pops.push({ at: sloth.point('body', [pivot[0], pivot[1] - 5, pivot[2]]), hue, since: time });
    if (pops.length > 40) pops.shift();
  });
  function wander(time) {
    const plan = now(wild, time);
    let doing = plan;
    if (!doing) {
      if (wild.act === 'feed') wild.hue = (wild.hue + 1) % 3;
      if (wild.act) [wild.act, wild.from] = ['', time];
      let t = (time - (wild.from ?? 0)) % DAY.reduce((n, [, s]) => n + s, 0);
      for (const [clip, s] of DAY) { if (t < s) { doing = { clip, t }; break; } t -= s; }
    }
    const { x, y, z, r } = hall.loop;
    // The claws hold on: it moves by exactly as much as its arms push.
    if (doing.clip === 'climb') wild.angle += (Math.max(0, time - wild.last) * 4.3) / (r * 16);
    wild.last = time;
    const a = wild.angle;
    const at = [(x + Math.cos(a) * r) * 16, y * 16, (z + Math.sin(a) * r) * 16];
    const next = (wild.hue + 1) % 3;
    const light = hall.shine([at.map((v, i) => Math.floor(v / 16) - (i === 1 ? 1 : 0))]).map((v) => 0.55 + v * 0.8);
    wild.show = () => drawSloth(doing.clip, doing.t, at, Math.atan2(-Math.sin(a), Math.cos(a)) / RAD, doing.fed ? next : wild.hue, { bare: doing.bare, light, next: doing.feed ? next : undefined });
    wild.show();
    if (doing.clip === 'brush') shed('wild', wild, doing.t, wild.hue, time);
  }
  const homes = hall.sloths.map((s) => ({ ...s, light: hall.shine([[Math.floor(s.at[0]), s.at[1] - 1, Math.floor(s.at[2])]]).map((v) => 0.55 + v * 0.8) }));
  const others = (time) => homes.forEach((s, i) => {
    const t = time + i * 3.7;
    const eats = Math.floor(t / 12) % 2;
    drawSloth(eats ? 'eat' : 'idle', t, s.at.map((v) => v * 16), s.yaw, s.hue, s);
  });
  const posing = { act: 'idle', since: 0 };
  function sloths(time) {
    perch.spots.forEach((x, hue) => {
      const late = time - hue * 0.5;
      const plan = PLANS[posing.act] ? now({ ...posing, since: posing.since + hue * 0.5 }, time) : null;
      const doing = plan && plan.t >= 0 ? plan : { clip: posing.act === 'climb' ? 'climb' : 'idle', t: late + hue * 2.1 + 10 };
      // On the spot, as if the branch moved under it.
      drawSloth(doing.clip, doing.t, [x * 16 + 8, 38, 40], 0, hue, { baby: hue === 1, bare: doing.bare });
      if (doing.clip === 'brush') shed('near' + hue, posing, doing.t, hue, time);
    });
  }

  /* ---- the outfit ---- */
  const grove = new Grove();
  const warm = [0.86, 0.83, 0.92];
  const scene = (room, tone, extra = []) => [stage.mesh(build(room, { soft: tone })), clear(build(room, { soft: tone, glass: true })), ...extra];
  const branch = new Bag();
  rod(branch, 0, [38, 66, 32], warm);
  const clearing = scene(grove, warm, [stage.mesh(branch.full)]);
  const wear = await new Mob(stage, DATA.wear).load();
  const body = stage.mesh(bodyOf(DATA.wear));
  const worn = new Set(Object.keys(DATA.outfit.pieces));
  const model = { hue: 0, back: false, walk: false, yaw: 24, full: -100, changed: -100 };
  function fitting(time) {
    stage.draw(clearing[0], 1, atlas);
    stage.draw(clearing[2], 1, atlas);
    const all = worn.size === Object.keys(DATA.outfit.pieces).length;
    // It waves as soon as the outfit is complete, and again every now and then.
    const t = (time - model.full) % 11;
    const greets = all && t < SECONDS.wave;
    drawSloth(greets ? 'wave' : 'idle', greets ? t : time, [40, 70, 62], 14, 0, { light: [1.1, 1.08, 1.12] });
    model.yaw += ((model.back ? 204 : 24) - model.yaw) * 0.08;
    const hop = Math.max(0, 1 - (time - model.changed) * 3);
    const hidden = Object.entries(DATA.outfit.pieces).flatMap(([name, p]) => (worn.has(name) ? [] : p.bones));
    const answers = greets && t > 2.6 && !model.back && !model.walk;
    const bones = wear.pose(model.walk ? 'walk' : answers ? 'wave' : 'idle', answers ? t - 2.6 : time, place([95, 16 + Math.sin(hop * Math.PI) * 1.5, 68], model.yaw, 0.9375), { hidden });
    const light = [1.12, 1.1, 1.14];
    stage.draw(body, 0, skin, { shine: skin, bones, ambient: light });
    wear.draw(bones, model.hue, light);
  }

  /* ---- the cookie ---- */
  const DUSK = [0.5, 0.48, 0.6];
  const pantry = new Pantry();
  const cellar = scene(pantry, DUSK);
  const cellarGrid = gridOf(stage, pantry);
  const plate = stage.mesh(dish(DATA.cookie.plate));
  const halves = [0, 1].map((side) => stage.mesh(halfCookie(side)));
  const eater = stage.mesh(person([4.2, 1, 7.4], [0.62, 0.6, 0.72]));
  const snack = { crack: -1, eat: -1, far: 0 };
  const TABLE = [136, 32, 120];
  const GLOW = [[0.45, 1, 0.98], [0.35, 1, 0.5], [1, 0.85, 0.25], [1, 0.3, 0.25]];
  const xray = stage.mesh(new Float32Array(700 * 4 * STRIDE), true);
  const xrayBuffer = new Float32Array(700 * 4 * STRIDE);
  const LAST = 10;
  const chews = [0.35, 0.95, 1.55];
  /** Ores shine through the rock: their pictures, and a line around each vein. The light spreads from the one who ate. */
  function seeOres(t) {
    const a = into(xrayBuffer, 700);
    for (const { what, cells } of pantry.veins) {
      const own = new Set(cells.map((c) => c.join()));
      const away = Math.hypot(cells[0][0] - 8, cells[0][1] - 2, 6);
      const on = ease((t - away * 0.07) * 2.5) * ease((LAST - t) / 0.8) * (0.86 + 0.14 * Math.sin(t * 5));
      if (on <= 0) continue;
      const glow = GLOW[what - ORE];
      for (const c of cells) SIX.forEach((n, side) => {
        const next = (d) => own.has(c.map((v, i) => v + d[i]).join());
        if (side === 1 || side === 5 || next(n)) return;
        const lo = c.map((v) => v * 16);
        a.quad(sideOf(lo, lo.map((v) => v + 16), side), LOOKS[what][0], [...glow.map((v) => 0.55 + v * 0.7), 0.62 * on]);
        // A side of the block is an edge of the vein when the vein doesn't go on there.
        SIX.forEach((m, k) => {
          if (k >> 1 === side >> 1 || next(m)) return;
          const [p, q] = [[...lo], lo.map((v) => v + 16)];
          if (m[k < 2 ? 1 : k < 4 ? 0 : 2] > 0) p[k < 2 ? 1 : k < 4 ? 0 : 2] += 15; else q[k < 2 ? 1 : k < 4 ? 0 : 2] -= 15;
          a.quad(sideOf(p, q, side), 'blank', [...glow, on]);
        });
      });
    }
    a.end();
    stage.update(xray, xrayBuffer);
    gl.disable(gl.DEPTH_TEST);
    stage.draw(xray, 3, atlas);
    gl.enable(gl.DEPTH_TEST);
  }
  const crumbs = (a, time) => {
    if (snack.crack >= 0) puffOf(a, time - snack.crack, 30, 401, [TINT[0], TINT[1], TINT[2], [1, 0.95, 0.85]], 0);
    if (snack.eat >= 0) chews.forEach((c, i) => puffOf(a, time - snack.eat - c, 22, 430 + i, [[0.77, 0.42, 0.2], [0.55, 0.27, 0.13], [1, 0.96, 0.88], TINT[i]], i === 0 ? -6 : 6));
  };
  const puffOf = (a, t, n, seed, colours, x) => {
    if (t < 0 || t > 1.1) return;
    for (let i = 0; i < n; i++) {
      const v = [rnd(i, seed) - 0.5, 0.35 + rnd(i, seed, 1) * 0.8, rnd(i, seed, 2) - 0.5];
      const p = [TABLE[0] + x + v[0] * t * 34, Math.max(TABLE[1] + 0.4, TABLE[1] + 5 + v[1] * t * 34 - t * t * 62), TABLE[2] + v[2] * t * 34];
      a.board(p, 0.42, 0.42, 'blank', [...colours[i % colours.length], Math.min(1, (1.1 - t) * 3)]);
    }
  };
  function tasting(time, eye) {
    const eaten = snack.eat < 0 ? -1 : time - snack.eat;
    const seen = eaten - 2;
    // The camera steps back from the table when the ores begin to shine, and returns when they fade.
    const far = seen > -0.6 && seen < LAST ? 1 : 0;
    if (far !== snack.far) [snack.far, snack.move] = [far, time];
    const g = ease((time - (snack.move ?? -9)) / 1.4);
    if (g < 1) {
      const [p, q] = [VIEWS.cookie, { eye: [10.6, 4.9, 19], at: [8.3, 3.7, 3], fov: 38 }];
      const f = far ? g : 1 - g;
      aim({ eye: p.eye.map((v, i) => mix(v, q.eye[i], f)), at: p.at.map((v, i) => mix(v, q.at[i], f)), fov: mix(p.fov, q.fov, f) });
    }
    if (seen > LAST + 0.6) [snack.eat, snack.crack] = [-1, -1];
    gl.uniform4fv(stage.at.lamp, [11, 6, 8.5, 1.15]);
    stage.draw(cellar[0], 1, atlas);
    stage.draw(eater, 1, skin);
    const put = (m, x, y, z, turn) => stage.draw(m, 1, atlas, { bones: M.bone([TABLE[0] + x, TABLE[1] + y, TABLE[2] + z], turn, [1, 1, 1]) });
    put(plate, 0, 0, 0, [0, 0, 0]);
    const open = snack.crack < 0 ? 0 : ease((time - snack.crack) / 0.7);
    const shiver = snack.crack >= 0 ? 0 : Math.max(0, Math.sin(time * 1.3) - 0.93) * 30 * Math.sin(time * 40);
    halves.forEach((m, side) => {
      const s = side ? 1 : -1;
      const gone = eaten >= chews[side ? 2 : 0];
      const bite = side && eaten >= chews[1] ? 0.72 : 1;
      if (gone) return;
      // Each half rolls onto its back, with the hollow towards whoever looks.
      const size = 0.8 * bite;
      const lean = M.bone([TABLE[0] + s * open * 4.2, TABLE[1] + 4.6 + open * 0.9 + Math.sin(open * Math.PI) * 2.5, TABLE[2] + open], [open * 40, 0, 0], [size, size, size]);
      const bones = M.mul(lean, M.bone([0, 0, 0], [0, 0, s * -84 * open + shiver], [1, 1, 1]));
      stage.draw(m, 1, atlas, { bones });
    });
    through(cellar[1], eye);
    if (seen > 0 && seen < LAST) seeOres(seen);
    const [right, up] = sides(eye, cam.at);
    const a = into(buffer, COUNT, right, up);
    crumbs(a, time);
    a.end();
    stage.update(air, buffer);
    stage.draw(air, 3, atlas);
    return seen > 0 && seen < LAST ? `Rudy widać jeszcze ${Math.ceil(LAST - seen)} s` : '';
  }

  /* ---- things in the air ---- */
  const COUNT = 1900;
  const air = stage.mesh(new Float32Array(COUNT * 4 * STRIDE), true);
  const buffer = new Float32Array(COUNT * 4 * STRIDE);
  const halo = stage.mesh(new Float32Array(80 * 4 * STRIDE), true);
  const glow = new Float32Array(80 * 4 * STRIDE);
  const TINT = [[0.8, 0.62, 1], [1, 0.74, 0.74], [1, 0.86, 0.5]];
  const landing = (x, y, z) => { while (y > LAKE && hall.open(x, y, z)) y--; return y <= LAKE ? { y: WATER * 16, wet: true } : { y: (y + 1) * 16, wet: false }; };
  const drops = Array.from({ length: 420 }, (_, i) => {
    const hue = i < 220 ? 1 : i % 2 ? 0 : 2;
    const list = hall.drip[hue];
    const [x, y, z] = list[Math.floor(rnd(i, 61) * list.length)];
    const from = [x * 16 + 2 + rnd(i, 62) * 12, y * 16, z * 16 + 2 + rnd(i, 63) * 12];
    const land = landing(x, y, z);
    return { hue, from, land, fall: (from[1] - land.y) / 62, wait: 3 + rnd(i, 64) * 16, phase: rnd(i, 65) * 40 };
  });
  const mother = hall.crowns[0];
  const under = hall.drip[1].filter(([x, , z]) => Math.hypot(x - mother.x, z - mother.z) < mother.r + 2);
  const rain = Array.from({ length: 420 }, (_, i) => {
    const [x, y, z] = under[Math.floor(rnd(i, 71) * under.length)];
    const from = [x * 16 + rnd(i, 72) * 16, y * 16 + 6, z * 16 + rnd(i, 73) * 16];
    const land = landing(x, y, z);
    return { hue: 1, from, land, fall: (from[1] - land.y) / 80, start: rnd(i, 74) * 2.6 };
  });
  const shower = { since: -100 };
  const UV = {};
  const sides = (eye, at) => {
    const back = eye.map((v, i) => v - at[i]);
    const len = Math.hypot(...back) || 1;
    const flat = Math.hypot(back[0], back[2]) || 1;
    const right = [back[2] / flat, 0, -back[0] / flat];
    const b = back.map((v) => v / len);
    return [right, [b[1] * right[2] - b[2] * right[1], b[2] * right[0] - b[0] * right[2], b[0] * right[1] - b[1] * right[0]]];
  };
  /** What the brush takes off. */
  const fly = (a, time) => {
    pops.forEach((p, k) => {
      const t = time - p.since;
      if (t < 0 || t > 2.2) return;
      for (let i = 0; i < 9; i++) {
        const j = i + k * 9;
        const v = [rnd(j, 41) - 0.5, rnd(j, 42) * 0.7, rnd(j, 43) - 0.5];
        const big = i < 2 ? 1.9 : 1;
        a.board(p.at.map((q, n) => q + v[n] * t * 34 - (n === 1 ? t * t * 38 : 0)), 0.6 * big, 1 * big, 'shard', [...TINT[p.hue], Math.min(1, (2.2 - t) * 2)]);
      }
    });
  };
  function brushed(time, eye, at) {
    const [right, up] = sides(eye, at);
    const a = into(buffer, COUNT, right, up);
    fly(a, time);
    a.end();
    stage.update(air, buffer);
  }
  const into = (target, limit, right, up) => {
      let n = 0;
      const quad = (corners, tile, tint) => {
        if (n >= limit) return;
        const uv = (UV[tile] ??= uvOf(tile));
        for (let k = 0; k < 4; k++) {
          const i = (n * 4 + k) * STRIDE;
          for (let j = 0; j < 3; j++) target[i + j] = corners[k][j];
          target[i + 6] = uv[k][0];
          target[i + 7] = uv[k][1];
          for (let j = 0; j < 4; j++) target[i + 8 + j] = tint[j];
        }
        n++;
      };
      const board = (p, w, h, tile, tint) => quad([[-1, 1], [1, 1], [1, -1], [-1, -1]].map(([a, b]) => p.map((v, i) => v + right[i] * a * w + up[i] * b * h)), tile, tint);
      return { quad, board, end: () => target.fill(0, n * 4 * STRIDE) };
  };
  function dust(time, eye, at) {
    const [right, up] = sides(eye, at);
    const a = into(buffer, COUNT, right, up);
    const chip = (d, i, t) => {
      if (t < 0) return;
      const c = TINT[d.hue];
      if (t < d.fall) {
        const sway = Math.sin(t * 1.3 + i) * 5;
        const w = 0.5 + Math.abs(Math.cos(t * 3 + i)) * (1 + rnd(i, 66));
        a.board([d.from[0] + sway, d.from[1] - (t / d.fall) * (d.from[1] - d.land.y), d.from[2] + Math.cos(t * 1.1 + i) * 5], w, 1.6 + rnd(i, 67) * 1.2, 'shard', [...c, Math.min(1, t * 3)]);
      } else if (d.land.wet && t < d.fall + 1.5) {
        const s = (t - d.fall) / 1.5;
        const r = 3 + s * 20;
        const x = d.from[0] + Math.sin(d.fall * 1.3 + i) * 5;
        const z = d.from[2] + Math.cos(d.fall * 1.1 + i) * 5;
        a.quad([[x - r, z - r], [x + r, z - r], [x + r, z + r], [x - r, z + r]].map(([p, q]) => [p, WATER * 16 + 0.6, q]), 'ring', [...c, (1 - s) * 0.45]);
      }
    };
    drops.forEach((d, i) => chip(d, i, (time + d.phase) % (d.fall + d.wait) - d.wait * 0.5));
    if (time - shower.since < 14) rain.forEach((d, i) => chip(d, i, time - shower.since - d.start));
    // Glitter hangs around the crowns.
    for (let i = 0; i < 420; i++) {
      const c = hall.crowns[i % hall.crowns.length];
      const angle = rnd(i, 51) * 6.28 + time * 0.03 * (rnd(i, 52) - 0.5);
      const far = Math.sqrt(rnd(i, 53)) * (c.r + 5);
      const y = c.y + (rnd(i, 54) - 0.55) * c.r * 2.4 + Math.sin(time * 0.3 + i) * 0.5;
      const flash = Math.max(0, Math.sin(time * (0.7 + rnd(i, 55)) + i * 1.7)) ** 4;
      if (flash > 0.02 && y > LAKE + 2) a.board([(c.x + Math.cos(angle) * far) * 16, y * 16, (c.z + Math.sin(angle) * far) * 16], 0.8 + flash, 0.8 + flash, 'shard', [...TINT[c.hue].map((v) => v * 0.5 + 0.5), flash * 0.9]);
    }
    fly(a, time);
    for (const g of gems) {
      const t = time - g.since;
      if (t < 0 || t > 1.6) continue;
      for (let i = 0; i < 150; i++) {
        const v = [rnd(i, 81) - 0.5, rnd(i, 82) * 0.9, rnd(i, 83) - 0.3];
        const p = g.at.map((q, k) => (q + (rnd(i, 84 + k) - 0.5) * [3, 5, 3][k]) * 16 + v[k] * t * 130 - (k === 1 ? t * t * 210 : 0));
        if (p[1] > (LAKE + 1) * 16) a.board(p, 1 + rnd(i, 87) * 2.2, 2 + rnd(i, 88) * 2.6, 'shard', [...TINT[g.hue], 1 - t / 1.6]);
      }
    }
    if (view === 'noon') {
      const { sun, wide, hit, bow } = dayAt(time);
      // Dust shines where the beam goes through it.
      const long = (hall.h - hit[1]) / -sun[1];
      for (let i = 0; i < 90 && wide > 0.2; i++) {
        const f = ((rnd(i, 341) + time * (0.004 + rnd(i, 342) * 0.01)) % 1) * long;
        const [angle, far] = [rnd(i, 343) * 6.28 + time * 0.1, Math.sqrt(rnd(i, 344)) * wide * 0.85];
        const p = [hit[0] - sun[0] * f + Math.cos(angle) * far, hit[1] - sun[1] * f, hit[2] + Math.sin(angle) * far];
        a.board(p.map((v) => v * 16), 0.9, 0.9, 'shard', [1, 0.95, 0.8, 0.35 + 0.5 * Math.sin(time * 1.4 + i) ** 2]);
      }
      const b = into(rayBuffer, 8, right, up);
      const top = hit.map((v, k) => v - sun[k] * long);
      const back = eye.map((v, k) => v - at[k]);
      const across = [sun[1] * back[2] - sun[2] * back[1], sun[2] * back[0] - sun[0] * back[2], sun[0] * back[1] - sun[1] * back[0]];
      const size = Math.hypot(...across);
      const deep = hit.map((v, k) => v + sun[k] * 1.5);
      for (const [w, v] of [[2.2, 0.24], [1.2, 0.24]]) {
        const side = across.map((q) => (q / size) * wide * w);
        const corner = (p, s) => p.map((q, k) => (q + side[k] * s) * 16);
        b.quad([corner(top, -1), corner(top, 1), corner(deep, 1), corner(deep, -1)], 'beam', [1, 0.95, 0.82, v]);
      }
      const shine = Math.min(1, wide / 1.4);
      b.board(hit.map((v) => v * 16), 150, 130, 'puff', [1, 0.86, 0.8, 0.17 * shine]);
      b.board(PRISM.map((v) => v * 16), 420, 330, 'puff', [1, 0.76, 0.8, 0.06 * bow]);
      b.end();
      stage.update(ray, rayBuffer);
    }
    a.end();
    stage.update(air, buffer);
    const h = into(glow, 80, right, up);
    for (const c of hall.crowns) h.board([c.x * 16, c.y * 16, c.z * 16], c.r * 46, c.r * 40, 'puff', [...LIGHT[c.hue].map((v) => v * 0.9), 0.11]);
    h.end();
    stage.update(halo, glow);
  }

  /* ---- the camera ---- */
  const cam = { yaw: 0, pitch: 0, dist: 0, at: [0, 0, 0], fov: 50, roll: 0, turn: 0 };
  let view = VIEWS[fixed?.view] ? fixed.view : 'hall';
  const aim = ({ eye, at, fov }) => {
    const d = eye.map((v, i) => v - at[i]);
    cam.dist = Math.hypot(...d) * 16;
    cam.yaw = Math.atan2(d[0], d[2]);
    cam.pitch = Math.asin(d[1] / Math.hypot(...d));
    cam.at = at.map((v) => v * 16);
    cam.fov = fov;
  };
  aim(VIEWS[view]);
  const eyeOf = () => {
    const eye = [cam.at[0] + Math.sin(cam.yaw) * Math.cos(cam.pitch) * cam.dist, cam.at[1] + Math.sin(cam.pitch) * cam.dist, cam.at[2] + Math.cos(cam.yaw) * Math.cos(cam.pitch) * cam.dist];
    if (!VIEWS[view].table) eye[1] = Math.max(eye[1], (WATER + 1.2) * 16);
    return eye;
  };

  function frame(time) {
    const ratio = fixed ? 1 : Math.min(2, devicePixelRatio);
    const [w, h] = [Math.round(canvas.clientWidth * ratio), Math.round(canvas.clientHeight * ratio)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    const eye = eyeOf();
    const { table } = VIEWS[view];
    // The same width fits on every screen.
    const wide = view === 'near' ? 2.3 : view === 'color' ? 2.2 : 1.7;
    const fov = w / h > wide ? cam.fov : Math.min(100, (2 * Math.atan((Math.tan((cam.fov * RAD) / 2) * wide * h) / w)) / RAD);
    cam.roll += (cam.turn - cam.roll) * 0.09;
    const look = M.mul(M.bone([0, 0, 0], [0, 0, cam.roll], [1, 1, 1]), M.look(eye, cam.at));
    stage.begin({ eye, at: cam.at, fov, time, fog: table ? [0.13, 0.12, 0.18] : [0.075, 0.06, 0.13], far: table ? [1e5, 2e5] : [700, 3000] });
    const from = (m) => gl.uniformMatrix4fv(stage.at.view, false, m);
    tags.forEach((e, i) => {
      e.hidden = view !== 'grow';
      if (e.hidden) return;
      const lens = M.mul(M.lens(fov, w / h, 2, 4000), look);
      const p = [(TAGS[i][1] + 0.5) * 16, 1.2 * 16, 8 * 16, 1];
      const c = [0, 1, 3].map((r) => lens[r] * p[0] + lens[4 + r] * p[1] + lens[8 + r] * p[2] + lens[12 + r]);
      e.style.transform = `translate(${((c[0] / c[2] + 1) / 2) * canvas.clientWidth}px,${((1 - c[1] / c[2]) / 2) * canvas.clientHeight}px) translate(-50%,-50%)`;
    });
    from(look);
    const noon = view === 'noon' ? dayAt(time) : null;
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_3D, view === 'color' ? booths[lampState.picture].grid : view === 'cookie' ? cellarGrid : cave);
    gl.uniform2fv(stage.at.noon, noon ? [noon.bow, noon.wide > 0 ? 1 : 0] : [0, 0]);
    gl.uniform3fv(stage.at.sun, noon ? noon.sun : [0, -1, 0]);
    gl.uniform1f(stage.at.dim, noon ? 0.88 - noon.bow * 0.24 : 1);
    gl.uniform1f(stage.at.sea, table ? -1e5 : WATER * 16);
    gl.uniform4fv(stage.at.lamp, [0, 0, 0, 0]);
    clock.hidden = !noon;
    if (noon) {
      const minutes = Math.round(noon.hour * 60);
      const text = Math.floor(minutes / 60) + ':' + String(minutes % 60).padStart(2, '0');
      if (clock.textContent !== text) clock.textContent = text;
    }
    if (view === 'color') return booth(time, eye);
    if (view === 'outfit') return fitting(time), through(clearing[1], eye);
    if (view === 'cookie') {
      const left = tasting(time, eye);
      clock.hidden = !left;
      if (left && clock.textContent !== left) clock.textContent = left;
      return;
    }
    if (view === 'near') {
      stage.draw(stand3[0], 1, atlas);
      stage.draw(stand3[2], 1, atlas);
      sloths(time);
      through(stand3[1], eye);
      brushed(time, eye, cam.at);
      stage.draw(air, 3, atlas);
      return;
    }
    if (table) {
      stage.draw(roof, 1, atlas);
      const t = time - plot.since;
      const grown = t > 9 ? 0 : t < 3 ? ease(t / 3) * 22 : 22;
      if (grown < 1) stage.draw(young, 1, atlas);
      else for (const k of [0, 1]) layers.slice(0, Math.floor(grown)).forEach((m) => (k ? through(m[1], eye) : stage.draw(m[0], 1, atlas)));
      return;
    }
    // Its place is needed before the air is filled, and it is drawn again with the rest.
    wander(time);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    dust(time, eye, cam.at);
    const world = (flipped, between) => {
      stage.draw(solid, 1, atlas);
      stage.draw(sky, 1, atlas);
      people.forEach((m) => stage.draw(m, 1, skin));
      others(time);
      wild.show();
      between?.();
      stage.draw(halo, 3, atlas, { add: true });
      through(glass, eye, flipped);
      gems.forEach((g) => time - g.since > 7 && through(g.mesh, eye, flipped));
      if (noon) {
        stage.draw(shells, 5, atlas, { bones: place(PRISM.map((v) => v * 16), time * 0.0035 * 360), power: noon.bow * mist(eye) });
        stage.draw(ray, 5, atlas);
      }
      stage.draw(air, 3, atlas);
    };
    // First the cave as the lake shows it, then the cave itself over it. The water in between only darkens the picture.
    from(M.mul(look, MIRROR));
    world(true);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    from(look);
    const steep = Math.max(0, (eye[1] - WATER * 16) / Math.hypot(...eye.map((v, i) => v - cam.at[i])));
    world(false, () => sea(0.24 + Math.min(0.4, steep * 0.6)));
  }
  /** From inside the cone its shells pile up, so they get thinner. */
  const mist = (eye) => {
    const d = eye.map((v, i) => v / 16 - PRISM[i]);
    const down = Math.acos(-d[1] / Math.hypot(...d)) / RAD;
    return 1 - 0.7 * ease((68 - down) / 8);
  };
  /** The lamp swings, and the picture on the wall swings the other way. */
  function booth(time, eye) {
    const { solid, panes, room } = booths[lampState.picture];
    const t = time - lampState.since;
    const push = t < 12 ? 17 * Math.exp(-t * 0.28) * Math.min(1, t * 2) : 0;
    const turn = [1.4 * Math.sin(time * 0.9), 0, 2 * Math.sin(time * 1.15) + push * Math.sin(t * 2.1)];
    lampState.z += ((lampState.close ? 18.5 : 22) - lampState.z) * 0.06;
    const hang = M.bone([HOOK[0] * 16, HOOK[1] * 16, lampState.z * 16], turn, [1, 1, 1]);
    const flame = go(hang, [0, -CHAIN, 0]).map((v) => v / 16);
    gl.uniform4fv(stage.at.lamp, [...flame, 3.6 + 0.08 * Math.sin(time * 9) * Math.sin(time * 5.3)]);
    stage.draw(solid, 1, atlas);
    stage.draw(watcher, 1, skin);
    stage.draw(lampMesh, 1, atlas, { bones: hang });
    through(panes, eye);
    beams(coneBuffer, room.panes, flame);
    stage.update(cone, coneBuffer);
    stage.draw(cone, 5, atlas);
    const [right, up] = sides(eye, cam.at);
    const b = into(rayBuffer, 8, right, up);
    b.board(flame.map((v) => v * 16), 40, 40, 'puff', [1, 0.72, 0.36, 0.38]);
    b.end();
    stage.update(ray, rayBuffer);
    stage.draw(ray, 5, atlas);
  }
  /** Draws crystal from far to near, without the sides that look away. A mirror turns the sides around. */
  function through(mesh, eye, flipped = false) {
    if (!mesh.count) return;
    gl.enable(gl.CULL_FACE);
    gl.cullFace(flipped ? gl.FRONT : gl.BACK);
    if (!mesh.parts) stage.draw(mesh, 3, atlas, { mark: 1 });
    else {
      const from = flipped ? [eye[0], 2 * WATER * 16 - eye[1], eye[2]] : eye;
      for (const p of mesh.parts) p.far = Math.hypot(...p.middle.map((v, i) => v - from[i]));
      mesh.parts.sort((a, b) => b.far - a.far);
      // The first call sets everything up and draws nothing.
      stage.draw({ ...mesh, count: 0 }, 3, atlas, { mark: 1 });
      gl.depthMask(false);
      for (const { start, count } of mesh.parts) gl.drawElements(gl.TRIANGLES, count * 6, gl.UNSIGNED_INT, start * 24);
      gl.depthMask(true);
    }
    gl.disable(gl.CULL_FACE);
  }
  /** The surface of the lake. `dark` is how much of the mirror it hides. */
  const seas = new Map();
  function sea(dark) {
    const key = Math.round(dark * 20);
    if (!seas.has(key)) {
      const data = new Float32Array(lake.full);
      for (let i = 11; i < data.length; i += STRIDE) data[i] = key / 20;
      seas.set(key, stage.mesh(data));
    }
    stage.draw(seas.get(key), 3, atlas, { mark: 2 });
  }
  let hit = 0;
  const act = (key, time) => {
    if (key === 'flip') cam.turn = cam.turn ? 0 : 180;
    else if (key === 'shower') shower.since = time;
    else if (key === 'grow') plot.since = time;
    else if (key === 'dawn') day.since = time;
    else if (key === 'ring') aim((day.high = !day.high) ? { ...VIEWS.noon, eye: [71, 27.5, 101], at: [70, 11, 61], fov: 62 } : VIEWS.noon);
    else if (key === 'tint') [model.hue, model.changed] = [(model.hue + 1) % 3, time];
    else if (key === 'back') model.back = !model.back;
    else if (view === 'outfit' && key === 'walk') model.walk = !model.walk;
    else if (key === 'crack') { if (snack.crack < 0) snack.crack = time; }
    else if (view === 'cookie' && key === 'eat') { if (snack.eat < 0) [snack.eat, snack.crack] = [snack.crack < 0 ? time + 1.1 : time, snack.crack < 0 ? time : snack.crack]; }
    else if (key === 'bake') [snack.eat, snack.crack] = [-1, -1];
    else if (key in DATA.outfit.pieces) {
      if (!worn.delete(key)) worn.add(key);
      model.changed = time;
      if (worn.size === Object.keys(DATA.outfit.pieces).length) model.full = time;
    }
    else if (key === 'picture') lampState.picture = (lampState.picture + 1) % PICTURES.length;
    else if (key === 'swing') lampState.since = time;
    else if (key === 'close') lampState.close = !lampState.close;
    else if (view === 'near') [posing.act, posing.since] = [key, time];
    else if (view === 'sloth') {
      if (wild.act === 'feed' && now(wild, time)?.fed) wild.hue = (wild.hue + 1) % 3;
      [wild.act, wild.since] = [key, time];
    }
    else gems[hit++ % 3].since = time;
  };
  if (fixed) {
    if (fixed.view) model.full = 0;
    for (const key of [fixed.act ?? []].flat()) act(key, 0);
    if (lampState.close) lampState.z = 18.5;
    cam.roll = cam.turn;
    if (fixed.cam) aim({ ...VIEWS[view], ...fixed.cam });
    if (!fixed.bare) panel();
    if (VIEWS[view].acts?.brush || view === 'cookie' || view === 'outfit') for (let t = 0; t < (fixed.t ?? 3); t += 0.1) frame(t);
    frame(fixed.t ?? 3);
    document.title = 'ready';
    return;
  }

  /* ---- hands on ---- */
  let time = 0;
  function panel() {
    const make = (tag, props, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
    const text = make('p', {});
    const acts = make('div', { className: 'row acts' });
    const show = (key, keep) => {
      view = key;
      const v = VIEWS[key];
      if (!keep) { aim(v); cam.turn = 0; day.since = time; day.high = false; }
      tabs.forEach((b) => b.setAttribute('aria-pressed', b.dataset.key === key));
      tabs.find((b) => b.dataset.key === key).scrollIntoView({ block: 'nearest', inline: 'center' });
      text.textContent = v.text;
      if (!keep) { model.full = time; [snack.eat, snack.crack, snack.far, snack.move] = [-1, -1, 0, -9]; }
      const slots = !v.slots ? [] : Object.entries(DATA.outfit.pieces).map(([name, p]) => {
        const img = make('img', { src: DATA.outfit.icons[model.hue][name], alt: '' });
        const b = make('button', { type: 'button', className: 'slot', title: p.pl, onclick: () => { act(name, time); b.setAttribute('aria-pressed', worn.has(name)); } }, img);
        b.setAttribute('aria-label', p.pl);
        b.setAttribute('aria-pressed', worn.has(name));
        b.dataset.piece = name;
        return b;
      });
      acts.replaceChildren(...slots, ...Object.entries(v.acts ?? {}).map(([k, label]) => make('button', { type: 'button', textContent: label, onclick: () => { act(k, time); for (const b of acts.querySelectorAll('.slot')) b.firstChild.src = DATA.outfit.icons[model.hue][b.dataset.piece]; } })));
    };
    const tabs = Object.entries(VIEWS).map(([key, v]) => { const b = make('button', { type: 'button', textContent: v.name, onclick: () => show(key) }); b.dataset.key = key; return b; });
    const row = make('div', { className: 'row' }, ...tabs);
    row.setAttribute('role', 'group');
    row.setAttribute('aria-label', 'Miejsce');
    document.body.append(make('div', { className: 'panel' }, row, make('div', { className: 'about' }, text, acts)));
    show(view, !!fixed);
  }
  panel();
  const held = new Map();
  let pinch = 0;
  canvas.onpointerdown = (e) => (canvas.setPointerCapture(e.pointerId), held.set(e.pointerId, [e.clientX, e.clientY]));
  canvas.onpointerup = canvas.onpointercancel = (e) => (held.delete(e.pointerId), (pinch = 0));
  const zoom = (by) => (cam.dist = Math.min(1100, Math.max(40, cam.dist * by)));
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
    const way = cam.turn ? -1 : 1;
    cam.yaw -= (e.clientX - was[0]) * 0.006 * way;
    cam.pitch = Math.min(1.35, Math.max(-0.7, cam.pitch + (e.clientY - was[1]) * 0.006 * way));
  };
  canvas.addEventListener('wheel', (e) => (e.preventDefault(), zoom(Math.exp(e.deltaY * 0.001))), { passive: false });
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  let last = performance.now();
  const loop = (now) => {
    const dt = Math.min(0.1, Math.max(0, (now - last) / 1000));
    last = now;
    time += calm.matches ? dt * 0.35 : dt;
    frame(time);
    requestAnimationFrame(loop);
  };
  document.body.dataset.ready = 'yes';
  requestAnimationFrame(loop);
})();
