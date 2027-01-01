// Draws textured boxes into plain pixels. The build uses it for the icons, the pages for the models you can turn.
//
// A scene is a list of flat faces. Seen without perspective, a face stays a parallelogram, so one affine map
// takes every pixel back to its place in the texture.
//
//   face: { bone, t: texture, p: 3 corners (top left, top right, bottom left), uv: the same corners, c: tint, glow }
globalThis.HorizonDraw = (() => {
  'use strict';
  const identity = [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0];

  // Nine numbers of a turn (by rows), then where it puts the origin.
  function times(a, b) {
    const out = new Array(12);
    for (let r = 0; r < 3; r++) {
      for (let c = 0; c < 3; c++) out[r * 3 + c] = a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c];
      out[9 + r] = a[r * 3] * b[9] + a[r * 3 + 1] * b[10] + a[r * 3 + 2] * b[11] + a[9 + r];
    }
    return out;
  }
  /** Around x, then y, then z, as the game turns the parts of a mob. */
  function turn([x, y, z], at = [0, 0, 0], size = [1, 1, 1]) {
    const [sx, sy, sz] = [x, y, z].map(Math.sin);
    const [cx, cy, cz] = [x, y, z].map(Math.cos);
    return [
      cz * cy * size[0], (cz * sy * sx - sz * cx) * size[1], (cz * sy * cx + sz * sx) * size[2],
      sz * cy * size[0], (sz * sy * sx + cz * cx) * size[1], (sz * sy * cx - cz * sx) * size[2],
      -sy * size[0], cy * sx * size[1], cy * cx * size[2],
      ...at,
    ];
  }
  const apply = (m, x, y, z) => [
    m[0] * x + m[1] * y + m[2] * z + m[9],
    m[3] * x + m[4] * y + m[5] * z + m[10],
    m[6] * x + m[7] * y + m[8] * z + m[11],
  ];

  /** A picture to draw on. `depth` grows towards the viewer. */
  const sheet = (width, height) => ({ width, height, data: new Uint8ClampedArray(width * height * 4), depth: new Float32Array(width * height).fill(-1e9) });
  function wipe(target) {
    target.data.fill(0);
    target.depth.fill(-1e9);
  }

  /**
   * `view` takes the scene to the screen: x to the right and y up in pixels from the middle, z towards the viewer.
   * `bones` holds the matrix of each bone, or null for a part that does not show.
   */
  function draw(target, scene, view, bones) {
    const { width, height, data, depth } = target;
    const late = [];
    for (const face of scene.faces) {
      const bone = bones ? bones[face.bone] : identity;
      if (!bone) continue;
      const q = face.p;
      const world = [0, 3, 6].map((i) => apply(bone, q[i], q[i + 1], q[i + 2]));
      // The light of the game: full from above, less on the sides, half from below.
      const a = [0, 1, 2].map((i) => world[2][i] - world[0][i]);
      const b = [0, 1, 2].map((i) => world[1][i] - world[0][i]);
      const n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
      const size = n[0] * n[0] + n[1] * n[1] + n[2] * n[2] || 1;
      let light = (n[0] * n[0] * 0.64 + n[2] * n[2] * 0.82 + n[1] * n[1] * (n[1] > 0 ? 1 : 0.52)) / size;
      if (face.flat) light = 1;
      if (face.glow) light = Math.max(light, face.glow);
      const s = world.map((p) => apply(view, ...p));
      const job = { face, s, light, z: s[1][2] + s[2][2] };
      if (scene.textures[face.t].clear) late.push(job);
      else fill(job);
    }
    late.sort((a, b) => a.z - b.z).forEach(fill);

    function fill({ face, s: [o, u, v], light }) {
      const x0 = width / 2 + o[0];
      const y0 = height / 2 - o[1];
      const [ux, uy, vx, vy] = [u[0] - o[0], o[1] - u[1], v[0] - o[0], o[1] - v[1]];
      const area = ux * vy - uy * vx;
      if (Math.abs(area) < 0.01) return;
      const [uz, vz] = [u[2] - o[2], v[2] - o[2]];
      const xs = [x0, x0 + ux, x0 + vx, x0 + ux + vx];
      const ys = [y0, y0 + uy, y0 + vy, y0 + uy + vy];
      const left = Math.max(0, Math.ceil(Math.min(...xs) - 0.5));
      const right = Math.min(width - 1, Math.floor(Math.max(...xs) - 0.5));
      const top = Math.max(0, Math.ceil(Math.min(...ys) - 0.5));
      const bottom = Math.min(height - 1, Math.floor(Math.max(...ys) - 0.5));
      const t = scene.textures[face.t];
      const w = face.uv;
      const [du, dv, eu, ev] = [w[2] - w[0], w[3] - w[1], w[4] - w[0], w[5] - w[1]];
      const [r, g, bl] = (face.c ?? [1, 1, 1]).map((c) => c * light);
      for (let y = top; y <= bottom; y++) {
        const py = y + 0.5 - y0;
        for (let x = left; x <= right; x++) {
          const px = x + 0.5 - x0;
          const i = (px * vy - py * vx) / area;
          const j = (py * ux - px * uy) / area;
          if (i < 0 || j < 0 || i >= 1 || j >= 1) continue;
          const at = y * width + x;
          const z = o[2] + i * uz + j * vz;
          if (z <= depth[at]) continue;
          // A hair inside, so that rounding never lands on a neighbour.
          const tx = Math.min(t.width - 1, Math.max(0, Math.floor(w[0] + i * du + j * eu + (du + eu > 0 ? 1e-4 : -1e-4))));
          const ty = Math.min(t.height - 1, Math.max(0, Math.floor(w[1] + i * dv + j * ev + (dv + ev > 0 ? 1e-4 : -1e-4))));
          const from = (ty * t.width + tx) * 4;
          const alpha = t.data[from + 3];
          if (alpha < 26) continue;
          const to = at * 4;
          if (alpha > 250) {
            data[to] = t.data[from] * r;
            data[to + 1] = t.data[from + 1] * g;
            data[to + 2] = t.data[from + 2] * bl;
            data[to + 3] = 255;
          } else {
            const k = alpha / 255;
            const under = (data[to + 3] / 255) * (1 - k);
            const sum = k + under;
            data[to] = (t.data[from] * r * k + data[to] * under) / sum;
            data[to + 1] = (t.data[from + 1] * g * k + data[to + 1] * under) / sum;
            data[to + 2] = (t.data[from + 2] * bl * k + data[to + 2] * under) / sum;
            data[to + 3] = sum * 255;
          }
          depth[at] = z;
        }
      }
    }
  }

  /** Smaller by a whole number, with smooth edges. */
  function shrink({ width, height, data }, by) {
    const [w, h] = [width / by, height / by];
    const out = new Uint8ClampedArray(w * h * 4);
    for (let y = 0; y < h; y++)
      for (let x = 0; x < w; x++) {
        const sum = [0, 0, 0, 0];
        for (let j = 0; j < by; j++)
          for (let i = 0; i < by; i++) {
            const at = ((y * by + j) * width + x * by + i) * 4;
            const a = data[at + 3];
            for (let c = 0; c < 3; c++) sum[c] += data[at + c] * a;
            sum[3] += a;
          }
        out.set([...sum.slice(0, 3).map((c) => c / (sum[3] || 1)), sum[3] / (by * by)], (y * w + x) * 4);
      }
    return { width: w, height: h, data: out };
  }

  /* ------------------------------------------------------------- motion */

  /** Value of one channel of a clip at a time. */
  function sample(keys, time) {
    let i = keys.findIndex((k) => k[0] > time);
    if (i === 0) return keys[0].slice(1);
    if (i < 0) return keys.at(-1).slice(1);
    const [a, b] = [keys[i - 1], keys[i]];
    const k = (time - a[0]) / (b[0] - a[0]);
    return [1, 2, 3].map((n) => a[n] + (b[n] - a[n]) * k);
  }
  /** Matrices of all bones of a model, with a clip at this time if there is one. */
  function pose(model, clip, time) {
    const shifts = new Map();
    if (clip) {
      const at = clip.loop ? time % clip.length : Math.min(time, clip.length);
      for (const [bone, kind, keys] of clip.tracks) {
        if (!shifts.has(bone)) shifts.set(bone, {});
        shifts.get(bone)[kind] = sample(keys, at);
      }
    }
    const out = [];
    model.bones.forEach((b, i) => {
      const { r = [0, 0, 0], p = [0, 0, 0], s = [0, 0, 0] } = shifts.get(i) ?? {};
      const size = s.map((v, k) => (b.size?.[k] ?? b.size ?? 1) + v);
      const own = turn(b.turn.map((v, k) => v + r[k]), b.at.map((v, k) => v + p[k]), size);
      const parent = b.parent < 0 ? identity : out[b.parent];
      out.push(parent && size.every((v) => Math.abs(v) > 0.001) && !b.hidden ? times(parent, own) : null);
    });
    return out;
  }

  /** The box around a scene: `[low, high]`. */
  function bounds(scene, bones) {
    const low = [1e9, 1e9, 1e9];
    const high = [-1e9, -1e9, -1e9];
    for (const { bone, p } of scene.faces) {
      const m = bones ? bones[bone] : identity;
      if (!m) continue;
      const c = [0, 3, 6].map((i) => apply(m, p[i], p[i + 1], p[i + 2]));
      c.push([0, 1, 2].map((i) => c[1][i] + c[2][i] - c[0][i]));
      for (const q of c) q.forEach((v, i) => ((low[i] = Math.min(low[i], v)), (high[i] = Math.max(high[i], v))));
    }
    return [low, high];
  }

  /** A creature in one of its looks. Its faces name the skin or the glow, and the look says which texture that is. */
  const wear = (model, look) => ({ ...model, faces: model.faces.map((f) => (typeof f.t === 'string' ? { ...f, t: look[f.t] } : f)).filter((f) => f.t !== null && f.t !== undefined) });

  return { identity, times, turn, apply, sheet, wipe, draw, shrink, pose, bounds, wear };
})();
