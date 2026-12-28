'use strict';
const $ = (id) => document.getElementById(id);
const defs = globalThis.vanillaDefaults;
const alpine = globalThis.alpineDefaults;
const locales = {
  en_us: 'English',
  pl_pl: 'Polski',
  de_de: 'Deutsch',
  fr_fr: 'Français',
  es_es: 'Español',
  ja_jp: '日本語',
};
const localeKeys = Object.keys(locales);
const words = globalThis.frostWords;
const titleActions = ['worlds', 'servers', 'create', 'options', 'quit', 'mods', 'vanilla', 'submenu'];
const actions = {
  title: [...titleActions, 'realms', 'friends', 'language', 'accessibility'],
  submenu: [...titleActions.slice(0, -1), 'back'],
  pause: ['resume', 'vanilla', 'disconnect'],
  hud: [],
};
const flags = ['alpine', 'java_title', 'classic', 'stock', 'stock_pause', 'panorama', 'click', 'hover'];
const image = (w) => /^image[0-3]$/.test(w.id),
  splash = (w) => w.id.startsWith('splash-');
const menu = () => ['title', 'submenu', 'pause'].includes(page);
const imageMask = (layout) =>
  pages.reduce(
    (mask, p) =>
      layout[p].reduce(
        (m, w) => m | (image(w) ? 1 << Number(w.id.at(-1)) : 0) | (w.art === undefined ? 0 : 1 << w.art),
        mask,
      ),
    0,
  );
const needsFiles = () => Boolean(data.video || data.images || data.click || data.hover);
let locale = 'en_us',
  filesOpen = false,
  assets = {},
  pending = false;

// The direct theme link uses its own draft so opening a demo never overwrites a project.
const showAlpine = location.hash === '#alpine';
const cache = showAlpine ? 'frostui/alpine/v1' : 'frostui/layout/v1';
const icons = {
  undo: 'M9 5 3 10l6 5 M4 10h10a6 6 0 0 1 0 12h-2',
  redo: 'M15 5l6 5-6 5m5-5H10a6 6 0 0 0 0 12h2',
  export: 'M12 2v13m-5-5 5 5 5-5M4 16v5h16v-5',
  import: 'M12 16V3M7 8l5-5 5 5M4 16v5h16v-5',
  plus: 'M4 12h16M12 4v16',
  up: 'M5 10l7-7 7 7M12 3v18',
  down: 'M5 14l7 7 7-7M12 3v18',
  reset: 'M4 4v6h6M4 10a8.5 8.5 0 1 1 0 5',
  grid: 'M3 3h18v18H3zM9 3v18m6-18v18M3 9h18M3 15h18',
  snap: 'M3 4v10a9 9 0 0 0 18 0V4h-5v10a4 4 0 0 1-8 0V4zM4 9h4m8 0h4',
  play: 'M6 4v16l14-8z',
  title: 'M3 3h18v18H3zM3 9h18M9 9v12',
  submenu: 'M4 3v14h15M14 12l5 5-5 5M10 4h11',
  pause: 'M6 4h4v16H6zM15 4h4v16h-4z',
  hud: 'M3 9V3h6m6 0h6v6M3 15v6h6m6 0h6v-6M7 12h10M12 7v10',
  inventory: 'M5 20V8a6 6 0 0 1 6-6h2a6 6 0 0 1 6 6v12H5zM5 12h14M9 7h6M9 15h6',
  visible: 'M2 12Q12 -3 22 12Q12 27 2 12ZM15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
  off: 'M3 3l18 18M6 8l-4 4q6 8 13 6M10 6q6-2 12 6l-3 3',
  type: 'M4 7V4h16v3M12 4v16M8 20h8',
  action: 'M3 6h18v12H3zM9 12h6',
};
const svg = (key) =>
  '<svg class="type" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="' +
  icons[key] +
  '"/></svg>';
const titles = {
  title: ['Menu główne', 'Title menu'],
  pause: ['Pauza', 'Pause'],
  hud: ['HUD', 'HUD'],
  inventory: ['Ekwipunek', 'Inventory'],
  submenu: ['Podmenu', 'Submenu'],
  undo: ['Cofnij', 'Undo'],
  redo: ['Ponów', 'Redo'],
  import: ['Importuj', 'Import'],
  export: ['Eksportuj', 'Export'],
  front: ['Wyżej', 'Move up'],
  back: ['Niżej', 'Move down'],
  add: ['Dodaj element', 'Add element'],
  reset: ['Przywróć', 'Reset'],
  grid: ['Siatka', 'Grid'],
  snap: ['Przyciąganie', 'Snapping'],
  preview: ['Podgląd', 'Preview'],
  visible: ['Ukryj', 'Hide'],
  off: ['Pokaż', 'Show'],
};
const clone = structuredClone,
  clamp = (n, lo, hi) => Math.min(hi, Math.max(lo, n));
let lang = 1,
  page = 'title',
  selected = 'worlds',
  preview = false,
  snap = true,
  grid = false,
  drag;
const t = (pl, en) => (lang ? en : pl),
  word = (id) => titles[id][lang];
const label = (w) => {
  const action = w.action || w.id;
  if (w.game_label && Object.hasOwn(words, action)) return words[action][localeKeys.indexOf(locale)];
  if (locale === 'pl_pl' && w.label) return w.label;
  return w.translations?.[locale] || w.en || w.label;
};
const isText = (w) =>
  ['heading', 'subtitle', 'version', 'copyright'].includes(w.id) ||
  w.id.startsWith('text-') ||
  splash(w) ||
  image(w);
const fixed = (w) => ['chat', 'boss'].includes(w.id);
const color = (hex) => (hex.length === 9 ? '#' + hex.slice(3) + hex.slice(1, 3) : hex);
const opaque = (hex) => '#' + hex.slice(-6);
const alpha = (hex) => (hex.length === 9 ? parseInt(hex.slice(1, 3), 16) : 255);
const pages = ['title', 'pause', 'hud', 'submenu'];
const attributes = ['art', 'game_label', 'action', 'motion', 'splashes', 'translations', 'game_splash'];
const safe = (str) =>
  typeof str === 'string' && Array.from(str).length <= 64 && !/[\x00-\x1f\x7f-\x9f]/.test(str);
