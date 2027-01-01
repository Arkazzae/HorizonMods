// The page: places in one garden before and after, three gardens as maps, the new plants, and every texture next to its cousin
// from the game. `#{"view":"river","side":"both","t":3}` stops it for a picture.
const VIEWS = {
  river: { name: 'Nad rzeką', eye: [0, 5, -14], at: [3, 3, 4], text: 'Ta sama jaskinia i ta sama rzeka. Po zmianie przy wodzie rośnie gęsty pas wysokich paproci, a im dalej od brzegu, tym jest niżej i luźniej. Dziś wszystkie rośliny są wymieszane po równo.' },
  willow: { name: 'Pod wierzbą', eye: [-2, 6, 5], at: [10, 5, -2], text: 'Pod koroną jest cień, więc trawa ustępuje świecącym grzybkom, które stoją w kręgu wokół pnia. Wierzby rosną teraz w każdym ogrodzie gdzie indziej. Dziś stoją zawsze w tych samych miejscach.' },
  falls: { name: 'Przy wodospadzie', eye: [5, 5, -1], at: [12, 5, 10], text: 'Gdzie pryska woda, tam skałę porastają paprocie naskalne, a na dole rosną młode, jeszcze zwinięte pędy. Dziś skała wokół wodospadu jest prawie goła.' },
  grove: { name: 'W zagajniku', eye: [5.5, 5, 51], at: [-2, 5, 59], text: 'Nowe drzewo ogrodu: paproć drzewiasta. Rośnie grupami na skraju sal, a pod nią są młode pędy, niskie paprocie i pojedyncze lampowce. Dziś w tym miejscu jest zwykła mieszanka roślin.' },
  whole: { name: 'Cała hala', eye: [-4, 10, -18], at: [4, 3, 6], text: 'Widok spod stropu. Lampowce rosną po kilka, a między zaroślami zostają polany z mchem, po których da się swobodnie chodzić. Światło ma swoje miejsca i zostaje trochę mroku.' },
  map: { name: 'Mapa', kind: 'map', text: '' },
  plants: { name: 'Nowe rośliny', kind: 'orbit', eye: [8.5, 7.5, 25], at: [8.5, 4.9, 3.5], fov: 34, text: 'Paproć drzewiasta jest z całych bloków pnia i liści, jak każde drzewo w grze. Młode pędy i paproć naskalna to małe rośliny z modelem 3D.' },
  textures: { name: 'Tekstury', kind: 'orbit', fov: 30, text: '' },
};
/* ---- the plants whose textures are new: what stands on a shelf three blocks high, and what has changed ---- */
const column = (x, ...models) => models.map((m, i) => [m, x, 3 - i, 0]);
const SERIES = {
  fern: { name: 'Paproć rzeczna', cousin: 'duża paproć', text: 'Listki mają teraz dwa piksele grubości i różną długość, z jasną górą i ciemnym spodem. Wcześniej układały się w równy grzebień z jasną kropką na każdym końcu.',
    ours: [['river_fern_tall_bottom', 0, 1, 0], ['river_fern_tall_middle', 0, 2, 0], ['river_fern_tall_top', 0, 3, 0], ['river_fern_short_bottom', 1, 1, 0], ['river_fern_short_top', 1, 2, 0]], game: [['large_fern_bottom', 0, 1, 0], ['large_fern_top', 0, 2, 0], ['fern', 1, 1, 0]] },
  caps: { name: 'Świecące grzybki', cousin: 'spaczony grzyb', small: true, text: 'Kapelusze są spokojniejsze: gładki środek, ciemny brzeg i dwie, trzy jasne plamki zamiast rozsypanych białych pikseli. Kolory są te same, więc pasują do Mushroom Halls i do ślimaka.',
    ours: [['glowcaps_3', 0, 1, 0], ['glowcaps_2', 1, 1, 0]], game: [['warped_fungus', 0, 1, 0], ['brown_mushroom', 1, 1, 0]] },
  lamp: { name: 'Lampowiec', cousin: 'krzak słodkich jagód', small: true, text: 'Liść jest szerszy i zgięty wzdłuż żyłki: lewa połowa jasna, prawa w cieniu. Owoc ma jasny czubek i ciemniejszy spód, jak świecące jagody.',
    ours: [['lamp_plant_1', 0, 1, 0], ['lamp_plant_2', 1, 1, 0]], game: [['sweet_berry_bush_stage3', 0, 1, 0]] },
  vines: { name: 'Świecące pnącza', cousin: 'jaskiniowe pnącza', text: 'Liście są większe, mają jasny brzeg i cień od spodu, a rosną na zmianę z lewej i z prawej, każdy na innej wysokości. Wcześniej wisiały w regularnych kępkach.',
    ours: [...column(0, 'glowing_vines_1', 'glowing_vines_2', 'glowing_vines_tip'), ...column(1, 'glowing_vines_2', 'glowing_vines_tip')], game: [...column(0, 'cave_vines_plant', 'cave_vines_plant_lit', 'cave_vines_lit'), ...column(1, 'cave_vines_plant_lit', 'cave_vines')] },
  leaves: { name: 'Liście wierzby', cousin: 'liście namorzynu', text: 'Zamiast pionowego szumu po jednym pikselu są długie liście o szerokości dwóch pikseli, w czterech odcieniach. Brzeg korony kończy się nierówno.',
    ours: [['willow_leaves', 0, 3, 0], ['willow_leaves', 1, 3, 0], ['willow_leaves', 0, 2, 0], ['willow_leaves', 1, 2, 0]], game: [['Mangrove', 0, 3, 0], ['Mangrove', 1, 3, 0], ['Mangrove', 0, 2, 0], ['Mangrove', 1, 2, 0]] },
  fronds: { name: 'Witki wierzby', cousin: 'blady zwisający mech', text: 'Listki zwisają w nierównych odstępach i robią się jaśniejsze ku końcowi. Wcześniej witka była równym zygzakiem.',
    ours: [...column(0, 'willow_fronds_1', 'willow_fronds_2', 'willow_fronds_tip_1'), ...column(1, 'willow_fronds_2', 'willow_fronds_tip_2')], game: [...column(0, 'pale_hanging_moss', 'pale_hanging_moss', 'pale_hanging_moss_tip'), ...column(1, 'pale_hanging_moss', 'pale_hanging_moss_tip')] },
  azalea: { name: 'Kwitnąca azalia', cousin: 'kwitnące liście azalii', text: 'Kwiaty mają teraz ciemny środek i cztery odcienie różu, a między nimi widać kępki liści. Wcześniej były to duże różowe plamy.',
    ours: [['Blooming', 0, 1, 0], ['Blooming', 1, 1, 0], ['Blooming', 0, 2, 0], ['Blooming', 1, 2, 0]], game: [['Flowering', 0, 1, 0], ['Flowering', 1, 1, 0], ['Flowering', 0, 2, 0], ['Flowering', 1, 2, 0]] },
};
const ROWS_OF = [['Teraz', 'ours', true], ['Nowe', 'ours', false], ['Z gry', 'game', false]];
const ALL = 'Każda roślina w trzech wersjach: obecna, narysowana od nowa i jej krewniak z Minecrafta do porównania. Kształty modeli się nie zmieniły, tylko rysunek. Wybierz roślinę, żeby zobaczyć ją z bliska.';

