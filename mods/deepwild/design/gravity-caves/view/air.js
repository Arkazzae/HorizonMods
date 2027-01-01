// The way things fall, the pictures, the dust in the air, silver threads and loose things.

/** 1 is down, 0 is still and -1 is up. The caves are light: things fall at a third of their usual speed. */
const GRAVITY = { down: 1, still: 0, up: -1 };
/** The tide: how long each part of it lasts, in seconds. */
const TIDE = [['down', 9], ['still', 4], ['up', 9], ['still', 4]];
const tideAt = (time) => { let t = time % TIDE.reduce((a, [, s]) => a + s, 0); for (const [way, s] of TIDE) { if (t < s) return way; t -= s; } return 'down'; };
const wayOf = (g) => (g > 0.34 ? 'down' : g < -0.34 ? 'up' : 'still');
const SINK = [0.86, 0.55, 0.4], STILL = [0.86, 0.84, 0.77], LIFT = [0.6, 0.76, 0.93];
/** The colour of the dust. Everything else follows it, but paler. */
const toneOf = (g) => (g > 0 ? mix(STILL, SINK, Math.min(1, g)) : mix(STILL, LIFT, Math.min(1, -g)));

/** All pictures side by side, and a few drawn here. */
async function paint(stage) {
  const sheet = Object.assign(document.createElement('canvas'), { width: SHEET[0] * 32, height: SHEET[1] * 32 });
  const pen = sheet.getContext('2d');
  const spot = (name) => [(TILE[name] % SHEET[0]) * 32, Math.floor(TILE[name] / SHEET[0]) * 32];
  pen.imageSmoothingEnabled = false;
  const pictures = {};
  await Promise.all(Object.entries(DATA.tiles).map(async ([name, url]) => {
    const img = (pictures[name] = new Image());
    img.src = url;
    await img.decode();
  }));
  for (const name of Object.keys(DATA.tiles)) { const img = pictures[name]; pen.drawImage(img, 0, 0, img.width, img.width, ...spot(name), 32, 32); }
  for (const [name, layers] of Object.entries(DATA.blends)) for (const [layer, colour] of layers) {
    const one = Object.assign(document.createElement('canvas'), { width: 32, height: 32 });
    const brush = one.getContext('2d');
    brush.imageSmoothingEnabled = false;
    const img = pictures[layer];
    brush.drawImage(img, 0, 0, img.width, img.width, 0, 0, 32, 32);
    if (colour) {
      brush.globalCompositeOperation = 'multiply';
      brush.fillStyle = colour;
      brush.fillRect(0, 0, 32, 32);
      brush.globalCompositeOperation = 'destination-in';
      brush.drawImage(img, 0, 0, img.width, img.width, 0, 0, 32, 32);
    }
    pen.drawImage(one, ...spot(name));
  }
  pen.fillStyle = '#fff';
  pen.fillRect(...spot('blank'), 32, 32);
  for (let u = 0; u < 32; u++) for (let v = 0; v < 32; v++) {
    const far = Math.hypot((u >> 1) - 7.5, (v >> 1) - 7.5) / 8 + (rnd(u >> 2, v >> 2, 94) - 0.5) * 0.3;
    pen.fillStyle = `rgba(255,255,255,${Math.max(0, 1 - far) ** 0.8})`;
    pen.fillRect(spot('puff')[0] + u, spot('puff')[1] + v, 1, 1);
    pen.fillStyle = `rgba(255,255,255,${Math.sin(((u + 0.5) / 32) * Math.PI) ** 1.5})`;
    pen.fillRect(spot('beam')[0] + u, spot('beam')[1] + v, 1, 1);
  }
  return stage.texture(sheet.toDataURL());
}

