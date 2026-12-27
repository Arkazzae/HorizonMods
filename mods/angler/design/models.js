const TAU = Math.PI * 2,
  clamp = (v, a, b) => Math.max(a, Math.min(v, b)),
  rnd = (s) => () => (s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296;
const palettes = [
  '123743 146269 27a59e 7ce2bd f8e1ae f27360',
  '243c37 49633d 89aa44 c4d959 fde19b ff793b',
  '1a1936 2c3662 43679a 6bc6d6 dee9dc ffd46a',
  '482d2b 865336 b4874c e5ba63 fbe9b3 e67037',
  '203433 3a5942 648551 adb968 fcebb3 e8923c',
  '552630 b43d28 ff7b28 ffab55 fff1d7 e4561c',
  '24242e 444055 645871 97838a edc284 e77b72',
  '1c365d 295799 4aa7cb 8ce2f5 f2ffff 6797ff',
  '72361b cb6920 faa42e ffd74b fff8be f47720',
  '252723 404638 776841 96865c eac792 d0b65b',
  '233b48 416473 73949e b5c9c4 f4eee2 eb9954',
  '532435 a83f4a e8665c ffaa79 ffe9c1 e84837',
  '142348 204281 3279ac 8dcae1 e1f4ef fac35a',
  '071d2a 103644 0f6068 10bcae 96fff1 5dfff0',
  '54394e 975c76 d592a0 ffcebf fffff0 fd8ea5',
  '102341 233475 474396 7d83bc d7fff9 fcce41',
  '211822 443142 72404b d46332 ffe667 ff791f',
  '691d26 b4301f e24f17 ff9a16 fff492 ffc532',
  '221f2e 373340 504959 7f6d63 cab29b f48d2e',
  '110e24 27203f 49396d 706085 c8bce6 bc50ff',
  '300e23 681630 9c1f3a da3448 ff9c71 ff6950',
  '093449 0e535a 118482 29c9b0 a2fff3 ff8c51',
  '1c1236 39235e 6642af b282f7 fae7ff 59fae1',
  '421542 71275f ac5189 dc88bb ffdaed ffb5f2',
  '101c48 223171 4b64ab 8a99fc d5fbff b6f7ff',
  '38274b 614478 9660a4 c18bbb ffddef f7c45b',
  '241338 543172 9348ba d569fd ffe3fa fefd97',
  '182342 234565 487893 73cbc5 e4f7dc ffd272',
  '63523d 97855c c5b684 e4dca3 fffacd b2ad79',
].map((p) => p.split(' ').map((x) => '#' + x));
// Unit voxels are stored once. Internal faces are removed before projection.
const cache = new WeakMap(),
  shadeCache = new Map();
function shade(c, s) {
  const key = c + s;
  if (shadeCache.has(key)) return shadeCache.get(key);
  const n = parseInt(c.slice(1), 16),
    v = 'rgb(' + [16, 8, 0].map((b) => Math.min(255, Math.round(((n >> b) & 255) * s))).join(',') + ')';
  shadeCache.set(key, v);
  return v;
}
function model(o) {
  if (cache.has(o)) return cache.get(o);
  if (
    (o.locations && !o.itemOf) ||
    ['mob', 'album', 'pages', 'rod', 'float', 'board', 'bench'].includes(o.shape)
  ) {
    const object = nativeModel(o);
    cache.set(o, object);
    return object;
  }
  const m = new Map(),
    pal = palettes[o.p],
    k = o.shape,
    rand = rnd(15 + o.i * 55 + o.p),
    ink = '#111926',
    milk = '#fffae4',
    gold = '#ffd46c';
  const key = (x, y, z) => x * 65536 + y * 256 + z;
  function v(x, y, z, c, uv = null) {
    m.set(key(x, y, z), [x, y, z, typeof c === 'number' ? pal[c] : c, uv]);
  }
  function box(x, y, z, w, h, d, c) {
    for (let a = x; a < x + w; a++) for (let b = y; b < y + h; b++) for (let t = z; t < z + d; t++) v(a, b, t, c);
  }
  function seg(x, y, X, Y, z, c, w = 1) {
    let n = Math.max(Math.abs(x - X), Math.abs(y - Y), 1);
    for (let i = 0; i <= n; i++)
      box(Math.round(x + ((X - x) * i) / n), Math.round(y + ((Y - y) * i) / n), z, w, w, w, c);
  }
  function disk(x, y, z, r, c) {
    for (let a = -r; a <= r; a++)
      for (let b = -r; b <= r; b++) if (a * a + b * b <= r * r + r * 0.35) v(x + a, y + b, z, c);
  }
  function orb(x, y, z, r) {
    for (let a = -r; a <= r; a++)
      for (let b = -r; b <= r; b++)
        for (let t = -r; t <= r; t++)
          if (a * a + b * b + t * t <= r * r + r * 0.25)
            v(x + a, y + b, z + t, clamp(Math.round(2 + ((b - a * 0.6 + t * 0.4) / r) * 1.35), 0, 4));
  }
  function pattern(lines) {
    lines.forEach((s, y) =>
      [...s].forEach((a, x) => {
        if (a !== '.') box(x, -y, -1, 1, 1, 3, a === 'g' ? gold : a === 'w' ? milk : a === 'i' ? ink : +a);
      }),
    );
  }
  if (tackle[k]) buildGear(k, v);
  else if (k === 'block') {
    for (let x = 0; x < 10; x++)
      for (let y = 0; y < 10; y++)
        for (let z = 0; z < 10; z++) v(x, y, z, rand() < 0.09 ? 5 : 1 + Math.floor(rand() * 3));
  } else if (k === 'orb') {
    orb(0, 0, 0, 6);
    box(-3, 2, 5, 2, 2, 1, milk);
    box(2, -4, 4, 2, 1, 1, 3);
  } else if (k === 'book') {
    box(0, 0, -4, 12, 2, 9, 0);
    box(0, 2, -4, 11, 3, 8, milk);
    box(0, 5, -4, 12, 2, 9, 2);
    box(0, 1, -4, 1, 5, 9, 1);
    box(4, 0, -5, 2, 7, 11, gold);
    box(4, 2, 5, 2, 2, 1, 5);
  } else if (k === 'leaf') {
    for (let j = 0; j < 20; j++) {
      let a = Math.round(2 * Math.sin(j / 3));
      box(a, j, 0, 2, 1, 1, 2);
      if (j % 3 === 1) seg(a, j, a + (j % 2 ? 4 : -4), j + 3, 0, 3, 2);
    }
  } else if (k === 'berry') {
    for (let t = 0; t < 6; t++) {
      let a = (t * TAU) / 6;
      orb(Math.round(3 * Math.sin(a)), Math.round(3 * Math.cos(a)), (t % 2) * 3, 2);
    }
    seg(0, 3, 2, 8, 0, '#427741', 2);
    box(-4, 6, 0, 5, 2, 2, '#83ba59');
  } else if (k === 'mush') {
    box(-1, -6, -1, 3, 7, 3, 5);
    box(-5, 0, -4, 11, 3, 9, 1);
    box(-4, 3, -3, 9, 2, 7, 2);
    for (let n = 0; n < 11; n++) v(Math.floor(rand() * 8) - 4, 5, Math.floor(rand() * 6) - 3, 3);
  } else if (k === 'shard')
    pattern([
      '......0',
      '.....030',
      '....0340',
      '...03340',
      '..023430',
      '.0123320',
      '0123320',
      '012220',
      '.0100',
    ]);
  else if (k === 'nugget') pattern(['..0000.', '.034430', '03443320', '02333210', '.012210.', '..0000..']);
  else if (k === 'shell') {
    for (let z = -2; z < 3; z++) disk(0, 0, z, 6 - Math.abs(z), z === 2 ? 3 : 2);
    for (let i = 0; i < 74; i++) {
      let a = i / 6,
        r = i / 14;
      v(Math.round(r * Math.sin(a)), Math.round(r * Math.cos(a)), 3, 1);
    }
  } else {
    const tile = pixels[o.itemOf ?? 'silver_herring'];
    tile.forEach((c, i) => {
      if (c) v(i % 16, -(i >> 4), 0, c, [o.itemOf ?? 'silver_herring', i % 16, i >> 4]);
    });
  }
  const pts = [...m.values()],
    axes = [0, 1, 2],
    min = axes.map((i) => Math.min(...pts.map((v) => v[i]))),
    max = axes.map((i) => Math.max(...pts.map((v) => v[i]))),
    center = axes.map((i) => (min[i] + max[i]) / 2);
  const faces = [];
  for (const a of pts)
    for (let axis = 0; axis < 3; axis++)
      for (let sign of [-1, 1]) {
        const n = a.slice(0, 3);
        n[axis] += sign;
        if (m.has(key(...n))) continue;
        const xyz = axes.map((j) => a[j] - center[j] + (j === axis ? sign * 0.5 : 0));
        const uv = a[4];
        faces.push({ xyz, axis, sign, col: a[3], uv });
      }
  const obj = { faces, dims: axes.map((i) => max[i] - min[i] + 1) };
  cache.set(o, obj);
  return obj;
}
function render(c, o, x, y, w, h, ang = 0.28, pitch = 0.2, scale = 1) {
  const obj = model(o),
    {
      faces,
      dims: [a, b, d],
    } = obj,
    co = Math.cos(ang),
    si = Math.sin(ang),
    ct = Math.cos(pitch),
    st = Math.sin(pitch);
  let s = scale * Math.min(w / (a + 0.15 * d), h / (b + 0.3 * d));
  if (o.shape === 'ray' && !o.itemOf) s = scale * Math.min(w / (a + 0.15 * d), h / (d * 0.78 + b));
  if (o.shape === 'rod') s *= 1.17;
  if (o.shape === 'bench') s *= 1.24;
  if (o.shape === 'board') s *= 1.14;
  const rot = ([u, v, r]) => [u * co + r * si, -v * ct + (r * co - u * si) * st, (r * co - u * si) * ct + v * st];
  if (faces[0].a) return drawNative(c, faces, x, y, s, rot);
  const basis = [
    [1, 0, 0],
    [0, 1, 0],
    [0, 0, 1],
  ].map(rot);
  let view = [];
  for (let f of faces) {
    if (basis[f.axis][2] * f.sign < 0.002) continue;
    let [u, v, z] = rot(f.xyz);
    view.push([z, u, v, f]);
  }
  view.sort((a, b) => a[0] - b[0]);
  c.save();
  c.translate(x, y);
  const verts = basis.map((_, i) =>
    [
      [1, 1],
      [-1, 1],
      [-1, -1],
      [1, -1],
    ].map(([l, r]) => [0, 1].map((j) => (basis[(i + 1) % 3][j] * l + basis[(i + 2) % 3][j] * r) * 0.5)),
  );
  c.lineJoin = 'round';
  c.lineWidth = Math.min(0.86, s * 0.48);
  for (let [z, u, v, f] of view) {
    const light = f.axis === 1 ? (f.sign === 1 ? 1.18 : 0.57) : f.axis === 0 ? 0.73 : 1;
    c.beginPath();
    for (let [l, r] of verts[f.axis]) c.lineTo((u + l) * s, (v + r) * s);
    c.closePath();
    c.fillStyle = c.strokeStyle = shade(f.col, light);
    c.fill();
    c.stroke();
  }
  c.restore();
}