/* ---- stages ---- */
function stageOf(size, list) {
  // Air all around it, so that the outside has faces too.
  const names = ['Air'];
  const [w, h, l] = size.map((n) => n + 2);
  const cells = new Uint8Array(w * h * l);
  for (const [name, x, y, z] of list) {
    if (x < 0 || y < 0 || z < 0 || x >= size[0] || y >= size[1] || z >= size[2]) continue;
    if (!names.includes(name)) names.push(name);
    cells[((y + 1) * l + z + 1) * w + x + 1] = names.indexOf(name);
  }
  return new Garden({ from: [-1, -1, -1], size: [w, h, l], names, plan: {} }, cells);
}
const fill = ([a, b, c], [x, y, z], pick) => {
  const out = [];
  for (let i = a; i <= x; i++) for (let j = b; j <= y; j++) for (let k = c; k <= z; k++) out.push([typeof pick === 'string' ? pick : pick(i, j, k), i, j, k]);
  return out;
};
const piece = ([name, x, y, z], [a, b, c], old) => [/^[A-Z]/.test(name) ? (old ? name + ' { old: true }' : name) : `Game { model: "${name}"${old ? ', old: true' : ''} }`, x + a, y + b, z + c];
/** All plants: a column for each, a shelf for each version. */
const shelves = () => {
  const W = Object.keys(SERIES).length * 3 + 1;
  const list = [...fill([0, 0, 0], [W - 1, 12, 0], 'Stone'), ...[0, 4, 8, 12].flatMap((y) => fill([0, y, 1], [W - 1, y, 2], 'Moss'))];
  Object.values(SERIES).forEach((plant, i) => ROWS_OF.forEach(([, key, old], row) => plant[key].forEach((p) => list.push(piece(p, [1 + i * 3, 8 - row * 4, 1], old)))));
  return stageOf([W, 13, 3], list);
};
/** Small plants stand alone and closer to each other. */
const stepOf = (plant) => (plant.small ? 2 : 4);
const wideOf = (plant) => stepOf(plant) * 3 + (plant.small ? 1 : 0);
const trio = (plant) => {
  const [step, W, roof] = [stepOf(plant), wideOf(plant), plant.small ? 2 : 4];
  const list = [...fill([0, 0, 0], [W - 1, roof, 0], 'Stone'), ...fill([0, 0, 1], [W - 1, 0, 2], 'Moss'), ...(plant.small ? [] : fill([0, 4, 1], [W - 1, 4, 2], 'Moss'))];
  ROWS_OF.forEach(([, key, old], i) => plant[key].filter((p) => !plant.small || !p[1]).forEach((p) => list.push(piece(p, [1 + i * step, 0, 1], old))));
  return stageOf([W, 5, 3], list);
};
/** As `tree_fern` of the generator builds it. */
const treeFern = (x, y, z, high) => {
  const list = [];
  const top = y + high;
  for (let i = y; i < top; i++) list.push(['FernLog', x, i, z]);
  const leaves = [[0, 0, 0], ...(high > 4 ? [[0, 1, 0]] : [])];
  for (const [a, b] of [[1, 0], [0, 1], [-1, 0], [0, -1]]) {
    leaves.push([a, 0, b], [2 * a, 0, 2 * b]);
    if (high > 4) leaves.push([a, 1, b], [a - b, 0, b + a], [3 * a, 0, 3 * b], [3 * a, -1, 3 * b], [2 * (a - b), -1, 2 * (b + a)]);
    else leaves.push([a - b, -1, b + a]);
  }
  for (const [a, k, b] of leaves) {
    list.push(['FernLeaves', x + a, top + k, z + b]);
    if (k < 0 || (high < 5 && Math.abs(a) + Math.abs(b) === 2)) list.push(['FernTip', x + a, top + k - 1, z + b]);
  }
  return [...list, ['Fiddleheads { turn: 0 }', x, top + (high > 4 ? 2 : 1), z]];
};
const nursery = () =>
  stageOf([18, 12, 9], [
    ...fill([0, 0, 0], [17, 0, 8], 'Moss'),
    ...fill([14, 1, 0], [17, 5, 2], (x, y, z) => (rnd(x, y, z) > 0.6 ? 'Cobble' : 'Stone')),
    ...treeFern(3, 1, 4, 6), ...treeFern(9, 1, 4, 3),
    ['Fiddleheads { turn: 1 }', 13, 1, 5],
    ...[[14, 3], [15, 4], [16, 2], [17, 4]].map(([x, y]) => ['RockFern { wall: 0 }', x, y, 3]),
    ['Grass', 6, 1, 6], ['Fern', 1, 1, 6], ['Grass', 16, 1, 5],
  ]);