function upgrade(layout) {
  // Before the media editor, version 1 had no stock flags or submenu.
  return {
    alpine: false,
    java_title: false,
    submenu: clone(defs.submenu),
    classic: false,
    stock: false,
    stock_pause: false,
    panorama: false,
    video: 0,
    images: 0,
    click: false,
    hover: false,
    volume: 50,
    ...layout,
    ...(layout?.stock === true &&
    layout.java_title === undefined &&
    Array.isArray(layout.title) &&
    layout.title.some((w) => w?.id === 'worlds')
      ? { title: clone(defs.title), java_title: true }
      : {}),
  };
}
function valid(data) {
  const hex = (v) => typeof v === 'string' && /^#([0-9a-f]{6}|[0-9a-f]{8})$/i.test(v);
  const number = (v, min, max) => Number.isInteger(v) && v >= min && v <= max;
  if (
    !data ||
    data.version !== 1 ||
    !number(data.blur, 0, 10) ||
    !number(data.snow, 0, 360) ||
    !number(data.push, 0, 100) ||
    typeof data.winter !== 'boolean' ||
    typeof data.landscape !== 'boolean' ||
    !hex(data.background) ||
    !number(data.video, 0, 72) ||
    !number(data.images, 0, 15) ||
    !number(data.volume, 0, 100) ||
    !flags.every((k) => typeof data[k] === 'boolean') ||
    Object.keys(data).some((k) => !Object.hasOwn(defs, k))
  )
    return false;
  return (
    pages.every((p) => {
      const ids = new Set();
      if (!Array.isArray(data[p]) || data[p].length > 32) return false;
      return data[p].every((w) => {
        if (
          !w ||
          typeof w.id !== 'string' ||
          ids.has(w.id) ||
          w.id.length > 40 ||
          !/^[-\w]+$/.test(w.id) ||
          !(
            image(w) ||
            w.id.startsWith('text-') ||
            (p === 'hud'
              ? defs.hud.some((a) => a.id === w.id)
              : (p === 'title' && ['version', 'copyright'].includes(w.id)) ||
                ['heading', 'subtitle', ...actions[p]].includes(w.id) ||
                splash(w) ||
                w.id.startsWith('button-'))
          ) ||
          ('art' in w && (fixed(w) || image(w) || !number(w.art, 0, 3))) ||
          (w.action !== undefined && typeof w.action !== 'string') ||
          (w.action && (isText(w) || !actions[p].includes(w.action))) ||
          (w.id.startsWith('button-') && !w.action) ||
          ['game_label', 'game_splash', 'motion'].some((k) => k in w && typeof w[k] !== 'boolean') ||
          ('translations' in w &&
            (!w.translations ||
              typeof w.translations !== 'object' ||
              Array.isArray(w.translations) ||
              !Object.entries(w.translations).every(
                ([key, v]) => localeKeys.slice(2).includes(key) && safe(v),
              ))) ||
          ('splashes' in w &&
            (!Array.isArray(w.splashes) || w.splashes.length > 32 || !w.splashes.every(safe))) ||
          (!splash(w) && (w.game_splash || w.splashes?.length))
        )
          return false;
        ids.add(w.id);
        if (fixed(w)) {
          const def = defs.hud.find((a) => a.id === w.id);
          if (w.w !== def.w || w.h !== def.h || (w.id === 'chat' && !w.visible)) return false;
        }
        return (
          Object.keys(w).every((k) => Object.hasOwn(defs.title[0], k) || attributes.includes(k)) &&
          safe(w.en) &&
          safe(w.label) &&
          number(w.w, 8, 480) &&
          number(w.h, 8, 270) &&
          number(w.x, 0, 480 - w.w) &&
          number(w.y, 0, 270 - w.h) &&
          typeof w.size === 'number' &&
          w.size >= 0.5 &&
          w.size <= 4 &&
          typeof w.visible === 'boolean' &&
          hex(w.color) &&
          hex(w.text)
        );
      });
    }) && imageMask(data) === data.images
  );
}
let data = clone(showAlpine ? alpine : defs);
const studio = titleStudio({ $, t, render, renderScene, warn: (msg) => dialog('Resource pack', msg, 'OK') });
const layerName = (w) =>
  w.game_splash ? t('Hasło z gry', 'Game splash') : label(w) || words[w.id]?.[lang ? 0 : 1] || w.id;
const layers = () => data[page] || [],
  active = () => layers().find((w) => w.id === selected);
const past = [],
  future = [];
