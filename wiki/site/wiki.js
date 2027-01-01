// What moves on the pages: search, hints, recipes with a choice, filters, day and night, and the models you can turn.
(() => {
  'use strict';
  const { root, lang } = document.body.dataset;
  const all = (sel, from = document) => [...from.querySelectorAll(sel)];
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  const fold = (t) => t.toLowerCase().replaceAll('ł', 'l').normalize('NFD').replace(/[\u0300-\u036f]/g, '');

  /* ------------------------------------------------------ day and night */

  document.querySelector('[data-theme-switch]').addEventListener('click', () => {
    const next = document.documentElement.dataset.theme === 'night' ? 'day' : 'night';
    document.documentElement.dataset.theme = next;
    try {
      localStorage.wikiTheme = next;
    } catch {} // A page opened from a disk may have no storage.
  });

  /* -------------------------------------------------------------- menu */

  const menu = document.querySelector('.menu');
  document.addEventListener('click', (e) => menu.open && !menu.contains(e.target) && (menu.open = false));
  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && menu.open) {
      menu.open = false;
      menu.querySelector('summary').focus();
    }
  });
  // The language link keeps the place on the page.
  const tongue = document.querySelector('.tongue');
  tongue.addEventListener('click', () => (tongue.href = tongue.href.split(/[?#]/)[0] + location.search + location.hash));

  /* ------------------------------------------------------------ search */

  const finder = document.querySelector('.finder');
  const field = finder.querySelector('input');
  const list = finder.querySelector('ol');
  const entries = (globalThis.HorizonIndex ?? []).map(([name, note, url, picture, size]) => ({ name, note, url, picture, size, key: fold(name) }));
  function look() {
    const words = fold(field.value).split(/\s+/).filter(Boolean);
    const phrase = words.join(' ');
    const hits = words.length
      ? entries
          .map((e) => ({ e, rank: !words.every((w) => e.key.includes(w)) ? 0 : e.key === phrase ? 5 : e.key.startsWith(phrase) ? 4 : e.key.includes(' ' + phrase) ? 3 : 1 }))
          .filter((h) => h.rank)
          .sort((a, b) => b.rank - a.rank || !!b.e.size - !!a.e.size || a.e.name.length - b.e.name.length)
          .slice(0, 40)
      : entries.filter((e) => e.note === 'Mod').map((e) => ({ e }));
    list.replaceChildren(
      ...hits.map(({ e }) => {
        const row = document.createElement('li');
        const link = document.createElement('a');
        link.href = root + e.url;
        const picture = document.createElement(e.picture ? 'img' : 'i');
        if (e.picture) Object.assign(picture, { src: root + e.picture, alt: '', className: e.size === 1 ? 'flat' : '' });
        const name = document.createElement('span');
        name.textContent = e.name;
        const note = document.createElement('small');
        note.textContent = e.note;
        link.append(picture, name, note);
        row.append(link);
        return row;
      }),
    );
    finder.querySelector('p').hidden = !!hits.length;
  }
  function openFinder() {
    if (!finder.open) finder.showModal();
    field.select();
    look();
  }
  all('[data-seek]').forEach((b) => b.addEventListener('click', openFinder));
  field.addEventListener('input', look);
  finder.addEventListener('click', (e) => e.target === finder && finder.close());
  finder.querySelector('form').addEventListener('submit', (e) => {
    if (e.submitter && e.submitter.matches(':focus')) return;
    const first = list.querySelector('a');
    if (!first || !field.value) return;
    e.preventDefault();
    first.click();
  });
  finder.addEventListener('keydown', (e) => {
    if (e.key !== 'ArrowDown' && e.key !== 'ArrowUp') return;
    const rows = [field, ...all('a', list)];
    const at = rows.indexOf(document.activeElement) + (e.key === 'ArrowDown' ? 1 : -1);
    rows[Math.max(0, Math.min(rows.length - 1, at))].focus();
    e.preventDefault();
  });
  document.addEventListener('keydown', (e) => {
    const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName);
    if ((e.key === '/' && !typing) || (e.key === 'k' && (e.ctrlKey || e.metaKey))) {
      e.preventDefault();
      openFinder();
    }
  });

  /* ------------------------------------------------------------- hints */

  const hint = document.body.appendChild(Object.assign(document.createElement('div'), { className: 'hint', hidden: true }));
  hint.setAttribute('aria-hidden', 'true');
  let over = null;
  const place = (x, y) => {
    const { width, height } = hint.getBoundingClientRect();
    hint.style.translate = `${Math.round(Math.max(4, Math.min(innerWidth - width - 4, x)))}px ${Math.round(Math.max(4, Math.min(innerHeight - height - 4, y)))}px`;
  };
  function show(slot, x, y) {
    if (over !== slot) {
      over = slot;
      hint.textContent = slot.dataset.now ?? slot.dataset.tip;
      hint.hidden = false;
    }
    place(x, y);
  }
  const hide = () => ((over = null), (hint.hidden = true));
  document.addEventListener('pointermove', (e) => {
    if (e.pointerType === 'touch') return;
    const slot = e.target.closest?.('[data-tip]');
    if (slot) show(slot, e.clientX + 14, e.clientY - 30);
    else if (over) hide();
  });
  const below = (slot) => {
    const r = slot.getBoundingClientRect();
    show(slot, r.left, r.bottom + 6);
  };
  document.addEventListener('focusin', (e) => (e.target.matches('[data-tip]') && e.target.matches(':focus-visible') ? below(e.target) : hide()));
  // On a touch screen a tap on something without a page of its own only tells its name.
  document.addEventListener('pointerup', (e) => e.pointerType === 'touch' && (e.target.closest('span[data-tip]') ? below(e.target.closest('span[data-tip]')) : hide()));
  addEventListener('scroll', hide, { passive: true });

  /* --------------------------------------------- slots that take a choice */

  const changing = all('[data-cycle]');
  const near = new Set();
  if (changing.length) {
    const watch = new IntersectionObserver((seen) => seen.forEach((s) => (s.isIntersecting ? near.add(s.target) : near.delete(s.target))));
    changing.forEach((s) => (watch.observe(s), s.firstElementChild.classList.add('on')));
    let turn = 0;
    if (!calm.matches)
      setInterval(() => {
        turn++;
        for (const s of near) {
          const pictures = all('img', s);
          pictures.forEach((p, i) => p.classList.toggle('on', i === turn % pictures.length));
        }
      }, 1200);
  }

  /* ----------------------------------------------------------- filters */

  const sieve = document.querySelector('.sieve');
  if (sieve) {
    const [input, count] = [sieve.querySelector('input'), sieve.querySelector('output b')];
    const picks = all('select', sieve);
    const things = all('[data-find]').map((el) => ({ el, key: fold(el.dataset.find) }));
    const lots = all('.lot');
    const wanted = new URLSearchParams(location.search);
    input.value = wanted.get('q') ?? '';
    for (const p of picks) p.value = all('option', p).some((o) => o.value === wanted.get(p.dataset.by)) ? wanted.get(p.dataset.by) : '';
    const sift = () => {
      const words = fold(input.value).split(/\s+/).filter(Boolean);
      let seen = 0;
      for (const { el, key } of things) {
        const fits = words.every((w) => key.includes(w)) && picks.every((p) => !p.value || el.dataset[p.dataset.by] === p.value);
        el.hidden = !fits;
        seen += fits;
      }
      lots.forEach((l) => (l.hidden = !l.querySelector('[data-find]:not([hidden])')));
      count.textContent = seen;
      const query = new URLSearchParams([['q', input.value], ...picks.map((p) => [p.dataset.by, p.value])].filter(([, v]) => v)).toString();
      try {
        history.replaceState(null, '', location.pathname + (query ? '?' + query : '') + location.hash);
      } catch {} // Some browsers refuse it for pages from a disk.
    };
    sieve.addEventListener('submit', (e) => e.preventDefault());
    sieve.addEventListener('input', sift);
    if (wanted.size) sift();
  }

  /* -------------------------------------------- contents that follow you */

  const contents = document.querySelector('.contents');
  if (contents && matchMedia('(max-width: 900px)').matches) contents.open = false;
  const marks = all('.contents a').map((a) => [a, document.getElementById(decodeURIComponent(a.hash.slice(1)))]).filter(([, el]) => el);
  if (marks.length) {
    const follow = () => {
      const line = innerHeight * 0.25;
      const now = marks.findLast(([, el]) => el.getBoundingClientRect().top < line) ?? null;
      marks.forEach((m) => (m === now ? m[0].setAttribute('aria-current', 'true') : m[0].removeAttribute('aria-current')));
    };
    addEventListener('scroll', follow, { passive: true });
    follow();
  }

  /* ----------------------------------------------- how deep you are now */

  const gauge = document.querySelector('.gauge');
  if (gauge) {
    const layers = all('.layer');
    const dig = () => {
      const way = Math.min(1, scrollY / (document.documentElement.scrollHeight - innerHeight));
      const line = innerHeight * way;
      const layer = layers.findLast((l) => l.getBoundingClientRect().top <= line) ?? layers[0];
      const r = layer.getBoundingClientRect();
      const part = Math.max(0, Math.min(1, (line - r.top) / r.height));
      const from = Number(layer.dataset.from);
      gauge.firstElementChild.textContent = 'Y ' + Math.round(from + (Number(layer.dataset.to) - from) * part);
      gauge.style.setProperty('--at', way);
    };
    addEventListener('scroll', dig, { passive: true });
    addEventListener('resize', dig);
    dig();
  }

  /* ------------------------------------------------- models you can turn */

  async function stage(box) {
    const { HorizonDraw: D } = globalThis;
    const canvas = box.querySelector('canvas');
    const key = box.dataset.model;
    await new Promise((done, fail) => document.head.append(Object.assign(document.createElement('script'), { src: `${root}a/model/${key}.js`, onload: done, onerror: fail })));
    const model = globalThis.HorizonModels[key];
    const textures = await Promise.all(
      model.textures.map(async ({ pixels, ...size }) => {
        const packed = Uint8Array.from(atob(pixels), (c) => c.charCodeAt(0));
        const data = await new Response(new Blob([packed]).stream().pipeThrough(new DecompressionStream('deflate'))).arrayBuffer();
        return { ...size, data: new Uint8ClampedArray(data) };
      }),
    );
    const scene = { textures, faces: model.faces };
    const state = { pitch: model.view[0], yaw: model.view[1], zoom: 1, look: model.look ?? 0, clip: null, began: 0, held: false, seen: true };
    const wear = () => (model.looks ? D.wear(scene, model.looks[state.look]) : scene);
    let dressed = wear();

    // One size for all clips, so that nothing jumps when the motion changes.
    const open = model.clips?.find((c) => c.name === model.calm);
    const still = model.bones ? D.pose(model, open, open?.length) : null;
    const [low, high] = D.bounds(dressed, still);
    const middle = low.map((v, i) => (v + high[i]) / 2);
    const reach = Math.hypot(...low.map((v, i) => high[i] - v));

    const side = 300;
    const sheet = D.sheet(side, side);
    Object.assign(canvas, { width: side, height: side });
    const pen = canvas.getContext('2d');
    const picture = new ImageData(sheet.data, side, side);
    function paint(time) {
      const clip = model.clips?.find((c) => c.name === state.clip);
      const bones = model.bones ? D.pose(model, clip, (time - state.began) / 1000) : null;
      const scale = (side / reach) * state.zoom;
      const view = D.turn([(state.pitch * Math.PI) / 180, 0, 0]);
      const spin = D.times(view, D.turn([0, (state.yaw * Math.PI) / 180, 0])).map((v) => v * scale);
      const c = D.apply(spin, ...middle);
      [0, 1, 2].forEach((i) => (spin[9 + i] = -c[i]));
      D.wipe(sheet);
      D.draw(sheet, dressed, spin, bones);
      pen.putImageData(picture, 0, 0);
      return !!clip && (clip.loop || time - state.began < clip.length * 1000 + 700);
    }

    const rest = model.calm ?? ['idle', 'swim', 'fly', 'rest', 'walk', 'still'].find((n) => model.clips?.some((c) => c.name === n)) ?? null;
    let frame = 0;
    const run = (time) => {
      frame = 0;
      const moving = paint(time);
      if (moving) state.seen && ask();
      else if (state.clip !== rest && !state.held) choose(rest);
    };
    const ask = () => (frame ||= requestAnimationFrame(run));
    const buttons = all('[data-clip]');
    function choose(name) {
      state.clip = name;
      state.began = performance.now();
      buttons.forEach((b) => b.setAttribute('aria-pressed', b.dataset.clip === name));
      ask();
    }
    buttons.forEach((b) => b.addEventListener('click', () => choose(b.dataset.clip)));
    const looks = all('[data-look]');
    looks.forEach((b) => {
      b.setAttribute('aria-pressed', Number(b.dataset.look) === state.look);
      b.addEventListener('click', () => {
        state.look = Number(b.dataset.look);
        dressed = wear();
        looks.forEach((o) => o.setAttribute('aria-pressed', o === b));
        ask();
      });
    });

    canvas.tabIndex = 0;
    canvas.addEventListener('pointerdown', (e) => {
      canvas.setPointerCapture(e.pointerId);
      state.held = true;
    });
    canvas.addEventListener('pointermove', (e) => {
      if (!state.held) return;
      state.yaw += e.movementX * 0.6;
      state.pitch = Math.max(-80, Math.min(80, state.pitch + e.movementY * 0.5));
      ask();
    });
    for (const end of ['pointerup', 'pointercancel']) canvas.addEventListener(end, () => (state.held = false));
    canvas.addEventListener('keydown', (e) => {
      const step = { ArrowLeft: [-12, 0], ArrowRight: [12, 0], ArrowUp: [0, -8], ArrowDown: [0, 8] }[e.key];
      if (!step) return;
      e.preventDefault();
      state.yaw += step[0];
      state.pitch = Math.max(-80, Math.min(80, state.pitch + step[1]));
      ask();
    });
    new IntersectionObserver(([s]) => ((state.seen = s.isIntersecting), state.seen && ask())).observe(canvas);

    if (rest && !calm.matches) choose(rest);
    // Without motion a creature that folds up still has to open first.
    else if (model.calm) Object.assign(state, { clip: model.calm, began: -1e6 });
    paint(performance.now());
    box.classList.add('ready');
  }
  all('[data-model]').forEach((box) => stage(box).catch((e) => console.error(e)));
})();
