// The editor window. Every change goes through FrostUI.editor.project, so a
// script in the browser console can drive the same open project:
//
//   FrostUI.editor.project.move('title/worlds', 20, 60);
(() => {
  'use strict';
  const { limits, locales, actions, words } = FrostUI;
  const $ = (id) => document.getElementById(id);
  const menus = ['title', 'submenu', 'pause'];

  const draftKey = 'frostui/layout/v1';
  const prefsKey = 'frostui/editor/v1';
  const recall = (key) => {
    try {
      return JSON.parse(localStorage.getItem(key));
    } catch {
      return null;
    }
  };
  const keep = (key, value) => {
    try {
      localStorage.setItem(key, JSON.stringify(value));
      return true;
    } catch {
      return false;
    }
  };

  const prefs = { polish: /^pl\b/i.test(navigator.language), snap: true, grid: false, ...recall(prefsKey) };
  const t = (en, pl) => (prefs.polish ? pl : en);
  const both = (pair) => t(...pair.split('|'));
  const explain = (error) => FrostUI.explain(error, prefs.polish ? 'pl' : 'en');

  function restoreDraft() {
    try {
      return FrostUI.create(recall(draftKey) ?? 'vanilla');
    } catch {
      return FrostUI.create('vanilla');
    }
  }
  const project = restoreDraft();
  const view = { screen: 'title', selected: null, locale: 'en_us', testing: false, zoom: false };
  let archived = null;

  const screenNames = {
    title: 'Title menu|Menu główne',
    submenu: 'Submenu|Podmenu',
    pause: 'Pause|Pauza',
    hud: 'HUD|HUD',
    inventory: 'Inventory|Ekwipunek',
  };
  const typeNames = {
    button: 'Button|Przycisk',
    text: 'Text|Tekst',
    panel: 'Panel|Panel',
    image: 'Image|Obraz',
    splash: 'Splash|Hasło',
    gauge: 'Drawn by the game|Rysuje gra',
  };
  const kinds = ['text', 'panel', 'button', 'image', 'splash'];
  const sceneNames = {
    '@snow': ['snow', 'Snow|Śnieg'],
    '@background': ['background', 'Background|Tło'],
    '@sounds': ['sound', 'Button sounds|Dźwięki przycisków'],
    '@blur': ['blur', 'Background blur|Rozmycie tła'],
  };
  const sceneParts = (screen) =>
    screen === 'inventory'
      ? ['@blur']
      : screen === 'hud'
        ? []
        : ['@snow', ...(screen === 'pause' ? [] : ['@background']), '@sounds'];

  // ---- Small DOM helpers ----------------------------------------------------

  function h(tag, props, ...children) {
    const node = document.createElement(tag);
    for (const [name, value] of Object.entries(props ?? {})) {
      if (name.startsWith('on')) node.addEventListener(name.slice(2), value);
      else if (name in node && typeof value !== 'string') node[name] = value;
      else if (value !== undefined) node.setAttribute(name, value);
    }
    node.append(...children.flat(Infinity).filter((child) => child !== null && child !== undefined && child !== false));
    return node;
  }
  const iconButton = (glyph, title, onclick, props) =>
    h('button', { class: 'icon', title, 'aria-label': title, onclick, ...props }, FrostUI.glyph(glyph));

  const nameOf = (widget) => {
    if (widget.gameSplash) return t('Game splash', 'Hasło z gry');
    if (widget.id === 'chat') return t('Chat', 'Czat');
    if (widget.id === 'boss') return t('Boss bar', 'Pasek bossa');
    if (widget.id === 'coords') return t('Coordinates', 'Współrzędne');
    if (widget.id === 'clock') return t('Clock', 'Zegar');
    return (
      widget.caption(view.locale) ||
      words[widget.action]?.[prefs.polish ? 1 : 0] ||
      both(typeNames[widget.type])
    );
  };
  const widget = () => (view.selected?.includes('/') ? project.widget(view.selected) : null);

  // ---- Dialogs --------------------------------------------------------------

  function notice({ title, text = '', list = [], code = '', confirm = t('OK', 'OK'), onconfirm }) {
    const dialog = $('notice');
    dialog.querySelector('h2').textContent = title;
    dialog.querySelector('p').textContent = text;
    dialog.querySelector('ul').replaceChildren(...list.map((line) => h('li', null, line)));
    dialog.querySelector('code').textContent = code;
    const [cancel, accept] = dialog.querySelectorAll('button');
    cancel.hidden = !onconfirm;
    accept.textContent = confirm;
    dialog.returnValue = '';
    dialog.onclose = () => dialog.returnValue === 'yes' && onconfirm?.();
    if (!dialog.open) dialog.showModal();
  }

  function report(title, error) {
    const [text, ...list] = explain(error).split('\n');
    const extra = list.length - 6;
    if (extra > 0) list.splice(6, extra, t(`and ${extra} more`, `i jeszcze ${extra}`));
    notice({ title, text, list });
  }

  // Run an operation and show why it was refused.
  function attempt(operation) {
    try {
      return operation();
    } catch (error) {
      if (!(error instanceof FrostUI.FrostError)) throw error;
      const full = error.problems?.some(({ code }) => code === 'limit');
      report(full ? t('This screen is full', 'Ten ekran jest pełny') : t('Not changed', 'Bez zmian'), error);
      return null;
    }
  }

  // ---- Typing and dragging are single undo steps ------------------------------

  let editing = null;
  function beginEdit() {
    editing ??= project.gesture();
  }
  function endEdit(save = true) {
    const gesture = editing;
    editing = null;
    if (save) gesture?.commit();
    else gesture?.cancel();
  }
  function step(direction) {
    endEdit();
    project[direction]();
  }

  // ---- Navigation -------------------------------------------------------------

  const stage = new FrostUI.Stage($('frame'), project, {
    onsource() {
      renderSource();
      renderPictures();
    },
  });

  function open(screen) {
    endEdit();
    if (screen !== view.screen) view.selected = screen === 'inventory' ? '@blur' : null;
    view.screen = screen;
    stage.show({ screen });
    render();
  }

  function select(target) {
    endEdit();
    const screen = target?.includes('/') ? target.split('/')[0] : view.screen;
    if (screen !== view.screen) open(screen);
    view.selected = target;
    render();
  }

  // ---- Files ------------------------------------------------------------------

  const pick = (accept) =>
    new Promise((resolve) => {
      const input = h('input', { type: 'file', accept });
      input.onchange = () => resolve(input.files[0] ?? null);
      input.oncancel = () => resolve(null);
      input.click();
    });

  async function convert(file, kind) {
    const dialog = $('loading');
    const bar = dialog.querySelector('progress');
    bar.value = 0;
    dialog.showModal();
    try {
      return await FrostUI.media.convert(file, kind, (part) => (bar.value = part));
    } catch (error) {
      dialog.close();
      report(t('Cannot use this file', 'Nie można użyć tego pliku'), error);
      return null;
    } finally {
      dialog.close();
    }
  }

  async function attach(kind) {
    const file = await pick(kind === 'video' ? 'image/*,video/*' : 'audio/*');
    const bytes = file && (await convert(file, kind));
    if (bytes) attempt(() => project.attach(kind, bytes));
  }

  async function replaceImage(ref) {
    const file = await pick('image/*');
    const pixels = file && (await convert(file, 'image0'));
    if (pixels) attempt(() => project.replaceImage(ref, pixels));
  }

  async function addImage(screen, file) {
    const pixels = file && (await convert(file, 'image0'));
    if (!pixels) return;
    const bitmap = await createImageBitmap(file);
    const ratio = bitmap.width / bitmap.height;
    bitmap.close();
    const size = (part) => Math.max(limits.side, Math.round(128 * Math.min(1, part)));
    const ref = attempt(() =>
      project.add(screen, { type: 'image', image: pixels, w: size(ratio), h: size(1 / ratio) }),
    );
    if (ref) select(ref);
  }

  async function add(type) {
    endEdit();
    const { screen } = view;
    if (!kindsFor(screen).includes(type)) return;
    if (type === 'image') return addImage(screen, await pick('image/*'));
    const ref = attempt(() => project.add(screen, { type }));
    if (ref) select(ref);
  }
  const kindsFor = (screen) =>
    screen === 'inventory' ? [] : screen === 'hud' ? ['text', 'panel', 'image'] : kinds;

  async function load(source) {
    endEdit();
    try {
      await project.load(source);
    } catch (error) {
      return report(t('This file was not opened', 'Nie otwarto pliku'), error);
    }
    view.selected = null;
    if (source instanceof File && project.needsArchive) archived = JSON.stringify(project);
    render();
  }

  const unsaved = () => project.needsArchive && archived !== JSON.stringify(project);

  function save() {
    if (editing) return;
    let status;
    if (project.needsArchive)
      status = unsaved()
        ? t('Export to keep your media', 'Wyeksportuj, aby zachować multimedia')
        : t('Exported', 'Wyeksportowano');
    else
      status = keep(draftKey, project)
        ? t('Saved in this browser', 'Zapisano w tej przeglądarce')
        : t('Export before closing', 'Wyeksportuj przed zamknięciem');
    $('saved').textContent = status;
  }

  function exportProject() {
    endEdit();
    const file = attempt(() => project.export());
    if (!file) return;
    const zip = file.name.endsWith('.zip');
    notice({
      title: t('Install your menu', 'Zainstaluj swoje menu'),
      text: zip
        ? t('Extract the ZIP into this folder of your game instance.', 'Rozpakuj ZIP do tego folderu instancji gry.')
        : t('Save the file here in your game instance.', 'Zapisz plik w tym miejscu instancji gry.'),
      code: 'config/frostui/' + (zip ? '' : file.name),
      list: [
        t('Press F9 in the title or pause menu to load it.', 'F9 w menu głównym lub na pauzie wczytuje układ.'),
        t('Press F8 to switch to the original menu and back.', 'F8 przełącza na oryginalne menu i z powrotem.'),
      ],
      confirm: t(`Download ${file.name}`, `Pobierz ${file.name}`),
      onconfirm() {
        const link = h('a', { download: file.name, href: URL.createObjectURL(file) });
        link.click();
        setTimeout(() => URL.revokeObjectURL(link.href), 10000);
        if (zip) archived = JSON.stringify(project);
        save();
      },
    });
  }

  // ---- Inspector --------------------------------------------------------------

  // Controls stay in the document while a value changes. Only a different
  // set of controls rebuilds the panel.
  let controls = [];
  let shape = '';

  function bind(control, { get, set, live = true, note }) {
    const checkbox = control.type === 'checkbox';
    const sync = () => {
      if (checkbox) control.checked = get();
      else control.value = get();
      control.removeAttribute('aria-invalid');
      if (note) note.textContent = '';
    };
    const apply = () => {
      try {
        if (!control.checkValidity()) return;
        set(checkbox ? control.checked : ['number', 'range'].includes(control.type) ? control.valueAsNumber : control.value);
        control.removeAttribute('aria-invalid');
        if (note) note.textContent = '';
      } catch (error) {
        if (!(error instanceof FrostUI.FrostError)) throw error;
        control.setAttribute('aria-invalid', 'true');
        const problem = error.problems?.[0] ?? error;
        if (note) note.textContent = FrostUI.explain({ ...problem, path: undefined }, prefs.polish ? 'pl' : 'en');
      }
    };
    if (live && !checkbox) {
      control.addEventListener('input', () => {
        beginEdit();
        apply();
      });
      const finish = () => {
        endEdit();
        sync();
      };
      control.addEventListener('change', finish);
      control.addEventListener('blur', finish);
    } else control.addEventListener('change', () => (apply(), sync()));
    controls.push({ control, sync });
    sync();
    return control;
  }

  const row = (label, ...content) => h('label', { class: 'row' }, h('span', null, label), content);
  const toggle = (label, get, set, id) =>
    row(label, bind(h('input', { type: 'checkbox', id, class: 'switch' }), { get, set }));
  function slider(label, { get, set, format = String, ...range }) {
    const output = h('output');
    const show = () => (output.textContent = format(get()));
    const control = bind(h('input', { type: 'range', ...range }), { get, set });
    controls.push({ control: null, sync: show });
    show();
    return h('label', { class: 'slider' }, h('span', null, label), output, control);
  }
  function line(label, get, set, props) {
    const note = h('small', { class: 'refused', role: 'alert' });
    const control = bind(h('input', { type: 'text', maxlength: limits.text, ...props }), { get, set, note });
    return h('label', { class: 'line' }, h('span', null, label), control, note);
  }
  function choice(label, entries, get, set, id) {
    const control = h('select', { id }, Object.entries(entries).map(([value, text]) => new Option(text, value)));
    return h('label', { class: 'line' }, h('span', null, label), bind(control, { get, set, live: false }));
  }
  const opaque = (hex) => '#' + hex.slice(-6).toLowerCase();
  const alpha = (hex) => (hex.length === 9 ? parseInt(hex.slice(1, 3), 16) : 255);
  function swatch(label, get, set, id) {
    const text = bind(h('input', { type: 'text', class: 'hex', maxlength: 7, 'aria-label': label + ' (hex)' }), {
      get: () => opaque(get()),
      set,
    });
    const color = bind(h('input', { type: 'color', id }), { get: () => opaque(get()), set });
    return h('div', { class: 'row' }, h('label', { for: id }, label), text, color);
  }
  const group = (title, ...content) => h('fieldset', null, title && h('legend', null, title), content);
  const hint = (text) => h('p', { class: 'hint' }, text);
  const head = (title, kind, ...tools) =>
    h('div', { class: 'head' }, h('h2', { title }, title), kind && h('span', { class: 'kind' }, kind), tools);

  function widgetPanel(now) {
    const { ref, type, screen } = now;
    const current = () => project.widget(ref) ?? now;
    const field = (name) => [() => current()[name], (value) => project.update(ref, { [name]: value })];
    const caption = (locale, id) =>
      line(
        locales[locale],
        () => current().text[locale] ?? '',
        (value) => project.update(ref, { text: { [locale]: value } }),
        { id },
      );

    let restore = null;
    if (!now.removable) {
      restore = iconButton('restore', t('Restore the original', 'Przywróć oryginał'), () => project.restore(ref), {
        id: 'restore',
      });
      const sync = () => (restore.disabled = !project.canRestore(ref));
      controls.push({ sync });
      sync();
    }
    const tools = [
      type !== 'gauge' &&
        iconButton('copy', t('Duplicate (Ctrl+D)', 'Powiel (Ctrl+D)'), duplicate, { id: 'duplicate' }),
      restore,
      now.removable && iconButton('remove', t('Delete (Del)', 'Usuń (Del)'), remove, { id: 'remove' }),
    ];

    const parts = [head(nameOf(now), both(typeNames[type]), tools)];
    if (type === 'gauge')
      parts.push(
        hint(
          {
            chat: t('Chat returns to its usual place while you type.', 'Podczas pisania czat wraca na swoje miejsce.'),
            boss: t('The name and any stacked bars move together.', 'Nazwa i kolejne paski przesuwają się razem.'),
            coords: t('Your position in the world.', 'Twoje położenie w świecie.'),
            clock: t('The time in the game world.', 'Czas w świecie gry.'),
          }[now.id],
        ),
      );

    if (type === 'button') {
      const entries = actions[screen].map((action) => [action, words[action][prefs.polish ? 1 : 0]]);
      parts.push(group(null, choice(t('Opens', 'Otwiera'), Object.fromEntries(entries), ...field('action'), 'action')));
      if (screen === 'title' && ['realms', 'friends'].includes(now.action))
        parts.push(
          hint(
            t(
              'Horizon cannot open this page directly. The button shows the original menu.',
              'Horizon nie otwiera tej strony bezpośrednio. Przycisk pokaże oryginalne menu.',
            ),
          ),
        );
    }

    if (type === 'splash') {
      const note = h('small', { class: 'refused', role: 'alert' });
      parts.push(
        group(
          t('Line', 'Hasło'),
          toggle(t('Let the game choose', 'Niech wybierze gra'), ...field('gameSplash'), 'gameSplash'),
          toggle(t('Pulse', 'Pulsowanie'), ...field('pulse'), 'pulse'),
          !now.gameSplash && [
            caption('en_us', 'text-en'),
            caption('pl_pl', 'text-pl'),
            h(
              'label',
              { class: 'line' },
              h('span', null, t('More lines to pick from, one per row', 'Inne hasła do losowania, po jednym w wierszu')),
              bind(h('textarea', { rows: 3, id: 'lines' }), {
                get: () => current().lines.join('\n'),
                set: (value) =>
                  project.update(ref, { lines: value.split('\n').map((text) => text.trim()).filter(Boolean) }),
                live: false,
                note,
              }),
              note,
            ),
          ],
        ),
      );
    } else if (!['gauge', 'image'].includes(type)) {
      const extra = !['en_us', 'pl_pl'].includes(view.locale) && caption(view.locale, 'text-extra');
      parts.push(
        group(
          t('Text', 'Tekst'),
          now.translatable &&
            toggle(t('Use the game’s own text', 'Tekst z gry'), ...field('gameText'), 'gameText'),
          !now.gameText && [caption('en_us', 'text-en'), caption('pl_pl', 'text-pl'), extra],
        ),
      );
    }

    const note = h('small', { class: 'refused', role: 'alert' });
    const box = (now.fixed ? ['x', 'y'] : ['x', 'y', 'w', 'h']).map((key) =>
      h(
        'label',
        null,
        h('span', null, key.toUpperCase()),
        bind(h('input', { type: 'number', step: 1, required: true, id: 'box-' + key }), {
          get: () => current()[key],
          set: (value) => project.update(ref, { [key]: value }),
          note,
        }),
      ),
    );
    const edges = {
      left: 'To the left edge|Do lewej krawędzi',
      center: 'Centre across|Wyśrodkuj w poziomie',
      right: 'To the right edge|Do prawej krawędzi',
      top: 'To the top edge|Do górnej krawędzi',
      middle: 'Centre down|Wyśrodkuj w pionie',
      bottom: 'To the bottom edge|Do dolnej krawędzi',
    };
    parts.push(
      group(
        t('Position', 'Położenie'),
        h('div', { class: 'box' }, box),
        note,
        h(
          'div',
          { class: 'align' },
          Object.entries(edges).map(([edge, title]) =>
            iconButton(edge, both(title), () => project.align(ref, edge), { id: 'align-' + edge }),
          ),
        ),
      ),
    );

    if (!now.fixed) {
      const art = now.image && type !== 'image';
      parts.push(
        group(
          t('Look', 'Wygląd'),
          !now.image && [
            slider(t('Text size', 'Wielkość tekstu'), {
              ...Object.fromEntries(['get', 'set'].map((key, i) => [key, field('scale')[i]])),
              min: 0.5,
              max: 4,
              step: 0.05,
              id: 'scale',
              format: (value) => value.toLocaleString(prefs.polish ? 'pl' : 'en') + '×',
            }),
            swatch(t('Text colour', 'Kolor tekstu'), ...field('ink'), 'ink'),
            swatch(
              t('Fill', 'Wypełnienie'),
              () => current().fill,
              (value) => {
                const old = alpha(current().fill);
                project.update(ref, {
                  fill: old === 255 ? value : '#' + old.toString(16).padStart(2, '0') + value.slice(1),
                });
              },
              'fill',
            ),
            slider(t('Fill opacity', 'Krycie wypełnienia'), {
              get: () => Math.round(alpha(current().fill) / 2.55),
              set(value) {
                const rgb = opaque(current().fill).slice(1);
                const level = Math.round(value * 2.55);
                project.update(ref, { fill: '#' + (level === 255 ? '' : level.toString(16).padStart(2, '0')) + rgb });
              },
              min: 0,
              max: 100,
              step: 1,
              id: 'opacity',
              format: (value) => value + '%',
            }),
          ],
          type === 'button' &&
            project.style(screen) !== 'java' &&
            toggle(
              t('Classic shape for all buttons', 'Klasyczny kształt wszystkich przycisków'),
              () => project.settings.classicButtons,
              (classicButtons) => project.configure({ classicButtons }),
              'classic',
            ),
          h(
            'div',
            { class: 'files' },
            h(
              'button',
              { id: 'replaceImage', onclick: () => replaceImage(ref) },
              now.image ? t('Change image', 'Zmień obraz') : t('Draw an image instead', 'Zastąp obrazem'),
            ),
            art &&
              h(
                'button',
                { id: 'removeImage', onclick: () => project.replaceImage(ref, null) },
                t('Remove image', 'Usuń obraz'),
              ),
          ),
        ),
      );
    }
    return parts;
  }

  function mediaRow(kind, title) {
    const used = project.toJSON()[kind];
    return h(
      'div',
      { class: 'files' },
      h('span', null, title),
      used &&
        iconButton('play', t('Play', 'Odtwórz') + ', ' + title, () => play(kind), { id: 'play-' + kind }),
      h(
        'button',
        { id: 'attach-' + kind, onclick: () => attach(kind) },
        used ? t('Change', 'Zmień') : t('Choose file', 'Wybierz plik'),
      ),
      used &&
        iconButton('remove', t('Remove', 'Usuń') + ', ' + title, () => project.detach(kind), {
          id: 'detach-' + kind,
        }),
    );
  }

  const panels = {
    '@snow': () => {
      const setting = (name) => ({
        get: () => project.settings[name],
        set: (value) => project.configure({ [name]: value }),
      });
      const { get, set } = setting('snow');
      return [
        head(both(sceneNames['@snow'][1])),
        group(
          null,
          toggle(t('Snow in all menus', 'Śnieg we wszystkich menu'), get, set, 'snow'),
          get() && [
            slider(t('Flakes', 'Płatki'), { ...setting('flakes'), min: 0, max: 360, step: 1, id: 'flakes' }),
            slider(t('Mouse reach', 'Zasięg myszy'), { ...setting('reach'), min: 0, max: 100, step: 1, id: 'reach' }),
          ],
        ),
        hint(t('Move the mouse through the flakes to sweep them.', 'Przesuń myszą przez płatki, żeby je rozgarnąć.')),
      ];
    },

    '@background': () => {
      const { background, color } = project.settings;
      const pictures = {
        panorama: t('Panorama', 'Panorama'),
        landscape: t('Mountains', 'Góry'),
        color: t('Colour', 'Kolor'),
        media: t('Your file', 'Twój plik'),
      };
      const options = Object.entries(pictures).map(([value, name]) => {
        const canvas = h('canvas', { width: 192, height: 108 });
        const input = h('input', { type: 'radio', name: 'background', value, checked: value === background });
        input.addEventListener('change', async () => {
          if (value === 'media' && !project.media.video) {
            input.checked = false;
            await attach('video');
            return renderInspector(true);
          }
          project.configure({ background: value });
        });
        const empty = value === 'media' && !project.media.video;
        const sample = {
          settings: { background: value, color },
          media: project.media,
          widgets: () => [],
          style: (screen) => project.style(screen),
          owner: (screen) => project.owner(screen),
        };
        if (!empty) queueMicrotask(() => stage.miniature(canvas, 'title', sample));
        return h('label', { class: empty ? 'picture empty' : 'picture' }, input, canvas, h('span', null, name));
      });
      const frames = project.toJSON().video;
      return [
        head(both(sceneNames['@background'][1])),
        group(null, h('div', { class: 'pictures', role: 'radiogroup' }, options)),
        background === 'color' &&
          group(
            null,
            swatch(
              t('Colour', 'Kolor'),
              () => project.settings.color,
              (value) => project.configure({ color: value }),
              'backgroundColor',
            ),
          ),
        background === 'media' && [
          group(
            null,
            mediaRow('video', frames === 1 ? t('Image', 'Obraz') : `${(frames / FrostUI.media.fps).toFixed(1)} s`),
          ),
          hint(t('Clips loop silently at 320 × 180, up to 6 s.', 'Film jest zapętlony bez dźwięku, 320 × 180, do 6 s.')),
        ],
        background === 'panorama' &&
          stage.source === 'plain' &&
          hint(
            t(
              'The game draws its own panorama. This one is a stand-in.',
              'Gra rysuje własną panoramę. Ta tutaj ją tylko zastępuje.',
            ),
          ),
      ];
    },

    '@sounds': () => [
      head(both(sceneNames['@sounds'][1])),
      group(
        null,
        mediaRow('click', t('Click', 'Kliknięcie')),
        mediaRow('hover', t('Hover', 'Najechanie')),
        slider(t('Volume', 'Głośność'), {
          get: () => project.settings.volume,
          set: (volume) => project.configure({ volume }),
          min: 0,
          max: 100,
          step: 1,
          id: 'volume',
          format: (value) => value + '%',
        }),
      ),
      hint(
        t(
          'Up to 16 MiB. The first 5 seconds are used. Without a file, buttons click as usual.',
          'Do 16 MiB. Użyte zostanie pierwsze 5 sekund. Bez pliku przyciski brzmią jak zwykle.',
        ),
      ),
    ],

    '@blur': () => [
      head(both(sceneNames['@blur'][1])),
      group(
        null,
        slider(t('Strength', 'Siła'), {
          get: () => project.settings.blur,
          set: (blur) => project.configure({ blur }),
          min: 0,
          max: 10,
          step: 1,
          id: 'blur',
          format: (value) => (value ? String(value) : t('as in the game', 'jak w grze')),
        }),
      ),
      hint(
        t(
          'Blurs the world behind your inventory. Slots and tooltips stay sharp.',
          'Rozmywa świat za ekwipunkiem. Pola i podpowiedzi pozostają ostre.',
        ),
      ),
    ],

    screen: () => {
      const { screen } = view;
      const summary = {
        game: t(
          'The game draws this menu itself. Change anything here and Frost UI takes over.',
          'To menu rysuje sama gra. Zmień cokolwiek, a przejmie je Frost UI.',
        ),
        frost: t('Frost UI draws this menu.', 'To menu rysuje Frost UI.'),
        hud: t(
          'Hearts, hunger and the hotbar stay where the game puts them.',
          'Serca, głód i pasek szybkiego dostępu zostają tam, gdzie umieszcza je gra.',
        ),
      };
      const linked = project.widgets('title').some((item) => item.visible && item.action === 'submenu');
      const keys = [
        ['1–5', t('Add an element', 'Dodaj element')],
        [t('Arrows', 'Strzałki'), t('Move by 1, with Shift by 10', 'Przesuń o 1, z Shift o 10')],
        ['Alt', t('Hold to ignore snapping', 'Przytrzymaj, by nie przyciągać')],
        ['Ctrl+D', t('Duplicate', 'Powiel')],
        ['Del', t('Delete, or hide a built-in one', 'Usuń albo ukryj wbudowany')],
        ['Ctrl+Z', t('Undo', 'Cofnij')],
      ];
      return [
        head(both(screenNames[screen])),
        hint(screen === 'hud' ? summary.hud : summary[project.owner(screen)]),
        screen === 'submenu' &&
          !linked &&
          hint(
            t(
              'Nothing opens it yet. Your first change adds a More button to the title menu.',
              'Nic go jeszcze nie otwiera. Pierwsza zmiana doda w menu głównym przycisk Więcej.',
            ),
          ),
        group(
          t('Keys', 'Klawisze'),
          h('dl', null, keys.flatMap(([key, text]) => [h('dt', null, h('kbd', null, key)), h('dd', null, text)])),
        ),
      ];
    },
  };

  function renderInspector(force = false) {
    const now = widget();
    const { settings } = project;
    const raw = project.toJSON();
    const next = JSON.stringify([
      view.screen,
      view.selected,
      view.locale,
      prefs.polish,
      now
        ? [now.type, now.action, now.gameText, now.gameSplash, now.image, project.style(view.screen)]
        : [settings.background, settings.snow, raw.video, raw.click, raw.hover, project.owner(view.screen), stage.source],
    ]);
    // Replacing a control under the cursor would lose the caret or the slider.
    const busy = editing && document.activeElement?.closest('#inspector');
    if (force || (next !== shape && !busy)) {
      shape = next;
      controls = [];
      const focus = document.activeElement?.closest('#inspector') && document.activeElement.id;
      const panel = now ? widgetPanel(now) : (panels[view.selected] ?? panels.screen)();
      $('inspector').replaceChildren(...panel.flat().filter(Boolean));
      if (focus) $(focus)?.focus();
      return;
    }
    if (now) $('inspector').querySelector('h2').textContent = nameOf(now);
    for (const { control, sync } of controls) if (!control || control !== document.activeElement || !editing) sync();
  }

  // ---- Layers -----------------------------------------------------------------

  const rows = new Map();

  function layerRow(key, { glyph, name, shown, fixed, toggle: flip }) {
    let item = rows.get(key);
    if (!item) {
      const pickButton = h('button', { class: 'pick', onclick: () => select(key) }, h('span', { class: 'glyph' }), h('span', { class: 'name' }));
      item = { node: h('li', { 'data-layer': key }, pickButton), pickButton };
      rows.set(key, item);
    }
    const { node, pickButton } = item;
    if (item.glyph !== glyph) pickButton.firstChild.replaceChildren(FrostUI.glyph(glyph));
    item.glyph = glyph;
    pickButton.lastChild.textContent = name;
    pickButton.setAttribute('aria-pressed', key === view.selected);
    node.classList.toggle('off', shown === false);
    if (flip) {
      const title = (shown ? t('Hide', 'Ukryj') : t('Show', 'Pokaż')) + ' ' + name;
      const eye = iconButton(shown ? 'visible' : 'hidden', title, flip, { disabled: Boolean(fixed) });
      const focused = item.eye === document.activeElement;
      if (item.eye) item.eye.replaceWith(eye);
      else node.append(eye);
      item.eye = eye;
      if (focused) eye.focus();
    }
    return node;
  }

  function renderLayers() {
    const list = project.widgets(view.screen);
    const nodes = list
      .map((item) =>
        layerRow(item.ref, {
          glyph: item.type,
          name: nameOf(item),
          shown: item.visible,
          fixed: item.id === 'chat',
          toggle: () => project.update(item.ref, { visible: !item.visible }),
        }),
      )
      .reverse();
    FrostUI.arrange($('layers'), nodes);
    $('layers').hidden = !nodes.length;
    const { snow } = project.settings;
    FrostUI.arrange(
      $('fixtures'),
      sceneParts(view.screen).map((key) =>
        layerRow(key, {
          glyph: sceneNames[key][0],
          name: both(sceneNames[key][1]),
          ...(key === '@snow' && { shown: snow, toggle: () => project.configure({ snow: !snow }) }),
        }),
      ),
    );
    const index = list.findIndex((item) => item.ref === view.selected);
    $('raise').disabled = index < 0 || index === list.length - 1;
    $('lower').disabled = index <= 0;
  }

  const shift = (delta) => {
    const index = project.widgets(view.screen).findIndex((item) => item.ref === view.selected);
    if (index >= 0) project.reorder(view.selected, index + delta);
  };
  function duplicate() {
    const now = widget();
    if (!now || now.type === 'gauge') return;
    const ref = attempt(() => project.duplicate(now.ref));
    if (ref) select(ref);
  }
  function remove() {
    const now = widget();
    if (!now) return;
    if (now.removable) {
      view.selected = null;
      project.remove(now.ref);
    } else if (now.id !== 'chat') project.update(now.ref, { visible: false });
  }

  // Drag a row to restack it. A line shows where it will land.
  let lifted = null;
  $('layers').addEventListener('pointerdown', (event) => {
    const node = event.target.closest('li');
    if (event.button === 0 && node && event.target.closest('.pick'))
      lifted = { ref: node.dataset.layer, y: event.clientY, moving: false };
  });
  window.addEventListener('pointermove', (event) => {
    if (!lifted || (!lifted.moving && Math.abs(event.clientY - lifted.y) < 5)) return;
    lifted.moving = true;
    const items = [...$('layers').children];
    const after = items.filter((node) => {
      const box = node.getBoundingClientRect();
      return event.clientY > box.top + box.height / 2;
    }).length;
    items.forEach((node, index) => {
      node.classList.toggle('above', index === after);
      node.classList.toggle('below', index === items.length - 1 && after === items.length);
      node.classList.toggle('lifted', node.dataset.layer === lifted.ref);
    });
    lifted.slot = after;
  });
  window.addEventListener('pointerup', () => {
    if (!lifted) return;
    const { ref, moving, slot } = lifted;
    lifted = null;
    if (!moving) return;
    const items = [...$('layers').children];
    for (const node of items) node.classList.remove('above', 'below', 'lifted');
    const from = items.findIndex((node) => node.dataset.layer === ref);
    // The list runs from the front to the back.
    const to = slot > from ? slot - 1 : slot;
    if (to !== from) project.reorder(ref, items.length - 1 - to);
    select(ref);
  });

  // ---- Canvas -----------------------------------------------------------------

  const overlay = $('overlay');
  const percent = ({ x, y, w, h: height }) => ({
    left: (x / limits.width) * 100 + '%',
    top: (y / limits.height) * 100 + '%',
    width: (w / limits.width) * 100 + '%',
    height: (height / limits.height) * 100 + '%',
  });
  const outline = h('div', { id: 'outline' }, h('output'));
  for (const grip of ['nw', 'n', 'ne', 'e', 'se', 's', 'sw', 'w']) outline.append(h('i', { 'data-grip': grip }));
  const guideX = h('div', { class: 'guide-x', hidden: true });
  const guideY = h('div', { class: 'guide-y', hidden: true });
  overlay.append(guideX, guideY, outline);

  function renderOutline() {
    const now = widget();
    outline.hidden = view.testing || !now;
    if (outline.hidden) return;
    Object.assign(outline.style, percent(now));
    outline.classList.toggle('fixed', now.fixed);
    outline.classList.toggle('off', !now.visible);
    outline.classList.toggle('low', now.y < 14);
    outline.firstChild.textContent = `${now.x}, ${now.y}   ${now.w} × ${now.h}`;
    overlay.classList.toggle('dragging', Boolean(drag));
  }

  let drag = null;
  const frame = $('frame');

  // Pull to the closest line within three units. Each pair is a coordinate and
  // the lines it may meet.
  function attract(pairs) {
    let best = { distance: 3.01, shift: 0, line: null };
    for (const [value, lines] of pairs)
      for (const at of lines) {
        const distance = Math.abs(at - value);
        if (distance < best.distance) best = { distance, shift: at - value, line: at };
      }
    return best;
  }

  frame.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || drag) return;
    const grip = event.target.dataset.grip;
    const piece = event.target.closest('.piece');
    if (view.testing) {
      if (piece?.dataset.type === 'button') press(piece.dataset.ref);
      return;
    }
    if (!grip) select(piece?.dataset.ref ?? null);
    const start = widget();
    if (!start) return;
    event.preventDefault();
    document.activeElement?.blur();
    frame.setPointerCapture(event.pointerId);
    beginEdit();
    drag = { id: event.pointerId, x: event.clientX, y: event.clientY, start, grip };
  });

  frame.addEventListener('pointermove', (event) => {
    if (drag?.id !== event.pointerId) return;
    const { start, grip } = drag;
    const box = frame.getBoundingClientRect();
    const dx = ((event.clientX - drag.x) * limits.width) / box.width;
    const dy = ((event.clientY - drag.y) * limits.height) / box.height;
    const free = !prefs.snap || event.altKey;
    const others = project.widgets(view.screen).filter((item) => item.visible && item.ref !== start.ref);
    const axis = (delta, at, size, extent, near, far, guide) => {
      // Edges meet edges and centres meet centres.
      const sides = [0, extent / 2, extent, ...others.flatMap((item) => [item[at], item[at] + item[size]])];
      const middles = [extent / 2, ...others.map((item) => item[at] + item[size] / 2)];
      const edges = [start[at], start[at] + start[size]];
      const moving = grip ? [near, far].map((side, i) => (grip.includes(side) ? edges[i] + delta : null)) : edges.map((edge) => edge + delta);
      if (prefs.grid && !event.altKey) {
        const offset = Math.round((moving[0] ?? moving[1]) / 10) * 10 - (moving[0] ?? moving[1]);
        moving.forEach((edge, i) => edge !== null && (moving[i] += offset));
      }
      const pairs = moving.filter((edge) => edge !== null).map((edge) => [edge, sides]);
      if (!pairs.length) return edges;
      if (!grip) pairs.unshift([(moving[0] + moving[1]) / 2, middles]);
      const { shift: pull, line: hit } = free ? { shift: 0, line: null } : attract(pairs);
      guide.hidden = hit === null;
      if (hit !== null) guide.style[at === 'x' ? 'left' : 'top'] = (hit / extent) * 100 + '%';
      return moving.map((edge) => (edge === null ? undefined : edge + pull));
    };
    const [left, right] = axis(dx, 'x', 'w', limits.width, 'w', 'e', guideX);
    const [top, bottom] = axis(dy, 'y', 'h', limits.height, 'n', 's', guideY);
    if (grip)
      project.resize(start.ref, {
        ...(/[we]/.test(grip) && (grip.includes('w') ? { left } : { right })),
        ...(/[ns]/.test(grip) && (grip.includes('n') ? { top } : { bottom })),
      });
    else project.move(start.ref, left, top);
  });

  function drop(event) {
    if (drag?.id !== event.pointerId) return;
    drag = null;
    guideX.hidden = guideY.hidden = true;
    endEdit(event.type !== 'pointercancel');
    render();
  }
  for (const type of ['pointerup', 'pointercancel', 'lostpointercapture']) frame.addEventListener(type, drop);

  // ---- Test mode --------------------------------------------------------------

  function play(kind) {
    const bytes = project.media[kind];
    if (bytes) FrostUI.media.play(bytes, project.settings.volume);
  }
  frame.addEventListener('hoverbutton', () => view.testing && play('hover'));

  // Buttons only move between screens. Nothing here starts or joins a game.
  function press(ref) {
    play('click');
    const pressed = project.widget(ref);
    const target = { submenu: 'submenu', back: 'title', resume: 'hud', disconnect: 'title' }[pressed.action];
    if (target) open(target);
    $('testNote').textContent = target
      ? both(screenNames[target])
      : t('In the game: ', 'W grze: ') + words[pressed.action][prefs.polish ? 1 : 0];
  }

  function test(on) {
    endEdit();
    view.testing = on;
    if (on) view.selected = null;
    $('testNote').textContent = both(screenNames[view.screen]);
    stage.show({ testing: on });
    render();
    (on ? $('stop') : $('test')).focus();
  }

  // ---- Window -----------------------------------------------------------------

  function renderSource() {
    const { source } = stage;
    const waiting = studio && !studio.ready;
    $('sourceName').textContent = waiting
      ? studio.status.frame
        ? t('Reconnecting to the game', 'Łączę się ponownie z grą')
        : t('Starting Minecraft', 'Uruchamiam Minecrafta')
      : {
          java: t(`Drawn by Java ${studio?.status.game}`, `Rysuje Java ${studio?.status.game}`),
          pack: t('Drawn with your pack', 'Rysowane z Twojej paczki'),
          minecraft: t(`Minecraft ${FrostUI.minecraft.version} textures`, `Tekstury Minecrafta ${FrostUI.minecraft.version}`),
          loading: t('Loading Minecraft textures', 'Wczytuję tekstury Minecrafta'),
          plain: t('No connection to Minecraft textures', 'Brak połączenia z teksturami Minecrafta'),
        }[source];
    $('pack').textContent = pack ? t('Remove pack', 'Odłącz paczkę') : t('Load a resource pack', 'Wczytaj paczkę zasobów');
  }

  // Pictures of the screens follow a moment later, so dragging stays smooth.
  let pictures = 0;
  function renderPictures() {
    clearTimeout(pictures);
    pictures = setTimeout(() => {
      for (const canvas of $('screens').querySelectorAll('canvas')) stage.miniature(canvas, canvas.dataset.screen);
    }, 60);
  }

  function renderScreens() {
    for (const node of $('screens').children) {
      const { screen } = node.dataset;
      node.setAttribute('aria-pressed', screen === view.screen);
      node.querySelector('b').textContent = both(screenNames[screen]);
      node.querySelector('small').textContent = ['title', 'pause'].includes(screen)
        ? project.owner(screen) === 'game'
          ? t('Original', 'Oryginał')
          : t('Yours', 'Twoje')
        : '';
    }
  }

  function localise() {
    document.documentElement.lang = prefs.polish ? 'pl' : 'en';
    for (const node of document.querySelectorAll('[data-text], [data-tip], [data-label], [data-glyph]')) {
      const { text, tip, label, glyph } = node.dataset;
      if (tip) {
        node.title = both(tip);
        node.setAttribute('aria-label', both(tip));
      }
      if (label) node.setAttribute('aria-label', both(label));
      // Narrow windows show some of these as an icon alone.
      if (glyph && text) node.setAttribute('aria-label', both(text));
      if (glyph || text) node.replaceChildren(...(glyph ? [FrostUI.glyph(glyph)] : []), ...(text ? [h('span', null, both(text))] : []));
    }
    $('language').textContent = t('PL', 'EN');
    $('language').title = t('Polski', 'English');
    $('language').lang = prefs.polish ? 'en' : 'pl';
    $('hotbar').replaceChildren(
      ...kinds.map((type, index) =>
        h(
          'button',
          { 'data-add': type, onclick: () => add(type) },
          h('kbd', null, String(index + 1)),
          FrostUI.glyph(type),
          h('span', null, both(typeNames[type])),
        ),
      ),
    );
  }

  function render() {
    if (view.selected?.includes('/') && !widget()) view.selected = null;
    document.body.classList.toggle('testing', view.testing);
    $('testing').hidden = !view.testing;
    $('undo').disabled = !project.canUndo;
    $('redo').disabled = !project.canRedo;
    $('presetName').textContent = project.preset ? 'Vanilla' : t('Your layout', 'Twój układ');
    $('startOver').disabled = project.preset === 'vanilla';
    $('grid').hidden = !prefs.grid || view.testing || view.screen === 'inventory';
    for (const [id, on] of [
      ['gridToggle', prefs.grid],
      ['snapToggle', prefs.snap],
      ['zoom', view.zoom],
    ])
      $(id).setAttribute('aria-pressed', on);
    const full = project.widgets(view.screen).length >= limits.widgets;
    for (const node of $('hotbar').children)
      node.disabled = full || !kindsFor(view.screen).includes(node.dataset.add);
    renderScreens();
    renderPictures();
    renderLayers();
    renderInspector();
    renderOutline();
    renderSource();
    fit();
  }

  // At 1:1 the frame starts on a whole device pixel, so nothing is resampled.
  function fit() {
    const actual = view.zoom && !view.testing;
    $('room').classList.toggle('actual', actual);
    frame.style.width = actual ? 1440 / devicePixelRatio + 'px' : '';
    frame.style.translate = '';
    if (!actual) return;
    const { x, y } = frame.getBoundingClientRect();
    const rest = (value) => Math.round(value * devicePixelRatio) / devicePixelRatio - value;
    frame.style.translate = `${rest(x)}px ${rest(y)}px`;
  }

  function setPreference(name, value) {
    prefs[name] = value;
    keep(prefsKey, prefs);
    render();
  }

  // ---- Events -----------------------------------------------------------------

  let studio = null;
  let pack = null;

  $('wordmark').append(FrostUI.wordmark());
  $('screens').append(
    ...Object.keys(screenNames).map((screen) =>
      h(
        'button',
        { 'data-screen': screen, onclick: () => open(screen) },
        h('canvas', { width: 256, height: 144, 'data-screen': screen }),
        h('b'),
        h('small'),
      ),
    ),
  );
  $('locale').append(...Object.entries(locales).map(([code, name]) => new Option(name, code)));
  $('locale').onchange = () => {
    endEdit();
    view.locale = $('locale').value;
    stage.show({ locale: view.locale });
    render();
  };
  $('startOver').onclick = () => load('vanilla');
  $('undo').onclick = () => step('undo');
  $('redo').onclick = () => step('redo');
  $('raise').onclick = () => shift(1);
  $('lower').onclick = () => shift(-1);
  $('test').onclick = () => test(true);
  $('stop').onclick = () => test(false);
  $('gridToggle').onclick = () => setPreference('grid', !prefs.grid);
  $('snapToggle').onclick = () => setPreference('snap', !prefs.snap);
  $('zoom').onclick = () => {
    view.zoom = !view.zoom;
    render();
    const room = $('room');
    room.scrollTo((room.scrollWidth - room.clientWidth) / 2, (room.scrollHeight - room.clientHeight) / 2);
    fit();
  };
  $('language').onclick = () => {
    endEdit();
    prefs.polish = !prefs.polish;
    localise();
    setPreference('polish', prefs.polish);
    save();
  };
  $('export').onclick = exportProject;
  $('import').onclick = () => $('file').click();
  $('file').onchange = () => {
    const [file] = $('file').files;
    $('file').value = '';
    if (file) load(file);
  };
  $('pack').onclick = async () => {
    if (pack) pack = null;
    else {
      const file = await pick('.zip,.jar,application/zip');
      if (!file) return;
      try {
        pack = await FrostUI.packs.open(file);
      } catch (error) {
        return report(t('Cannot use this pack', 'Nie można użyć tej paczki'), error);
      }
    }
    stage.use(pack);
    render();
  };
  $('loading').addEventListener('cancel', (event) => event.preventDefault());

  // Without this, dropping a file would replace the editor and the project.
  window.addEventListener('dragover', (event) => event.preventDefault());
  window.addEventListener('drop', (event) => {
    event.preventDefault();
    const [file] = event.dataTransfer?.files ?? [];
    if (!file || document.querySelector('dialog[open]')) return;
    if (file.type.startsWith('image/') && kindsFor(view.screen).includes('image')) addImage(view.screen, file);
    else load(file);
  });

  window.addEventListener('keydown', (event) => {
    if (document.querySelector('dialog[open], [popover]:popover-open') || drag) return;
    const typing = event.target.closest?.('input:not([type=checkbox], [type=radio], [type=range]), textarea, select');
    const command = event.ctrlKey || event.metaKey;
    const key = event.key.toLowerCase();
    if (event.key === 'Escape') {
      if (view.testing && view.screen === 'submenu') return open('title');
      if (view.testing) return test(false);
      if (typing) return event.target.blur();
      return select(null);
    }
    if (typing || view.testing) return;
    const now = widget();
    const run = (action) => {
      event.preventDefault();
      action();
    };
    if (command && key === 'z') return run(() => step(event.shiftKey ? 'redo' : 'undo'));
    if (command && key === 'y') return run(() => step('redo'));
    if (command && key === 'd') return run(duplicate);
    if (command) return;
    if (/^[1-5]$/.test(key)) return run(() => add(kinds[key - 1]));
    if (['Delete', 'Backspace'].includes(event.key) && now) return run(remove);
    const by = { ArrowUp: [0, -1], ArrowDown: [0, 1], ArrowLeft: [-1, 0], ArrowRight: [1, 0] }[event.key];
    if (!by || !now || event.target.type === 'range' || event.target.type === 'radio') return;
    const amount = event.shiftKey ? 10 : 1;
    run(() => project.move(now.ref, now.x + by[0] * amount, now.y + by[1] * amount));
  });
  window.addEventListener('resize', fit);
  window.addEventListener('beforeunload', (event) => {
    if (unsaved()) event.preventDefault();
  });

  project.on('change', () => {
    render();
    save();
  });

  // Served by Studio, the editor connects to the game on its own.
  if (location.protocol === 'http:' && location.hostname === '127.0.0.1')
    FrostUI.studio
      .connect(location.origin)
      .then((connection) => {
        studio = connection;
        studio.on('status', render);
        stage.connect(studio);
        render();
      })
      .catch(() => {});

  FrostUI.editor = { project, stage, open, select };
  FrostUI.landscape.addEventListener('load', renderPictures);
  document.fonts.load('16px "Frost Pixel"').then(renderPictures);
  localise();
  render();
  save();
})();
