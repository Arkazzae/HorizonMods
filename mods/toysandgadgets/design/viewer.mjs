import * as T from 'three';
import { items } from './items.mjs';
import { V, buildModel, load, source } from './models.mjs';
import fly from './assets/fly1.ogg';
import winch from './assets/winch.ogg';
import hit from './assets/bite1.ogg';
import flutter from './assets/open.ogg';
import snow from './assets/snow1.ogg';

const $ = (s) => document.querySelector(s),
  $$ = (s) => [...document.querySelectorAll(s)];
const paths = {
  sound: 'M11 4 5 9H2v6h3l6 5z M15 8q4 4 0 8M18 5q7 7 0 14',
  mute: 'M11 4 5 9H2v6h3l6 5z M16 9l6 6m0-6-6 6',
  list: 'M4 5h.2M4 12h.2M4 19h.2M9 5h12M9 12h12M9 19h12',
  keys: 'M2 5h20v14H2zM5 9h.1M8.5 9h.1M12 9h.1M15.5 9h.1M19 9h.1M5 12h.1M8.5 12h.1M12 12h.1M15.5 12h.1M19 12h.1M8 15.5h8',
  play: 'M6 4v16l13-8z',
  stop: 'M5 5h14v14H5z',
  reset: 'M4 10a8.5 8.5 0 1 1 1 7 M4 4v6h6',
  left: 'M20 12H4m7-7-7 7 7 7',
  right: 'M4 12h16m-7-7 7 7-7 7',
  expand: 'M9 4H4v5m11-5h5v5M4 15v5h5m6 0h5v-5',
  shrink: 'M4 9h5V4m6 0v5h5M4 15h5v5m6 0v-5h5',
  orbit: 'M7 6C-2 7-1 16 11 16h3m-3-3 3 3-3 3M17 16c7-1 8-9 0-10M9 5l3-2 3 2v4l-3 2-3-2z',
  range: 'm3 16 13-13 5 5-13 13z M7 12l3 3m1-7 2 2m1-5 3 3',
  speed: 'M3 18A10 10 0 1 1 21 18ZM12 14l5-6M6 13h1m1-4 .5.5M12 7v1 M11 14a1 1 0 1 0 2 0a1 1 0 1 0-2 0',
  cube: 'M12 2 3 7v10l9 5 9-5V7z M3 7l9 5 9-5M12 12v10',
  pack: 'M3 6h7l2 2h9v12H3z M3 11h18',
  close: 'M5 5l14 14m0-14L5 19',
  search: 'M18 10a8 8 0 1 1-16 0 8 8 0 1 1 16 0M16 16l6 6',
};
const svg = (name, size = 21) =>
  '<svg width="' +
  size +
  '" height="' +
  size +
  '" viewBox="0 0 24 24" fill="' +
  (['play', 'stop'].includes(name) ? 'currentColor' : 'none') +
  '" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="' +
  paths[name] +
  '"/></svg>';
$$('[data-icon]').forEach((n) => (n.innerHTML = svg(n.dataset.icon)));
const canvas = $('#model'),
  strip = $('#strip'),
  stage = $('#stage'),
  dialog = $('#inventory');
const labels = ['Wszystkie', ...new Set(items.map((i) => i.group))];
const featured = [
  'grappling_hook',
  'chain_grappling_hook',
  'teddy_bear',
  'snow_launcher',
  'wind_up_helper',
  'jack_in_the_box',
  'cups_on_a_string',
  'glider',
];
const shelf = [
  ...featured.map((id) => items.find((i) => i.id === id)),
  ...items.filter((i) => !featured.includes(i.id)),
];
const filter = (k) => (k === labels[0] ? shelf : items.filter((i) => i.group === k));
let selection = items[0],
  subset = shelf,
  tab = labels[0],
  current,
  zoom = 1,
  rx = 0,
  ry = 0,
  drag = null,
  active = false,
  sound = true;
const cache = new Map(),
  thumbs = new Map();
let renderer;
const scene = new T.Scene(),
  camera = new T.OrthographicCamera(-1, 1, 1, -1, 0.1, 500);
