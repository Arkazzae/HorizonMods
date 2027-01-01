// The light of the day, the pictures, specks in the air and shafts of light.
const TIMES = { day: 'Dzień', night: 'Noc', storm: 'Burza' };
const LIGHT = {
  day: { sky: [1.0, 0.95, 0.83], lamp: [0.34, 0.3, 0.22], core: [1.5, 1.27, 0.9], fog: [0.2, 0.165, 0.12], air: [0.56, 0.74, 0.92] },
  night: { sky: [0.24, 0.32, 0.5], lamp: [1.12, 0.96, 0.7], core: [0.52, 0.7, 1.05], fog: [0.03, 0.04, 0.07], air: [0.045, 0.06, 0.12] },
  storm: { sky: [0.36, 0.38, 0.45], lamp: [0.8, 0.7, 0.52], core: [0.62, 0.68, 0.8], fog: [0.06, 0.065, 0.085], air: [0.27, 0.29, 0.34] },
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
    const t = time % 4.3;
    now.flash = now.mode === 'storm' ? Math.exp(-t / 0.07) + (t > 0.2 ? 0.8 * Math.exp(-(t - 0.2) / 0.22) : 0) : 0;
    const bright = (v, by) => v.map((c, i) => c + now.flash * by[i]);
    return { sky: bright(now.sky, [0.6, 0.72, 0.95]), lamp: now.lamp, core: bright(now.core, [1.6, 1.8, 2.2]) };
  }
  return { now, daytime };
}

/** All pictures side by side, and a few drawn here. */
async function paint(stage) {
  const sheet = Object.assign(document.createElement('canvas'), { width: SHEET[0] * 32, height: SHEET[1] * 32 });
  const pen = sheet.getContext('2d');
  const spot = (name) => [(TILE[name] % SHEET[0]) * 32, Math.floor(TILE[name] / SHEET[0]) * 32];
  pen.imageSmoothingEnabled = false;
  await Promise.all(Object.entries(DATA.tiles).map(async ([name, url]) => {
    const img = new Image();
    img.src = url;
    await img.decode();
    pen.drawImage(img, 0, 0, img.width, img.width, ...spot(name), 32, 32);
  }));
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
    /** Which way is right on the screen. */
    side: () => right,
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
/** Light on its way over mirrors: a soft shaft from place to place, with dust in it. */
function ray(places, { glow, speck }, light, power, time, wide = 1) {
  const tone = light.core.map((v) => Math.min(1, v / 1.45));
  places.slice(1).forEach((b, i) => {
    const a = places[i];
    const way = b.map((v, k) => v - a[k]);
    const long = Math.hypot(...way);
    if (long < 0.01) return;
    for (const axis of [0, 1, 2]) {
      if (Math.abs(way[axis]) > 0.01) continue;
      for (const [r, strong] of [[4.6 * wide, 0.13], [1.9 * wide, 0.2]]) {
        const at = (p, by) => p.map((v, k) => v * 16 + (k === axis ? by : 0));
        glow.quad([at(a, -r), at(a, r), at(b, r), at(b, -r)], uvOf('beam'), [...tone, Math.min(0.75, strong * power)]);
      }
    }
    for (let k = 0; k < Math.min(60, long * 5); k++) {
      const f = (rnd(k, i, 91) + time * 0.012 * (0.4 + rnd(k, i, 92))) % 1;
      const p = a.map((v, j) => (v + way[j] * f) * 16 + (rnd(k, i, 93 + j) - 0.5) * 5 * wide);
      speck(p, 0.24 + rnd(k, 96, i) * 0.2, [...tone, Math.min(0.9, 0.6 * power) * (0.6 + 0.4 * Math.sin(time * 1.4 + k))]);
    }
  });
}
