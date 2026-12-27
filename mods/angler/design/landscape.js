// Hand-built pixel landscapes, drawn at one texel per three screen pixels.
function landscape() {
  const el = $('#world'),
    bounds = $('#scene').getBoundingClientRect(),
    W = (el.width = Math.round(clamp(bounds.width / 3.2, 170, 490))),
    H = (el.height = Math.round((W * bounds.height) / bounds.width)),
    c = el.getContext('2d'),
    R = rnd(52112 + dim),
    I = (a, b) => a + Math.floor(R() * (b - a)),
    P = (x, y, w, h, col) => rect(c, x, y, w, h, col),
    pick = (a) => a[I(0, a.length)];
  const Y = Math.floor(H * 0.65),
    X = Math.floor(W * 0.8);
  if (plain) {
    P(0, 0, W, H, '#19282f');
    for (let i = 0; i < W; i += 9) for (let j = 0; j < H; j += 9) P(i, j, 1, 1, '#33464d');
    return;
  }
  const o = selected();
  const water =
    dim === 2 &&
    (cat === 0
      ? rodFor(dim, o, locationFilter < 0 ? o.locations[0] : locationFilter) === 1
      : (cat === 1 || cat === 2) && o.i === 1);
  const habitat = cat === 0 ? (locationFilter < 0 ? o.locations[0] : locationFilter) : -1;
  const ice = dim === 0 && [2, 3].includes(habitat);
  const swamp = dim === 0 && [4, 7].includes(habitat);
  const cave = dim === 0 && [5, 6].includes(habitat);
  const blossom = dim === 0 && habitat === 9;
  const warped = dim === 1 && [2, 4].includes(habitat);
  const sky = ice
    ? ['#273969', '#428ba5', '#aee8dd', '#efe3ff']
    : swamp
      ? ['#264643', '#709776', '#d2cd83', '#ebab6d']
      : cave
        ? ['#060d18', '#12263b', '#1b504f', '#88b683']
        : blossom
          ? ['#614874', '#e48399', '#f7b59d', '#ffecdb']
          : warped
            ? ['#072137', '#0c4c58', '#287370', '#bf5235']
            : [
                ['#326487', '#72bbc2', '#f1cb94', '#ffb17a'],
                ['#240e1a', '#621a23', '#c43e29', '#ff7933'],
                ['#141125', '#2d1f4d', '#624082', '#ab76b5'],
              ][dim];
  const blend = (a, b, t) =>
    'rgb(' +
    [1, 3, 5].map((i) =>
      Math.round(parseInt(a.slice(i, i + 2), 16) * (1 - t) + parseInt(b.slice(i, i + 2), 16) * t),
    ) +
    ')';
  for (let j = 0; j < H; j++) {
    const v = Math.min(2.99, (j / Y) * 3),
      n = Math.floor(v);
    P(0, j, W, 1, blend(sky[n], sky[n + 1], v - n));
  }
  function star(x, y, col) {
    P(x - 1, y, 3, 1, col);
    P(x, y - 1, 1, 3, col);
    P(x, y, 1, 1, '#fffbea');
  }
  function tree(x, y, h, col) {
    P(x - 1, y - h, 2, h, col);
    for (let j = 0; j < h * 0.82; j++) {
      let l = Math.floor((j + 2) * 0.24 * (0.65 + 0.35 * ((j % Math.max(3, Math.floor(h * 0.16))) / (h * 0.16))));
      if (j % 6 === 0 && j > 5) l -= 1;
      P(x - l, y - h + j, l * 2 + 1, 1, ice && j % 6 < 2 ? '#e7f6fe' : blossom && j < h * 0.45 ? '#ffa1bc' : col);
    }
  }
  function island(x, y, w, b) {
    for (let j = 0; j < w; j += 2) {
      let a = Math.sin((j / w) * Math.PI),
        high = Math.floor(a * w * 0.12) + I(0, 2),
        low = Math.floor(a * w * 0.33) + I(0, 4);
      P(x + j, y - high, 2, high + low, b ? '#32264c' : '#594277');
      P(x + j, y - high, 2, Math.floor(high * 0.65) + 2, b ? '#b4a1ac' : '#a48baf');
      P(x + j, y - high, 2, 1, b ? '#f6dfad' : '#d6b7cd');
      if (j % 8 === 0) P(x + j, y + 2, 1, I(1, 8), '#291e49');
    }
    for (let j = 0; j < Math.ceil(w / 10); j++) {
      let u = I(1, w - 2),
        t = y - Math.floor(Math.sin((u / w) * Math.PI) * w * 0.12),
        h = I(5, 16);
      P(x + u, t - h, 2, h, '#332244');
      P(x + u - 2, t - h, 5, 3, '#b767cd');
      P(x + u - 1, t - h, 2, 1, '#ffa9ea');
      P(x + u - 3, t - h * 0.7, 4, 2, '#633578');
      P(x + u - 3, t - h * 0.7 - 4, 2, 5, '#633578');
    }
  }
  if (dim === 0) {
    if (!cave)
      for (let j = 0; j < 18; j++) {
        let x = I(-20, W),
          y = I(4, Y * 0.67),
          w = I(11, 47);
        for (let q = 0; q < 7; q++) {
          let l = I(0, w * 0.7);
          P(x + l, y - I(1, 6), w - l, I(1, 4), '#f4dfbb55');
        }
        P(x, y, w, 1, '#ffe9b680');
      }
    let sun = Math.floor(H * 0.135);
    if (cave) {
      for (let x = 0; x < W; x += 3) {
        const n = I(1, 8) + H * (0.16 + 0.1 * Math.sin(x * 0.06));
        P(x, 0, 3, n, '#09101e');
        if (R() < 0.25) {
          P(x, n, 1, 7, '#3b8468');
          P(x, n + 6, 2, 2, habitat === 5 ? '#ffcd68' : '#43fcd9');
        }
      }
    } else {
      P(X - sun * 0.5, Y * 0.36, sun, sun, '#fff5b4');
      P(X - sun * 0.5 - 2, Y * 0.36 - 2, sun + 4, sun + 4, '#fff5b426');
    }
    for (let depth = 0; depth < 4; depth++) {
      let noise = 0,
        col = (
          ice
            ? ['#c8dcec', '#92b3ca', '#546a9a', '#344c67']
            : swamp
              ? ['#849962', '#546c44', '#304732', '#1f3934']
              : cave
                ? ['#2b615e', '#184443', '#0f3338', '#092431']
                : blossom
                  ? ['#eba1a7', '#bc717a', '#813f60', '#623850']
                  : ['#69939b', '#497784', '#2c5868', '#183c4d']
        )[depth];
      for (let x = 0; x < W; x += 2) {
        noise = noise * 0.91 + (R() - 0.5) * 3;
        let h = Math.round(
          (0.23 - depth * 0.047) *
            H *
            (0.78 + 0.26 * Math.sin(x * 0.044 + depth) + 0.35 * Math.cos(x * 0.054 + 4 * depth)) +
            noise +
            Math.pow(Math.abs(x / W - 0.5) * 2, 4) * H * 0.2,
        );
        P(x, Y - h, 2, Math.max(h + 1, 2), col);
        if (depth > 1 && R() < 0.43) tree(x, Y - h + 2, I(4, depth === 2 ? 10 : 17), col);
      }
    }
    for (let j = 0; j < 23; j++) {
      let x = R() < 0.5 ? I(-5, W * 0.14) : I(W * 0.89, W + 5);
      tree(x, Y, I(H * 0.14, H * 0.51), '#11313c');
    }
    for (let j = 0; j < 6; j++) {
      let x = I(W * 0.29, W * 0.55),
        y = I(H * 0.14, H * 0.3);
      P(x, y, 2, 1, '#3f5967');
      P(x + 2, y + 1, 1, 1, '#3f5967');
      P(x + 3, y, 2, 1, '#3f5967');
    }
  } else if (dim === 1) {
    for (let j = 0; j < 75; j++) {
      let x = I(0, W),
        t = I(0, H * 0.42),
        l = I(3, 15);
      P(x, 0, l, t, '#481424');
      P(x, Y - t * 0.6, l, t * 0.6 + 1, '#732025');
    }
    for (let i = 0; i < 4; i++) {
      let x = [0.095, 0.24, 0.68, 0.87][i] * W,
        w = I(3, 8);
      P(x - 3, 0, w + 7, Y, '#ff733826');
      P(x, 0, w, Y, '#f67724');
      P(x + 1, 0, w * 0.35, Y, '#ffd164');
      for (let j = 0; j < 13; j++) P(x + I(0, w), I(0, Y), 1, I(1, 8), '#ef481d');
    }
    for (let x = 0; x < W; x += 4) {
      let h = (0.08 + 0.5 * Math.pow(Math.abs(x / W - 0.5) * 2, 3)) * H + I(0, 7);
      P(x, 0, 4, h * 0.58, '#240f1e');
      P(x, Y - h * 0.6, 4, h * 0.6 + 1, '#411021');
    }
    for (let x of [0, 0.06, 0.12, 0.17, 0.81, 0.89, 0.95, 1]) {
      let t = Y - I(H * 0.22, H * 0.52);
      P(x * W, t, 4, Y - t, '#291124');
      P(x * W - 8, t, 20, 7, warped ? '#006465' : '#8e1732');
      P(x * W - 5, t - 4, 14, 4, warped ? '#05a596' : '#b12d37');
      P(x * W - 3, t + 4, 3, 3, '#ffbd50');
      P(x * W + 4, t + 2, 2, 2, '#fb5836');
    }
  } else {
    for (let i = 0; i < 260; i++) {
      let x = I(0, W),
        y = I(0, H);
      if (i % 21) P(x, y, 1, 1, pick(['#e4adff', '#6b69b2', '#adabff', '#90e0fb']));
      else star(x, y, '#b788f3');
    }
    for (let i = 0; i < 10; i++) island(I(-5, W), I(H * 0.24, Y), I(7, 21), false);
    island(-12, Y - 4, Math.floor(W * 0.3), true);
    island(W * 0.77, Y + 7, Math.floor(W * 0.31), true);
    island(W * 0.58, H * 0.23, 28, false);
    for (let j = 0; j < 23; j++) P(I(0, W), I(0, H * 0.7), I(4, 40), 1, '#e1b5ff24');
  }
  if (dim !== 2 || water) {
    let a = water
        ? '#798cee'
        : ice
          ? '#c3eeff'
          : swamp
            ? '#659072'
            : cave
              ? '#197f83'
              : dim
                ? '#ff8b28'
                : '#498797',
      b = water ? '#203064' : dim ? '#9b251c' : '#102938';
    for (let y = Y; y < H; y++) {
      let t = (y - Y) / (H - Y),
        dx = (1 - t) * 0.48;
      P(0, y, W, 1, blend(a, b, Math.pow(t, 0.69)));
      for (let i = 0; i < W / 13; i++) {
        let x = I(-3, W);
        P(
          x,
          y,
          I(2, 7 + 7 * t),
          1,
          dim === 1
            ? pick(['#ff8f2070', '#6c13155a', '#fa3a1090', '#ffda6255'])
            : pick(['#5abac949', '#28415245', '#a3e6cf32', '#091a263b']),
        );
      }
      if (dim === 0 && R() < 0.7) P(X - I(0, 8 + 14 * t), y, I(2, 7 + 18 * t), 1, '#ffd484a8');
      if (dim === 1 && R() < 0.55) P(I(0, W), y, I(1, 15), 1, '#ffc752');
    }
    P(0, Y, W, 1, dim === 1 ? '#ffb332' : '#8fc4bc');
  } else {
    for (let y = Y; y < H; y++) P(0, y, W, 1, blend('#a46cb5', '#20183a', (y - Y) / (H - Y)));
    for (let i = 0; i < 90; i++) P(I(0, W), I(Y, H), 1, 1, '#f0cfff');
  }
  for (let a of [1, -1]) {
    for (let i = 0; i < W * 0.22; i += 4) {
      let x = a === 1 ? i : W - i - 4,
        t = H - Math.round(Math.pow(1 - i / (W * 0.22), 0.6) * H * 0.13) - I(0, 5);
      P(x, t, 5, H - t, ['#102630', '#280e1a', '#251939'][dim]);
      if (dim === 0) {
        P(x, t, 5, 3, '#205154');
        for (let n = 0; n < 3; n++) {
          let l = I(2, H * 0.16);
          P(x + n * 2, t - l, 1, l, pick(['#22615f', '#215053', '#0e3542']));
          if (l > H * 0.115) P(x + n * 2, t - l, 1, 4, '#ecaa59');
        }
      } else P(x, t, 5, 3, dim === 1 ? '#702232' : '#86628d');
    }
  }
}