camera.position.z = 160;
scene.add(new T.HemisphereLight(0xfffcf6, 0xffe6de, 1.66));
function sun(color, power, ...pos) {
  const l = new T.DirectionalLight(color, power);
  l.position.set(...pos);
  scene.add(l);
}
sun(0xfff9ea, 2.01, -4, 8, 4);
sun(0xfff7dc, 1.1, 4, 5, -4);
sun(0xd0e2ff, 0.53, 5, 0, 3);
function get(item) {
  if (!cache.has(item)) {
    const model = buildModel(item);
    const bounds = new T.Box3();
    model.root.updateMatrixWorld(true);
    model.root.traverseVisible((o) => {
      if (o.geometry) bounds.expandByObject(o, true);
    });
    model.size = bounds.getSize(new V());
    model.root.position.copy(bounds.getCenter(new V())).negate();
    model.origin = model.root.position.clone();
    cache.set(item, model);
  }
  return cache.get(item);
}
function frame(model, w, h, thumb = false) {
  const ratio = w / h;
  const { size, root, origin } = model;
  const full = thumb ? 0.88 : stage.classList.contains('big') ? 0.84 : 0.72;
  const span = Math.max(size.y / full, size.x / ((thumb ? 0.86 : 0.82) * ratio)) / (thumb ? 1 : zoom);
  camera.left = (-span * ratio) / 2;
  camera.right = -camera.left;
  camera.top = span / 2;
  camera.bottom = -camera.top;
  camera.updateProjectionMatrix();
  root.rotation.set(thumb ? 0 : rx, thumb ? 0 : ry, 0, 'XYZ');
  root.position.copy(origin).applyEuler(root.rotation);
  if (!thumb) root.position.y += span * 0.025;
  scene.add(root);
  renderer.render(scene, camera);
  scene.remove(root);
  if (selection.motion === 'shine' && active) canvas.style.filter = 'drop-shadow(0 0 30px #57c8f1)';
  else canvas.style.filter = '';
}
function draw() {
  if (!current) return;
  const w = stage.clientWidth,
    h = stage.clientHeight;
  const scale = Math.min(2, window.devicePixelRatio);
  if (canvas.width !== Math.floor(w * scale) || canvas.height !== Math.floor(h * scale))
    renderer.setSize(Math.floor(w * scale), Math.floor(h * scale), false);
  frame(current, w, h);
}
function thumbnail(item) {
  if (!renderer) return 'data:image/gif;base64,R0lGODlhAQABAAD/ACwAAAAAAQABAAACADs=';
  if (thumbs.has(item)) return thumbs.get(item);
  const model = get(item);
  model.run(item.motion === 'jack' ? 0.53 : 0);
  renderer.setSize(300, 238, false);
  frame(model, 300, 238, true);
  const thumb = canvas.toDataURL();
  thumbs.set(item, thumb);
  model.run(0);
  return thumb;
}
const pad = (n) => String(n).padStart(2, '0');
const stat = (icon, label, value) =>
  '<span>' + svg(icon, 27) + '<div><small>' + label + '</small><strong>' + value + '</strong></div></span>';
const searchKey = (str) =>
  str
    .normalize('NFD')
    .toLowerCase()
    .replace(/ł/g, 'l')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/_/g, ' ');
