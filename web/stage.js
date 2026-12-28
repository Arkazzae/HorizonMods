// Draws one screen of a project. It has no editing tools, so the editor, the
// test mode and other pages can all use it:
//
//   const stage = new FrostUI.Stage(document.querySelector('#menu'), project);
//   stage.show({ screen: 'title', locale: 'pl_pl' });
(() => {
  'use strict';
  const FrostUI = (globalThis.FrostUI ??= {});
  const { width: WIDTH, height: HEIGHT } = FrostUI.limits;
  const menus = ['title', 'submenu', 'pause'];
  // Space around a widget for accents, outlines and shadows, in GUI units.
  const ROOM = 4;
  // Degrees, in the game's own menu and in Frost's.
  const tilt = (stock) => (stock ? -20 : -16);

  // #AARRGGBB in the file, #RRGGBBAA in CSS.
  const css = (hex) => (hex.length === 9 ? '#' + hex.slice(3) + hex.slice(1, 3) : hex);
  const opaque = (hex) => '#' + hex.slice(-6);

  function element(tag, className, size) {
    const node = document.createElement(tag);
    node.className = className;
    if (size) [node.width, node.height] = size;
    return node;
  }

  // Keep existing nodes in place. Moving them would drop focus and scrolling.
  function arrange(parent, nodes) {
    for (const child of [...parent.children]) if (!nodes.includes(child)) child.remove();
    nodes.forEach((node, index) => {
      if (parent.children[index] !== node) parent.insertBefore(node, parent.children[index] ?? null);
    });
  }

  const ruler = document.createElement('canvas').getContext('2d');
  // The width in GUI units at scale 1, where a letter is 8 units tall.
  function measure(text) {
    ruler.font = '80px "Frost Pixel", monospace';
    return ruler.measureText(text).width / 10;
  }

  function drawFrame(canvas, bytes, index, width, height) {
    const length = width * height * 4;
    if (!bytes || bytes.length < (index + 1) * length) return;
    const pixels = new Uint8ClampedArray(bytes.buffer, bytes.byteOffset + index * length, length);
    [canvas.width, canvas.height] = [width, height];
    canvas.getContext('2d').putImageData(new ImageData(pixels, width, height), 0, 0);
  }

  // What the game keeps in place, for orientation when its textures are missing.
  function drawInventory(ctx) {
    const slot = (x, y) => {
      ctx.fillStyle = '#373737';
      ctx.fillRect(x, y, 18, 18);
      ctx.fillStyle = '#ffffff';
      ctx.fillRect(x + 1, y + 1, 17, 17);
      ctx.fillStyle = '#8b8b8b';
      ctx.fillRect(x + 1, y + 1, 16, 16);
    };
    const [left, top] = [152, 52];
    for (const [color, x, y, w, h] of [
      ['#000000', 1, 0, 174, 166],
      ['#000000', 0, 1, 176, 164],
      ['#ffffff', 1, 1, 173, 163],
      ['#555555', 3, 3, 172, 162],
      ['#c6c6c6', 3, 3, 170, 160],
      ['#0a0a0a', 25, 7, 51, 72],
    ]) {
      ctx.fillStyle = color;
      ctx.fillRect(left + x, top + y, w, h);
    }
    for (let i = 0; i < 4; i++) slot(left + 7, top + 7 + i * 18);
    for (let i = 0; i < 4; i++) slot(left + 97 + (i % 2) * 18, top + 17 + (i >> 1) * 18);
    slot(left + 153, top + 27);
    for (let i = 0; i < 27; i++) slot(left + 7 + (i % 9) * 18, top + 83 + Math.floor(i / 9) * 18);
    for (let i = 0; i < 9; i++) slot(left + 7 + i * 18, top + 141);
  }
  function drawHud(ctx) {
    ctx.fillStyle = '#000000b0';
    ctx.fillRect(149, 248, 182, 22);
    for (let i = 0; i < 9; i++) {
      ctx.fillStyle = i ? '#ffffff40' : '#ffffffd0';
      ctx.strokeStyle = ctx.fillStyle;
      ctx.strokeRect(151.5 + i * 20, 250.5, 17, 17);
    }
    for (let i = 0; i < 10; i++) {
      ctx.fillStyle = '#d8302f';
      ctx.fillRect(150 + i * 8, 232, 6, 6);
      ctx.fillStyle = '#b5702c';
      ctx.fillRect(324 - i * 8, 232, 6, 6);
    }
    ctx.fillStyle = '#7fd12f';
    ctx.fillRect(149, 242, 121, 3);
    ctx.fillStyle = '#000000b0';
    ctx.fillRect(270, 242, 61, 3);
  }

  const chat = {
    pl_pl: ['<Mira> Kto jest w schronisku?', '<Olek> Już idę, mam drewno', 'Mira dołączyła do gry'],
    en_us: ['<Mira> Anyone at the lodge?', '<Olek> On my way with wood', 'Mira joined the game'],
  };

  class Stage {
    #project;
    #view = { screen: 'title', locale: 'en_us', testing: false };
    #pieces = new Map();
    #pack = null;
    #game = null;
    #layered = null;
    #waiting = true;
    #studio = null;
    #lettering = false;
    #hover = null;
    #background = null;
    #started = performance.now();
    #drawn = null;
    #movie = document.createElement('canvas');
    #roll = 0;
    #sent = '';
    #sentMedia = null;
    #stills = new WeakMap();
    #scratch = element('canvas', '');

    constructor(container, project, { onsource = () => {} } = {}) {
      this.#project = project;
      this.onsource = onsource;
      container.classList.add('stage');
      this.sky = element('div', 'sky');
      this.cube = element('div', 'cube');
      this.vignette = element('canvas', 'vignette');
      this.sky.append(this.cube, this.vignette);
      this.backdrop = element('canvas', 'backdrop', [1440, 810]);
      this.flakes = element('canvas', 'flakes', [960, 540]);
      this.guide = element('canvas', 'guide', [WIDTH * 3, HEIGHT * 3]);
      this.widgets = element('div', 'widgets');
      container.append(this.sky, this.backdrop, this.flakes, this.guide, this.widgets);

      this.widgets.addEventListener('pointerover', (event) => this.#point(event.target));
      this.widgets.addEventListener('pointerleave', () => this.#point(null));
      project.on('change', () => this.render());
      FrostUI.snow(this.flakes, () => {
        const { snow, flakes, reach } = this.#project.settings;
        return menus.includes(this.#view.screen) && { winter: snow, snow: flakes, push: reach };
      });
      document.fonts.load('8px "Frost Pixel"').then(() => {
        this.#lettering = true;
        this.render();
      });
      FrostUI.minecraft
        .open()
        .then((pack) => (this.#game = pack))
        .catch(() => {})
        .finally(() => {
          this.#waiting = false;
          this.use(this.#pack);
        });
      requestAnimationFrame((now) => this.#tick(now));
    }

    /** Choose the screen, the locale and whether buttons react as in the game. */
    show(view) {
      if (view.testing && !this.#view.testing) this.#roll = Math.random();
      Object.assign(this.#view, view);
      this.render();
    }

    /** Draw widgets with a resource pack from FrostUI.packs.open(), or null. */
    use(pack) {
      this.#pack = pack;
      this.#layered = pack && this.#game ? pack.over(this.#game) : pack;
      this.render();
    }

    /** Let the game draw the title menu. */
    connect(studio) {
      this.#studio = studio;
      studio.on('status', () => {
        this.#sent = '';
        this.render();
      });
      studio.on('frame', async (blob) => {
        if (!this.#live) return;
        const picture = await createImageBitmap(blob);
        if (this.#live) this.backdrop.getContext('2d').drawImage(picture, 0, 0);
        picture.close();
      });
      this.render();
    }

    /** What draws the picture: "java", "pack", "minecraft", "loading" or "plain". */
    get source() {
      if (this.#live) return 'java';
      if (this.#pack) return 'pack';
      return this.#game ? 'minecraft' : this.#waiting ? 'loading' : 'plain';
    }

    // The best source of textures, if there is any.
    get #skin() {
      return this.#layered ?? this.#game;
    }

    get #live() {
      return Boolean(this.#studio?.ready && this.#project.style(this.#view.screen) === 'java');
    }

    /** The element of a widget, for hit testing and measuring. */
    piece(ref) {
      return this.#pieces.get(ref) ?? null;
    }

    #point(target) {
      const ref = target?.closest('[data-type=button]')?.dataset.ref ?? null;
      if (ref === this.#hover) return;
      this.#hover = ref;
      this.render();
      if (ref) this.widgets.dispatchEvent(new CustomEvent('hoverbutton', { bubbles: true, detail: ref }));
    }

    render() {
      const project = this.#project;
      const { screen, locale } = this.#view;
      const { background, color, blur } = project.settings;
      const outdoors = screen === 'title' || screen === 'submenu';
      const live = this.#live;

      const cube = !live && this.#surroundings(project, screen);
      const landscape = !cube && this.#scenic(outdoors, background);
      this.sky.style.backgroundImage = landscape ? 'url("range.png")' : 'none';
      this.sky.style.backgroundColor = opaque(color);
      this.sky.style.filter =
        screen === 'inventory' ? `blur(${blur * 0.21}cqw) brightness(.6)` : screen === 'pause' ? 'brightness(.43)' : '';
      this.#build(cube);
      // Only the menus turn. Elsewhere the player stands still.
      this.cube.classList.toggle('turning', outdoors);

      this.#background = outdoors && !live && background === 'media' ? project.media.video : null;
      this.#drawn = null;
      this.backdrop.hidden = !live && !this.#background;

      this.guide.hidden = !['hud', 'inventory'].includes(screen);
      const skin = this.#skin;
      if (!this.guide.hidden && (this.guide.dataset.screen !== screen || this.guide.skin !== skin)) {
        const ctx = this.guide.getContext('2d');
        ctx.setTransform(1, 0, 0, 1, 0, 0);
        ctx.clearRect(0, 0, this.guide.width, this.guide.height);
        ctx.setTransform(this.guide.width / WIDTH, 0, 0, this.guide.height / HEIGHT, 0, 0);
        this.#furnish(ctx, screen, skin);
        this.guide.dataset.screen = screen;
        this.guide.skin = skin;
      }

      const skipped = [];
      const nodes = project
        .widgets(screen)
        .filter((widget) => widget.visible)
        .map((widget) => {
          const node = this.#pieces.get(widget.ref) ?? element('div', 'piece');
          this.#pieces.set(widget.ref, node);
          node.dataset.ref = widget.ref;
          node.dataset.id = widget.id;
          node.dataset.type = widget.type;
          Object.assign(node.style, {
            left: (widget.x / WIDTH) * 100 + '%',
            top: (widget.y / HEIGHT) * 100 + '%',
            width: (widget.w / WIDTH) * 100 + '%',
            height: (widget.h / HEIGHT) * 100 + '%',
          });
          if (this.#paint(node, widget, live, locale)) skipped.push(widget.ref);
          return node;
        });
      const refs = new Set(nodes.map((node) => node.dataset.ref));
      for (const ref of this.#pieces.keys()) if (!refs.has(ref)) this.#pieces.delete(ref);
      arrange(this.widgets, nodes);

      if (live) {
        const scene = project.scene(screen, { locale, hover: this.#hover, skip: skipped });
        const key = JSON.stringify(scene);
        const media = project.media;
        if (key !== this.#sent || media !== this.#sentMedia) {
          this.#sent = key;
          this.#sentMedia = media;
          this.#studio.show(scene, media);
        }
      }
      this.onsource(this.source);
    }

    // The panorama behind a screen: the title's own, or a world to play in.
    #surroundings(project, screen) {
      const outdoors = screen === 'title' || screen === 'submenu';
      return !outdoors || project.settings.background === 'panorama' ? (this.#skin?.panorama ?? null) : null;
    }

    // Whether the mountains show. They also stand in for a missing panorama.
    #scenic(outdoors, background) {
      return !outdoors || background === 'landscape' || (background === 'panorama' && !this.#waiting);
    }

    #furnish(ctx, screen, skin) {
      ctx.imageSmoothingEnabled = false;
      if (screen === 'hud' && !skin?.hud(ctx)) drawHud(ctx);
      if (screen === 'inventory' && !skin?.inventory(ctx)) drawInventory(ctx);
    }

    // Six pictures around the camera. The graphics card turns them, which also
    // works for pictures whose pixels this page may not read.
    #build(panorama) {
      this.cube.hidden = !panorama;
      const [front] = panorama?.faces ?? [];
      if (!panorama || this.cube.front === front) return;
      this.cube.front = front;
      const { faces, side, overlay } = panorama;
      this.cube.replaceChildren(
        ...faces.map((picture) => {
          const face = element('canvas', '', [side, side]);
          face.getContext('2d').drawImage(picture, 0, 0);
          return face;
        }),
      );
      this.vignette.hidden = !overlay;
      if (overlay) {
        [this.vignette.width, this.vignette.height] = [overlay.width, overlay.height];
        this.vignette.getContext('2d').drawImage(overlay, 0, 0);
      }
    }

    // Returns true when the browser drew the widget and the game must not.
    #paint(node, widget, live, locale) {
      const { type, image, w, h, scale, ink, fill, id, ref } = widget;
      const style = this.#project.style(widget.screen);
      const hover = type === 'button' && ref === this.#hover;
      const pixels = image && this.#project.media[image];
      let label = widget.caption(locale);
      if (this.#view.testing && type === 'splash' && !widget.gameSplash) {
        const lines = [label, ...widget.lines];
        label = lines[Math.floor(this.#roll * lines.length)];
      }
      const stock = this.#project.owner(widget.screen) === 'game';
      // Java draws whatever the user's own pack does not cover.
      const skin = image || (live && widget.gameSplash) ? null : live ? this.#pack : this.#skin;
      if (type === 'gauge' && id === 'chat') label = (chat[locale] ?? chat.en_us).join('\n');
      const key = JSON.stringify([w, h, scale, ink, fill, label, style, hover, live, locale, widget.pulse, image, stock]);
      const cached = node.painted;
      if (
        cached?.key === key &&
        cached.pixels === pixels &&
        cached.lettering === this.#lettering &&
        cached.skin === skin
      )
        return cached.byBrowser;

      node.className = `piece ${style}` + (widget.pulse ? ' pulse' : '');
      node.classList.toggle('hover', hover);
      Object.assign(node.style, { color: css(ink), backgroundColor: 'transparent' });
      node.style.setProperty('--tilt', tilt(stock) + 'deg');
      node.replaceChildren();
      node.role = 'img';
      node.ariaLabel = label;
      let byBrowser = false;
      if (image) {
        if (!live) {
          const canvas = element('canvas', '');
          drawFrame(canvas, pixels, 0, FrostUI.media.imageSide, FrostUI.media.imageSide);
          node.append(canvas);
        }
      } else {
        const canvas = element('canvas', 'art', [(w + 2 * ROOM) * 3, (h + 2 * ROOM) * 3]);
        byBrowser = Boolean(skin?.paint(canvas, widget, label, { hover, style, stock }));
        if (byBrowser) {
          Object.assign(canvas.style, {
            left: (-ROOM / w) * 100 + '%',
            top: (-ROOM / h) * 100 + '%',
            width: (1 + (2 * ROOM) / w) * 100 + '%',
            height: (1 + (2 * ROOM) / h) * 100 + '%',
          });
          node.append(canvas);
        }
        if (!byBrowser && !live) this.#write(node, widget, label);
      }
      node.painted = { key, pixels, skin, lettering: this.#lettering, byBrowser };
      return byBrowser;
    }

    // The same sizes as paint() in screen.rs, with the browser's text.
    #write(node, { id, type, w, h, scale, fill, screen }, label) {
      const unit = (value) => (value / WIDTH) * 100 + 'cqw';
      if (screen === 'hud' && id === 'chat') {
        node.classList.add('chat');
        for (const line of label.split('\n')) {
          const row = element('p', '');
          row.textContent = line;
          node.append(row);
        }
        return;
      }
      if (screen === 'hud' && id === 'boss') {
        node.classList.add('boss');
        const name = element('p', '');
        name.textContent = label;
        node.append(name, element('i', ''));
        return;
      }
      node.style.backgroundColor = css(fill);
      const span = element('span', '');
      span.textContent = label;
      const padding = type === 'button' ? 6 : 0;
      const size = Math.min(scale, Math.max(0, w - padding) / Math.max(1, measure(label)), h / 9);
      span.style.fontSize = unit(size * 8);
      span.style.setProperty('--shade', unit(size));
      node.append(span);
    }

    #tick(now) {
      requestAnimationFrame((next) => this.#tick(next));
      if (document.hidden || !this.#background) return;
      const { width, height, frameSize, fps } = FrostUI.media;
      const index = Math.floor(((now - this.#started) * fps) / 1000) % (this.#background.length / frameSize);
      if (index === this.#drawn) return;
      this.#drawn = index;
      drawFrame(this.#movie, this.#background, index, width, height);
      this.backdrop.getContext('2d').drawImage(this.#movie, 0, 0, 1440, 810);
    }

    /** Draw a small, still picture of any screen. */
    miniature(canvas, screen, project = this.#project) {
      const ctx = canvas.getContext('2d');
      ctx.setTransform(canvas.width / WIDTH, 0, 0, canvas.height / HEIGHT, 0, 0);
      const { background, color } = project.settings;
      const outdoors = screen === 'title' || screen === 'submenu';
      const style = project.style(screen);
      const stock = project.owner(screen) === 'game';
      const skin = this.#skin;
      ctx.fillStyle = opaque(color);
      ctx.fillRect(0, 0, WIDTH, HEIGHT);
      const panorama = this.#surroundings(project, screen);
      if (panorama) ctx.drawImage(this.#still(panorama), 0, 0, WIDTH, HEIGHT);
      else if (outdoors && background === 'media') {
        const { width, height } = FrostUI.media;
        drawFrame(this.#scratch, project.media.video, 0, width, height);
        ctx.drawImage(this.#scratch, 0, 0, WIDTH, HEIGHT);
      } else if (this.#scenic(outdoors, background) && range.width) ctx.drawImage(range, 0, 0, WIDTH, HEIGHT);
      if (!outdoors && screen !== 'hud') {
        ctx.fillStyle = screen === 'pause' ? '#00000090' : '#00000066';
        ctx.fillRect(0, 0, WIDTH, HEIGHT);
      }
      this.#furnish(ctx, screen, skin);
      ctx.imageSmoothingEnabled = true;
      ctx.imageSmoothingQuality = 'high';
      for (const widget of project.widgets(screen)) {
        const { x, y, w, h, type, id, fill, image } = widget;
        if (!widget.visible) continue;
        if (image) {
          const { imageSide } = FrostUI.media;
          drawFrame(this.#scratch, project.media[image], 0, imageSide, imageSide);
          ctx.drawImage(this.#scratch, x, y, w, h);
          continue;
        }
        const label = type === 'gauge' && id === 'chat' ? chat.en_us.join('\n') : widget.caption();
        [this.#scratch.width, this.#scratch.height] = [(w + 2 * ROOM) * 3, (h + 2 * ROOM) * 3];
        if (skin?.paint(this.#scratch, widget, label, { style, stock })) {
          ctx.save();
          if (type === 'splash') {
            ctx.translate(x + w / 2, y + h / 2);
            ctx.rotate((tilt(stock) * Math.PI) / 180);
            ctx.translate(-x - w / 2, -y - h / 2);
          }
          ctx.drawImage(this.#scratch, x - ROOM, y - ROOM, w + 2 * ROOM, h + 2 * ROOM);
          ctx.restore();
        } else {
          ctx.fillStyle = css(fill);
          ctx.fillRect(x, y, w, h);
        }
      }
    }

    // The view at rest, one column at a time. Straight walls need no more.
    #still({ faces: [front, right, , left], side }) {
      if (!this.#stills.has(front)) {
        const canvas = element('canvas', '', [WIDTH, HEIGHT]);
        const ctx = canvas.getContext('2d');
        const reach = Math.tan((42.5 * Math.PI) / 180);
        for (let column = 0; column < WIDTH; column++) {
          const x = (((column + 0.5) * 2 - WIDTH) / HEIGHT) * reach;
          const far = Math.max(1, Math.abs(x));
          const u = far === 1 ? x : -Math.sign(x) / far;
          // Look slightly down, as the menu does, without leaving the wall.
          const [top, bottom] = [(0.12 - reach) / far, (0.08 + reach) / far];
          const picture = far === 1 ? front : x > 0 ? right : left;
          const at = Math.min(side - 1, ((u + 1) / 2) * side);
          ctx.drawImage(picture, at, ((top + 1) / 2) * side, 1, ((bottom - top) / 2) * side, column, 0, 1, HEIGHT);
        }
        this.#stills.set(front, canvas);
      }
      return this.#stills.get(front);
    }
  }

  const range = new Image();
  range.src = 'range.png';

  Object.assign(FrostUI, { Stage, arrange });
  FrostUI.landscape = range;
})();
