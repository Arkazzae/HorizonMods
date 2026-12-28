// The game owns its visual resources. The browser sends display parameters
// and receives complete frames. No Java textures enter a project archive.
function titleStudio({ $, t, render, renderScene, warn }) {
  const frame = $('frame'),
    canvas = $('client'),
    stage = frame.parentElement;
  const ctx = canvas.getContext('2d');
  let zoom = false,
    pack,
    live = false,
    animated = false;
  let alpine,
    loading,
    themed = false,
    useBuiltIn = false,
    background,
    origin;
  const uploaded = new Map();
  let scene, media;
  let previous,
    sending = false,
    next,
    pointer,
    latest,
    online = false;
  const width = canvas.width,
    height = canvas.height;
  function size() {
    const actual = zoom && width > 0 && height > 0;
    const entering = !stage.classList.contains('actual');
    stage.classList.toggle('actual', actual);
    frame.style.width = actual ? width / window.devicePixelRatio + 'px' : '';
    frame.style.height = actual ? height / window.devicePixelRatio + 'px' : '';
    $('zoom').textContent = actual ? t('Dopasuj', 'Fit') : '1:1';
    $('zoom').setAttribute('aria-pressed', actual);
    $('zoom').title = width + ' × ' + height;
    // Fractional grid centring can add a row or column to a native capture.
    // Snap the origin and extent to physical pixels without resampling.
    frame.style.left = frame.style.top = '';
    if (actual) {
      if (entering) {
        stage.scrollLeft = (stage.scrollWidth - stage.clientWidth) / 2;
        stage.scrollTop = (stage.scrollHeight - stage.clientHeight) / 2;
      }
      const { x, y } = frame.getBoundingClientRect();
      const snap = (n) => Math.round(n * devicePixelRatio) / devicePixelRatio - n + 'px';
      frame.style.left = snap(x);
      frame.style.top = snap(y);
    }
  }
  $('zoom').onclick = () => {
    zoom = !zoom;
    size();
  };
  window.addEventListener('resize', size);
  document.addEventListener('visibilitychange', () => {
    if (document.hidden || !live) return;
    previous = undefined;
    uploaded.clear();
    update();
  });
  $('resources').onclick = () => {
    if (pack) {
      pack = null;
      render();
    } else $('resourceFile').click();
  };
  $('resourceFile').onchange = async (e) => {
    const file = e.target.files[0];
    e.target.value = '';
    if (!file) return;
    try {
      pack = await frostPack.open(file);
      render();
    } catch (error) {
      warn(error.message);
    }
  };
  function status() {
    $('source').textContent = live
      ? online
        ? pack
          ? 'Java 26.3 + ZIP'
          : 'Java 26.3'
        : t('Łączenie z grą…', 'Connecting to game…')
      : pack
        ? t('Paczka lokalna', 'Local pack')
        : themed
          ? 'Frost Alpine'
          : t('Tryb offline', 'Offline layout');
  }

  async function send() {
    if (sending) return;
    sending = true;
    try {
      while (next !== undefined) {
        const { body, files } = next;
        next = undefined;
        for (const [name, bytes] of files) {
          if (uploaded.get(name) === bytes) continue;
          const response = await fetch('/' + name, {
            method: 'POST',
            headers: { 'Content-Type': 'application/octet-stream' },
            body: bytes,
          });
          if (!response.ok) throw Error();
          uploaded.set(name, bytes);
        }
        const result = await fetch('/layout', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body,
        });
        if (!result.ok) throw Error();
      }
    } catch {
      online = false;
      status();
      previous = undefined;
      setTimeout(update, 1000);
    } finally {
      sending = false;
    }
  }
  function update() {
    if (!live || !latest) return;
    const hover = pointer && document.elementFromPoint(pointer.x, pointer.y)?.closest('.action')?.dataset.id;
    const body = JSON.stringify({ ...scene, items: latest.map((l) => ({ ...l, hover: l.id === hover })) });
    const files = Object.entries(media).filter(([name]) => name === 'video' || /^image[0-3]$/.test(name));
    if (
      previous?.body === body &&
      files.length === previous.files.length &&
      files.every(([name, bytes], i) => previous.files[i][0] === name && previous.files[i][1] === bytes)
    )
      return;
    next = previous = { body, files };
    send();
  }
  frame.addEventListener('pointermove', (e) => {
    pointer = { x: e.clientX, y: e.clientY };
    update();
  });
  frame.addEventListener('pointerleave', () => {
    pointer = null;
    update();
  });

  async function refresh() {
    if (document.hidden || (!live && !animated)) return setTimeout(refresh, 200);
    if (animated) background(canvas, performance.now() - origin);
    if (live) {
      try {
        const response = await fetch('/frame.png', { cache: 'no-store' });
        if (!response.ok) throw Error();
        const bitmap = await createImageBitmap(await response.blob());
        if (live) {
          ctx.drawImage(bitmap, 0, 0);
          online = true;
        }
        bitmap.close();
      } catch {
        online = false;
        previous = undefined;
        update();
      }
      status();
    }
    setTimeout(refresh, animated ? 33 : live && !online ? 600 : 80);
  }
  const argb = (s) => parseInt(s.length === 7 ? 'ff' + s.slice(1) : s.slice(1), 16) | 0;
  refresh();
  return {
    get live() {
      return live;
    },
    get pack() {
      return pack;
    },
    begin(enabled, data, assets, page) {
      const panorama = data.panorama && !data.video && page !== 'pause';
      themed = enabled && data.alpine;
      useBuiltIn = enabled && (themed || !window.frostStudio);
      if (useBuiltIn && !loading) {
        loading = frostPack
          .alpine()
          .then((value) => {
            alpine = value;
            if (useBuiltIn) renderScene();
          })
          .catch((err) => warn(err.message));
      }
      media = assets;
      scene = { panorama, background: argb(data.background), video: !!data.video, landscape: data.landscape };
      size();
      $('resources').hidden = $('source').hidden = !enabled;
      $('resources').textContent = pack
        ? t('Odłącz paczkę', 'Unload pack')
        : window.frostStudio && !themed
          ? t('Widżety z ZIP', 'Widget pack ZIP')
          : t('Wczytaj paczkę ZIP', 'Load pack ZIP');
      live = Boolean(enabled && !themed && window.frostStudio);

      if (!animated) origin = performance.now();
      const lastBackground = background;
      background = undefined;
      if (!live && enabled && panorama) {
        for (const candidate of [pack, useBuiltIn && alpine]) {
          if (
            candidate &&
            (candidate.background === lastBackground ||
              candidate.background(canvas, performance.now() - origin))
          ) {
            background = candidate.background;
            break;
          }
        }
      }
      animated = !!background;
      canvas.hidden = !live && !animated;
      latest = [];
      status();
    },
    paint(box, w, text, button, art = 0) {
      for (const skin of [pack, useBuiltIn && alpine]) {
        if (!skin || art || (w.game_splash && live)) continue;
        const surface = document.createElement('canvas');
        surface.width = w.w * 3;
        surface.height = w.h * 3;
        const draw = (hover) => skin.paint(surface, w, text, hover, themed);
        if (draw(false)) {
          box.classList.add('rendered');
          if (!themed && skin === alpine && button) surface.className = 'slate';
          box.append(surface);
          if (button) {
            box.addEventListener('pointerenter', () => draw(true));
            box.addEventListener('pointerleave', () => draw(false));
          }
          return;
        }
      }
      if (live) {
        const { id, x, y, w: width, h, size } = w;
        latest.push({
          id,
          x,
          y,
          w: width,
          h,
          size,
          label: text,
          button,
          art,
          text: argb(w.text),
          color: argb(w.color),
          logo: (id === 'heading' && text === 'Minecraft') || (id === 'subtitle' && text === 'JAVA EDITION'),
          splash: id.startsWith('splash-'),
          random: !!w.game_splash,
          motion: w.motion !== false,
        });
        box.classList.add('rendered');
      }
    },
    update,
  };
}