// History shares immutable media payloads. A drag only snapshots the layout.
function remember(before, previous = assets, auto = true) {
  if (JSON.stringify(data) === JSON.stringify(before) && previous === assets) return;
  if (auto) {
    for (const [p, flag] of [
      ['title', 'stock'],
      ['pause', 'stock_pause'],
    ]) {
      const affects = [
        p,
        'winter',
        'classic',
        'click',
        'hover',
        'volume',
        ...(p === 'title' ? ['video', 'panorama', 'landscape', 'background', 'submenu'] : []),
      ];
      if (affects.some((k) => JSON.stringify(before[k]) !== JSON.stringify(data[k]))) {
        // Restoring the last changed layer also restores native screen ownership.
        data[flag] =
          data.java_title &&
          !data.alpine &&
          affects.every((k) => JSON.stringify(data[k]) === JSON.stringify(defs[k]));
      }
    }
    if (JSON.stringify(before.submenu) !== JSON.stringify(data.submenu)) {
      let entry = data.title.find((w) => (w.action || w.id) === 'submenu');
      if (!entry && data.title.length < 32) {
        entry = clone(defs.title.find((w) => w.id === 'submenu'));
        if (data.title.some((w) => w.id === entry.id))
          Object.assign(entry, { id: 'button-' + Date.now(), action: 'submenu' });
        data.title.push(entry);
      }
      if (entry && !data.title.some((w) => w.visible && (w.action || w.id) === 'submenu'))
        entry.visible = true;
      data.stock = false;
    }
  }
  past.push({ data: before, assets: previous });
  if (past.length > 80) past.shift();
  // Drop the oldest states if multiple imported movies would accumulate.
  const movies = new Set();
  for (let i = past.length - 1; i >= 0; i--) {
    if (past[i].assets.video) movies.add(past[i].assets.video);
    if (movies.size > 3) {
      past.splice(0, i + 1);
      break;
    }
  }
  future.length = 0;
  storeLayout();
}
function storeLayout() {
  try {
    if (needsFiles()) {
      // Keep binary projects in memory until explicitly archived. Do not
      // save a JSON draft that would lose the user's media on next launch.
      $('status').textContent = t('Zapisz projekt jako ZIP', 'Export ZIP to save media');
    } else {
      localStorage.setItem(cache, JSON.stringify(data));
      $('status').textContent = t('Zapisano lokalnie', 'Saved locally');
    }
  } catch {
    $('status').textContent = t('Wyeksportuj przed zamknięciem', 'Export before closing');
  }
  $('undo').disabled = !past.length;
  $('redo').disabled = !future.length;
}
function change(fn, auto = true) {
  const before = clone(data),
    previous = assets;
  fn();
  remember(before, previous, auto);
  render();
}
function historyStep(a, b) {
  if (!a.length) return;
  b.push({ data, assets });
  ({ data, assets } = a.pop());
  storeLayout();
  render();
}
try {
  const saved = upgrade(JSON.parse(localStorage.getItem(cache)));
  // Preserve custom projects made with older versions of the editor.
  if (valid(saved) && !(saved.video || saved.click || saved.hover || saved.images)) data = saved;
} catch {}
function choose(next) {
  filesOpen = false;
  page = next;
  selected = layers().find((w) => w.visible)?.id;
  render();
}
function select(id) {
  filesOpen = false;
  selected = id;
  render();
}
function action(id) {
  const w = layers().find((w) => w.id === id);
  if (data.click) play('click');
  if (w.action) id = w.action;
  if (id === 'submenu') return choose('submenu');
  if (id === 'back') return choose('title');

  // The preview never joins a server, launches a world or quits the browser.
  if (id === 'resume') choose('hud');
  else if (id === 'disconnect') choose('title');
  else $('hint').textContent = t('Akcja w grze · ', 'In-game action · ') + layerName(w);
}
function button(title, icon, fn, show = true) {
  const el = document.createElement('button');
  el.title = title;
  el.setAttribute('aria-label', title);
  el.innerHTML = svg(icon);
  if (show) {
    const name = document.createElement('span');
    name.textContent = title;
    el.append(name);
  }
  el.onclick = fn;
  return el;
}
function render() {
  document.documentElement.lang = t('pl', 'en');
  $('language').textContent = t('EN', 'PL');
  $('openStudio').hidden = !!window.frostStudio || page !== 'title';
  $('openStudio').textContent = t('Podgląd Java', 'Java preview');
  $('language').title = t('English', 'Polski');
  document.querySelectorAll('button[data-icon]').forEach((b) => {
    const name = b.id === 'preview' && preview ? t('Edytuj', 'Edit') : word(b.id);
    b.title = name;
    b.setAttribute('aria-label', name);
    b.innerHTML =
      svg(b.dataset.icon) +
      (['preview', 'export', 'import', 'reset'].includes(b.id) ? '<span>' + name + '</span>' : '');
  });
  $('palette').hidden = true;
  const theme = themeName();
  options(
    $('theme'),
    {
      vanilla: 'Vanilla',
      alpine: 'Frost Alpine',
      custom: t('Własny układ', 'Custom layout'),
    },
    theme,
    t('Szablon', 'Preset'),
  );
  $('theme').querySelector('[value=custom]').disabled = true;
  options($('locale'), locales, locale, t('Język gry', 'Game language'));
  $('layoutTab').textContent = t('Układ', 'Layout');
  $('mediaTab').textContent = t('Multimedia', 'Media');
  $('screenLabel').textContent = t('Ekrany', 'Screens');
  $('layersLabel').textContent = t('Warstwy', 'Layers');
  $('screenName').textContent = word(page);
  $('screens').replaceChildren(
    ...['title', 'submenu', 'pause', 'hud', 'inventory'].map((p) => {
      const el = button(word(p), p, () => choose(p));
      el.setAttribute('aria-pressed', p === page);
      return el;
    }),
  );
  $('add').disabled = page === 'inventory' || layers().length >= 32;
  $('grid').setAttribute('aria-pressed', grid);
  $('snap').setAttribute('aria-pressed', snap);
  $('preview').setAttribute('aria-pressed', preview);
  $('hint').textContent =
    preview && !data.winter
      ? t('Esc kończy podgląd.', 'Esc closes the preview.')
      : page === 'inventory'
        ? t('Poglądowe rozmycie tła', 'Background blur preview')
        : preview
          ? t(
              'Porusz myszą, żeby rozgarnąć śnieg. Esc kończy podgląd.',
              'Move to sweep the snow. Esc closes the preview.',
            )
          : t(
              'Przeciągnij element lub użyj strzałek. Shift przyspiesza.',
              'Drag an element or use arrow keys. Hold Shift to move faster.',
            );
  renderScene();
  renderLayers();
  inspector();
}
function renderLayers() {
  const idx = layers().indexOf(active());
  $('front').disabled = idx < 0 || idx === layers().length - 1;
  $('back').disabled = idx <= 0;
  const rows = layers()
    .slice()
    .reverse()
    .map((w) => {
      const row = document.createElement('div');
      row.className = 'layer' + (w.id === selected ? ' active' : '') + (!w.visible ? ' hidden' : '');
      const name = layerName(w);
      const pick = button(name, isText(w) ? 'type' : 'action', () => {
        preview = false;
        select(w.id);
      });
      const icon = w.visible ? 'visible' : 'off';
      const toggle = button(
        word(icon) + ' · ' + name,
        icon,
        () =>
          change(() => {
            w.visible = !w.visible;
          }),
        false,
      );
      if (w.id === 'chat') toggle.disabled = true;
      row.append(pick, toggle);
      return row;
    });
  $('layers').replaceChildren(...rows);
}
function position(node, w) {
  Object.assign(node.style, {
    left: w.x / 4.8 + '%',
    top: w.y / 2.7 + '%',
    width: w.w / 4.8 + '%',
    height: w.h / 2.7 + '%',
    color: color(w.text),
    backgroundColor: color(w.color),
  });
  const value = node.querySelector('span')?.textContent || label(w);
  const size = Math.min(
    w.size * 9,
    w.h,
    (w.w - 2) /
      Math.max(
        1,
        Array.from(value).reduce((sum, c) => sum + (/[\u3000-\u9fff]/.test(c) ? 1 : 0.65), 0),
      ),
  );
  node.style.fontSize = size / 4.8 + 'cqw';
}
function renderScene() {
  const inventory = page === 'inventory',
    scene = $('frame');
  const javaTitle = page === 'title' && data.java_title;
  const alpineMenu = data.alpine && menu();
  studio.begin(javaTitle || alpineMenu, data, assets, page);
  scene.classList.toggle('grid', grid && !preview && !inventory);
  scene.classList.toggle('preview', preview);
  const title = page === 'title' || page === 'submenu';
  scene.classList.toggle('classic', data.classic && menu());
  scene.classList.toggle('panorama', title && data.panorama);
  $('sky').style.backgroundImage = !title || data.landscape ? 'url("range.png")' : 'none';
  $('movie').hidden = studio.live || !(title && data.video && assets.video);
  paintFrame();

  $('sky').style.backgroundColor = opaque(data.background);
  $('sky').style.filter = inventory
    ? 'blur(' + data.blur + 'px) brightness(.65)'
    : page === 'pause'
      ? 'brightness(.43)'
      : 'none';
  $('mock').innerHTML = inventory
    ? '<div class="inventory">' + word(page) + '<div class="slots"></div></div>'
    : '';
  $('widgets').replaceChildren(
    ...layers()
      .filter((w) => w.visible)
      .map((w) => {
        const box = document.createElement('div');
        box.className =
          'piece' + (isText(w) || page === 'hud' ? '' : ' action') + (w.id === 'heading' ? ' logo' : '');
        box.dataset.id = w.id;
        const caption = document.createElement('span');
        box.setAttribute('aria-label', layerName(w));
        if (image(w) || w.art !== undefined) {
          const slot = image(w) ? Number(w.id.at(-1)) : w.art;
          if (studio.live) studio.paint(box, w, '', !isText(w), slot + 1);
          else {
            box.classList.add('rendered');
            const bitmap = document.createElement('canvas');
            bitmap.width = bitmap.height = 256;
            drawPixels(bitmap, assets[image(w) ? w.id : 'image' + w.art], 0);
            box.append(bitmap);
          }
        } else {
          caption.textContent = label(w);
          if (splash(w)) {
            box.classList.add('splash');
            box.classList.toggle('motion', w.motion !== false);
            if (preview && !w.game_splash && w.splashes?.length)
              caption.textContent = [label(w), ...w.splashes][
                Math.floor(Math.random() * (w.splashes.length + 1))
              ];
          }

          box.append(caption);
          if (javaTitle || alpineMenu) studio.paint(box, w, caption.textContent, !isText(w));
          if (!caption.textContent && !isText(w)) caption.textContent = layerName(w);
        }
        if (preview && data.hover && box.classList.contains('action'))
          box.onpointerenter = () => play('hover');
        position(box, w);
        if (selected === w.id && !preview) {
          box.classList.add('selected');
          if (!fixed(w) && !image(w)) {
            const handle = document.createElement('i');
            handle.className = 'handle';
            box.append(handle);
          }
        }
        return box;
      }),
  );
  studio.update();
  $('coords').textContent = active() && !preview ? 'X ' + active().x + '   Y ' + active().y : '';
}
function section(parent, title) {
  parent.replaceChildren();
  const head = document.createElement('h2');
  head.textContent = title;
  parent.append(head);
}
function input(parent, cfg, key, title, type, opts = {}) {
  const block = document.createElement('label');
  const name = document.createElement('span');
  name.textContent = title;
  const control = document.createElement('input');
  control.type = type;
  control.id = 'field-' + key;
  control.setAttribute('aria-label', title);
  let before;
  const val = () => (type === 'color' ? opaque(cfg[key]) : (cfg[key] ?? (key === 'motion' ? true : '')));
  Object.assign(control, opts);
  if (type === 'checkbox') control.checked = val();
  else control.value = val();
  if (type === 'text') control.maxLength = 64;
  if (type === 'range') {
    const row = document.createElement('div');
    row.className = 'row';
    const value = document.createElement('output');
    value.className = 'readout';
    value.textContent = val();
    row.append(name, value);
    block.append(row);
    control.addEventListener('input', () => {
      value.textContent = control.value;
    });
  } else if (type === 'number') {
    const tiny = document.createElement('small');
    tiny.textContent = title;
    block.append(tiny);
  } else {
    block.append(name);
    if (type !== 'text') block.className = 'row';
  }
  block.append(control);
  parent.append(block);
  control.oninput = () => {
    if (type === 'number' && (!control.validity.valid || !Number.isInteger(control.valueAsNumber))) return;
    before ??= clone(data);
    if (localeKeys.slice(2).includes(key)) active().translations = cfg;
    if (type === 'checkbox') cfg[key] = control.checked;
    else if (type === 'range' || type === 'number') {
      if (!Number.isFinite(control.valueAsNumber)) return;
      cfg[key] = control.valueAsNumber;
    } else if (type === 'color')
      cfg[key] = cfg[key].length === 9 ? cfg[key].slice(0, 3) + control.value.slice(1) : control.value;
    else cfg[key] = control.value;
    if (key === 'opacity')
      active().color = '#' + cfg.opacity.toString(16).padStart(2, '0') + opaque(active().color).slice(1);
    renderScene();
    renderLayers();
  };
  control.onchange = () => {
    if (before) {
      remember(before);
      before = null;
    }
    if (type === 'number') {
      for (const field of ['x', 'y', 'w', 'h']) {
        const node = $('field-' + field);
        if (node) node.max = { x: 480 - cfg.w, y: 270 - cfg.h, w: 480 - cfg.x, h: 270 - cfg.y }[field];
      }
    }
    if (type === 'checkbox') inspector();
    updatePreset();
  };
  if (type === 'number') {
    control.required = true;
    control.onblur = () => {
      control.value = val();
    };
  }
}
function note(parent, text) {
  const el = document.createElement('p');
  el.className = 'note';
  el.textContent = text;
  parent.append(el);
}
function inspector() {
  const w = active(),
    p = $('properties'),
    f = $('effects');
  $('layoutTab').setAttribute('aria-pressed', !filesOpen);
  $('mediaTab').setAttribute('aria-pressed', filesOpen);
  p.hidden = filesOpen;
  $('files').hidden = !filesOpen;
  if (filesOpen) {
    f.hidden = true;
    renderFiles();
    return;
  }
  section(p, page === 'inventory' ? word(page) : t('Właściwości', 'Properties'));
  if (w) {
    if (image(w)) {
      note(p, t('Obraz z przezroczystością', 'Image with transparency'));
    } else if (!fixed(w) && !['clock', 'coords'].includes(w.id)) {
      if (!isText(w)) {
        const name = document.createElement('label');
        name.htmlFor = 'binding';
        name.textContent = t('Akcja', 'Button action');
        p.append(name);
        const control = document.createElement('select');
        control.id = 'binding';
        options(
          control,
          Object.fromEntries(actions[page].map((id) => [id, words[id][lang ? 0 : 1]])),
          w.action || w.id,
          t('Akcja', 'Button action'),
        );
        control.onchange = () =>
          change(() => {
            const previous = w.action || w.id;
            w.action = control.value;
            const values = words[w.action];
            if (w.game_label || w.en === words[previous]?.[0]) {
              w.en = values[0];
              w.label = values[1];
              w.translations = Object.fromEntries(
                localeKeys.slice(2).map((lang, i) => [lang, values[i + 2]]),
              );
            }
            if (['mods', 'vanilla', 'submenu'].includes(w.action)) w.game_label = false;
          });
        p.append(control);
        if (!['mods', 'vanilla', 'submenu'].includes(w.action || w.id))
          input(p, w, 'game_label', t('Tłumaczenie z gry', 'Use game translation'), 'checkbox');
      }
      if (splash(w)) {
        input(p, w, 'game_splash', t('Hasło z gry', 'Use game splash'), 'checkbox');

        input(p, w, 'motion', t('Pulsowanie', 'Pulse'), 'checkbox');
        if (w.game_splash)
          note(
            p,
            t('Hasło wybiera gra przy otwieraniu menu.', 'The game chooses the splash when the title opens.'),
          );
        else splashLines(p, w);
      }
      if ((w.id === 'heading' && page === 'pause') || ['version', 'copyright'].includes(w.id))
        input(p, w, 'game_label', t('Tłumaczenie z gry', 'Use game translation'), 'checkbox');
      if (!w.game_splash && !w.game_label) {
        input(p, w, 'en', t('Tekst EN', 'English label'), 'text');
        input(p, w, 'label', t('Tekst PL', 'Polish label'), 'text');
        if (localeKeys.indexOf(locale) > 1) {
          input(p, w.translations || {}, locale, locales[locale], 'text');
        }
      }
    } else
      note(
        p,
        {
          chat: t(
            'Czat wraca na swoje miejsce podczas pisania.',
            'Chat returns to its usual position while typing.',
          ),
          boss: t(
            'Nazwa bossa i kolejne paski przesuwają się razem.',
            'The boss name and stacked bars move together.',
          ),
          coords: t('Pozycja gracza w świecie', 'Player position in the world'),
          clock: t('Czas w świecie gry', 'In-game time'),
        }[w.id],
      );
    if (!fixed(w) && !image(w)) {
      const row = document.createElement('div');
      row.className = 'row file-row';
      const slot = w.art ?? [0, 1, 2, 3].find((i) => !(data.images & (1 << i)));
      const replace = button(t('Zastąp grafikę', 'Replace image'), 'import', () =>
        pickFile('image' + slot, w),
      );
      replace.id = 'replaceArt';
      replace.disabled = slot === undefined;
      row.append(replace);
      if (w.art !== undefined) {
        const reset = button(
          t('Przywróć oryginał', 'Restore original'),
          'reset',
          () =>
            change(() => {
              delete w.art;
              pruneImages();
            }),
          false,
        );
        reset.id = 'removeArt';
        row.append(reset);
      }
      p.append(row);
      if (slot === undefined) note(p, t('Wykorzystano 4 obrazy.', 'All 4 image slots are in use.'));
    }
    const group = document.createElement('div');
    group.className = 'pair';
    p.append(group);
    for (const [key, min, max] of [
      ['x', 0, 480 - w.w],
      ['y', 0, 270 - w.h],
      ['w', 8, 480 - w.x],
      ['h', 8, 270 - w.y],
    ]) {
      if (fixed(w) && 'wh'.includes(key)) continue;
      input(group, w, key, key.toUpperCase(), 'number', { min, max, step: 1 });
    }
    const rowActions = document.createElement('div');
    rowActions.className = 'row';
    p.append(rowActions);
    const center = button(t('Wyśrodkuj', 'Centre'), 'snap', () =>
      change(() => {
        w.x = Math.round((480 - w.w) / 2);
      }),
    );
    rowActions.append(center);
    const original = (data.alpine ? alpine : defs)[page]?.find((item) => item.id === w.id);
    if (original && (data.java_title || data.alpine)) {
      const reset = button(t('Przywróć warstwę', 'Reset layer'), 'reset', () =>
        change(() => {
          layers()[layers().indexOf(w)] = clone(original);
          if (w.art !== undefined) pruneImages();
        }),
      );
      reset.id = 'resetLayer';
      rowActions.append(reset);
    }
    if (/^(text-|button-|splash-|image)/.test(w.id)) {
      const remove = document.createElement('button');
      remove.textContent = t('Usuń', 'Delete');
      remove.onclick = () =>
        change(() => {
          layers().splice(layers().indexOf(w), 1);
          pruneImages();
          selected = null;
        });
      rowActions.append(remove);
    }
    if (!fixed(w) && !image(w)) {
      const line = document.createElement('div');
      line.className = 'line';
      p.append(line);
      input(p, w, 'size', t('Skala tekstu', 'Text scale'), 'range', { min: 0.5, max: 4, step: 0.1 });
      input(p, w, 'text', t('Kolor tekstu', 'Text colour'), 'color');
      input(p, w, 'color', t('Tło elementu', 'Element fill'), 'color');
      input(p, { opacity: alpha(w.color) }, 'opacity', t('Krycie tła', 'Fill opacity'), 'range', {
        min: 0,
        max: 255,
        step: 1,
      });
    }
  } else if (page === 'inventory') {
    note(
      p,
      t(
        'Filtr działa za ekwipunkiem gracza. Sloty i podpowiedzi pozostają ostre.',
        'Only the scene behind your inventory is blurred. Slots and tooltips stay sharp.',
      ),
    );
    input(p, data, 'blur', t('Rozmycie', 'Blur'), 'range', { min: 0, max: 10 });
    note(p, t('Przy 0 obowiązuje ustawienie gry.', '0 keeps the game setting.'));
  } else
    note(
      p,
      t(
        'Wybierz element na podglądzie lub z listy warstw.',
        'Pick a widget on the canvas or in the layer list.',
      ),
    );
  f.hidden = !menu();
  if (f.hidden) return;
  section(f, t('Sceneria', 'Scene'));
  if (page === 'title' && (data.java_title || data.alpine)) {
    if (!studio.live && !studio.pack && !data.alpine)
      note(
        f,
        t(
          'Offline używa grafik Frost UI. Oryginalny wygląd Minecrafta zobaczysz w Podglądzie Java.',
          'Offline uses Frost UI artwork. Open Java preview to see the original game resources.',
        ),
      );
    if (['realms', 'friends'].includes(w?.action || w?.id))
      note(
        f,
        t('W Horizon ten przycisk otwiera menu gry.', 'In Horizon this button opens the original menu.'),
      );
  } else if (page === 'pause' && data.stock_pause) {
    note(
      f,
      t(
        'Gra wyświetla oryginalny ekran. Edycja zmieni go na układ Frost UI widoczny w podglądzie.',
        'The game uses its original screen until you edit it. The canvas shows the editable version.',
      ),
    );
  }
  if (page === 'submenu') {
    const linked = data.title.some((w) => w.visible && (w.action || w.id) === 'submenu');
    note(
      f,
      linked
        ? t('Dostęp z menu głównego.', 'Linked from the title menu.')
        : t('Dodaj w menu przycisk Więcej.', 'Link a More button on the title menu.'),
    );
  }
  if (!data.alpine && (!data.java_title || page !== 'title'))
    input(f, data, 'classic', t('Klasyczne przyciski', 'Classic buttons'), 'checkbox');
  if (page !== 'pause' && !data.video) {
    input(
      f,
      data,
      'panorama',
      data.alpine ? t('Panorama alpejska', 'Alpine panorama') : t('Panorama gry', 'Game panorama'),
      'checkbox',
    );
    if (!data.panorama) input(f, data, 'landscape', t('Górski krajobraz', 'Mountain landscape'), 'checkbox');
    if (!data.panorama && !data.landscape)
      input(f, data, 'background', t('Tło menu', 'Menu background'), 'color');
  }
  input(f, data, 'winter', t('Zimowe opady', 'Winter snow'), 'checkbox');
  if (data.winter) {
    input(f, data, 'snow', t('Liczba płatków', 'Snowflakes'), 'range', { min: 0, max: 360 });
    input(f, data, 'push', t('Zasięg kursora', 'Pointer reach'), 'range', { min: 0, max: 100 });
  }
}
function move(w, x, y) {
  w.x = clamp(Math.round(x), 0, 480 - w.w);
  w.y = clamp(Math.round(y), 0, 270 - w.h);
}
const stage = $('widgets');
stage.onpointerdown = (e) => {
  if (e.button !== 0 || drag) return;
  const box = e.target.closest('.piece');
  if (preview) {
    if (box?.classList.contains('action')) action(box.dataset.id);
    return;
  }
  if (!box) {
    select(null);
    return;
  }
  const resize = e.target.classList.contains('handle');
  select(box.dataset.id);
  if (resize && fixed(active())) return;
  stage.setPointerCapture(e.pointerId);
  drag = { before: clone(data), start: { ...active() }, id: e.pointerId, x: e.clientX, y: e.clientY, resize };
};
stage.onpointermove = (e) => {
  if (!drag || drag.id !== e.pointerId) return;
  const r = stage.getBoundingClientRect(),
    w = active(),
    s = drag.start;
  const dx = Math.round((480 * (e.clientX - drag.x)) / r.width),
    dy = Math.round((270 * (e.clientY - drag.y)) / r.height);
  if (drag.resize) {
    w.w = clamp(s.w + dx, 8, 480 - w.x);
    w.h = clamp(s.h + dy, 8, 270 - w.y);
  } else {
    let x = s.x + dx,
      y = s.y + dy;
    if (snap && !e.altKey) {
      const neighbors = layers().filter((n) => n.visible && n !== w);
      function align(pos, size, axis, len, extent) {
        if (grid) pos = Math.round(pos / 10) * 10;
        const anchors = [
          extent / 2,
          ...neighbors.flatMap((v) => [v[axis], v[axis] + v[len] / 2, v[axis] + v[len]]),
        ];
        let best = 3,
          result = pos;
        for (const target of anchors)
          for (const edge of [0, size / 2, size]) {
            const d = Math.abs(target - (pos + edge));
            if (d < best) {
              best = d;
              result = target - edge;
            }
          }
        return result;
      }
      x = align(x, w.w, 'x', 'w', 480);
      y = align(y, w.h, 'y', 'h', 270);
    }
    move(w, x, y);
    $('guideX').hidden = Math.abs(w.x + w.w / 2 - 240) > 0.5;
    $('guideY').hidden = Math.abs(w.y + w.h / 2 - 135) > 0.5;
  }
  for (const key of ['x', 'y', 'w', 'h']) if ($('field-' + key)) $('field-' + key).value = w[key];
  renderScene();
};
function endDrag(e) {
  if (!drag || drag.id !== e.pointerId) return;
  const old = drag.before;
  drag = null;
  $('guideX').hidden = $('guideY').hidden = true;
  if (e.type === 'pointercancel') data = old;
  else remember(old);
  render();
}
stage.onlostpointercapture = stage.onpointercancel = stage.onpointerup = endDrag;
$('openStudio').onclick = () => {
  $('confirm').querySelector('code').textContent = 'tools/frostui studio';
  dialog(
    'Java 26.3',
    t(
      'Uruchom to polecenie w katalogu HorizonMods, potem otwórz lokalny edytor. Własny projekt przeniesiesz przez Eksport i Import.',
      'Run this command in HorizonMods, then open the local editor. Use Export and Import to move a project between editors.',
    ),
    t('Otwórz edytor', 'Open Studio'),
    () => window.open('http://127.0.0.1:18634/', '_blank', 'noopener,noreferrer'),
    true,
  );
};
$('language').onclick = () => {
  lang = 1 - lang;
  storeLayout();
  render();
};
$('undo').onclick = () => historyStep(past, future);
$('redo').onclick = () => historyStep(future, past);
$('add').onclick = () => {
  const panel = $('palette');
  panel.hidden = !panel.hidden;
  const entries = [
    ['text', t('Tekst', 'Text')],
    ['panel', t('Prostokąt', 'Panel')],
    ['image', t('Obraz', 'Image')],
  ];
  if (menu()) entries.push(['button', t('Przycisk', 'Button')], ['splash', t('Hasło', 'Splash')]);
  panel.replaceChildren(
    ...entries.map(([key, title]) => {
      const item = button(title, key === 'button' ? 'action' : 'type', () => addWidget(key));
      item.id = 'new-' + key;
      item.disabled = key === 'image' && data.images === 15;
      return item;
    }),
  );
};
for (const [id, delta] of [
  ['front', 1],
  ['back', -1],
]) {
  $(id).onclick = () =>
    change(() => {
      const list = layers(),
        i = list.indexOf(active());
      list.splice(i + delta, 0, ...list.splice(i, 1));
    });
}
$('preview').onclick = () => {
  preview = !preview;
  render();
};
$('grid').onclick = () => {
  grid = !grid;
  render();
};
$('snap').onclick = () => {
  snap = !snap;
  render();
};
window.addEventListener('keydown', (e) => {
  if (pending || $('confirm').open || ['INPUT', 'TEXTAREA', 'SELECT'].includes(e.target.tagName) || drag)
    return;
  if (e.key === 'Escape') {
    if (preview && page === 'submenu') return choose('title');
    preview = false;
    render();
    return;
  }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') {
    e.preventDefault();
    $(e.shiftKey ? 'redo' : 'undo').click();
    return;
  }
  const dir = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] }[e.key];
  const w = active();
  if (!dir || !w || preview) return;
  e.preventDefault();
  const step = e.shiftKey ? 10 : 1;
  change(() => move(w, w.x + dir[0] * step, w.y + dir[1] * step));
});
function dialog(title, description, ok, fn, showPath = false) {
  const modal = $('confirm');
  modal.querySelector('h2').textContent = title;
  modal.querySelector('p').textContent = description;
  modal.querySelector('code').hidden = !showPath;
  $('cancel').textContent = t('Anuluj', 'Cancel');
  $('cancel').hidden = !fn;
  $('accept').textContent = ok;
  modal.returnValue = '';
  modal.onclose = () => {
    if (modal.returnValue === 'yes') fn?.();
  };
  modal.showModal();
}
function options(control, entries, value, name) {
  control.title = name;
  control.setAttribute('aria-label', name);
  control.replaceChildren(...Object.entries(entries).map(([v, text]) => new Option(text, v)));
  control.value = value;
}
function themeName() {
  const matches = (preset) =>
    Object.keys(preset).every((key) => JSON.stringify(data[key]) === JSON.stringify(preset[key]));
  if (matches(defs)) return 'vanilla';
  if (matches(alpine)) return 'alpine';
  return 'custom';
}
function updatePreset() {
  $('theme').value = themeName();
}
function restore(layout, media = {}) {
  change(() => {
    data = upgrade(clone(layout));
    assets = media;
    page = 'title';
    selected = 'worlds';
    preview = false;
    filesOpen = false;
  }, false);
}
$('theme').onchange = () => restore($('theme').value === 'alpine' ? alpine : defs);
$('locale').onchange = () => {
  locale = $('locale').value;
  render();
};
$('layoutTab').onclick = () => {
  filesOpen = false;
  inspector();
};
$('mediaTab').onclick = () => {
  filesOpen = true;
  inspector();
};
function splashLines(p, w) {
  const el = document.createElement('label');
  el.textContent = t('Dodatkowe hasła, jedno na wiersz', 'Extra splashes, one per line');
  const area = document.createElement('textarea');
  area.id = 'splashLines';
  area.rows = 3;
  area.value = (w.splashes || []).join('\n');
  area.onchange = () => {
    const lines = area.value
      .split('\n')
      .map((line) => line.trim())
      .filter(Boolean);
    if (lines.length > 32 || !lines.every(safe)) {
      area.value = (w.splashes || []).join('\n');
      return dialog(
        t('Za długie hasło', 'Splash list too long'),
        t('Do 32 wierszy po 64 znaki.', 'Use up to 32 lines of 64 characters each.'),
        'OK',
      );
    }
    const before = clone(data);
    w.splashes = lines;
    remember(before);
    updatePreset();
  };
  el.append(area);
  p.append(el);
}
function addWidget(kind) {
  $('palette').hidden = true;
  if (kind === 'image') {
    const slot = [0, 1, 2, 3].find((i) => !(data.images & (1 << i)));
    if (slot !== undefined) pickFile('image' + slot);
    return;
  }
  const w = {
    id: (kind === 'panel' ? 'text' : kind) + '-' + Date.now(),
    label: 'Nowy tekst',
    en: 'New text',
    x: 180,
    y: 126,
    w: 120,
    h: 18,
    size: 1,
    color: '#b3172238',
    text: '#ffffff',
    visible: true,
  };
  if (kind === 'panel') Object.assign(w, { en: '', label: '', h: 55 });
  if (kind === 'button') {
    const id = page === 'title' ? 'submenu' : page === 'pause' ? 'resume' : 'back';
    Object.assign(w, {
      action: id,
      label: words[id][1],
      en: words[id][0],
      h: 20,
      color: data.classic ? '#808080' : '#e31a2944',
    });
  }
  if (kind === 'splash')
    Object.assign(w, {
      label: 'Witaj, świecie!',
      en: 'Hello, world!',
      text: '#ffff55',
      size: 1.4,
      color: '#00000000',
      motion: true,
      x: 290,
      y: 52,
    });
  change(() => insert(w));
}
function insert(w) {
  layers().push(w);
  selected = w.id;
  filesOpen = false;
  preview = false;
}
const movie = $('movie');
const frameSize = 320 * 180 * 4;
let drawn = -1,
  clip;
