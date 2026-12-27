// The game bakes a layer0 item with a one-pixel rim. The UVs of the
// segmented rod and the swimming entities use the same 16-pixel grid.
const pixels = Object.fromEntries(
  Object.entries(textures).map(([id, [colors, indices]]) => [
    id,
    [...indices].map(
      (ch) => colors['0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ-_'.indexOf(ch)],
    ),
  ]),
);
const add3 = (a, b) => a.map((v, i) => v + b[i]);
const sub3 = (a, b) => a.map((v, i) => v - b[i]);
const mul3 = (a, n) => a.map((v) => v * n);
const cross3 = ([x, y, z], [a, b, c]) => [y * c - z * b, z * a - x * c, x * b - y * a];
const unit3 = (v) => mul3(v, 1 / Math.hypot(...v));
const identity = (v) => v;
function tinted(col, tint) {
  return (
    '#' +
    [1, 3, 5]
      .map((i) =>
        Math.min(255, Math.round((parseInt(col.slice(i, i + 2), 16) * parseInt(tint.slice(i, i + 2), 16)) / 255))
          .toString(16)
          .padStart(2, '0'),
      )
      .join('')
  );
}
function nativeModel(o) {
  const faces = [],
    min = [Infinity, Infinity, Infinity],
    max = min.map((x) => -x);
  function patch(xyz, a, b, col, uv) {
    const normal = unit3(cross3(a, b));
    for (let i = 0; i < 3; i++) {
      const r = (Math.abs(a[i]) + Math.abs(b[i])) * 0.5;
      min[i] = Math.min(min[i], xyz[i] - r);
      max[i] = Math.max(max[i], xyz[i] + r);
    }
    faces.push({ xyz, a, b, normal, col, uv });
  }
  function textured(start, end, top, [tex, u, v, U, V, turn], paint = identity) {
    const flip = turn === 90 || turn === 270;
    const w = Math.max(1, Math.round(Math.abs(flip ? V - v : U - u))),
      h = Math.max(1, Math.round(Math.abs(flip ? U - u : V - v)));
    const a = mul3(sub3(end, start), 1 / w),
      b = mul3(sub3(top, start), 1 / h);
    for (let y = 0; y < h; y++)
      for (let x = 0; x < w; x++) {
        let du = (x + 0.5) / w,
          dv = (y + 0.5) / h;
        for (let i = 0; i < turn; i += 90) [du, dv] = [dv, 1 - du];
        const row = clamp(Math.floor(v + (V - v) * dv), 0, 15),
          col = clamp(Math.floor(u + (U - u) * du), 0, 15);
        const color = (o.locations ? tiles : pixels)[tex][row * 16 + col];
        if (color) {
          const result = paint(color, tex);
          const uv = tiles[tex]?.[row * 16 + col] === result ? [tex, col, row] : null;
          patch(add3(start, add3(mul3(a, x + 0.5), mul3(b, y + 0.5))), a, b, result, uv);
        }
      }
  }
  function part(name, transform = identity, paint = identity) {
    for (const [lo, hi, sides] of parts[name])
      for (const [i, uv] of sides.entries()) {
        if (!uv) continue;
        const axis = i >> 1;
        const at = (u, v) => {
          const point = lo.slice();
          point[axis] = i % 2 ? lo[axis] : hi[axis];
          const h = axis === 0 ? 2 : 0,
            k = axis === 1 ? 2 : 1;
          point[h] = [0, 5].includes(i) ? (u ? lo[h] : hi[h]) : u ? hi[h] : lo[h];
          point[k] = i === 2 ? (v ? hi[k] : lo[k]) : v ? lo[k] : hi[k];
          return transform(point);
        };
        textured(at(0, 0), at(1, 0), at(0, 1), uv, paint);
      }
  }
  // Thin cuboid along the line between two guides.
  function thread(from, to) {
    const dir = sub3(to, from),
      u = mul3(unit3(cross3(dir, [0, 0, 1])), 0.15),
      v = mul3(unit3(cross3(dir, u)), 0.15);
    const center = mul3(add3(from, to), 0.5);
    for (const sign of [-1, 1]) {
      patch(add3(center, mul3(u, sign)), dir, mul3(v, 2), '#161618');
      patch(add3(center, mul3(v, sign)), dir, mul3(u, 2), '#161618');
    }
  }
  const tiles = materialTiles(o);
  function dye(color, key) {
    return tiles[key][pixels[key].indexOf(color)];
  }
  function trim(pose, x, y, z, w, h, d, col) {
    const spans = [
      [w, 0, 0],
      [0, h, 0],
      [0, 0, d],
    ];
    for (let axis = 0; axis < 3; axis++)
      for (const sign of [-1, 1]) {
        const center = pose(add3([x, y, z], mul3(spans[axis], sign * 0.5)));
        const step = (i) => sub3(pose(spans[i % 3]), pose([0, 0, 0]));
        patch(center, mul3(step(axis + 1), sign), step(axis + 2), col);
      }
  }
  if (o.locations) {
    if (relatedMobs[o.id]) for (const q of entities[relatedMobs[o.id]]) textured(...q);
    else buildFish(o, patch);
  } else if (o.shape === 'bench') drawCuboids(benchBlock, benchTiles, patch);
  else if (o.p === -1) drawCuboids(starterForms[Number(o.cast === true)], starterTiles, patch);
  else if (o.shape === 'board') buildRecordBoard(patch);
  else if (o.shape === 'mob') {
    for (const q of entities[o.id]) textured(...q);
  } else if (o.shape === 'album') part('fish_album_model');
  else if (o.shape === 'pages') {
    part('album_body');
    const open = ([x, y, z]) => [6 - x, y, 18 - z];
    part('album_cover', open);
    part('album_leaf', open);
  } else if (o.shape === 'float') {
    part('bobber', identity, o.p === 11 ? identity : dye);
    if (o.p === 22) for (const side of [-1, 1]) trim(identity, 8 + side * 1.9, 4, 8, 0.8, 2, 0.8, '#75c6b5');
    if (o.p === 21 || o.p === 24) trim(identity, 8, 4, 8, 3.8, 0.5, 3.8, o.p === 21 ? '#78cfc0' : '#e9dfc1');
  } else if (o.shape === 'rod') {
    const base = o.p === 0;
    // GRIP, BUTT, LINK and draw_rod from mcc_arms and glue/fishing/rod.rs.
    const roll = -0.99,
      cos = Math.cos(roll),
      sin = Math.sin(roll);
    const pose = ([x, y, z]) => [(z - 8) * cos - y * sin, (z - 8) * sin + y * cos, 8 - x];
    const paint = base ? identity : dye;
    part('rod_butt', pose, paint);
    part('rod_reel', pose, base ? (c) => tinted(c, '#8b8f94') : paint);
    part('rod_spool', pose, (c) => tinted(c, '#d8dcd2'));
    part('rod_crank', pose, paint);
    if (!base) {
      const accent = '#' + finishes[o.p][3];
      const metal = '#' + finishes[o.p][1];
      if ([1, 3, 8].includes(o.p)) for (const y of [1, 4, 9]) trim(pose, 8, y, 8, 2.18, 0.48, 2.18, accent);
      if ([7, 13, 16, 21].includes(o.p))
        for (let j = 0; j < 3; j++)
          trim(pose, 8, 9 + j * 1.6, 6.7 - j * 0.25, 1.3, 1, 1.5 + j * 0.5, j === 1 ? accent : metal);
      if ([22, 24, 8].includes(o.p)) {
        trim(pose, 8, 6.4, 6, 2.6, 2.6, 2.6, metal);
        trim(pose, 8, 6.4, 6, 2.8, 1.4, 2.8, accent);
      }
      if (o.p === 18) for (let y of [1, 3, 9, 13, 16]) trim(pose, 8, y, 8, 2.45, 1.15, 2.45, '#483c48');
      if ([13, 18, 24].includes(o.p))
        for (let x of [6.45, 9.55]) {
          trim(pose, x, 6.5, 11, 1.1, 3.65, 3.65, metal);
          trim(pose, x, 6.5, 11, 1.3, 1.9, 1.9, accent);
        }
    }
    let previous = pose([8, 7.5, 11]);
    const chain = ['thick_eye', 'thick', 'thin_eye', 'thin', 'thin_eye', 'thin', 'thin_eye', 'tip'];
    for (const [i, name] of chain.entries()) {
      const offset = 11 + 3 * i;
      const link = ([x, y, z]) => pose([x, y + offset, z]);
      part('rod_' + name, link, paint);
      if (name.endsWith('eye')) {
        const next = link([8, 1.4, i === 0 ? 9.8 : 9.3]);
        thread(previous, next);
        previous = next;
      }
    }
    thread(previous, pose([8, 35, 8]));
  }
  const center = mul3(add3(min, max), 0.5);
  for (const f of faces) f.xyz = sub3(f.xyz, center);
  return { faces, dims: sub3(max, min) };
}
function shadeHex(col, k) {
  return (
    '#' +
    [1, 3, 5]
      .map((i) =>
        clamp(Math.round(parseInt(col.slice(i, i + 2), 16) * k), 0, 255)
          .toString(16)
          .padStart(2, '0'),
      )
      .join('')
  );
}

