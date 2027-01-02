// The Frost UI API. It has no DOM dependency, so the editor, tests and Node
// scripts all change a project through the same checked operations.
//
// layout.json keeps the names the native mod reads ("text" is a colour there
// and "label" is the Polish caption). Callers use the clearer names below and
// never see image slots, bit masks or the flags that hand a menu to the game.
(() => {
  'use strict';
  const FrostUI = (globalThis.FrostUI ??= {});

  const limits = Object.freeze({
    width: 480,
    height: 270,
    side: 8,
    widgets: 32,
    text: 64,
    lines: 32,
    images: 4,
    frames: 72,
    bytes: 65536,
  });
  const locales = Object.freeze({
    en_us: 'English',
    pl_pl: 'Polski',
    de_de: 'Deutsch',
    fr_fr: 'Français',
    es_es: 'Español',
    ja_jp: '日本語',
  });
  const localeKeys = Object.keys(locales);
  const shared = ['worlds', 'servers', 'create', 'options', 'keys', 'quit', 'mods', 'vanilla'];
  const actions = Object.freeze({
    title: [...shared, 'submenu', 'realms', 'friends', 'language', 'accessibility'],
    submenu: [...shared, 'back'],
    pause: ['resume', 'vanilla', 'disconnect'],
    hud: [],
  });
  const screens = Object.freeze(Object.keys(actions));
  const captions = { title: ['heading', 'subtitle', 'version', 'copyright'] };
  const fixtures = { chat: [200, 38], boss: [182, 15] };
  const gauges = [...Object.keys(fixtures), 'coords', 'clock'];
  // The game has no caption of its own for these actions.
  const untranslated = ['mods', 'vanilla', 'submenu'];

  // ---- Errors -------------------------------------------------------------

  // Each entry is [English, Polish]. Keep the codes stable. Scripts match on them.
  const wording = {
    type: [(p) => `must be ${p.expected}`, (p) => `ma nieprawidłowy typ (oczekiwano: ${p.expected})`],
    range: [
      (p) => `must be between ${p.min} and ${p.max}, not ${p.value}`,
      (p) => `musi mieścić się między ${p.min} a ${p.max}, a wynosi ${p.value}`,
    ],
    color: [() => 'must be #RRGGBB or #AARRGGBB', () => 'musi mieć postać #RRGGBB albo #AARRGGBB'],
    text: [
      () => `must be up to ${limits.text} characters without line breaks`,
      () => `może mieć do ${limits.text} znaków, bez podziału wiersza`,
    ],
    unknown: [() => 'is not a known field', () => 'to nieznane pole'],
    version: [(p) => `must be 1, not ${p.value}`, (p) => `musi wynosić 1, a wynosi ${p.value}`],
    limit: [(p) => `can hold up to ${p.max} entries`, (p) => `mieści najwyżej ${p.max} pozycji`],
    duplicate: [() => 'is already used on this screen', () => 'powtarza się na tym ekranie'],
    id: [() => 'does not belong on this screen', () => 'nie pasuje do tego ekranu'],
    action: [
      (p) => `cannot be "${p.value}" on this screen`,
      (p) => `nie może mieć wartości „${p.value}” na tym ekranie`,
    ],
    fixed: [() => 'is set by the game', () => 'ustala gra'],
    images: [
      () => 'does not match the images used by the widgets',
      () => 'nie zgadza się z obrazami użytymi w elementach',
    ],
    size: [
      () => `is larger than ${limits.bytes / 1024} KiB`,
      () => `przekracza ${limits.bytes / 1024} KiB`,
    ],

    'invalid-layout': [() => 'The layout has errors.', () => 'Układ zawiera błędy.'],
    'not-json': [() => 'This is not a JSON file.', () => 'To nie jest plik JSON.'],
    'missing-media': [
      () => 'This layout.json uses media. Open the ZIP it was exported with.',
      () => 'Ten layout.json korzysta z multimediów. Otwórz ZIP, z którego pochodzi.',
    ],
    'bad-archive': [
      () => 'This ZIP was not exported by Frost UI or it is damaged.',
      () => 'Ten ZIP nie pochodzi z Frost UI albo jest uszkodzony.',
    ],
    'bad-pack': [
      () => 'Unsupported or invalid resource pack.',
      () => 'Nieobsługiwana albo uszkodzona paczka zasobów.',
    ],
    'no-minecraft': [
      () => 'Minecraft textures could not be downloaded.',
      () => 'Nie udało się pobrać tekstur Minecrafta.',
    ],
    'too-large': [() => 'The file is empty or too large.', () => 'Plik jest pusty albo za duży.'],
    undecodable: [
      () => 'The browser cannot read this file.',
      () => 'Przeglądarka nie potrafi odczytać tego pliku.',
    ],
    'no-slot': [
      () => `All ${limits.images} images are in use.`,
      () => `Wykorzystano wszystkie obrazy (${limits.images}).`,
    ],
    'no-widget': [(p) => `There is no widget "${p.ref}".`, (p) => `Nie ma elementu „${p.ref}”.`],
    'no-field': [
      (p) => `Unknown field "${p.field}". Use ${p.known.join(', ')}.`,
      (p) => `Nieznane pole „${p.field}”. Dostępne: ${p.known.join(', ')}.`,
    ],
    'no-media': [(p) => `Attach "${p.kind}" first.`, (p) => `Najpierw dodaj plik „${p.kind}”.`],
    protected: [
      () => 'Built-in widgets can be hidden but not removed.',
      () => 'Wbudowane elementy można ukryć, ale nie usunąć.',
    ],
    busy: [() => 'Finish the open gesture first.', () => 'Najpierw zakończ rozpoczętą zmianę.'],
    studio: [(p) => `Studio refused the request. ${p.reason}`, (p) => `Studio odrzuciło żądanie. ${p.reason}`],
  };

  // Describe a problem or an error in English or Polish.
  function explain(issue, language = 'en') {
    const entry = wording[issue?.code];
    if (!entry) return String(issue?.message ?? issue);
    const line = entry[language === 'pl' ? 1 : 0](issue);
    const where = issue.path === undefined ? '' : (issue.widget ? issue.widget + ', ' : '') + issue.path + ' ';
    const more = issue.problems?.map((problem) => explain(problem, language)) ?? [];
    return [where + line, ...more].join('\n');
  }

  class FrostError extends Error {
    constructor(code, detail = {}) {
      super(explain({ code, ...detail }));
      Object.assign(this, detail, { name: 'FrostError', code });
    }
  }
  const fail = (code, detail) => {
    throw new FrostError(code, detail);
  };

  // ---- layout.json --------------------------------------------------------

  const isObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);
  const same = (a, b) => a === b || JSON.stringify(a) === JSON.stringify(b);
  const clamp = (n, low, high) => Math.min(high, Math.max(low, n));
  const isHex = (v) => typeof v === 'string' && /^#([0-9a-f]{6}|[0-9a-f]{8})$/i.test(v);
  const isLine = (v) =>
    typeof v === 'string' && Array.from(v).length <= limits.text && !/[\x00-\x1f\x7f-\x9f]/.test(v);
  const slotOf = (raw) => (/^image[0-3]$/.test(raw.id) ? Number(raw.id.at(-1)) : raw.art);
  const actionOf = (raw) => raw.action || raw.id;

  function typeOf(raw) {
    if (/^image[0-3]$/.test(raw.id)) return 'image';
    if (raw.id.startsWith('splash-')) return 'splash';
    if (gauges.includes(raw.id)) return 'gauge';
    if (raw.id.startsWith('text-'))
      return raw.en || raw.label || Object.values(raw.translations ?? {}).some(Boolean) ? 'text' : 'panel';
    return captions.title.includes(raw.id) ? 'text' : 'button';
  }

  function imageMask(layout) {
    let mask = 0;
    for (const screen of screens)
      for (const raw of layout[screen]) if (slotOf(raw) !== undefined) mask |= 1 << slotOf(raw);
    return mask;
  }

  // Fill in what version 1 files gained over time. The input is not changed.
  function migrate(layout) {
    if (!isObject(layout)) return layout;
    const { vanilla } = FrostUI.presets;
    const oldTitle =
      layout.stock === true &&
      layout.java_title === undefined &&
      Array.isArray(layout.title) &&
      layout.title.some((raw) => raw?.id === 'worlds');
    // Drafts from before the theme was dropped still name it.
    const { alpine, ...known } = layout;
    const filled = {
      java_title: false,
      submenu: vanilla.submenu,
      classic: false,
      stock: false,
      stock_pause: false,
      panorama: false,
      video: 0,
      images: 0,
      click: false,
      hover: false,
      volume: 50,
      ...known,
      ...(oldTitle && { title: vanilla.title, java_title: true }),
    };
    // One key order, so that equal projects also compare and export equal.
    const order = Object.keys(vanilla).filter((key) => key in filled);
    return structuredClone(Object.assign(Object.fromEntries(order.map((key) => [key, null])), filled));
  }

  const numbers = {
    snow: [0, 360],
    push: [0, 100],
    blur: [0, 10],
    video: [0, limits.frames],
    images: [0, 2 ** limits.images - 1],
    volume: [0, 100],
  };
  const switches = [
    'winter',
    'landscape',
    'java_title',
    'classic',
    'stock',
    'stock_pause',
    'panorama',
    'click',
    'hover',
  ];
  const required = ['id', 'label', 'en', 'x', 'y', 'w', 'h', 'color', 'text', 'size', 'visible'];
  const optional = ['art', 'game_label', 'action', 'motion', 'splashes', 'translations', 'game_splash'];

  // Every problem in a layout.json document. An empty list means that the
  // native mod accepts the file. The rules mirror parse() in layout.rs.
  function validate(layout) {
    const problems = [];
    const report = (path, code, detail) => {
      const problem = { path, code, ...detail };
      problems.push(Object.freeze({ ...problem, message: explain(problem) }));
    };
    if (!isObject(layout)) {
      report('layout', 'type', { expected: 'object' });
      return problems;
    }
    const whole = (path, value, min, max, detail) => {
      if (!Number.isInteger(value)) report(path, 'type', { expected: 'integer', ...detail });
      else if (value < min || value > max) report(path, 'range', { min, max, value, ...detail });
    };
    const flag = (path, value, detail) => {
      if (typeof value !== 'boolean') report(path, 'type', { expected: 'boolean', ...detail });
    };

    if (layout.version !== 1) report('version', 'version', { value: layout.version });
    for (const [key, [min, max]] of Object.entries(numbers)) whole(key, layout[key], min, max);
    for (const key of switches) flag(key, layout[key]);
    if (!isHex(layout.background)) report('background', 'color');
    const known = ['version', 'background', ...Object.keys(numbers), ...switches, ...screens];
    for (const key of Object.keys(layout)) if (!known.includes(key)) report(key, 'unknown');

    let readable = true;
    for (const screen of screens) {
      const list = layout[screen];
      if (!Array.isArray(list)) {
        report(screen, 'type', { expected: 'array' });
        readable = false;
        continue;
      }
      if (list.length > limits.widgets) report(screen, 'limit', { max: limits.widgets });
      const seen = new Set();
      list.forEach((raw, index) => {
        const at = `${screen}[${index}]`;
        if (!isObject(raw) || typeof raw.id !== 'string') {
          report(at + '.id', 'type', { expected: 'string' });
          readable = false;
          return;
        }
        const { id } = raw;
        const who = { widget: id.slice(0, 40) };
        const field = (name) => `${at}.${name}`;
        const isImage = /^image[0-3]$/.test(id);
        const isSplash = screen !== 'hud' && id.startsWith('splash-');
        const isButton = actions[screen].includes(id) || (screen !== 'hud' && id.startsWith('button-'));
        const isCaption =
          screen === 'hud'
            ? gauges.includes(id)
            : (captions[screen] ?? captions.title.slice(0, 2)).includes(id);
        if (id.length > 40 || !/^[-\w]+$/.test(id)) report(field('id'), 'id', who);
        else if (!(isImage || isSplash || isButton || isCaption || id.startsWith('text-')))
          report(field('id'), 'id', who);
        if (seen.has(id)) report(field('id'), 'duplicate', who);
        seen.add(id);

        for (const key of Object.keys(raw))
          if (!required.includes(key) && !optional.includes(key)) report(field(key), 'unknown', who);
        for (const key of ['en', 'label']) if (!isLine(raw[key])) report(field(key), 'text', who);
        for (const key of ['color', 'text']) if (!isHex(raw[key])) report(field(key), 'color', who);
        flag(field('visible'), raw.visible, who);
        whole(field('w'), raw.w, limits.side, limits.width, who);
        whole(field('h'), raw.h, limits.side, limits.height, who);
        whole(field('x'), raw.x, 0, limits.width - (raw.w || 0), who);
        whole(field('y'), raw.y, 0, limits.height - (raw.h || 0), who);
        if (typeof raw.size !== 'number') report(field('size'), 'type', { expected: 'number', ...who });
        else if (!(raw.size >= 0.5 && raw.size <= 4))
          report(field('size'), 'range', { min: 0.5, max: 4, value: raw.size, ...who });

        for (const key of ['game_label', 'game_splash', 'motion'])
          if (key in raw) flag(field(key), raw[key], who);
        if ('art' in raw) {
          if (isImage || id in fixtures) report(field('art'), 'fixed', who);
          else whole(field('art'), raw.art, 0, limits.images - 1, who);
        }
        if (raw.action !== undefined && typeof raw.action !== 'string')
          report(field('action'), 'type', { expected: 'string', ...who });
        else if (raw.action ? !isButton || !actions[screen].includes(raw.action) : id.startsWith('button-'))
          report(field('action'), 'action', { value: raw.action ?? '', ...who });
        if ('translations' in raw) {
          if (!isObject(raw.translations))
            report(field('translations'), 'type', { expected: 'object', ...who });
          else
            for (const [locale, line] of Object.entries(raw.translations)) {
              if (!localeKeys.slice(2).includes(locale))
                report(field('translations.' + locale), 'unknown', who);
              else if (!isLine(line)) report(field('translations.' + locale), 'text', who);
            }
        }
        if ('splashes' in raw) {
          if (!Array.isArray(raw.splashes)) report(field('splashes'), 'type', { expected: 'array', ...who });
          else {
            if (raw.splashes.length > limits.lines)
              report(field('splashes'), 'limit', { max: limits.lines, ...who });
            raw.splashes.forEach((line, i) => {
              if (!isLine(line)) report(field(`splashes[${i}]`), 'text', who);
            });
          }
        }
        if (!isSplash && (raw.game_splash || raw.splashes?.length))
          report(field(raw.game_splash ? 'game_splash' : 'splashes'), 'id', who);
        const size = fixtures[id];
        if (screen === 'hud' && size) {
          if (raw.w !== size[0]) report(field('w'), 'fixed', who);
          if (raw.h !== size[1]) report(field('h'), 'fixed', who);
          if (id === 'chat' && raw.visible === false) report(field('visible'), 'fixed', who);
        }
      });
    }
    if (readable && Number.isInteger(layout.images) && imageMask(layout) !== layout.images)
      report('images', 'images');
    if (new TextEncoder().encode(JSON.stringify(layout)).length >= limits.bytes) report('layout', 'size');
    return problems;
  }

  // ---- Widgets ------------------------------------------------------------

  const renamed = {
    x: 'x',
    y: 'y',
    w: 'w',
    h: 'h',
    visible: 'visible',
    scale: 'size',
    ink: 'text',
    fill: 'color',
    gameText: 'game_label',
    gameSplash: 'game_splash',
    pulse: 'motion',
    lines: 'splashes',
  };
  const editable = [...Object.keys(renamed), 'text', 'action'];

  // The caption shown for a locale, with the same fallbacks as the mod.
  function caption(raw, locale) {
    const words = raw.game_label ? FrostUI.words[actionOf(raw)] : null;
    if (words) return words[localeKeys.indexOf(locale)];
    if (locale === 'pl_pl' && raw.label) return raw.label;
    return raw.translations?.[locale] || raw.en || raw.label;
  }

  function describe(screen, raw) {
    const type = typeOf(raw);
    const action = type === 'button' ? actionOf(raw) : null;
    return Object.freeze({
      ref: screen + '/' + raw.id,
      screen,
      id: raw.id,
      type,
      action,
      x: raw.x,
      y: raw.y,
      w: raw.w,
      h: raw.h,
      visible: raw.visible,
      scale: raw.size,
      ink: raw.text,
      fill: raw.color,
      text: Object.freeze({ en_us: raw.en, pl_pl: raw.label, ...raw.translations }),
      gameText: raw.game_label === true,
      gameSplash: raw.game_splash === true,
      lines: Object.freeze([...(raw.splashes ?? [])]),
      pulse: raw.motion !== false,
      image: slotOf(raw) === undefined ? null : 'image' + slotOf(raw),
      // Chat and boss bars keep the size drawn by the game.
      fixed: raw.id in fixtures,
      removable: /^(text-|button-|splash-|image)/.test(raw.id),
      translatable:
        type === 'button'
          ? !untranslated.includes(action)
          : ['version', 'copyright'].includes(raw.id) || (raw.id === 'heading' && screen === 'pause'),
      caption: (locale = 'en_us') => caption(raw, locale),
    });
  }

  function setText(raw, text) {
    if (typeof text === 'string') {
      Object.assign(raw, { en: text, label: text });
      delete raw.translations;
      return;
    }
    if (!isObject(text)) fail('no-field', { field: 'text', known: localeKeys });
    for (const [locale, line] of Object.entries(text)) {
      if (!Object.hasOwn(locales, locale)) fail('no-field', { field: 'text.' + locale, known: localeKeys });
      if (locale === 'en_us') raw.en = line;
      else if (locale === 'pl_pl') raw.label = line;
      else raw.translations = { ...raw.translations, [locale]: line };
    }
  }

  // Follow the new action with its caption, unless the text is custom.
  function setAction(raw, action) {
    const words = FrostUI.words[action];
    const stock = raw.game_label || raw.en === FrostUI.words[actionOf(raw)]?.[0];
    raw.action = action;
    if (words && stock)
      setText(raw, Object.fromEntries(localeKeys.map((locale, index) => [locale, words[index]])));
    if (untranslated.includes(action)) raw.game_label = false;
  }

  function patch(raw, changes) {
    for (const field of Object.keys(changes))
      if (!editable.includes(field)) fail('no-field', { field, known: editable });
    if (changes.action !== undefined) setAction(raw, changes.action);
    for (const [field, value] of Object.entries(changes)) {
      if (field === 'text') setText(raw, value);
      else if (field === 'lines') raw.splashes = Array.isArray(value) ? [...value] : value;
      else if (field !== 'action') raw[renamed[field]] = value;
    }
  }

  const blank = {
    text: { w: 120, h: 18, color: '#b3172238', en: 'New text', label: 'Nowy tekst' },
    panel: { w: 120, h: 55, color: '#b3172238', en: '', label: '' },
    button: { w: 134, h: 20, color: '#e31a2944' },
    image: { w: 128, h: 128, color: '#00000000' },
    splash: {
      w: 120,
      h: 34,
      size: 1.4,
      color: '#00000000',
      text: '#ffff55',
      motion: true,
      en: 'Hello, world!',
      label: 'Witaj, świecie!',
    },
  };

  // ---- Project ------------------------------------------------------------

  function freeze(value) {
    if (value !== null && typeof value === 'object' && !Object.isFrozen(value)) {
      Object.freeze(value);
      Object.values(value).forEach(freeze);
    }
    return value;
  }

  // Read a File, Blob, JSON string or parsed layout. Never changes the input.
  async function read(source) {
    let project = { layout: source, assets: {} };
    let archive = false;
    if (source instanceof Blob) {
      archive = (await source.slice(0, 2).text()) === 'PK';
      if (!archive && source.size > limits.bytes) fail('too-large');
      if (archive) project = await FrostUI.media.unpack(source);
      else source = await source.text();
    }
    if (typeof source === 'string') {
      try {
        project.layout = JSON.parse(source);
      } catch {
        fail('not-json');
      }
    }
    return { layout: accept(project.layout, archive), assets: project.assets };
  }

  function accept(source, archive = false) {
    const layout = migrate(source);
    const problems = validate(layout);
    if (problems.length) fail('invalid-layout', { problems });
    if (!archive && (layout.video || layout.images || layout.click || layout.hover)) fail('missing-media');
    return layout;
  }

  // Menus that nobody edited stay with the game, including all of its own
  // controls. The first edit moves them to Frost UI. Undoing it by hand
  // gives them back.
  function assignOwners(before, layout) {
    const { vanilla } = FrostUI.presets;
    const common = ['winter', 'classic', 'click', 'hover', 'volume'];
    for (const [flag, keys] of [
      ['stock', ['title', 'video', 'panorama', 'landscape', 'background', 'submenu', ...common]],
      ['stock_pause', ['pause', ...common]],
    ])
      if (keys.some((key) => !same(before[key], layout[key])))
        layout[flag] =
          layout.java_title && keys.every((key) => same(layout[key], vanilla[key]));
    if (same(before.submenu, layout.submenu) || same(layout.submenu, vanilla.submenu)) return;

    // A submenu needs a way in.
    const links = layout.title.filter((raw) => typeOf(raw) === 'button' && actionOf(raw) === 'submenu');
    if (!links.length && layout.title.length < limits.widgets) {
      const link = structuredClone(vanilla.title.find((raw) => raw.id === 'submenu'));
      links.push(link);
      layout.title.push(link);
    }
    if (links.length && !links.some((raw) => raw.visible)) links[0].visible = true;
    layout.stock = false;
  }

  // Media payloads are never edited in place, so identity is enough.
  const sameState = (a, b) =>
    same(a.layout, b.layout) &&
    Object.keys({ ...a.assets, ...b.assets }).every((kind) => a.assets[kind] === b.assets[kind]);

  class Project {
    #state;
    #past = [];
    #future = [];
    #gesture = null;
    #listeners = new Set();

    constructor(layout, assets = {}) {
      this.#state = { layout: freeze(layout), assets: Object.freeze({ ...assets }) };
    }

    // JSON.stringify(project) is the layout.json document.
    toJSON() {
      return this.#state.layout;
    }

    /** Listen for changes. Returns a function that stops listening. */
    on(event, listener) {
      if (event !== 'change') throw new TypeError(`Unknown event "${event}"`);
      this.#listeners.add(listener);
      return () => this.#listeners.delete(listener);
    }

    #publish(state, reason, ref) {
      this.#state = state;
      for (const listener of [...this.#listeners]) listener({ reason, ref, project: this });
    }

    // Apply one operation to a copy, check it and only then publish it. A
    // failed operation leaves the project and its history as they were.
    #change(reason, ref, operation, automatic = true) {
      const before = this.#state;
      const draft = { layout: structuredClone(before.layout), assets: { ...before.assets } };
      const result = operation(draft);
      const { layout, assets } = draft;
      const mask = imageMask(layout);
      layout.images = mask;
      for (let slot = 0; slot < limits.images; slot++)
        if (!(mask & (1 << slot))) delete assets['image' + slot];
      if (automatic) assignOwners(before.layout, layout);
      const problems = validate(layout);
      if (problems.length) fail('invalid-layout', { problems });
      if (sameState(before, draft)) return result;
      if (!this.#gesture) this.#remember(before);
      this.#publish({ layout: freeze(layout), assets: Object.freeze(assets) }, reason, ref);
      return result;
    }

    #remember(state) {
      this.#past.push(state);
      if (this.#past.length > 80) this.#past.shift();
      this.#future.length = 0;
      // A six-second background is 16 MiB. Keep at most three of them.
      const movies = new Set();
      for (let i = this.#past.length - 1; i >= 0; i--) {
        if (this.#past[i].assets.video) movies.add(this.#past[i].assets.video);
        if (movies.size > 3) {
          this.#past.splice(0, i + 1);
          break;
        }
      }
    }

    #find({ layout }, ref) {
      const [screen, id] = String(ref).split('/');
      const list = Object.hasOwn(actions, screen) ? layout[screen] : [];
      const index = list.findIndex((raw) => raw.id === id);
      if (index < 0) fail('no-widget', { ref });
      return { screen, list, index, raw: list[index] };
    }

    // ---- Reading

    /** Widgets of one screen, from the back to the front. */
    widgets(screen) {
      return (this.#state.layout[screen] ?? []).map((raw) => describe(screen, raw));
    }

    /** One widget, or null. */
    widget(ref) {
      const [screen, id] = String(ref).split('/');
      return this.widgets(screen).find((widget) => widget.id === id) ?? null;
    }

    get settings() {
      const { layout } = this.#state;
      return Object.freeze({
        background: layout.video
          ? 'media'
          : layout.panorama
            ? 'panorama'
            : layout.landscape
              ? 'landscape'
              : 'color',
        color: layout.background,
        snow: layout.winter,
        flakes: layout.snow,
        reach: layout.push,
        blur: layout.blur,
        classicButtons: layout.classic,
        volume: layout.volume,
      });
    }

    /** Raw media in use: video, click, hover and image0 to image3. */
    get media() {
      return this.#state.assets;
    }

    /** "game" while Horizon draws its own menu, otherwise "frost". */
    owner(screen) {
      const { stock, stock_pause } = this.#state.layout;
      return (screen === 'title' && stock) || (screen === 'pause' && stock_pause) ? 'game' : 'frost';
    }

    /** How the mod draws a screen: "java", "classic" or "flat". */
    style(screen) {
      const { java_title, classic } = this.#state.layout;
      if (screen === 'hud') return 'flat';
      if (screen === 'title' && java_title) return 'java';
      return classic ? 'classic' : 'flat';
    }

    /** The preset this project equals, or null for a custom layout. */
    get preset() {
      const names = Object.keys(FrostUI.presets);
      return names.find((name) => same(this.#state.layout, FrostUI.presets[name])) ?? null;
    }

    /** Whether the export is a ZIP because it includes media. */
    get needsArchive() {
      const { video, images, click, hover } = this.#state.layout;
      return Boolean(video || images || click || hover);
    }

    get canUndo() {
      return this.#past.length > 0;
    }

    get canRedo() {
      return this.#future.length > 0;
    }

    /** What Studio needs to draw a screen. See PUT /api/v1/scene. */
    scene(screen, { locale = 'en_us', hover = null, skip = [] } = {}) {
      const { background, color } = this.settings;
      return {
        panorama: background === 'panorama' && screen !== 'pause',
        landscape: background === 'landscape',
        video: background === 'media',
        background: color,
        items: this.widgets(screen)
          .filter((widget) => widget.visible && !skip.includes(widget.ref))
          .map((widget) => {
            const { id, type, x, y, w, h, scale, ink, fill, image, gameSplash, pulse, ref } = widget;
            const label = image ? '' : widget.caption(locale);
            return {
              id,
              x,
              y,
              w,
              h,
              label,
              size: scale,
              text: ink,
              color: fill,
              art: image ? Number(image.at(-1)) + 1 : 0,
              button: type === 'button',
              hover: ref === hover,
              logo:
                (id === 'heading' && label === 'Minecraft') || (id === 'subtitle' && label === 'JAVA EDITION'),
              splash: type === 'splash',
              random: gameSplash,
              motion: pulse,
            };
          }),
      };
    }

    // ---- Editing

    /** Add a text, panel, button, splash or image. Returns its reference. */
    add(screen, { type, image, ...changes }) {
      if (!Object.hasOwn(actions, screen)) fail('no-widget', { ref: screen });
      const known = screen === 'hud' ? ['text', 'panel', 'image'] : Object.keys(blank);
      if (!known.includes(type)) fail('no-field', { field: 'type: ' + type, known });
      return this.#change('add', screen, ({ layout, assets }) => {
        const list = layout[screen];
        const raw = { id: '', x: 0, y: 0, visible: true, size: 1, text: '#ffffff', ...blank[type] };
        if (type === 'image') {
          const slot = this.#freeSlot(layout);
          raw.id = 'image' + slot;
          assets[raw.id] = image ?? fail('no-media', { kind: 'image' });
          Object.assign(raw, { en: `Image ${slot + 1}`, label: `Obraz ${slot + 1}` });
        } else {
          const prefix = type === 'panel' ? 'text' : type;
          for (let n = 1; !raw.id || list.some((other) => other.id === raw.id); n++) raw.id = `${prefix}-${n}`;
        }
        if (type === 'button') {
          const action = { title: 'submenu', pause: 'resume' }[screen] ?? 'back';
          Object.assign(raw, { action, en: FrostUI.words[action][0], label: FrostUI.words[action][1] });
          if (this.style(screen) !== 'flat') raw.color = '#808080';
        }
        patch(raw, changes);
        // Centre it, then step down past anything already in that spot.
        if (changes.x === undefined) raw.x = Math.round((limits.width - raw.w) / 2);
        if (changes.y === undefined) {
          raw.y = Math.round((limits.height - raw.h) / 2);
          while (list.some((other) => other.x === raw.x && other.y === raw.y) && raw.y + raw.h + 10 <= limits.height)
            raw.y += 10;
        }
        list.push(raw);
        return screen + '/' + raw.id;
      });
    }

    #freeSlot(layout) {
      const mask = imageMask(layout);
      for (let slot = 0; slot < limits.images; slot++) if (!(mask & (1 << slot))) return slot;
      return fail('no-slot');
    }

    /** Change fields of a widget. Values out of range are refused. */
    update(ref, changes) {
      this.#change('update', ref, (draft) => patch(this.#find(draft, ref).raw, changes));
    }

    /** Move a widget, keeping it on the screen. */
    move(ref, x, y) {
      this.#change('move', ref, (draft) => {
        const { raw } = this.#find(draft, ref);
        raw.x = clamp(Math.round(x), 0, limits.width - raw.w);
        raw.y = clamp(Math.round(y), 0, limits.height - raw.h);
      });
    }

    /** Set the edges of a widget, keeping it on the screen. */
    resize(ref, { left, top, right, bottom }) {
      this.#change('resize', ref, (draft) => {
        const { raw } = this.#find(draft, ref);
        if (raw.id in fixtures) return;
        const span = (from, to, low, high, extent) => {
          const start = clamp(Math.round(from ?? low), 0, extent - limits.side);
          const end = clamp(Math.round(to ?? high), start + limits.side, extent);
          // Dragging the near edge past the far one must not push it away.
          return from === undefined || start <= high - limits.side ? [start, end] : [high - limits.side, high];
        };
        const [x, x2] = span(left, right, raw.x, raw.x + raw.w, limits.width);
        const [y, y2] = span(top, bottom, raw.y, raw.y + raw.h, limits.height);
        Object.assign(raw, { x, y, w: x2 - x, h: y2 - y });
      });
    }

    /** Align to the screen: left, center, right, top, middle or bottom. */
    align(ref, edge) {
      const widget = this.widget(ref) ?? fail('no-widget', { ref });
      const x = { left: 0, center: (limits.width - widget.w) / 2, right: limits.width - widget.w }[edge];
      const y = { top: 0, middle: (limits.height - widget.h) / 2, bottom: limits.height - widget.h }[edge];
      if (x === undefined && y === undefined)
        fail('no-field', { field: edge, known: ['left', 'center', 'right', 'top', 'middle', 'bottom'] });
      this.move(ref, x ?? widget.x, y ?? widget.y);
    }

    /** Move a widget in the stack. Index 0 is the back. */
    reorder(ref, index) {
      this.#change('reorder', ref, (draft) => {
        const { list, index: from } = this.#find(draft, ref);
        list.splice(clamp(index, 0, list.length - 1), 0, ...list.splice(from, 1));
      });
    }

    /** Copy a widget in front of the original. Returns the new reference. */
    duplicate(ref) {
      const widget = this.widget(ref) ?? fail('no-widget', { ref });
      if (widget.type === 'gauge') fail('protected');
      return this.#change('add', ref, (draft) => {
        const { screen, list, index, raw } = this.#find(draft, ref);
        const copy = structuredClone(raw);
        if (widget.type === 'image') {
          copy.id = 'image' + this.#freeSlot(draft.layout);
          draft.assets[copy.id] = draft.assets[raw.id];
        } else {
          const prefix = { panel: 'text' }[widget.type] ?? widget.type;
          let n = 1;
          while (list.some((other) => other.id === `${prefix}-${n}`)) n++;
          copy.id = `${prefix}-${n}`;
          if (widget.type === 'button') copy.action = widget.action;
        }
        copy.x = clamp(raw.x + 10, 0, limits.width - raw.w);
        copy.y = clamp(raw.y + 10, 0, limits.height - raw.h);
        list.splice(index + 1, 0, copy);
        return screen + '/' + copy.id;
      });
    }

    /** Remove an added widget. Hide a built-in one instead. */
    remove(ref) {
      this.#change('remove', ref, (draft) => {
        const { list, index, raw } = this.#find(draft, ref);
        if (!describe('', raw).removable) fail('protected');
        list.splice(index, 1);
      });
    }

    #original(ref) {
      const [screen, id] = String(ref).split('/');
      return FrostUI.presets.vanilla[screen]?.find((raw) => raw.id === id);
    }

    /** Whether restore() would change anything. */
    canRestore(ref) {
      const original = this.#original(ref);
      const { raw } = this.#find(this.#state, ref);
      return original !== undefined && !same(original, raw);
    }

    /** Put a built-in widget back as it was in the preset. */
    restore(ref) {
      const original = this.#original(ref) ?? fail('no-widget', { ref });
      this.#change('restore', ref, (draft) => {
        const { list, index } = this.#find(draft, ref);
        list[index] = structuredClone(original);
      });
    }

    /** Draw an image instead of a widget, or pass null to undo that. */
    replaceImage(ref, pixels) {
      this.#change('image', ref, ({ layout, assets }) => {
        const { raw } = this.#find({ layout }, ref);
        if (/^image[0-3]$/.test(raw.id)) {
          assets[raw.id] = pixels ?? fail('no-media', { kind: 'image' });
        } else if (pixels) {
          raw.art ??= this.#freeSlot(layout);
          assets['image' + raw.art] = pixels;
        } else delete raw.art;
      });
    }

    /** Change the background, snow, blur, button style or volume. */
    configure(changes) {
      const names = {
        color: 'background',
        snow: 'winter',
        flakes: 'snow',
        reach: 'push',
        blur: 'blur',
        classicButtons: 'classic',
        volume: 'volume',
      };
      this.#change('configure', null, ({ layout, assets }) => {
        for (const [field, value] of Object.entries(changes)) {
          if (field === 'background') {
            const known = ['panorama', 'landscape', 'color', 'media'];
            if (!known.includes(value)) fail('no-field', { field: 'background: ' + value, known });
            if (value === 'media' && !assets.video) fail('no-media', { kind: 'video' });
            // Keep the converted file, so that switching back is instant.
            layout.video = value === 'media' ? assets.video.length / FrostUI.media.frameSize : 0;
            layout.panorama = value === 'panorama';
            layout.landscape = value === 'landscape';
          } else if (Object.hasOwn(names, field)) layout[names[field]] = value;
          else fail('no-field', { field, known: ['background', ...Object.keys(names)] });
        }
      });
    }

    /** Use converted media: video (or a still), click or hover. */
    attach(kind, bytes) {
      if (!['video', 'click', 'hover'].includes(kind))
        fail('no-field', { field: kind, known: ['video', 'click', 'hover'] });
      this.#change('media', null, ({ layout, assets }) => {
        assets[kind] = bytes;
        if (kind === 'video') layout.video = bytes.length / FrostUI.media.frameSize;
        else layout[kind] = true;
      });
    }

    detach(kind) {
      this.#change('media', null, ({ layout, assets }) => {
        delete assets[kind];
        layout[kind] = kind === 'video' ? 0 : false;
      });
    }

    // ---- History and files

    /**
     * Group every change until commit() into one undo step. The changes are
     * published as they happen. cancel() takes them back.
     */
    gesture() {
      if (this.#gesture) fail('busy');
      const before = this.#state;
      const token = (this.#gesture = {});
      const finish = (keep) => {
        if (this.#gesture !== token) return;
        this.#gesture = null;
        if (this.#state === before) return;
        if (!keep) this.#publish(before, 'cancel');
        else {
          if (!sameState(before, this.#state)) this.#remember(before);
          this.#publish(this.#state, 'commit');
        }
      };
      return Object.freeze({ commit: () => finish(true), cancel: () => finish(false) });
    }

    #step(from, to, reason) {
      if (this.#gesture) fail('busy');
      if (!from.length) return false;
      to.push(this.#state);
      this.#publish(from.pop(), reason);
      return true;
    }

    undo() {
      return this.#step(this.#past, this.#future, 'undo');
    }

    redo() {
      return this.#step(this.#future, this.#past, 'redo');
    }

    /** Replace everything with a preset name, layout, JSON, File or Blob. */
    async load(source) {
      const preset = typeof source === 'string' && Object.hasOwn(FrostUI.presets, source);
      const next = preset ? { layout: FrostUI.presets[source], assets: {} } : await read(source);
      this.#change(
        'load',
        null,
        (draft) => Object.assign(draft, { layout: structuredClone(next.layout), assets: { ...next.assets } }),
        false,
      );
    }

    /** The file to install: layout.json, or a ZIP when there is media. */
    export() {
      const { layout, assets } = this.#state;
      if (this.needsArchive) return new File([FrostUI.media.pack(layout, assets)], 'frostui.zip');
      return new File([JSON.stringify(layout) + '\n'], 'layout.json', { type: 'application/json' });
    }
  }

  /** Start from "vanilla" or a parsed layout without media. */
  function create(source = 'vanilla') {
    const known = Object.keys(FrostUI.presets);
    if (typeof source === 'string' && !known.includes(source))
      fail('no-field', { field: 'preset: ' + source, known });
    return new Project(accept(FrostUI.presets[source] ?? source));
  }

  /** Open a File, Blob, JSON string or parsed layout. */
  async function open(source) {
    const { layout, assets } = await read(source);
    return new Project(layout, assets);
  }

  Object.assign(FrostUI, {
    limits,
    locales,
    actions,
    screens,
    create,
    open,
    validate,
    migrate,
    explain,
    FrostError,
  });
})();