function populate() {
  strip.replaceChildren();
  for (const item of subset) {
    const button = document.createElement('button');
    button.className = 'tile';
    button.innerHTML =
      '<img alt="" draggable="false" src="' + thumbnail(item) + '"><span>' + item.name + '</span>';
    button.onclick = () => select(item);
    strip.append(button);
  }
  strip.scrollLeft = 0;
  $$('#tabs button').forEach((b) => {
    b.classList.toggle('on', b.dataset.tab === tab);
    b.setAttribute('aria-pressed', String(b.dataset.tab === tab));
  });
}
function changeTab(next, item = filter(next)[0]) {
  stop();
  tab = next;
  subset = filter(tab);
  populate();
  select(item);
  const tabs = $('#tabs'),
    chosen = $('#tabs .on');
  if (tabs.scrollWidth > tabs.clientWidth)
    tabs.scrollLeft = chosen.offsetLeft - tabs.firstElementChild.offsetLeft - 16;
}
function select(item, write = true) {
  stop();
  current = renderer ? get(item) : null;
  selection = item;
  const index = subset.indexOf(item);
  $('#position').textContent = pad(index + 1) + ' / ' + pad(subset.length);
  $('#kind').textContent = {
    Gadżety: 'Gadżet',
    Zabawki: 'Zabawka',
    Pomysły: 'Nowy pomysł',
    Warsztat: 'Warsztat',
  }[item.group];
  $('#seq').textContent = 'NR ' + pad(shelf.indexOf(item) + 1);
  $('h1').textContent = item.name;
  $('h1').classList.toggle('long', item.name.length > 11);
  $('#desc').textContent = item.description;
  const rope = item.motion === 'hook' || item.motion === 'chain',
    chain = item.motion === 'chain';
  $('#stats').innerHTML = rope
    ? stat('range', 'Zasięg', chain ? '40 bloków' : '24 bloki') +
      stat('speed', 'Zwijanie', chain ? '13 bl./s' : '10 bl./s')
    : stat('cube', 'Forma', source(item.id)) +
      stat('pack', 'Źródło', item.group === 'Pomysły' ? 'Pomysł' : 'MCC');
  $('#play span').textContent = item.action;
  canvas.setAttribute('aria-label', item.name + ' — przeciągnij, aby obrócić model');
  $$('.tile').forEach((btn, i) => btn.setAttribute('aria-pressed', String(i === index)));
  const target = strip.children[index];
  if (target) {
    const left = target.offsetLeft - strip.firstElementChild.offsetLeft - strip.scrollLeft;
    if (left < -1 || left + target.offsetWidth > strip.clientWidth + 1)
      strip.scrollBy({
        left: left < 0 ? left : left + target.offsetWidth - strip.clientWidth,
        behavior: 'instant',
      });
  }
  if (write) history.replaceState(null, '', '#' + item.id);
  reset();
}
function reset() {
  stop();
  rx = ry = 0;
  zoom = 1;
  draw();
}
function cycle(dir) {
  select(subset[(subset.indexOf(selection) + dir + subset.length) % subset.length]);
}
const audio = new Map();
function effect(file) {
  if (!sound) return;
  if (!audio.has(file)) audio.set(file, new Audio(file));
  const clip = audio.get(file);
  clip.volume = 0.34;
  clip.currentTime = 0;
  clip.play().catch(() => {});
}
function quiet() {
  for (const clip of audio.values()) clip.pause();
}
let request;
function stop() {
  if (!active) return;
  cancelAnimationFrame(request);
  active = false;
  quiet();
  current.run(0);
  $('#play i').innerHTML = svg('play');
  $('#play span').textContent = selection.action;
  draw();
}
function play() {
  if (!current) return;
  if (active) {
    stop();
    return;
  }
  active = true;
  const { motion } = selection;
  const hook = motion === 'hook' || motion === 'chain';
  const length = motion === 'chain' ? 2050 : hook ? 2500 : motion === 'glide' ? 3600 : 2200;
  const cues = hook
    ? [
        [0.07, fly],
        [0.28, hit],
        [0.52, winch],
      ]
    : motion === 'glide'
      ? [[0.02, flutter]]
      : motion === 'snow'
        ? [[0.32, snow]]
        : [];
  $('#play i').innerHTML = svg('stop');
  $('#play span').textContent = 'Zatrzymaj';
  const start = performance.now();
  function tick(time) {
    const t = Math.max(0, (time - start) / length);
    if (t >= 1) {
      stop();
      return;
    }
    while (cues.length && cues[0][0] <= t) effect(cues.shift()[1]);
    current.run(t);
    draw();
    request = requestAnimationFrame(tick);
  }
  request = requestAnimationFrame(tick);
}
function toggle() {
  if (!current) return;
  const big = stage.classList.toggle('big');
  $('#expand').innerHTML = svg(big ? 'shrink' : 'expand');
  $('#expand').title = big ? 'Wróć do kolekcji' : 'Powiększ widok';
  $('#expand').setAttribute('aria-label', $('#expand').title);
  $('#hint').innerHTML = svg('orbit') + (big ? 'PPM · Animacja　 Esc · Powrót' : 'Przeciągnij, aby obrócić');
  draw();
}
function magnify(factor) {
  zoom = T.MathUtils.clamp(zoom * factor, 0.48, 2.8);
  draw();
}
const query = $('#query');
function results() {
  const q = searchKey(query.value.trim());
  const found = items.filter((i) => searchKey(i.name + ' ' + i.id + ' ' + i.group).includes(q));
  $('#info').textContent = q
    ? 'Znaleziono: ' + found.length
    : '40 z MerryChristmasCraft i 4 nowe pomysły. Ikony 2D pokazujemy z dodaną grubością.';
  const panel = $('#results');
  panel.replaceChildren();
  if (!found.length) panel.textContent = 'Spróbuj innej nazwy lub ID.';
  for (const label of labels.slice(1)) {
    const group = found.filter((i) => i.group === label);
    if (!group.length) continue;
    const title = document.createElement('h3');
    title.textContent = label + ' · ' + group.length;
    panel.append(title);
    for (const item of group) {
      const b = document.createElement('button');
      b.innerHTML =
        '<img alt="" src="' +
        thumbnail(item) +
        '"><span>' +
        item.name +
        '<small>' +
        item.id +
        '</small></span><em>' +
        source(item.id) +
        '</em>';
      b.onclick = () => {
        dialog.close();
        changeTab(labels[0], item);
      };
      panel.append(b);
    }
  }
  panel.scrollTop = 0;
  draw();
}
async function init() {
  try {
    renderer = new T.WebGLRenderer({ canvas, alpha: true, antialias: true, preserveDrawingBuffer: true });
  } catch {
    // Preserve the inventory and the links to each design on systems without WebGL.
    $('#loading').textContent = 'Otwórz planszę z włączonym WebGL 2, aby obejrzeć modele.';
    $('#hint').hidden = true;
    document.body.classList.add('inventory-only');
    for (const name of ['#sound', '#help', '#reset', '#play', '#expand', '#minus', '#plus'])
      $(name).disabled = true;
  }
  if (renderer) await load();
  for (const label of labels) {
    const button = document.createElement('button');
    button.dataset.tab = label;
    button.innerHTML = label + '<span>' + filter(label).length + '</span>';
    button.onclick = () => changeTab(label);
    $('#tabs').append(button);
  }
  if (renderer) $('#loading').remove();
  populate();
  select(items.find((i) => i.id === location.hash.slice(1)) || items[0], false);
  new ResizeObserver(draw).observe(stage);
  canvas.onpointerdown = (e) => {
    if (e.button !== 0) return;
    drag = { x: e.clientX, y: e.clientY };
    canvas.setPointerCapture(e.pointerId);
  };
  canvas.onpointermove = (e) => {
    if (!drag) return;
    ry += (e.clientX - drag.x) * 0.011;
    rx += (e.clientY - drag.y) * 0.011;
    drag.x = e.clientX;
    drag.y = e.clientY;
    draw();
  };
  canvas.onlostpointercapture = () => (drag = null);
  canvas.oncontextmenu = (e) => {
    e.preventDefault();
    play();
  };
  canvas.onwheel = (e) => {
    e.preventDefault();
    magnify(Math.exp(-e.deltaY * 0.0012));
  };
  $('#sound').onclick = (e) => {
    sound = !sound;
    quiet();
    e.currentTarget.setAttribute('aria-pressed', sound);
    e.currentTarget.innerHTML = svg(sound ? 'sound' : 'mute');
  };
  $('#minus').onclick = () => magnify(0.8);
  $('#plus').onclick = () => magnify(1.25);
  $('#prev').onclick = () => cycle(-1);
  $('#next').onclick = () => cycle(1);
  $('#play').onclick = play;
  $('#reset').onclick = reset;
  $('#expand').onclick = toggle;
  $('#all').onclick = () => {
    stop();
    query.value = '';
    results();
    dialog.showModal();
    query.focus();
  };
  $('#help').onclick = () => $('#guide').showModal();
  query.oninput = results;
  $$('.close').forEach((b) => (b.onclick = () => b.closest('dialog').close()));
  $$('dialog').forEach((d) =>
    d.addEventListener('click', (e) => {
      if (e.target !== d) return;
      const b = d.getBoundingClientRect();
      if (e.clientX < b.left || e.clientX > b.right || e.clientY < b.top || e.clientY > b.bottom) d.close();
    }),
  );
  window.onkeydown = (e) => {
    if ($('dialog[open]') || e.ctrlKey || e.altKey || e.metaKey) return;
    const fn = {
      ArrowRight: () => cycle(1),
      ArrowLeft: () => cycle(-1),
      ' ': play,
      '+': () => magnify(1.25),
      '-': () => magnify(0.8),
      0: reset,
      f: toggle,
      Escape: () => (stage.classList.contains('big') ? toggle() : stop()),
    }[e.key];
    if (fn) {
      e.preventDefault();
      if (!e.repeat || e.key !== ' ') fn();
    }
  };
  window.onhashchange = () =>
    changeTab(labels[0], items.find((i) => i.id === location.hash.slice(1)) || items[0]);
}
init().catch((err) => {
  console.error(err);
  if ($('#loading')) $('#loading').textContent = 'Nie udało się wczytać modeli.';
});
