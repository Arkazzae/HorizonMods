import { model } from './assets.mjs';

// Bake the mesh surfaces into thin sections of a Minecraft item model.
// Rays are sampled from above so both wings retain their shape. Each side
// has its own UVs. Coalesce equal depth runs and omit their shared faces.
export function heldItem(o, id, geometry = model(o)) {
  const { faces, dims } = geometry;
  const axes = o.shape === 'ray' ? [0, 2, 1] : [0, 1, 2];
  const [width, height, depth] = axes.map((i) => dims[i]);
  const grid = Math.min(1, 30 / Math.max(...dims));
  const w = Math.ceil(grid * width),
    h = Math.ceil(grid * height);
  const columns = Array.from({ length: w * h }, () => ({ lo: Infinity, hi: -Infinity }));
  const samples = Array(64 * 64).fill(null);
  const offset = [w / 2, h / 2, 0];
  for (const f of faces) {
    const sign = f.normal?.[axes[2]] ?? (f.axis === axes[2] ? f.sign : 0);
    if (Math.abs(sign) < 0.05) continue;
    const [cx, cy, z] = axes.map((a, i) => offset[i] + f.xyz[a] * grid);
    const [sx, sy] = axes.slice(0, 2).map((a) => (f.a ? (Math.abs(f.a[a]) + Math.abs(f.b[a])) * grid : 1));
    const x0 = Math.max(0, Math.floor(cx - sx / 2 + 0.5)),
      x1 = Math.min(w, Math.max(x0 + 1, Math.floor(cx + sx / 2 + 0.5)));
    const y0 = Math.max(0, Math.floor(cy - sy / 2 + 0.5)),
      y1 = Math.min(h, Math.max(y0 + 1, Math.floor(cy + sy / 2 + 0.5)));
    for (let y = y0; y < y1; y++)
      for (let x = x0; x < x1; x++) {
        const c = columns[y * w + x],
          p = (h - 1 - y) * 64 + x;
        if (z >= c.hi) {
          c.hi = z;
          samples[p] = f.col;
        }
        if (z <= c.lo) {
          c.lo = z;
          samples[p + 32] = f.col;
        }
      }
  }
  for (const c of columns) {
    if (c.lo === Infinity) continue;
    if (c.hi - c.lo < 0.24) {
      c.lo -= 0.14;
      c.hi += 0.14;
    }
    c.lo = Math.floor(c.lo * 4) / 4;
    c.hi = Math.ceil(c.hi * 4) / 4;
  }
  const elements = [];
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const c = columns[y * w + x];
      if (c.lo === Infinity) continue;
      let n = 1;
      while (x + n < w && columns[y * w + x + n].lo === c.lo && columns[y * w + x + n].hi === c.hi) n++;
      const uv = (a, b) => ({ texture: '#skin', uv: [a, h - y - 1, b, h - y].map((v) => v / 4) });
      const row = uv(x, x + n),
        end = uv(x + n - 1, x + n),
        start = uv(x, x + 1);
      const sides = { south: row, north: uv(32 + x + n, 32 + x) };
      if (!y || columnsAt(y - 1)) sides.down = row;
      if (y + 1 === h || columnsAt(y + 1)) sides.up = row;
      if (!x || exposed(columns[y * w + x - 1])) sides.west = start;
      if (x + n === w || exposed(columns[y * w + x + n])) sides.east = end;
      function exposed(b) {
        return b.lo > c.lo || b.hi < c.hi;
      }
      function columnsAt(row) {
        for (let j = 0; j < n; j++) if (exposed(columns[row * w + x + j])) return true;
        return false;
      }
      elements.push({
        from: [8 + x - w / 2, 8 + y - h / 2, 8 + c.lo],
        to: [8 + x + n - w / 2, 9 + y - h / 2, 8 + c.hi],
        faces: sides,
      });
      x += n - 1;
    }
  const k = Number((8 / Math.max(w, h, depth * grid)).toFixed(3));
  const hand = { rotation: [0, 28, 12], translation: [0, 2, 0], scale: [k, k, k] };
  // In an item frame and on a trophy board it hangs flat, as large as any other item.
  const hung = { rotation: [0, 180, 0], scale: Array(3).fill(Number((k * 1.875).toFixed(3))) };
  const floor = { scale: [k * 0.65, k * 0.65, k * 0.65] };
  const factor = ['bait', 'line', 'hook', 'reel'].includes(id) ? 0.6 : 0.81;
  const first =
    id === 'bait'
      ? { rotation: [-9, 14, -9], translation: [0.9, 1.35, -1.35], scale: Array(3).fill(k * factor) }
      : { rotation: [0, -15, 14], translation: [-1.6, 3.8, 0], scale: Array(3).fill(k * factor) };
  const display = {
    firstperson_righthand: first,
    firstperson_lefthand: first,
    thirdperson_righthand: hand,
    thirdperson_lefthand: hand,
    fixed: hung,
    ground: floor,
  };
  if (!elements.length || !samples.some(Boolean)) throw Error(id);
  return {
    samples,
    json: { textures: { skin: 'angler:item/' + id + '_body', particle: '#skin' }, elements, display },
  };
}
