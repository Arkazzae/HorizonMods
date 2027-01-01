// The page: the hall of today on one side and the cave of geodes on the other. Each side has a walker of its own.
// `#{"view":"middle","seed":"3","layout":"both","t":3}` stops it for a picture.
const VIEWS = {
  door: { name: 'Wejście', text: 'Teraz wchodzi się tunelem prosto do wielkiej sali z jeziorem. W nowej jaskini wchodzisz szczeliną do małej geody, a dopiero dalej otwiera się największa.' },
  middle: { name: 'Środek', text: 'Zamiast drzew ze stropu kryształy wyrastają prosto ze skały. Wielkie są z pełnych bloków i zwężają się ku końcowi, a małe to płaskie kolce i kępki, takie jak sople i kryształy lodu w Deep Freeze. Kolor mają na końcach.' },
  high: { name: 'Na górze', text: 'Teraz wszystko, co ciekawe, wisi poza zasięgiem. W nowej jaskini dwie belki prowadzą w górę: pierwsza na półkę w ścianie, druga do osobnej geody pod stropem. Pod belką wisi leniwiec.' },
  dark: { name: 'Ciemna geoda', text: 'Jedna z małych geod ma czarny kryształ. Im bliżej podchodzisz, tym bardziej z obrazu uchodzą kolory, a w środku wszystko jest szare. Gdy wychodzisz, kolory wracają.' },
  walk: { name: 'Spacer', text: 'Obie jaskinie przechodzisz naraz: starą brzegiem jeziora, nową po belkach aż na samą górę. Zatrzymaj spacer albo idź dalej samodzielnie.' },
  mob: { name: 'Skolopendra', text: '' },
  cut: { name: 'Przekrój', text: 'Teraz to jedna hala z wodą. Nowa jaskinia to kilka geod różnej wielkości, połączonych szczelinami. Widać warstwy skorupy: bazalt, kalcyt, kryształ.' },
};
const ACTS = {
  meet: 'Na stropie udaje rząd kryształów, aż ktoś pod nią stanie. Prawie nie widzi i szuka po ruchu. Kto zamrze, tego mija. Kto się ruszy, tego oplata i gryzie w głowę.',
  beam: 'Chodzi też pod belkami, po których idziesz. Najpierw widać same czułki i końce nóg, a potem przelewa się przez krawędź. Zanim wyjdzie, z obrazu uchodzą kolory.',
  look: 'Płyty ma czarne jak bazalt ścian, a na grzbiecie te same płaskie kolce i kępki co jaskinia, w jej kolorze. Ostatnia para nóg jest długa i udaje drugą głowę.',
};
const TINTS = { violet: 'Fioletowa', rose: 'Różowa', honey: 'Miodowa' };
const LAYOUTS = { both: 'Obok siebie', before: 'Tylko teraz', after: 'Tylko nowa' };
const NAMES = { before: 'Teraz', after: 'Nowa' };
const HINTS = {
  walk: 'Przeciągnij, żeby się rozejrzeć. Chodzisz klawiszami W, A, S, D, a spacją skaczesz. Przycisk „Idź” działa też palcem.',
  meet: 'Gdy jej głowa zwisa przed tobą, nie ruszaj obrazem ani W, A, S, D. Po złapaniu kliknij, żeby ją uderzyć.',
  beam: 'Przeciągnij, żeby się rozejrzeć.',
  look: 'Przeciągnij, żeby obrócić, a kółkiem myszy przybliż.',
};
const SKIN = { violet: 0, rose: 1, honey: 2 };
const EYE = 1.62;