function drawPixels(canvas, bytes, index) {
  const length = canvas.width * canvas.height * 4;
  if (!bytes || bytes.length < (index + 1) * length) return;
  const pixels = new Uint8ClampedArray(bytes.buffer, bytes.byteOffset + index * length, length);
  canvas.getContext('2d').putImageData(new ImageData(pixels, canvas.width, canvas.height), 0, 0);
}
function paintFrame() {
  if (movie.hidden) {
    clip = null;
    return;
  }
  const index = Math.floor((performance.now() * 12) / 1000) % data.video;
  if (index !== drawn || clip !== assets.video) {
    drawn = index;
    clip = assets.video;
    drawPixels(movie, clip, index);
  }
}
function play(kind) {
  try {
    if (assets[kind]) frostMedia.play(assets[kind], data.volume);
  } catch {
    dialog(t('Brak dźwięku', 'No audio'), t('Sprawdź urządzenie audio.', 'Check your audio output.'), 'OK');
  }
}
function pruneImages() {
  data.images = imageMask(data);
  assets = { ...assets };
  for (let i = 0; i < 4; i++) if (!(data.images & (1 << i))) delete assets['image' + i];
}
function pickFile(kind, target) {
  const isImage = kind.startsWith('image');
  const input = document.createElement('input');
  input.type = 'file';
  input.accept = isImage ? 'image/*' : kind === 'video' ? 'video/*,image/*' : 'audio/*';
  input.onchange = async () => {
    const file = input.files[0];
    if (!file) return;
    pending = true;
    const loading = $('loading');
    loading.showModal();
    try {
      loading.querySelector('span').textContent = t('Przygotowywanie pliku', 'Preparing media');
      const bar = loading.querySelector('progress');
      bar.value = 0;
      let ratio = 1;
      if (isImage) {
        const bitmap = await createImageBitmap(file);
        ratio = bitmap.width / bitmap.height;
        bitmap.close();
      }
      const bytes = await frostMedia.convert(file, kind, (n) => (bar.value = n));
      change(() => {
        assets = { ...assets, [kind]: bytes };
        if (target) {
          target.art = Number(kind.at(-1));
          pruneImages();
        } else if (isImage) {
          const w = Math.max(8, Math.round(128 * Math.min(1, ratio))),
            h = Math.max(8, Math.round(128 / Math.max(1, ratio)));
          insert({
            id: kind,
            x: Math.round((480 - w) / 2),
            y: Math.round((270 - h) / 2),
            w,
            h,
            visible: true,
            size: 1,
            color: '#00000000',
            text: '#ffffff',
            en: 'Image ' + (Number(kind.at(-1)) + 1),
            label: 'Obraz ' + (Number(kind.at(-1)) + 1),
          });
          data.images = imageMask(data);
        } else {
          data[kind] = kind === 'video' ? bytes.length / frameSize : true;
          if (kind === 'video' && !['title', 'submenu'].includes(page)) {
            page = 'title';
            selected = 'worlds';
          }
        }
      });
    } catch (error) {
      loading.close();
      dialog(
        t('Błąd odczytu', 'Cannot read file'),
        t('Sprawdź format i rozmiar. ', 'Check the format and size. ') + error.message,
        'OK',
      );
    } finally {
      loading.close();
      pending = false;
    }
  };
  input.click();
}
function renderFiles() {
  const parent = $('files');
  section(parent, t('Tło menu głównego', 'Title background'));
  function fileRow(kind, title) {
    const row = document.createElement('div');
    row.className = 'row file-row';
    const add = button(title, 'import', () => pickFile(kind));
    add.id = 'upload-' + kind;
    row.append(add);
    if (data[kind]) {
      const remove = button(
        t('Usuń', 'Remove'),
        'reset',
        () =>
          change(() => {
            data[kind] = kind === 'video' ? 0 : false;
            assets = { ...assets };
            delete assets[kind];
          }),
        false,
      );
      if (kind !== 'video') row.append(button(t('Odtwórz', 'Play'), 'play', () => play(kind), false));
      row.append(remove);
    }
    parent.append(row);
  }
  fileRow(
    'video',
    data.video ? t('Zastąp tło', 'Replace background') : t('Obraz lub film', 'Image or video'),
  );
  note(
    parent,
    data.video
      ? data.video === 1
        ? t('Obraz', 'Still image')
        : (data.video / 12).toFixed(2) + ' s · 12 fps'
      : t(
          'Pierwsze 6 s bez dźwięku, 320 × 180, 12 kl./s. Do 256 MiB.',
          'First 6 s, muted, looping at 320 × 180 and 12 fps. Up to 256 MiB.',
        ),
  );
  const header = document.createElement('h2');
  header.textContent = t('Dźwięki przycisków', 'Button sounds');
  parent.append(header);
  fileRow('click', t('Kliknięcie', 'Click'));
  fileRow('hover', t('Najechanie', 'Hover'));
  input(parent, data, 'volume', t('Głośność', 'Volume'), 'range', { min: 0, max: 100, step: 1 });
  note(parent, t('Do 16 MiB. Użyjemy pierwszych 5 s.', 'Up to 16 MiB. Uses the first 5 seconds.'));
  const info = document.createElement('h2');
  info.textContent = t('Pliki lokalne', 'Local files');
  parent.append(info);
  note(
    parent,
    t(
      'Pliki pozostają na komputerze. Przed zamknięciem wyeksportuj ZIP. Aby wrócić do pracy, wczytaj ZIP przez Importuj.',
      'Files stay local. Export a ZIP before closing and import it to resume editing.',
    ),
  );
}
$('loading').oncancel = (e) => e.preventDefault();
$('reset').onclick = () =>
  dialog(
    t('Przywrócić Vanilla?', 'Restore Vanilla?'),
    t('Zresetujesz wszystkie ekrany, pliki i efekty.', 'This resets every screen, media file and effect.'),
    word('reset'),
    () => restore(defs),
  );
