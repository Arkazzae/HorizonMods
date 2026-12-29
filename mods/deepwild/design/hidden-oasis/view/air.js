// What both pages share: the light of the day, the pictures, specks in the air, shafts of light and falling sand.
const TIMES = { day: 'Dzień', night: 'Noc', storm: 'Burza' };
const LIGHT = {
  day: { sky: [1.2, 1.05, 0.8], lamp: [0, 0, 0], core: [1.5, 1.24, 0.84], fog: [0.36, 0.29, 0.2], air: [0.56, 0.74, 0.92] },
  night: { sky: [0.2, 0.3, 0.54], lamp: [1.02, 0.98, 1.16], core: [0.5, 0.72, 1.15], fog: [0.035, 0.05, 0.095], air: [0.045, 0.06, 0.12] },
  storm: { sky: [0.24, 0.26, 0.34], lamp: [0.3, 0.3, 0.36], core: [0.5, 0.55, 0.66], fog: [0.075, 0.08, 0.105], air: [0.27, 0.29, 0.34] },
};
/** The light outside, on its way from one time of the day to the next. `still` changes it at once. */
function sunlight(mode, still) {
  const now = { mode: LIGHT[mode] ? mode : 'day', dark: 0, flash: 0 };
  for (const [k, v] of Object.entries(LIGHT[now.mode])) now[k] = [...v];
  now.dark = now.mode === 'night' ? 1 : 0;
  function daytime(time, dt) {
    const f = still ? 1 : 1 - Math.exp(-dt * 2.2);
    for (const [k, v] of Object.entries(LIGHT[now.mode])) now[k] = mix(now[k], v, f);
    now.dark += ((now.mode === 'night' ? 1 : 0) - now.dark) * f;
    const t = time % 3.1;
    now.flash = now.mode === 'storm' ? Math.exp(-t / 0.07) + (t > 0.2 ? 0.8 * Math.exp(-(t - 0.2) / 0.22) : 0) : 0;
    const bright = (v, by) => v.map((c, i) => c + now.flash * by[i]);
    return { sky: bright(now.sky, [0.6, 0.72, 0.95]), lamp: now.lamp, core: bright(now.core, [1.6, 1.8, 2.2]) };
  }
  return { now, daytime };
}

/** All pictures side by side, and a few drawn here. */
async function paint(stage) {
  const sheet = Object.assign(document.createElement('canvas'), { width: NAMES.length * 32, height: 32 });
  const pen = sheet.getContext('2d');
  pen.imageSmoothingEnabled = false;
  await Promise.all(Object.entries(DATA.tiles).map(async ([name, url]) => {
    const img = new Image();
    img.src = url;
    await img.decode();
    pen.drawImage(img, 0, 0, img.width, img.width, TILE[name] * 32, 0, 32, 32);
  }));
  pen.fillStyle = '#fff';
  pen.fillRect(TILE.blank * 32, 0, 32, 32);
  for (let u = 0; u < 32; u++) for (let v = 0; v < 32; v++) {
    const far = Math.hypot((u >> 1) - 7.5, (v >> 1) - 7.5) / 8 + (rnd(u >> 2, v >> 2, 94) - 0.5) * 0.3;
    pen.fillStyle = `rgba(255,255,255,${Math.max(0, 1 - far) ** 0.8})`;
    pen.fillRect(TILE.puff * 32 + u, v, 1, 1);
    pen.fillStyle = `rgba(255,255,255,${Math.sin(((u + 0.5) / 32) * Math.PI) ** 1.5})`;
    pen.fillRect(TILE.beam * 32 + u, v, 1, 1);
  }
  return stage.texture(sheet.toDataURL());
}