/* ---- the maps ---- */
const INKS = {
  Rzeka: ['#3d9a94', /^(Water|Falling|Cascade|LilyPad)/], 'Paproć rzeczna': ['#a5cf52', /^RiverFern/], Paprocie: ['#5d8a35', /^Fern$/], Trawa: ['#3f5f33', /^(Grass|Carpet)/],
  Grzybki: ['#6fe0cf', /^Glowcaps/], Lampowiec: ['#ffb347', /^Lamp/], 'Młode pędy': ['#d6e88a', /^Fiddleheads/], 'Paproć naskalna': ['#8c9c5e', /^RockFern/], Azalia: ['#dd78c8', /^(Azalea|Blooming|Flowering)/],
};
const TREES = { Willow: ['Wierzba', 5], Azalea: ['Azalia', 3.4], Fern: ['Paproć drzewiasta', 1.9] };
/** What grows on the floor of every column. Returns a colour or null where there is only rock. */
function floorOf(garden) {
  const [W, L] = [garden.W, garden.L];
  const out = [];
  for (let z = 0; z < L; z++) for (let x = 0; x < W; x++) {
    const at = (y) => garden.kind(x + garden.from[0], y, z + garden.from[2]);
    let tone = null;
    for (let y = -2; y < 12 && !tone; y++) {
      const [k, under] = [at(y), at(y - 1)];
      if (!k || k.solid || !(under?.solid || under?.water)) { if (k?.water && !at(y + 1)?.water) tone = INKS.Rzeka[0]; continue; }
      tone = Object.values(INKS).find(([, test]) => test.test(k.name))?.[0] ?? '#2a3d2a';
      for (let up = y + 1; up < y + 9; up++) if (at(up)?.name === 'RockFern') tone = INKS['Paproć naskalna'][0];
    }
    out.push(tone);
  }
  return out;
}
function drawMap(canvas, gardens, seeds) {
  const ratio = Math.min(2, devicePixelRatio);
  const [w, h] = [canvas.clientWidth, canvas.clientHeight];
  Object.assign(canvas, { width: w * ratio, height: h * ratio });
  const pen = canvas.getContext('2d');
  pen.scale(ratio, ratio);
  const [left, top, gap] = [14, 30, 26];
  const { W, L } = gardens[seeds[0]].before;
  // The river runs from left to right.
  const k = Math.min((w - 2 * left - gap * (seeds.length - 1)) / seeds.length / L, (h - top - 12 - gap) / 2 / W);
  const shift = (w - seeds.length * L * k - gap * (seeds.length - 1)) / 2;
  pen.textBaseline = 'middle';
  seeds.forEach((seed, i) => ['before', 'after'].forEach((side, j) => {
    const g = gardens[seed][side];
    const [x0, y0] = [shift + i * (L * k + gap), top + j * (W * k + gap)];
    g.floor ??= floorOf(g);
    pen.fillStyle = '#141b18';
    pen.fillRect(x0, y0, L * k, W * k);
    g.floor.forEach((tone, id) => {
      if (!tone) return;
      const [x, z] = [id % W, Math.floor(id / W)];
      pen.fillStyle = tone;
      pen.fillRect(x0 + z * k, y0 + x * k, k + 0.4, k + 0.4);
    });
    const trees = [...g.plan.trees];
    for (const [kind, x, z] of trees.sort((a, b) => a[0].startsWith('Fern') - b[0].startsWith('Fern'))) {
      const [, r] = TREES[kind.split('(')[0]];
      const [a, b] = [x0 + (z - g.from[2] + 0.5) * k, y0 + (x - g.from[0] + 0.5) * k];
      pen.beginPath();
      pen.arc(a, b, r * k, 0, 7);
      pen.fillStyle = kind.startsWith('Azalea') ? '#c65fb255' : kind.startsWith('Willow') ? '#2f6b3c99' : '#1d3a1ccc';
      pen.fill();
      pen.lineWidth = 1.5;
      pen.strokeStyle = kind.startsWith('Azalea') ? '#f0a5df' : kind.startsWith('Willow') ? '#9fd07c' : '#e6ecd8';
      pen.stroke();
    }
    pen.fillStyle = '#e6ecd8';
    pen.font = '600 14px system-ui,sans-serif';
    pen.fillText(`Ogród ${seed}: ${side === 'before' ? 'przed' : 'po'}`, x0, y0 - 11);
  }));
}

