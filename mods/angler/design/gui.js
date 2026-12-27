// The inventory uses a single 176 × 200 texture. Button coordinates, export
// and preview all use native GUI pixels, independent of the window scale.
const panelWidth = 176,
  panelHeight = 200;
const assemblySlots = [10, 48, 70, 92, 145];
const slotPos = (i) => [7 + 18 * (i % 9), 117 + Math.floor(i / 9) * 18 + (i >= 27 ? 4 : 0)];
function benchPanel(d) {
  const data = Array(panelWidth * panelHeight).fill(null);
  function fill(x, y, w, h, c) {
    for (let j = y; j < y + h; j++) data.fill(c, j * panelWidth + x, j * panelWidth + x + w);
  }
  const black = '#19191c',
    gray = '#c6c6c6',
    white = '#ffffff',
    shade = '#56565a';
  function bevel(x, y, w, h, top, face, bottom) {
    fill(x, y, w, h, bottom);
    fill(x, y, w - 1, h - 1, top);
    fill(x + 1, y + 1, w - 2, h - 2, face);
    fill(x, y + h - 1, 1, 1, face);
    fill(x + w - 1, y, 1, 1, face);
  }
  for (let j = 0; j < 200; j++) {
    const m = Math.min(j, 199 - j),
      cut = Math.max(0, 3 - m);
    fill(cut, j, 176 - cut * 2, 1, black);
    if (!m) continue;
    const u = Math.max(1, 4 - m);
    fill(u, j, 176 - 2 * u, 1, j < 3 ? white : '#555559');
    if (m >= 3) {
      fill(u, j, 2, 1, white);
      fill(3, j, 170, 1, gray);
    }
  }
  const slot = (x, y, n = 18) => bevel(x, y, n, n, '#373739', '#8b8b8b', white);
  for (let i = 0; i < 36; i++) slot(...slotPos(i));
  for (const x of assemblySlots.slice(0, 4)) slot(x, 70);
  slot(141, 66, 26);
  fill(34, 78, 8, 2, '#696969');
  fill(37, 75, 2, 8, '#696969');
  const arrow = '#88888a';
  fill(115, 77, 16, 4, arrow);
  for (let j = 0; j < 7; j++) fill(128 + j, 72 + j, 1, 14 - j * 2, arrow);
  // Distant banks, waterline, and a quiet area for the rod.
  bevel(7, 19, 162, 44, '#44444a', '#233e48', white);
  const palette = [
    ['#22505d', '#316775', '#41868b', '#214e5b', '#133946', '#132d3b', '#366771', '#2a525e', '#ffeab4'],
    ['#572237', '#933631', '#c85a30', '#662331', '#431926', '#2a1322', '#e27236', '#af432b', '#ffca72'],
    ['#24173b', '#392659', '#674581', '#41265e', '#281d45', '#1b1434', '#6e598e', '#523c70', '#b7fff5'],
  ][d];
  const random = rnd(3150 + d);
  const paint = (x, y, w, h, c) => fill(8 + x, 20 + y, w, h, palette[c]);
  for (let j = 0; j < 42; j++)
    paint(0, j, 160, 1, j < 6 ? 0 : j < 14 ? 1 : j < 23 ? 2 : j < 25 ? 6 : j < 30 ? 7 : 5);
  paint(134, 5, 7, 7, 8);
  for (let i = 0; i < 48; i++)
    paint(
      Math.floor(random() * 154),
      23 + Math.floor(random() * 7),
      1 + Math.floor(random() * 5),
      1,
      random() < 0.4 ? 6 : 7,
    );
  for (let i = 0; i < 13; i++) paint(Math.floor(random() * 156), Math.floor(random() * 10), 1, 1, 8);
  for (let x = 0; x < 160; x++) {
    const h = Math.round(3 + 2 * Math.cos(x / 6) + 2 * Math.sin(x / 12) + random());
    paint(x, 23 - h, 1, h, 3);
    const a = Math.min(x, 159 - x);
    if (a < 31) {
      const t = Math.floor((31 - a) / 6) + 1;
      paint(x, 24 - t, 1, t, 4);
    }
  }
  for (const x of [3, 9, 15, 20, 145, 151, 156]) {
    const h = 7 + Math.floor(random() * 10);
    if (d === 0) {
      paint(x, 23 - h, 1, h, 5);
      for (let i = 1; i <= 3; i++) paint(x - i, 24 - h + i * 3, 2 * i + 1, 2, 5);
    } else if (d === 1) {
      paint(x - 2, 24 - h, 5, h, 5);
      paint(x - 2, 24 - h, 5, 1, 7);
    } else {
      paint(x, 24 - h, 2, h, 5);
      paint(x - 2, 26 - h, 3, 2, 5);
      paint(x - 2, 23 - h, 1, 4, 5);
      paint(x - 2, 22 - h, 2, 2, 6);
    }
  }
  for (const x of [136, 154]) bevel(x, 4, 15, 14, white, '#aaa9aa', '#565655');
  for (let i = 0; i < 7; i++) {
    fill(158 + i, 7 + i, 1, 2, shade);
    fill(158 + i, 13 - i, 1, 2, shade);
  }
  return data;
}