/** Quads that are new in every frame. `face` turns the specks to the camera. */
function particles(stage, atlas) {
  const board = (count, kind) => {
    const buffer = new Float32Array(count * 4 * STRIDE);
    const mesh = stage.mesh(new Float32Array(count * 4 * STRIDE), true);
    let n = 0;
    return {
      quad(corners, uv, tint) {
        if (n >= count) return;
        corners.forEach((p, k) => buffer.set([...p, 0, 1, 0, ...uv[k], ...tint, 0, 0, 0, 0], (n * 4 + k) * STRIDE));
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
  const air = board(2400, 3);
  const glow = board(700, 3);
  let right = [1, 0, 0];
  return {
    air,
    glow,
    face(eye, at) {
      const d = [eye[0] - at[0], eye[2] - at[2]];
      const len = Math.hypot(...d) || 1;
      right = [d[1] / len, 0, -d[0] / len];
    },
    speck: (p, size, tint, tile = 'blank', onto = air) => onto.quad([[-1, 1], [1, 1], [1, -1], [-1, -1]].map(([a, b]) => [p[0] + right[0] * a * size, p[1] + b * size, p[2] + right[2] * a * size]), uvOf(tile), tint),
  };
}

/** Light under the open ends of fulgurite. `ends` has x, top, z and floor of each, in blocks. */
function sunbeams(ends, { glow, speck }, light, power, time, motes = 260) {
  ends.forEach(([x, y, z, low], i) => {
    const [top, end] = [y * 16, low * 16];
    const r = 7;
    for (let k = 0; k < 4; k++) {
      const a = k * 45 * RAD + i;
      const [dx, dz] = [Math.cos(a) * r, Math.sin(a) * r];
      const wide = 2.2 + ((top - end) / 16) * 0.1;
      const tint = [...light.core.map((v) => v / 1.6), 0.105 * power * (0.92 + 0.08 * Math.sin(time * 0.7 + i))];
      glow.quad([[x * 16 - dx, top, z * 16 - dz], [x * 16 + dx, top, z * 16 + dz], [x * 16 + dx * wide, end, z * 16 + dz * wide], [x * 16 - dx * wide, end, z * 16 - dz * wide]], uvOf('beam'), tint);
    }
    speck([x * 16, top + 4, z * 16], 20, [...light.core.map((v) => v / 1.6), 0.3 * power], 'puff', glow);
  });
  for (let i = 0; i < motes && ends.length; i++) {
    const [x, y, z, low] = ends[i % ends.length];
    const f = (rnd(i, 4) - time * 0.014 * (0.5 + rnd(i, 5)) + 100) % 1;
    const a = rnd(i, 1) * 6.28 + time * 0.08 * (rnd(i, 2) - 0.5);
    const far = Math.sqrt(rnd(i, 3)) * 1.7;
    speck([(x + Math.cos(a) * far) * 16, (low + f * (y - low)) * 16, (z + Math.sin(a) * far) * 16], 0.3 + rnd(i, 6) * 0.3, [...light.core.map((v) => Math.min(1, v / 1.3)), Math.sin(f * Math.PI) * power * (0.4 + 0.3 * Math.sin(time * 1.5 + i))]);
  }
}

const DRY = ([r, g, b]) => [r, g * 1.01, b * 1.02];
/** Sand that falls: a rope of grains that gets thicker on its way, grains that left it, and dust over the heap. */
function sandfalls(world, falls, { air, speck }, litBy, time) {
  for (const { x, z, low, top } of falls) {
    const [cx, cz, roof, floor] = [x * 16, z * 16, top * 16, low * 16 + 5];
    // Every tile hangs from its own clock. The picture stays on the grid of its pixels, as an animated picture does.
    const strips = (speed, draw) => {
      for (let y = roof + 16 - (Math.floor(time * speed) % 16); y > floor; y -= 16) {
        const [up, down] = [Math.min(y, roof), Math.max(y - 16, floor)];
        if (up > down) draw(up, down, y - up, DRY(litBy(world.shine([[Math.floor(x), Math.floor((down + 1) / 16), Math.floor(z)]]))));
      }
    };
    strips(170, (up, down, v, c) => {
      const r = roof - up < 24 ? 1.5 : up - floor < 40 ? 2.5 : 2;
      for (const [i, [a, b, shade]] of [[0, -1, 0.86], [1, 0, 0.74], [0, 1, 1], [-1, 0, 0.92]].entries()) {
        const [px, pz] = [cx + a * r, cz + b * r];
        air.quad([[px - b * r, up, pz + a * r], [px + b * r, up, pz - a * r], [px + b * r, down, pz - a * r], [px - b * r, down, pz + a * r]], uvOf('sandfall', i * 4, v, 4, up - down), [...c.map((n) => n * shade), 1]);
      }
    });
    strips(210, (up, down, v, c) => {
      const r = roof - up < 24 ? 3 : up - floor < 40 ? 6.4 : 4.6;
      for (const [a, b] of [[r, r], [-r, r * 0.8]]) air.quad([[cx - a, up, cz - b], [cx + a, up, cz + b], [cx + a, down, cz + b], [cx - a, down, cz - b]], uvOf('sandspray', 0, v, 16, up - down), [...c.map((n) => n * 0.95), 1]);
    });
    const c = DRY(litBy(world.shine([[Math.floor(x), Math.ceil(low), Math.floor(z)]])));
    const sand = [0.89, 0.82, 0.64].map((n, i) => n * c[i]);
    for (let i = 0; i < 14; i++) {
      // Grains jump off the top of the heap and roll down.
      const f = (time * (1.1 + rnd(i, 61) * 0.5) + rnd(i, 62)) % 1;
      const a = rnd(i, 63) * 6.28 + Math.floor(time * (1.1 + rnd(i, 61) * 0.5) + rnd(i, 62)) * 2.4;
      const far = 2 + f * (5 + rnd(i, 64) * 5);
      speck([cx + Math.cos(a) * far, floor + 1.5 + f * (9 + rnd(i, 65) * 6) - f * f * (16 + rnd(i, 65) * 6), cz + Math.sin(a) * far], 0.5, [...sand.map((n) => n * (0.85 + rnd(i, 66) * 0.25)), 1]);
    }
    for (let i = 0; i < 9; i++) {
      const f = (time * 0.35 + i / 9) % 1;
      const a = i * 2.4 + Math.floor(time * 0.35 + i / 9);
      speck([cx + Math.cos(a) * (3 + f * 15), low * 16 + 3 + f * 7, cz + Math.sin(a) * (3 + f * 15)], 3 + f * 8, [...sand, 0.3 * Math.sin(Math.min(1, f * 3) * 1.57) * (1 - f)], 'puff');
    }
  }
}