// Depth test also handles paper-thin fins and nested winding hardware.
function drawNative(c, faces, x, y, s, rot) {
  const ratio = c.getTransform().a;
  const width = c.canvas.width,
    height = c.canvas.height;
  const canvas = (drawNative.canvas ??= document.createElement('canvas'));
  if (canvas.width !== width || canvas.height !== height) {
    canvas.width = width;
    canvas.height = height;
  }
  const ctx = canvas.getContext('2d');
  const image = ctx.createImageData(width, height),
    data = new Uint32Array(image.data.buffer);
  const depth = new Float32Array(data.length).fill(-Infinity);
  const k = s * ratio;
  for (const f of faces) {
    const [u, v, z] = rot(f.xyz),
      a = rot(f.a),
      b = rot(f.b);
    const det = a[0] * b[1] - a[1] * b[0];
    if (Math.abs(det) < 1e-8) continue;
    const X = x * ratio + u * k,
      Y = y * ratio + v * k;
    const dx = (Math.abs(a[0]) + Math.abs(b[0])) * 0.5 * k,
      dy = (Math.abs(a[1]) + Math.abs(b[1])) * 0.5 * k;
    const l = Math.max(0, Math.floor(X - dx)),
      r = Math.min(width, Math.ceil(X + dx));
    const top = Math.max(0, Math.floor(Y - dy)),
      bottom = Math.min(height, Math.ceil(Y + dy));
    const norm = rot(f.normal),
      side = norm[2] < 0 ? -1 : 1;
    const light = clamp(0.81 + side * (-0.32 * norm[1] - 0.12 * norm[0] + 0.19 * norm[2]), 0.47, 1.19);
    const rgb = parseInt(shadeHex(f.col, light).slice(1), 16);
    const pixel = 0xff000000 | ((rgb & 255) << 16) | (rgb & 65280) | (rgb >> 16);
    for (let j = top; j < bottom; j++)
      for (let i = l; i < r; i++) {
        const px = i + 0.5 - X,
          py = j + 0.5 - Y;
        const h = (b[1] * px - b[0] * py) / (det * k),
          t = (a[0] * py - a[1] * px) / (det * k);
        if (Math.abs(h) > 0.500001 || Math.abs(t) > 0.500001) continue;
        const d = z + h * a[2] + t * b[2],
          p = j * width + i;
        if (d >= depth[p]) {
          depth[p] = d;
          data[p] = pixel;
        }
      }
  }
  ctx.putImageData(image, 0, 0);
  c.save();
  c.resetTransform();
  c.drawImage(canvas, 0, 0);
  c.restore();
}
// Dark grain, two middle tones and a broken highlight. Preserve the grain
// of the original materials instead of tinting every face the same colour.
const finishes = {
  1: ['596832', 'b2be65', '806337', 'd4c37b'],
  3: ['794332', 'df8853', '583523', 'ae7751'],
  8: ['915629', 'ffc955', '365885', 'ffda6f'],
  13: ['21585b', '80c4a4', '265063', '6eced0'],
  7: ['4e7795', 'c2e9ed', '446078', 'a6d9e7'],
  16: ['6d2939', 'c35440', '382331', 'ee9d4b'],
  21: ['175558', '45aa92', '253c42', '6cb7ab'],
  18: ['403740', '736269', '302e35', 'c76d3e'],
  22: ['533862', '9e76af', '39304e', '69bba4'],
  24: ['82788c', 'd7c8ad', '71617e', 'b8d5ca'],
};
function finish(o, key) {
  const source = pixels[key];
  if (o.p === 0 || o.p === 11) return source;
  const colors = finishes[o.p];
  const main =
    colors[{ rod_wood: 0, iron: 2, cork: 2, ribbon: 3, pine: 0, steel: 1, pale: 1, snow: 1 }[key] ?? 0];
  const shades = [...new Set(source.filter(Boolean))].sort(
    (a, b) => parseInt(a.slice(1), 16) - parseInt(b.slice(1), 16),
  );
  return source.map((c) =>
    c ? shadeHex('#' + main, 0.78 + (0.4 * shades.indexOf(c)) / Math.max(1, shades.length - 1)) : null,
  );
}
function materialTiles(o) {
  if (o.p === -1) return starterTiles;
  if (o.locations && !o.itemOf) return { [o.id]: pixels[o.id], ...skins[o.id] };
  if (o.shape === 'trout' && !o.locations) return { silver_herring: pixels.silver_herring };
  if (o.shape === 'bench') return benchTiles;
  if (o.shape === 'board') return boardTiles;
  if (o.shape === 'mob')
    return Object.fromEntries([...new Set(entities[o.id].map((q) => q[3][0]))].map((id) => [id, pixels[id]]));
  if (o.shape === 'rod' || o.shape === 'float') {
    const keys =
      o.shape === 'rod'
        ? ['rod_wood', 'cork', 'ribbon', 'iron', 'steel', 'pale']
        : ['pine', 'snow', 'ribbon', 'steel'];
    return Object.fromEntries(keys.map((key) => [key, finish(o, key)]));
  }
  if (o.shape === 'album' || o.shape === 'pages') {
    return Object.fromEntries(
      ['fish_album', 'ribbon', 'paper', 'gold', 'ink', 'knit', 'cream', 'water', 'snow', 'iron'].map((key) => [
        key,
        pixels[key],
      ]),
    );
  }
  const id = tackle[o.shape] ? 'angler_' + tackle[o.shape] : (o.itemOf ?? o.id);
  return pixels[id] ? { [id]: pixels[id] } : {};
}