(async () => {
  const canvas = document.getElementById('c');
  const stage = new Stage(canvas);
  const painter = new Painter(stage);
  const asked = decodeURIComponent(location.hash.slice(1));
  const fixed = asked.startsWith('{') ? JSON.parse(asked) : null;
  const wait = document.querySelector('.wait');
  const breathe = () => new Promise((done) => setTimeout(done, 30));
  await breathe();
  await painter.pictures();
  const sloth = await new Mob(stage, DATA.sloth).load();
  const scolopendra = await new Scolopendra(stage).load();
  const sounds = new Sounds();

  /* ---- the caves ---- */
  const loaded = {};
  const caveOf = async (hue, side) => (loaded[hue + side] ??= await (async () => {
    const cave = await Cave.load(DATA.caves[hue][side]);
    cave.side = side;
    cave.meshes = painter.ready(cave);
    const { head } = cave;
    const look = ([x, y, z], [a, b, c]) => ({ at: [x, y, z], yaw: Math.atan2(a - x, c - z), pitch: Math.atan2(b - y - EYE, Math.hypot(a - x, c - z)) });
    const floor = ([x, y, z]) => { let v = Math.round(y) + 3; while (v > 1 && !cave.solid(x, v - 1, z)) v--; return [x, v, z]; };
    if (side === 'before') {
      const [x, z] = head.lake;
      cave.route = route(cave, [head.door, head.bend, ...head.finds.map(([a, b]) => [a, 10, b])]);
      const shore = cave.route.at(Math.min(cave.route.long * 0.5, 62));
      const bank = cave.route.at(cave.route.long - 1);
      cave.spots = { door: look(cave.route.at(1), [cave.route.at(26)[0], 15, cave.route.at(26)[2]]), middle: look(shore, [x, 22, z]), high: look(bank, [x, 34, z]) };
      cave.hang = hangers(cave, [[x, 24, z], [x + 16, 24, z + 10]]);
    } else {
      const { door, middle, ledge, upper } = head.sights;
      cave.route = route(cave, head.tour);
      const stand = ([x, y, z]) => { const p = floor([x, y, z]); [x, z] = [Math.floor(x), Math.floor(z)]; return !cave.solid(x, p[1], z) && !cave.solid(x, p[1] + 1, z) && cave.away(x, p[1], z) > 20 ? p : null; };
      const legs = [1, 3, 5].map((i) => cave.route.near(head.tour[i]));
      const way = (from, to) => Array.from({ length: 24 }, (_, i) => cave.route.at(from + ((to - from) * i) / 23));
      const ground = Array.from({ length: 90 }, (_, i) => { const [a, r] = [i * 2.4, 6 + i * 0.3]; return stand([middle[0] + Math.cos(a) * r, middle[1] + 1, middle[2] + Math.sin(a) * r]); }).filter(Boolean);
      cave.ground = ground;
      cave.spots = { door: cave.vista(way(2, legs[0] + 3), [0.06, 0.16], 20), middle: cave.vista(ground, [0.1, 0.22], 46), high: cave.vista(way(legs[1] + 14, legs[2]), [-0.16, -0.02], 46) };
      if (head.sights.dark) cave.trip = route(cave, [middle, head.sights.dark]);
      const over = (t) => [ledge[0] + (upper[0] - ledge[0]) * t, ledge[1] + (upper[1] - ledge[1]) * t - 4, ledge[2] + (upper[2] - ledge[2]) * t];
      cave.hang = hangers(cave, [over(0.45), [(middle[0] + ledge[0]) / 2, middle[1] + 6, (middle[2] + ledge[2]) / 2]]);
    }
    return cave;
  })());
  /** Where a sloth can hang: below crystal, with room under it. */
  function hangers(cave, near) {
    const taken = [];
    for (const [x, y, z] of near) {
      let best = null;
      let far = 1e9;
      for (let a = -12; a <= 12; a++) for (let b = -9; b <= 9; b++) for (let c = -12; c <= 12; c++) {
        const p = [x + a, y + b, z + c].map(Math.round);
        const d = a * a + b * b + c * c;
        if (d >= far || cave.kind(...p) !== CLEAR || taken.some((t) => Math.hypot(...t.map((v, i) => v - p[i])) < 7)) continue;
        let room = true;
        for (let k = 1; k <= 4 && room; k++) for (const [i, j] of [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]]) if (cave.kind(p[0] + i, p[1] - k, p[2] + j) !== OPEN) room = false;
        if (room) [best, far] = [p, d];
      }
      if (best) taken.push(best);
    }
    return taken.map(([x, y, z]) => [x + 0.5, y, z + 0.5]);
  }

  const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const held = new Map();

  /* ---- who looks ---- */
  let view = fixed ? fixed.view ?? 'middle' : 'mob';
  let hue = fixed?.hue ?? 'violet';
  let layout = fixed?.layout ?? 'both';
  let walking = true;
  let act = fixed?.act ?? 'meet';
  let scene = null;
  const panes = Object.fromEntries(['before', 'after'].map((side) => [side, { side, at: [0, 0, 0], yaw: 0, pitch: 0, fall: 0, gone: 0, grey: 0, free: false, turn: [0.28, 0.16], zoom: 1, tag: Object.assign(document.createElement('span'), { className: 'label', textContent: NAMES[side] }) }]));
  for (const p of Object.values(panes)) canvas.parentElement.append(p.tag);
  // Colours fade near black crystal. This lies over the picture and takes them away.
  const veil = Object.assign(document.createElement('div'), { className: 'veil' });
  canvas.after(veil);
  const tours = () => view === 'walk' || view === 'dark';
  /** The scene with the scolopendra, if that is what is shown. */
  const staged = () => {
    if (view !== 'mob') return null;
    const { cave } = panes.after;
    if (!(scene instanceof SCENES[act]) || scene.home !== cave) {
      scene = new SCENES[act](cave);
      scene.home = cave;
      scene.meshes = scene.cave === cave ? cave.meshes : painter.ready(scene.cave);
      Object.assign(panes.after, { look: [0, 0], turn: [0.75, 0.5], zoom: 1 });
    }
    return scene;
  };
  const wayOf = (p) => (view === 'dark' && p.cave.trip) || p.cave.route;
  let active = 'after';
  const stand = () => { for (const p of Object.values(panes)) {
    p.free = false;
    p.gone = fixed?.gone ?? (view === 'dark' ? Math.max(1, wayOf(p).long - 34) : 1);
    p.fall = 0;
    Object.assign(p, { turn: [0.28, 0.16], zoom: 1, look: [0, 0] });
    const spot = p.cave.spots[view];
    if (spot) Object.assign(p, { at: [...spot.at], yaw: spot.yaw, pitch: spot.pitch });
  } };
  const enter = async () => {
    for (const p of Object.values(panes)) { p.cave = await caveOf(hue, p.side); await breathe(); }
    stand();
  };
  await enter();

  /* ---- walking ---- */
  const keys = new Set();
  const blocked = (cave, [x, y, z]) => { for (const a of [-0.28, 0.28]) for (const c of [-0.28, 0.28]) for (const b of [0.01, 0.9, 1.75]) if (cave.solid(x + a, y + b, z + c)) return true; return false; };
  function step(p, dt) {
    const fore = (keys.has('KeyW') || keys.has('ArrowUp') || keys.has('hold') ? 1 : 0) - (keys.has('KeyS') || keys.has('ArrowDown') ? 1 : 0);
    const aside = (keys.has('KeyD') || keys.has('ArrowRight') ? 1 : 0) - (keys.has('KeyA') || keys.has('ArrowLeft') ? 1 : 0);
    const { cave } = p;
    const ground = blocked(cave, [p.at[0], p.at[1] - 0.06, p.at[2]]);
    const speed = (keys.has('ShiftLeft') ? 7.5 : 4.6) * dt / Math.max(1, Math.hypot(fore, aside));
    const d = [(Math.sin(p.yaw) * fore - Math.cos(p.yaw) * aside) * speed, (Math.cos(p.yaw) * fore + Math.sin(p.yaw) * aside) * speed];
    let bump = false;
    for (const i of [0, 2]) {
      const to = [...p.at];
      to[i] += d[i >> 1];
      if (blocked(cave, to)) bump = true; else p.at = to;
    }
    if (ground && p.fall <= 0) p.fall = (bump && !blocked(cave, [p.at[0], p.at[1] + 1.1, p.at[2]])) || keys.has('Space') ? 7.9 : 0;
    else p.fall = Math.max(-30, p.fall - 25 * dt);
    const to = [p.at[0], p.at[1] + p.fall * dt, p.at[2]];
    if (!blocked(cave, to)) p.at = to;
    else if (p.fall < 0) { const y = Math.floor(p.at[1] + 0.02); p.at[1] = blocked(cave, [p.at[0], y + 0.001, p.at[2]]) ? p.at[1] : y + 0.001; p.fall = 0; } else p.fall = 0;
    if (p.at[1] < 1) stand();
  }
  /** Follows the route and looks ahead. What the viewer adds by dragging stays on top. */
  function follow(p, dt, still) {
    const r = wayOf(p);
    if (walking && !still) p.gone += dt * 3.9;
    // In the black geode it stops and looks around.
    if (walking && !still && view === 'dark' && p.gone > r.long - 1) p.yaw += dt * 0.5;
    if (!still && p.gone > r.long - 1 + (view === 'dark' ? 36 : 0)) p.gone = view === 'dark' ? Math.max(1, r.long - 34) : 1;
    p.at = r.at(p.gone);
    const ahead = r.at(Math.min(r.long - 0.5, p.gone + 7));
    const far = Math.hypot(ahead[0] - p.at[0], ahead[2] - p.at[2]);
    if (far > 1.5) {
      const [yaw, pitch] = [Math.atan2(ahead[0] - p.at[0], ahead[2] - p.at[2]), Math.atan2(ahead[1] - p.at[1], far) * 0.7 + 0.06];
      const f = still || p.gone < 1.2 ? 1 : 1 - Math.exp(-dt * 2);
      p.yaw += angle(p.yaw, yaw) * f;
      p.pitch += (pitch - p.pitch) * f;
    }
  }

  /** One step of the scene with the scolopendra. It moves the viewer. */
  function perform(p, dt) {
    const now = staged();
    if (walking && dt) {
      now.step(dt);
      sounds.step(now, dt);
      if (still) now.shake = 0;
    }
    // After a while it comes again.
    if (now.stage === 'gone' && now.since > 4) scene = null;
    if (!now.camera) { if (!held.size && walking && !still) p.turn[0] += dt * 0.12; return; }
    // In its grip there is no looking away.
    if (!now.free && !now.still) p.look = p.look.map((v) => v * Math.exp(-dt * 6));
    const { at, yaw, pitch } = now.camera;
    Object.assign(p, { at, yaw, pitch });
    told();
  }

  /* ---- drawing ---- */
  const FOG = { before: [0.022, 0.02, 0.03], after: [0.03, 0.027, 0.038] };
  function paint(p, [x, y, w, h], time) {
    const now = staged();
    const cave = now?.cave ?? p.cave;
    const cut = view === 'cut';
    const round = now && !now.camera;
    if (cut) cave.sliced ??= painter.ready(cave, p.side === 'before' ? cave.head.lake[1] : Math.round(cave.head.sights.middle[2]));
    let [eye, at, fov] = [[p.at[0], p.at[1] + EYE, p.at[2]], null, 72];
    const [yaw, pitch] = [p.yaw + p.look[0], Math.min(1.5, Math.max(-1.5, p.pitch + p.look[1]))];
    at = [eye[0] + Math.sin(yaw) * Math.cos(pitch), eye[1] + Math.sin(pitch), eye[2] + Math.cos(yaw) * Math.cos(pitch)];
    if (cut) {
      // The same scale on both sides, so that their sizes can be compared.
      const z = p.side === 'before' ? cave.head.lake[1] : cave.head.sights.middle[2];
      at = p.side === 'before' ? [70, 31, z] : [cave.w / 2, 36, z];
      fov = 24;
      const d = Math.max(160 / (w / h), 80) / 2 / Math.tan((fov * RAD) / 2) * p.zoom;
      eye = [at[0] + Math.sin(p.turn[0]) * Math.cos(p.turn[1]) * d, at[1] + Math.sin(p.turn[1]) * d, at[2] + Math.cos(p.turn[0]) * Math.cos(p.turn[1]) * d];
    } else if (round) {
      // The model on its piece of rock, from all sides.
      at = [10.5, 4.3, 10.5];
      fov = 32;
      const d = Math.max(15 / (w / h), 9.4) / 2 / Math.tan((fov * RAD) / 2) * 1.02 * p.zoom;
      eye = [at[0] + Math.sin(p.turn[0]) * Math.cos(p.turn[1]) * d, at[1] + Math.sin(p.turn[1]) * d, at[2] + Math.cos(p.turn[0]) * Math.cos(p.turn[1]) * d];
    } else if (w < h) fov = 84;
    const px = (v) => v.map((n) => n * 16);
    const fog = cut || round ? [0.075, 0.068, 0.088] : FOG[p.side];
    const far = cut || round ? [1e4, 2e4] : p.side === 'before' ? [30, 150] : [22, 110];
    stage.begin({ eye: px(eye), at: px(at), fov, area: [x, y, w, h], time, fog, far: far.map((v) => v * 16), range: [cut ? 200 : 1.2, cut ? 16000 : 3600] });
    const view4 = M.look(px(eye), px(at));
    const lens = M.lens(fov, w / h, cut ? 200 : 1.2, cut ? 16000 : 3600);
    const lit = (q) => soft(cave, q).map((v) => Math.min(1.15, v * 1.6 + (round ? 0.3 : 0.16 + 0.26 * ease((4 - Math.hypot(...V.sub(q, eye))) / 2.5))));
    painter.draw(cut ? cave.sliced : now?.meshes ?? cave.meshes, { view: view4, lens, eye, fog, far, patient: !!fixed }, cut ? null : () => {
      if (now?.shown) scolopendra.draw(now.trail, now.s, now, SKIN[hue], lit);
      cave.hang?.forEach(([a, b, c], i) => {
      const lit = lightOf(cave, Math.max(0.1, cave.bright(Math.floor(a), b - 2, Math.floor(c)))).map((v) => Math.min(1.1, v * 1.5));
      sloth.draw(sloth.pose('idle', time + i * 3.1, place([a * 16, b * 16, c * 16], i * 130 + 40)), p.side === 'before' ? (i + 1) % 3 : SKIN[hue], lit);
      });
    });
  }
  /** How much colour is left: all of it from 18 blocks away, none within 5. */
  function shade(p, [x, y, w, h], ratio, all, dt) {
    const now = staged();
    const goal = view === 'cut' || (now && !now.camera) ? 0 : 1 - ease((p.cave.away(...[p.at[0], p.at[1] + EYE, p.at[2]].map(Math.floor)) - 5) / 13);
    // Steps from block to block don't show.
    p.grey = dt ? p.grey + (goal - p.grey) * (1 - Math.exp(-dt * 2.5)) : goal;
    const grey = Math.max(p.grey, now?.grey ?? 0);
    const hurt = now?.hurt ?? 0;
    veil.hidden = grey < 0.01 && hurt < 0.01;
    // A bite darkens the edges of the view.
    veil.style.background = hurt < 0.01 ? '' : `radial-gradient(farthest-side, rgba(30,2,6,0) 25%, rgba(30,2,6,${(hurt * 0.9).toFixed(3)}))`;
    Object.assign(veil.style, { left: `${x / ratio}px`, top: `${(all - y - h) / ratio}px`, width: `${w / ratio}px`, height: `${h / ratio}px`, backdropFilter: `grayscale(${grey.toFixed(3)})` });
  }
  const areas = (w, h) => {
    if (view === 'dark' || view === 'mob') return { after: [0, 0, w, h] };
    if (layout !== 'both') return { [layout]: [0, 0, w, h] };
    const gap = Math.max(2, Math.round(w / 500));
    // The canvas counts its rows from below.
    return w > h * 0.95 ? { before: [0, 0, (w - gap) >> 1, h], after: [(w + gap) >> 1, 0, (w - gap) >> 1, h] } : { before: [0, (h + gap) >> 1, w, (h - gap) >> 1], after: [0, 0, w, (h - gap) >> 1] };
  };
  const size = () => { const r = fixed ? 1 : Math.min(2, devicePixelRatio); return [Math.round(canvas.clientWidth * r), Math.round(canvas.clientHeight * r), r]; };
  function frame(time, dt = 0) {
    const [w, h, ratio] = size();
    if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
    const { gl } = stage;
    gl.disable(gl.SCISSOR_TEST);
    gl.clearColor(0.42, 0.38, 0.5, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    const list = areas(w, h);
    for (const p of Object.values(panes)) {
      const area = list[p.side];
      p.tag.hidden = !area || view === 'mob';
      if (!area) continue;
      if (view === 'mob') perform(p, dt);
      else if (tours() && !p.free) follow(p, dt, !!fixed);
      else if (view !== 'cut' && (p.side === active || layout !== 'both')) for (let k = 0; k < 2; k++) step(p, dt / 2);
      paint(p, area, time);
      if (p.side === 'after') shade(p, area, ratio, h, dt);
      p.tag.style.transform = `translate(${area[0] / ratio + 12}px,${(h - area[1] - area[3]) / ratio + 10}px)`;
    }
  }

  /* ---- hands on ---- */
  let refresh = () => {};
  let told = () => {};
  function panel() {
    const make = (tag, props, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
    const group = (className, label, ...kids) => { const e = make('div', { className }, ...kids); e.setAttribute('role', 'group'); e.setAttribute('aria-label', label); return e; };
    const button = (textContent, onclick, className = '') => make('button', { type: 'button', textContent, onclick, className });
    const text = make('p', {});
    const tabs = Object.fromEntries(Object.entries(VIEWS).map(([k, v]) => [k, button(v.name, () => { view = k; walking = true; if (k === 'dark') active = 'after'; stand(); refresh(); })]));
    const tints = Object.fromEntries(Object.entries(TINTS).map(([k, n]) => [k, button(n, async () => { hue = k; refresh(); wait.hidden = false; await breathe(); await enter(); wait.hidden = true; }, k)]));
    const kinds = Object.fromEntries(Object.entries(LAYOUTS).map(([k, n]) => [k, button(n, () => { layout = k; if (k !== 'both') active = k; refresh(); })]));
    const sides = group('row', 'Układ', ...Object.values(kinds));
    const acts = Object.fromEntries(Object.entries(SCENES).map(([k, c]) => [k, button(c.name, () => { act = k; scene = null; walking = true; refresh(); })]));
    const scenes = group('row', 'Scena', ...Object.values(acts));
    const again = button('Od nowa', () => { scene = null; walking = true; refresh(); });
    const hit = button('Uderz', () => staged()?.hit());
    const sound = button('Dźwięk', () => { sounds.toggle(); refresh(); });
    const said = make('p', { className: 'said' });
    said.setAttribute('aria-live', 'polite');
    canvas.parentElement.append(said);
    told = () => { const t = staged()?.said ?? ''; if (said.textContent !== t) said.textContent = t; said.hidden = !t; hit.disabled = scene?.stage !== 'hold'; };
    const pause = button('', () => { const free = Object.values(panes).some((p) => p.free); if (free) { for (const p of Object.values(panes)) Object.assign(p, { free: false, look: [0, 0] }); walking = true; } else walking = !walking; refresh(); });
    const hold = button('Idź', null);
    hold.onpointerdown = (e) => { hold.setPointerCapture(e.pointerId); take(); keys.add('hold'); };
    hold.onpointerup = hold.onpointercancel = () => keys.delete('hold');
    const hint = make('p', { className: 'hint' });
    document.body.append(make('div', { className: 'panel' },
      make('div', { className: 'bar' }, group('row', 'Widok', ...Object.values(tabs)), group('row', 'Kolor nowej jaskini', ...Object.values(tints)), sides, scenes),
      make('div', { className: 'about' }, text, hint, group('row', 'Ruch', pause, hold, again, hit, sound))));
    refresh = () => {
      for (const [list, now] of [[tabs, view], [tints, hue], [kinds, layout], [acts, act]]) for (const [k, b] of Object.entries(list)) b.setAttribute('aria-pressed', k === now);
      const mob = view === 'mob';
      text.textContent = mob ? ACTS[act] : VIEWS[view].text;
      // The hall of today has neither a black geode nor a scolopendra to compare with.
      sides.hidden = view === 'dark' || mob;
      scenes.hidden = again.hidden = sound.hidden = !mob;
      hit.hidden = !mob || act !== 'meet';
      sound.setAttribute('aria-pressed', sounds.on);
      pause.hidden = !tours() && !mob;
      pause.textContent = mob ? (walking ? 'Zatrzymaj' : 'Dalej') : walking && !Object.values(panes).some((p) => p.free) ? 'Zatrzymaj' : 'Idź trasą';
      hold.hidden = view === 'cut' || mob;
      hint.hidden = view === 'cut';
      hint.textContent = HINTS[mob ? act : 'walk'];
      said.hidden = true;
      if (mob) told();
    };
    refresh();
  }
  /** The viewer takes over from the tour. */
  function take() {
    if (view === 'cut') return;
    if (view === 'mob') return void (staged().moved = true);
    for (const p of Object.values(panes)) if (p.side === active || layout !== 'both') {
      p.yaw += p.look[0];
      p.pitch += p.look[1];
      p.look = [0, 0];
      if (tours() && !p.free) { p.free = true; p.at[1] = Math.floor(p.at[1] + 0.99) + 0.01; }
    }
    refresh();
  }
  if (!fixed?.bare) panel();
  if (fixed) {
    // For pictures: the page stays open, and every call shows something else.
    window.show = async (o) => {
      [view, layout] = [o.view ?? 'middle', o.layout ?? 'both'];
      if (o.hue && o.hue !== hue) { hue = o.hue; await enter(); }
      // Below zero it counts from the end of the way.
      fixed.gone = o.gone < 0 ? wayOf(panes.after).long + o.gone : o.gone;
      stand();
      for (const p of Object.values(panes)) Object.assign(p, o[p.side]);
      if (view === 'mob') {
        // Plays a scene up to a moment. `move` and `hit` are when the viewer does that.
        act = o.act ?? 'meet';
        scene = null;
        const now = staged();
        Object.assign(panes.after, o.after);
        for (let n = 0; n < (o.run ?? 0) * 60; n++) {
          if (o.move !== undefined && n === Math.round(o.move * 60)) now.moved = true;
          if (o.hit !== undefined && n === Math.round(o.hit * 60)) now.hit();
          now.step(1 / 60);
        }
      }
      refresh();
      frame(o.t ?? 3);
      wait.hidden = true;
      return `grey ${panes.after.grey.toFixed(2)}${scene ? ` ${scene.stage ?? act} at ${scene.s.toFixed(1)} of ${scene.trail.long.toFixed(1)}` : ''}`;
    };
    await window.show(fixed);
    document.title = 'ready';
    return;
  }
  const MOVES = ['KeyW', 'KeyA', 'KeyS', 'KeyD', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Space'];
  addEventListener('keydown', (e) => {
    if (!MOVES.includes(e.code) && e.code !== 'ShiftLeft') return;
    if (e.code === 'Space' && e.target.closest?.('button')) return;
    if (MOVES.includes(e.code)) { e.preventDefault(); if (!keys.has(e.code)) take(); }
    keys.add(e.code);
  });
  addEventListener('keyup', (e) => keys.delete(e.code));
  addEventListener('blur', () => keys.clear());
  canvas.onpointerdown = (e) => {
    canvas.setPointerCapture(e.pointerId);
    held.set(e.pointerId, [e.clientX, e.clientY]);
    const [w, h, ratio] = size();
    const box = canvas.getBoundingClientRect();
    const [x, y] = [(e.clientX - box.left) * ratio, h - (e.clientY - box.top) * ratio];
    if (view === 'mob') staged().hit();
    for (const [side, [a, b, c, d]] of Object.entries(areas(w, h))) if (x >= a && x <= a + c && y >= b && y <= b + d) active = side;
  };
  canvas.onpointerup = canvas.onpointercancel = (e) => held.delete(e.pointerId);
  canvas.onpointermove = (e) => {
    const was = held.get(e.pointerId);
    if (!was) return;
    held.set(e.pointerId, [e.clientX, e.clientY]);
    const d = [(e.clientX - was[0]) * 0.005, (e.clientY - was[1]) * 0.005];
    const p = panes[active];
    const now = staged();
    if (now && !now.camera) p.turn = [p.turn[0] - d[0], Math.min(1.45, Math.max(-0.15, p.turn[1] + d[1]))];
    else if (now) { now.moved ||= Math.hypot(...d) > 0.004; if (now.free || now.still) p.look = [p.look[0] + d[0], Math.min(1.4 - p.pitch, Math.max(-1.4 - p.pitch, p.look[1] + d[1]))]; }
    else if (view === 'cut') for (const q of Object.values(panes)) q.turn = [Math.min(1.2, Math.max(-1.2, q.turn[0] - d[0])), Math.min(1.2, Math.max(-0.5, q.turn[1] + d[1]))];
    else if (tours() && !p.free) p.look = [p.look[0] + d[0], Math.min(1.2, Math.max(-1.2, p.look[1] + d[1]))];
    else { p.yaw += d[0]; p.pitch = Math.min(1.5, Math.max(-1.5, p.pitch + d[1])); }
  };
  canvas.addEventListener('wheel', (e) => { if (view !== 'cut' && !(view === 'mob' && act === 'look')) return; e.preventDefault(); for (const p of Object.values(panes)) p.zoom = Math.min(1.6, Math.max(0.3, p.zoom * Math.exp(e.deltaY * 0.001))); }, { passive: false });
  if (still) walking = false;
  let last = performance.now();
  let time = 0;
  const loop = (now) => {
    const dt = Math.min(0.05, Math.max(0, (now - last) / 1000));
    last = now;
    time += dt;
    frame(time, dt);
    requestAnimationFrame(loop);
  };
  frame(0);
  wait.hidden = true;
  requestAnimationFrame(loop);
  document.body.dataset.ready = 'yes';
})();