(async () => {
  const $ = (q) => document.querySelector(q);
  const canvas = $('#c');
  const map = $('#m');
  const asked = decodeURIComponent(location.hash.slice(1));
  const fixed = asked.startsWith('{') ? JSON.parse(asked) : null;
  await new Promise((done) => setTimeout(done, 30));
  const stage = new Stage(canvas, LIGHTS.replace('/*ROWS*/1', ROWS));
  const { gl } = stage;
  const atlas = await paint(stage);
  const SEEDS = Object.keys(DATA.gardens);
  const gardens = {};
  await Promise.all(SEEDS.flatMap((seed) => ['before', 'after'].map(async (side) => { (gardens[seed] ??= {})[side] = await Garden.open(DATA.gardens[seed][side]); })));
  const made = {};
  const WORLDS = {
    ...Object.fromEntries(SEEDS.flatMap((seed) => ['before', 'after'].map((side) => [side + seed, () => build(gardens[seed][side], { old: side === 'before' })]))),
    plants: () => build(nursery()),
    all: () => build(shelves()),
    ...Object.fromEntries(Object.entries(SERIES).map(([key, plant]) => [key, () => build(trio(plant))])),
  };
  const meshOf = (key) => (made[key] ??= (({ solid, water }) => ({ solid: stage.mesh(solid), water: stage.mesh(water) }))(WORLDS[key]()));
  const CAVE = { ambient: [0.3, 0.33, 0.3], fog: [0.035, 0.062, 0.056], far: [26 * 16, 95 * 16] };
  const ROOM = { ambient: [0.8, 0.82, 0.78], fog: [0.1, 0.13, 0.115], far: [1e5, 2e5] };
  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;

  let view = fixed?.view ?? 'river';
  let side = fixed?.side ?? 'both';
  let plant = fixed?.plant ?? 'all';
  let garden = fixed?.seed ?? SEEDS[0];
  /** `eye` is where the viewer is, in blocks. On a stage it goes around `at`. */
  const cam = { eye: [0, 0, 0], at: [0, 0, 0], yaw: 0, pitch: 0, dist: 0, fov: 62 };
  const kind = () => VIEWS[view].kind ?? 'walk';
  const here = () => String(fixed?.cam?.seed ?? VIEWS[view].seed ?? SEEDS[0]);
  const aim = () => {
    let v = { ...VIEWS[view], ...fixed?.cam };
    if (view === 'textures') v = { ...v, ...(plant === 'all' ? { eye: [10.6, 7.2, 27.5], at: [10.6, 6.5, 1] } : SERIES[plant].small ? { eye: [3.5, 2.4, 7.4], at: [3.5, 1.2, 1] } : { eye: [6, 3, 11.8], at: [6, 2.45, 1] }), ...fixed?.cam };
    if (kind() === 'map') return;
    const d = v.at.map((c, i) => c - v.eye[i]);
    Object.assign(cam, { eye: [...v.eye], at: [...v.at], dist: Math.hypot(...d), yaw: Math.atan2(d[0], d[2]), pitch: Math.asin(d[1] / Math.hypot(...d)), fov: v.fov ?? 62, least: Math.hypot(...d) * 0.4, most: Math.hypot(...d) * 1.5 });
  };
  const ahead = () => [Math.sin(cam.yaw) * Math.cos(cam.pitch), Math.sin(cam.pitch), Math.cos(cam.yaw) * Math.cos(cam.pitch)];
  const free = (p) => ['before', 'after'].every((s) => [-0.3, 0.3].every((a) => [-0.3, 0.3].every((b) => { const k = gardens[here()][s].kind(...[p[0] + a, p[1] + b, p[2] + a].map(Math.floor)); return k && !k.solid && !k.water; })));
  /** Walks on, and slides along what is in the way. */
  const move = (front, aside = 0) => {
    const d = ahead();
    const way = [d[0] * front - Math.cos(cam.yaw) * aside, d[1] * front, d[2] * front + Math.sin(cam.yaw) * aside];
    way.forEach((v, i) => { const next = [...cam.eye]; next[i] += v; if (free(next)) cam.eye = next; });
  };
  const nearer = (by) => (kind() === 'walk' ? move(by) : (cam.dist = Math.min(cam.most, Math.max(cam.least, cam.dist * (1 - by * 0.08)))));
  const turn = (dx, dy) => {
    const k = kind() === 'walk' ? 0.0042 : -0.006;
    cam.yaw += dx * k;
    cam.pitch = Math.max(-1.3, Math.min(kind() === 'walk' ? 1.3 : 0.1, cam.pitch + dy * (kind() === 'walk' ? k : -0.006)));
    if (kind() !== 'walk') cam.yaw = Math.max(Math.PI - 1.2, Math.min(Math.PI + 1.2, (cam.yaw + 2 * Math.PI) % (2 * Math.PI)));
  };

  /* ---- labels ---- */
  const tags = new Map();
  const LABELS = {
    plants: [['Paproć drzewiasta', 3.5, 10.6, 4.5], ['Niska', 9.5, 6.9, 4.5], ['Młode pędy', 13.5, 2.5, 5.5], ['Paproć naskalna', 16, 6.6, 3]],
    all: [...Object.values(SERIES).map((p, i) => [p.name, 2 + i * 3, 12.5, 3]), ...ROWS_OF.map(([name], i) => [name, -1, 10.5 - i * 4, 2])],
    trio: ROWS_OF.map(([name], i) => [name, 2 + i * 4, 0.45, 3]),
    small: ROWS_OF.map(([name], i) => [name, 1.5 + i * 2, 0.45, 3]),
  };
  const label = (lens, w, h) => {
    const list = view === 'plants' ? LABELS.plants : view === 'textures' ? (plant === 'all' ? LABELS.all : LABELS[SERIES[plant].small ? 'small' : 'trio']) : [];
    for (const [key, e] of tags) e.hidden = !list.includes(key);
    for (const one of list) {
      if (!tags.has(one)) { const e = Object.assign(document.createElement('span'), { className: 'label', textContent: one[0] }); canvas.parentElement.append(e); tags.set(one, e); }
      const e = tags.get(one);
      if (one === LABELS.trio[2] || one === LABELS.small[2]) e.textContent = w < 700 ? 'Z gry' : 'Z gry: ' + SERIES[plant].cousin;
      const p = go(lens, one.slice(1).map((v) => v * 16));
      const d = lens[3] * one[1] * 16 + lens[7] * one[2] * 16 + lens[11] * one[3] * 16 + lens[15];
      const small = w < 700 && plant === 'all' && view === 'textures' && one[2] > 12;
      e.hidden = d < 0 || small;
      const x = Math.min(w - e.offsetWidth / 2 - 4, Math.max(e.offsetWidth / 2 + 4, ((p[0] / d + 1) / 2) * w));
      e.style.transform = `translate(${x}px,${((1 - p[1] / d) / 2) * h}px) translate(-50%,-50%)`;
    }
  };

  function frame(time) {
    if (kind() === 'map') return;
    const ratio = fixed ? 1 : Math.min(1.5, devicePixelRatio);
    const [cw, ch] = [canvas.clientWidth, canvas.clientHeight];
    const [w, h] = [Math.round(cw * ratio), Math.round(ch * ratio)];
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    const walk = kind() === 'walk';
    const d = ahead();
    const eye = (walk ? cam.eye : cam.at.map((v, i) => v - d[i] * cam.dist)).map((v) => v * 16);
    const at = (walk ? cam.eye.map((v, i) => v + d[i]) : cam.at).map((v) => v * 16);
    // A stage keeps its whole width on a narrow screen.
    const wide = walk ? 1 : view === 'plants' ? 1.85 : plant === 'all' ? (w < h ? 2 : 1.75) : SERIES[plant].small ? 2 : 2.3;
    const parts = !walk ? [[view === 'plants' ? 'plants' : plant, 0, 0, w, h]] : side !== 'both' ? [[side, 0, 0, w, h]]
      : w > h ? [['before', 0, 0, (w >> 1) - 1, h], ['after', (w >> 1) + 1, 0, (w >> 1) - 1, h]] : [['before', 0, (h >> 1) + 1, w, (h >> 1) - 1], ['after', 0, 0, w, (h >> 1) - 1]];
    const aspect = parts[0][3] / parts[0][4];
    const fov = aspect > wide ? cam.fov : Math.min(walk ? 80 : 110, (2 * Math.atan((Math.tan((cam.fov * RAD) / 2) * wide) / aspect)) / RAD);
    const sky = walk ? CAVE : ROOM;
    gl.disable(gl.SCISSOR_TEST);
    gl.clearColor(0.9, 0.93, 0.85, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    for (const [key, ...area] of parts) {
      const mesh = meshOf(walk ? key + here() : key);
      stage.begin({ eye, at, fov, time, ...sky, range: [1.5, 3000], area });
      gl.uniform3fv(stage.at.lamp, walk ? [0.8, 1.02, 0.96] : [0, 0, 0]);
      gl.uniform3fv(stage.at.core, walk ? [1.35, 1.08, 0.72] : [0, 0, 0]);
      stage.draw(mesh.solid, 1, atlas);
      if (mesh.water.count) stage.draw(mesh.water, 2, atlas);
    }
    label(M.mul(M.lens(fov, w / h, 1.5, 3000), M.look(eye, at)), cw, ch);
  }

  /* ---- the panel ---- */
  const button = (row, text, press) => { const b = Object.assign(document.createElement('button'), { type: 'button', textContent: text, onclick: press }); $(row).append(b); return b; };
  const views = Object.entries(VIEWS).map(([key, { name }]) => [button('.views', name, () => { view = key; aim(); show(); }), () => view === key]);
  const sides = [['before', 'Przed'], ['both', 'Porównaj'], ['after', 'Po']].map(([key, name]) => [button('.sides', name, () => { side = key; show(); }), () => side === key]);
  const kinds = [['all', { name: 'Cała seria' }], ...Object.entries(SERIES)].map(([key, { name }]) => [button('.series', name, () => { plant = key; aim(); show(); }), () => plant === key]);
  const seeds = SEEDS.map((seed) => [button('.seeds', 'Ogród ' + seed, () => { garden = seed; show(); }), () => garden === seed]);
  for (const [name, [tone]] of Object.entries(INKS)) $('.legend').insertAdjacentHTML('beforeend', `<span><i style="background:${tone}"></i>${name}</span>`);
  for (const [name, tone] of [['Wierzba', '#9fd07c'], ['Drzewo azalii', '#f0a5df'], ['Paproć drzewiasta', '#e6ecd8']]) $('.legend').insertAdjacentHTML('beforeend', `<span><i class="tree" style="border-color:${tone}"></i>${name}</span>`);
  const place = () => {
    $('#was').hidden = kind() !== 'walk' || side === 'after';
    $('#now').hidden = kind() !== 'walk' || side === 'before';
    $('#now').classList.toggle('second', side === 'both');
  };
  const plot = () => kind() === 'map' && drawMap(map, gardens, innerWidth < 800 ? [garden] : SEEDS);
  const show = () => {
    for (const [b, on] of [...views, ...sides, ...kinds, ...seeds]) b.ariaPressed = on();
    $('.sides').hidden = kind() !== 'walk';
    $('.series').hidden = view !== 'textures';
    $('.seeds').hidden = $('.legend').hidden = map.hidden = kind() !== 'map';
    canvas.hidden = kind() === 'map';
    $('.about p').textContent = view === 'textures' ? (plant === 'all' ? ALL : SERIES[plant].text) : view === 'map' ? 'Trzy ogrody z góry, narysowane przez generator moda. Przed zmianą rośliny są rozsypane po równo, a drzewa stoją zawsze w tych samych miejscach. Po zmianie widać strefy, a każdy ogród ma drzewa gdzie indziej.' : VIEWS[view].text;
    for (const e of tags.values()) e.hidden = true;
    place();
    plot();
    views.find(([, on]) => on())[0].scrollIntoView({ block: 'nearest', inline: 'nearest' });
  };

  /* ---- hands ---- */
  const touches = new Map();
  canvas.onpointerdown = (e) => { canvas.setPointerCapture(e.pointerId); touches.set(e.pointerId, [e.clientX, e.clientY]); };
  canvas.onpointerup = canvas.onpointercancel = (e) => touches.delete(e.pointerId);
  canvas.onpointermove = (e) => {
    const last = touches.get(e.pointerId);
    if (!last) return;
    const now = [e.clientX, e.clientY];
    if (touches.size === 1) turn(now[0] - last[0], now[1] - last[1]);
    else {
      const other = [...touches].find(([id]) => id !== e.pointerId)[1];
      nearer((Math.hypot(now[0] - other[0], now[1] - other[1]) - Math.hypot(last[0] - other[0], last[1] - other[1])) * 0.04);
    }
    touches.set(e.pointerId, now);
  };
  canvas.addEventListener('wheel', (e) => { e.preventDefault(); nearer(-Math.sign(e.deltaY) * 0.7); }, { passive: false });
  const held = new Set();
  const KEYS = { ArrowUp: [1, 0], KeyW: [1, 0], ArrowDown: [-1, 0], KeyS: [-1, 0], ArrowLeft: [0, -1], KeyA: [0, -1], ArrowRight: [0, 1], KeyD: [0, 1] };
  canvas.onkeydown = (e) => { if (KEYS[e.code]) { e.preventDefault(); held.add(e.code); } };
  addEventListener('keyup', (e) => held.delete(e.code));
  addEventListener('blur', () => held.clear());
  addEventListener('resize', plot);

  aim();
  show();
  if (fixed) { frame(fixed.t ?? 2); $('.wait').hidden = true; document.title = 'ready'; return; }
  let [last, clock] = [performance.now(), 0];
  const tick = (now) => {
    const dt = Math.min(0.1, (now - last) / 1000);
    last = now;
    if (!still) clock += dt;
    for (const code of held) { const [a, b] = KEYS[code]; if (kind() === 'walk') move(a * dt * 5, b * dt * 5); else { turn(-b * dt * 200, 0); nearer(a * dt * 8); } }
    frame(clock);
    requestAnimationFrame(tick);
  };
  frame(0);
  $('.wait').hidden = true;
  document.body.dataset.ready = 1;
  requestAnimationFrame(tick);
})();