let archived;
$('export').onclick = () => {
  const zip = needsFiles();
  $('confirm').querySelector('code').textContent = 'config/frostui/' + (zip ? '' : 'layout.json');
  dialog(
    t('Eksport do Frost UI', 'Export to Frost UI'),
    (zip
      ? t('Rozpakuj zawartość ZIP w podanym folderze. ', 'Extract the ZIP contents into this folder. ')
      : t('Zapisz w podanym miejscu w instancji gry. ', 'Save this file in your game instance. ')) +
      t(
        'F9 wczytuje układ w menu lub na pauzie. F8 przywraca oryginalne menu.',
        'Press F9 in the title or pause menu to reload. F8 restores the original menu.',
      ),
    zip ? t('Pobierz ZIP', 'Download ZIP') : t('Pobierz layout.json', 'Download layout.json'),
    () => {
      try {
        if (!valid(data)) throw Error('layout');
        const blob = zip
          ? frostMedia.pack(data, assets)
          : new Blob([JSON.stringify(data) + '\n'], { type: 'application/json' });
        if (!zip && blob.size > 65536) throw Error('size');
        const link = document.createElement('a');
        link.download = zip ? 'frostui.zip' : 'layout.json';
        link.href = URL.createObjectURL(blob);
        link.click();
        setTimeout(() => URL.revokeObjectURL(link.href), 10000);
        if (zip) {
          archived = { assets, json: JSON.stringify(data) };
          $('status').textContent = t('Wyeksportowano ZIP', 'ZIP exported');
        }
      } catch {
        dialog(
          t('Nie zapisano układu', 'Layout not saved'),
          t('Sprawdź dane i limit 64 KiB.', 'Check the layout and the 64 KiB limit.'),
          'OK',
        );
      }
    },
    true,
  );
};
window.addEventListener('beforeunload', (event) => {
  if (needsFiles() && (archived?.assets !== assets || archived.json !== JSON.stringify(data))) {
    event.preventDefault();
    event.returnValue = true;
  }
});
$('import').onclick = () => $('file').click();
$('file').onchange = async (e) => {
  const file = e.target.files[0];
  e.target.value = '';
  if (!file) return;
  try {
    const zip = (await file.slice(0, 2).text()) === 'PK';
    if (!zip && file.size > 65536) throw Error();
    const project = zip
      ? await frostMedia.unpack(file)
      : { layout: JSON.parse(await file.text()), assets: {} };
    const layout = upgrade(project.layout);
    if (!valid(layout) || (!zip && (layout.video || layout.images || layout.click || layout.hover)))
      throw Error();
    restore(layout, project.assets);
    if (zip) archived = { assets, json: JSON.stringify(data) };
  } catch {
    dialog(
      t('Nie wczytano układu', 'Layout not loaded'),
      t(
        'Wybierz prawidłowy layout.json do 64 KiB lub ZIP z edytora.',
        'Choose a valid layout.json up to 64 KiB or an original Frost UI ZIP.',
      ),
      'OK',
    );
  }
};
storeLayout();
render();
setInterval(paintFrame, 1000 / 12);
startSnow($('flakes'), () => menu() && data);