/** Quads that are new in every frame. */
function particles(stage, atlas) {
  const board = (count, kind) => {
    const buffer = new Float32Array(count * 4 * STRIDE);
    const mesh = stage.mesh(new Float32Array(count * 4 * STRIDE), true);
    let n = 0;
    return {
      quad(corners, uv, tint, light = [0, 0, 0], normal = [0, 1, 0]) {
        if (n >= count) return;
        corners.forEach((p, k) => buffer.set([...p, ...normal, ...uv[k], ...tint, 0, ...light], (n * 4 + k) * STRIDE));
        n++;
      },
      draw(options) {
        buffer.fill(0, n * 4 * STRIDE);
        stage.update(mesh, buffer);
        stage.draw(mesh, kind, atlas, options);
        n = 0;
      },
    };
  };
  const [air, glow, rocks] = [board(3600, 3), board(900, 3), board(2600, 1)];
  let [right, up] = [[1, 0, 0], [0, 1, 0]];
  return {
    air, glow, rocks,
    /** Turns the specks to the viewer. */
    face(eye, at, roll) {
      const z = unit(add(eye, at, -1));
      const x = unit(cross([0, 1, 0], z));
      const y = cross(z, x);
      const [c, s] = [Math.cos(roll * RAD), Math.sin(roll * RAD)];
      right = x.map((v, i) => v * c + y[i] * s);
      up = y.map((v, i) => v * c - x[i] * s);
    },
    speck: (p, size, tint, tile = 'blank', onto = air) => onto.quad([[-1, 1], [1, 1], [1, -1], [-1, -1]].map(([a, b]) => p.map((v, i) => v + (right[i] * a + up[i] * b) * size)), uvOf(tile), tint),
    /** A small cube of rock: middle and half its size in pixels, a turn, a picture and the light on it. */
    cube(p, r, turn, tile, light) {
      const m = M.bone(p, turn, [1, 1, 1]);
      SIX.forEach((n, side) => {
        const normal = [0, 1, 2].map((i) => m[i] * n[0] + m[4 + i] * n[1] + m[8 + i] * n[2]);
        const k = 0.72 + 0.28 * normal[1];
        const [tint, shine] = lightOf(light, k);
        rocks.quad(sideOf([-r, -r, -r], [r, r, r], side).map((c) => go(m, c)), uvOf(tile, 2 + (side % 3) * 4, 3, r * 2, r * 2), tint, shine, normal);
      });
    },
  };
}

/** Dust in a box around the viewer. `fallen` is how far all of it has come so far, in blocks. */
function dust({ speck }, world, middle, [w, h, l], count, fallen, time, g) {
  const tone = toneOf(g);
  const wrap = (v, from, size) => from + ((((v - from) % size) + size) % size);
  for (let i = 0; i < count; i++) {
    const quick = 0.6 + rnd(i, 7) * 0.8;
    const x = wrap(rnd(i, 1) * w + Math.sin(time * 0.13 + i) * 0.5, middle[0] - w / 2, w);
    const y = wrap(rnd(i, 2) * h - fallen * quick + Math.sin(time * 0.5 + i * 1.7) * 0.12, middle[1] - h / 2, h);
    const z = wrap(rnd(i, 3) * l + Math.cos(time * 0.11 + i) * 0.5, middle[2] - l / 2, l);
    if (!world.open(Math.floor(x), Math.floor(y), Math.floor(z)) || !world.inside(Math.floor(x), Math.floor(y), Math.floor(z))) continue;
    // Towards the edge of the box it fades, so nothing pops up.
    const edge = Math.min(1, 4 * (0.5 - Math.abs(x - middle[0]) / w), 4 * (0.5 - Math.abs(y - middle[1]) / h), 4 * (0.5 - Math.abs(z - middle[2]) / l));
    const big = rnd(i, 4) > 0.9;
    speck([x * 16, y * 16, z * 16], big ? 0.62 : 0.34, [...tone, edge * (0.34 + 0.4 * rnd(i, 5)) * (0.8 + 0.2 * Math.sin(time * 1.3 + i))]);
  }
}

/** Silver threads. They stand on the rock like hair and bend with what pulls at them. */
function threads({ air }, world, eye, g, time, far = 30) {
  for (const [n, [x, y, z, side]] of world.tufts.entries()) {
    const away = Math.hypot(x - eye[0], y - eye[1], z - eye[2]);
    if (away > far) continue;
    const up = side ? -1 : 1;
    const [, core, warm] = world.shine([[x, y, z]]);
    const level = Math.min(0.95, 0.42 + core * 0.3 + warm * 0.4) * Math.min(1, (far - away) / 6);
    for (let k = 0; k < 6; k++) {
      const a = k * 1.05 + n;
      const lean = 0.35 + rnd(n, k, 5) * 0.5;
      let p = [(x + 0.5) * 16 + Math.cos(a) * 1.6 + (rnd(n, 1) - 0.5) * 6, (y + (side ? 1 : 0)) * 16, (z + 0.5) * 16 + Math.sin(a) * 1.6 + (rnd(n, 2) - 0.5) * 6];
      for (let j = 0; j < 3; j++) {
        const sway = Math.sin(time * 0.9 + n + k + j * 0.6) * 0.1;
        const way = unit([Math.cos(a) * lean + sway, up * 1.05 - g * j * (up * g > 0 ? 0.5 : 0.95), Math.sin(a) * lean + sway]);
        const q = add(p, way, 3);
        const wide = [0.3 * Math.sin(a + 1.5), 0, 0.3 * Math.cos(a + 1.5)];
        air.quad([add(q, wide, -1), add(q, wide), add(p, wide), add(p, wide, -1)], uvOf('blank'), [...[0.78, 0.77, 0.74].map((v) => v * (0.62 + j * 0.19)), level]);
        p = q;
      }
    }
  }
}

/** Something that gravity takes along: a pebble, a thing or a mob. Its column of air stays the same. */
class Loose {
  constructor(world, [x, y, z], high, more = {}) {
    Object.assign(this, { x, z, high, y: world.floor(x, y, z), v: 0, lo: world.floor(x, y, z), hi: world.roof(x, y, z), flip: 0, turn: 0, seed: rnd(x * 97, y, z * 89), rest: true }, more);
  }
  /** `g` is the pull now. `strong` is how quickly things fall, in blocks per second and second. */
  step(dt, g, strong = 3.4) {
    const still = Math.abs(g) < 0.2;
    // The turn of the tide gives everything a small push.
    if (still && !this.floating) this.v += (this.rest === false ? 0 : this.y < (this.lo + this.hi) / 2 ? 1 : -1) * (0.5 + this.seed * 0.9);
    this.floating = still;
    this.v -= g * strong * dt;
    this.v *= Math.exp(-dt * (still ? 0.42 : 0.3));
    this.y += this.v * dt;
    const top = this.hi - this.high;
    this.rest = false;
    if (this.y <= this.lo) { this.y = this.lo; this.v = Math.abs(this.v) > 0.8 ? -this.v * 0.28 : 0; this.rest = g > 0.2; }
    if (this.y >= top) { this.y = top; this.v = Math.abs(this.v) > 0.8 ? -this.v * 0.28 : 0; this.rest = g < -0.2; }
    // Whoever falls up lands on their feet, on the roof.
    const aim = g < -0.25 ? 1 : g > 0.25 ? 0 : this.flip;
    this.flip += (aim - this.flip) * (1 - Math.exp(-dt * 2.6));
    if (!this.rest) this.turn += dt * (0.4 + this.seed);
  }
  /** Where a mob of this height stands, turned over if it has to be. */
  place(yaw, tilt = 0, size = 1) {
    const middle = M.bone([this.x * 16, (this.y + this.high / 2) * 16, this.z * 16], [0, yaw, this.flip * 180 + tilt], [size, size, size]);
    return M.mul(middle, M.bone([0, (-this.high * 8) / size, 0], [0, 0, 0], [1, 1, 1]));
  }
}
