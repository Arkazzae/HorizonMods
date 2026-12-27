// Compact lettering for the native-resolution overlay. Each digit stores a five-bit row.
const smallFont = {
  A: 'ehhvhhh',
  B: 'uhhuhhu',
  C: 'fgggggf',
  D: 'uhhhhhu',
  E: 'vgguggv',
  F: 'vgguggg',
  G: 'eggnhhe',
  H: 'hhhvhhh',
  I: 'e44444e',
  J: '71111he',
  K: 'hikokih',
  L: 'ggggggv',
  M: 'hrllhhh',
  N: 'hppljhh',
  O: 'ehhhhhe',
  P: 'uhhuggg',
  R: 'uhhukih',
  S: 'fgge11u',
  T: 'v444444',
  U: 'hhhhhhe',
  W: 'hhhllla',
  Z: 'v1248gv',
  a: '00e1fhf',
  b: 'gguhhhu',
  c: '00fgggf',
  d: '11fhhhf',
  e: '00ehvge',
  f: '348u888',
  g: '00fhhhf1e',
  h: 'gguhhhh',
  i: '4044444',
  j: '2022222ic',
  k: 'ggikoki',
  l: '8888884',
  m: '00qllll',
  n: '00uhhhh',
  o: '00ehhhe',
  p: '00uhhhugg',
  r: '00mphgg',
  s: '00fge1u',
  t: '88s8884',
  u: '00hhhhf',
  w: '00hhlla',
  y: '00hhhhf1e',
  z: '00v248v',
  ń: '24uhhhh',
  ź: '24v248v',
  ł: '88cs884',
  ó: '24ehhhe',
  ę: '00ehvge24',
  ą: '00e1fhf24',
  ć: '24fgggf',
  ś: '24fge1u',
  ż: '40v248v',
  Ż: '40v248v',
  Ł: 'ggksggv',
  0: 'ehjlphe',
  1: '4c4444e',
  2: 'eh1248v',
  3: 'u11611u',
  4: '26aiv22',
  5: 'vggu1he',
  6: '68guhhe',
  7: 'v124888',
  8: 'ehhehhe',
  9: 'ehhf12c',
  '/': '112448g',
  '+': '0044v44',
  '-': '000v000',
  '.': '0000004',
  ',': '00000048',
  '!': '4444404',
};
function lettering(ctx, label, x, y, color, shadow = false) {
  for (const ch of label) {
    if (ch === ' ') {
      x += 4;
      continue;
    }
    const rows = [...(smallFont[ch] ?? 'eh12404')].map((bit) => parseInt(bit, 32));
    const mask = rows.reduce((value, n) => value | n, 0);
    const start = Math.clz32(mask) - 27;
    const w = Math.log2(mask & -mask);
    for (const z of shadow ? [1, 0] : [0])
      rows.forEach((bits, j) => {
        for (let i = start; i < 5; i++)
          if (bits & (16 >> i)) rect(ctx, x + i - start + z, y + j + z, 1, 1, z ? '#161222' : color);
      });
    x += 6 - start - w;
  }
}
const slotImages = Object.fromEntries(Object.entries(itemArt).map(([name, tile]) => [name, textureCanvas(tile)]));
const partArt = ['line', 'hook', 'reel'];
const socketArt = partArt.map((key) =>
  textureCanvas(
    itemArt[key].map((pixel) =>
      !pixel ? null : parseInt(pixel.slice(3, 5), 16) < 58 ? '#656565' : '#bcbcbc',
    ),
  ),
);
function drawPole(c, rod, levels) {
  const palette = finishes[rod.p] ?? ['90532b', 'e9b46b', '4a3830', 'd63232'];
  const [wood, light, trim, wrap] = palette.map((x) => '#' + x);
  const ink = '#25181c';
  const plot = (x, y, w, h, color) => rect(c, x, y, w, h, color);
  // Pixel-art side view with wraps and fittings for the chosen modules.
  for (let i = 0; i < 104; i++) {
    const y = 39 - Math.floor(i / 8);
    const thick = i < 27 ? 5 : i < 66 ? 4 : 3;
    plot(i + 30, y, 1, thick, ink);
    plot(i + 30, y + 1, 1, thick - 2, i < 27 ? wood : light);
    if (i < 27) plot(i + 30, y + 1, 1, 1, light);
  }
  for (const i of [3, 22, 44, 74, 101]) {
    const y = 39 - Math.floor(i / 8);
    plot(30 + i, y - 1, 3, i < 27 ? 7 : 5, ink);
    plot(31 + i, y, 1, i < 27 ? 5 : 3, i === 22 ? wrap : '#ffc369');
  }
  const line = levels[0] ? ['', '#bde8ed', '#6ee6ff', '#c6a9ff'][levels[0]] : '#26232a';
  for (let i = 0; i < 75; i++) {
    const y = 42 - Math.floor(i / 8);
    plot(58 + i, y, 1, 1, line);
    if (i % 25 === 0) plot(58 + i, y - 4, 2, 5, trim);
  }
  plot(132, 33, 1, 8, line);
  plot(130, 39, 5, 7, ink);
  plot(131, 38, 3, 1, ink);
  plot(131, 39, 3, 3, '#dc3f32');
  plot(131, 42, 3, 3, '#fff2cd');
  plot(132, 46, 1, 4, levels[1] ? '#ffcd70' : '#b0c1cb');
  plot(130, 49, 2, 1, '#b0c1cb');
  plot(130, 48, 1, 1, '#b0c1cb');
  plot(54, 39, 4, 6, ink);
  const reel = slotImages.reel;
  c.drawImage(reel, 50, 40, 12, 12);
  if (!levels[2]) {
    plot(53, 45, 6, 5, trim);
    plot(55, 46, 2, 2, light);
  }
}
function openInventory() {
  const gui = $('#gameGui'),
    screen = $('#inventoryScreen'),
    c = screen.getContext('2d');
  c.imageSmoothingEnabled = false;
  const tips = $('#itemTip'),
    map = $('#inventorySlots');
  let levels = workshop.levels.slice(),
    rod = workshop.rod;
  const tier = stages[workshop.stage],
    capacity = tier.cap;
  const rods = lists.flatMap((group) => group[1]).filter((item) => planFor(item).stage <= workshop.stage);
  const items = [
    ...upgrades.map((p, i) => ({ part: i, name: p.name, art: partArt[i] })),
    { art: 'bait', name: 'Przynęta rybaka', count: 12 },
    ...Array(3).fill(null),
    ...fish[0].slice(0, 2).map((o, i) => ({ art: o.id, name: o.name, count: i ? 2 : 4 })),
    ...Array(9).fill(null),
    ...fish[0].slice(3, 6).map((o) => ({ name: o.name, art: o.id })),
    ...Array(5).fill(null),
    { art: 'album', name: 'Album ryb', book: true },
    ...rods.slice(0, 9).map((rod) => ({ name: rod.name, rod })),
  ];
  for (const item of rods.slice(9)) items[items.indexOf(null)] = { name: item.name, rod: item };
  const sum = () => levels.reduce((a, b) => a + b, 0);
  const total = () => sum() + ' / ' + capacity;
  const pending = () => rod !== workshop.rod || levels.some((v, i) => v !== workshop.levels[i]);
  const notice = $('#inventoryNotice');
  let status = '';
  const backgrounds = [0, 1, 2].map((d) => textureCanvas(benchPanel(d), 176, 200));
  const message = (t) => {
    status = t;
    notice.textContent = t;
    paint();
  };
  function modify(i, direction) {
    const next = levels.slice();
    next[i] += direction;
    if (!validBuild(workshop.stage, rod, next))
      return message(
        !capacity
          ? 'Odblokuj warsztat'
          : sum() === capacity && direction > 0
            ? 'Brak miejsca na części'
            : 'Limit poziomu części',
      );
    levels = next;
    message('');
  }
  function apply() {
    if (!pending()) return message('Wybierz część lub kij');
    if (workshop.rod !== rod) {
      workshop.place = planFor(rod).bonus.where?.[0] ?? planFor(rod).places[0];
      workshop.lure = -1;
    }
    Object.assign(workshop, { rod, levels: levels.slice() });
    message('Zapisano zestaw');
  }
  function showTip(label, b) {
    tips.textContent = label;
    tips.hidden = false;
    const box = b.getBoundingClientRect(),
      g = gui.getBoundingClientRect();
    const x = box.right - g.left + 8,
      y = box.top - g.top;
    tips.style.left = Math.max(0, Math.min(x, g.width - tips.offsetWidth)) + 'px';
    tips.style.top = (y < tips.offsetHeight + 6 ? box.bottom - g.top + 5 : y - tips.offsetHeight - 3) + 'px';
  }
  function control(id, x, y, w, h, tip, click) {
    const button = document.createElement('button');
    button.id = id;
    button.style.cssText =
      'left:' + (x / 176) * 100 + '%;top:' + y / 2 + '%;width:' + (w / 176) * 100 + '%;height:' + h / 2 + '%';
    button.setAttribute('aria-label', tip);
    button.onfocus = () => {
      if (button.matches(':focus-visible')) showTip(tip, button);
    };
    button.onmouseenter = () => showTip(tip, button);
    button.onmouseleave = button.onblur = () => (tips.hidden = true);
    button.onclick = () => {
      tips.hidden = true;
      click();
    };
    map.append(button);
  }
  function paint() {
    const focus = map.contains(document.activeElement) ? document.activeElement.id : null;
    map.replaceChildren();
    const { d } = planFor(rod);
    c.clearRect(0, 0, 176, 200);
    c.drawImage(backgrounds[d], 0, 0);
    lettering(c, 'Stół wędkarski', 8, 8, '#363637');
    lettering(c, 'Ekwipunek', 8, 105, '#393939');
    const art = (name, x, y) => c.drawImage(slotImages[name], x, y);
    c.drawImage(slotImages.album, 137, 5, 13, 13);
    control('invBook', 136, 4, 15, 14, 'Progresja i zaklęcia', () => {
      gui.close();
      openWorkshop();
    });
    control('invClose', 154, 4, 15, 14, 'Zamknij', () => gui.close());
    drawPole(c, rod, levels);
    lettering(c, rod.name, 11, 53, '#fff2cb', true);
    lettering(c, total(), 140, 53, sum() === capacity ? '#ffcc6d' : '#83f0be', true);
    for (let i = 0; i < capacity; i++)
      rect(c, 136 - (capacity - i) * 5, 55, 4, 4, i < sum() ? '#67eba6' : '#536877');

    art(workshop.rod.id, 11, 71);
    control('invRod', 10, 70, 18, 18, workshop.rod.name + ' · Zmień kij', () => {
      rod = rods[(rods.indexOf(rod) + 1) % rods.length];
      message('');
    });
    upgrades.forEach((part, i) => {
      const x = assemblySlots[i + 1];
      if (levels[i]) art(partArt[i], x + 1, 71);
      else c.drawImage(socketArt[i], x + 1, 71);
      for (let j = 0; j < 3; j++)
        rect(c, x + 2 + j * 5, 89, 4, 2, levels[i] > j ? '#368044' : j < tier.max ? '#808080' : '#afafaf');
      control(
        'socket' + i,
        x,
        70,
        18,
        18,
        part.name + ' · ' + levels[i] + ' / ' + tier.max + '\n' + (levels[i] ? 'Zdejmij poziom' : 'Załóż część'),
        () => modify(i, levels[i] ? -1 : 1),
      );
    });
    art(rod.id, 146, 71);
    for (let i = 0; i < 3; i++)
      if (levels[i]) rect(c, 146 + i * 6, 89, 4, 2, ['#9ae2f4', '#fff4d1', '#f7be63'][i]);
    if (pending()) {
      for (let i = 0; i < 5; i++) rect(c, 129 + i, 74 + i, 1, 10 - i * 2, '#438a39');
      rect(c, 115, 78, 15, 2, '#438a39');
      rect(c, 161, 67, 4, 4, '#e6ed79');
    }
    const plan = planFor(rod),
      place = rod === workshop.rod ? workshop.place : (plan.bonus.where?.[0] ?? plan.places[0]);
    const [line, hook, reel] = rodStats(rod, levels, place, false).stats;
    control(
      'invOutput',
      141,
      66,
      26,
      26,
      'Zastosuj zestaw\n' +
        rod.name +
        '\nŻyłka ' +
        line.toFixed(2) +
        ' s · Haczyk ' +
        hook.toFixed(2) +
        ' s\nZwijanie ' +
        Math.round(reel) +
        '%',
      apply,
    );
    lettering(
      c,
      status || (pending() ? 'Kliknij wynik, by zapisać' : 'Wybierz część lub kij'),
      9,
      94,
      status === 'Zapisano zestaw' || (pending() && !status) ? '#265f29' : '#464647',
    );
    for (let i = 0; i < 36; i++) {
      const [x, y] = slotPos(i),
        item = items[i];
      if (!item) continue;
      if (item.rod) {
        if (item.rod === rod) rect(c, x + 1, y + 1, 16, 16, '#b4bda8');
        art(item.rod.id, x + 1, y + 1);
      } else art(item.art, x + 1, y + 1);
      if (item.count) lettering(c, String(item.count), x + (item.count > 9 ? 7 : 11), y + 9, '#fff', true);
      if (item.part !== undefined) {
        const available = tier.max - levels[item.part];
        if (available > 1) lettering(c, String(available), x + 11, y + 9, '#fff', true);
        else if (!available) rect(c, x + 1, y + 1, 16, 16, '#4444449c');
      }
      const tip =
        item.name +
        (item.part !== undefined
          ? levels[item.part] >= tier.max
            ? '\nOsiągnięto limit'
            : '\nDodaj poziom'
          : item.rod
            ? '\nZałóż wędkę'
            : item.book
              ? '\nProgresja i zaklęcia'
              : '');
      control('bag' + i, x, y, 18, 18, tip, () => {
        if (item.part !== undefined) modify(item.part, 1);
        else if (item.rod) {
          rod = item.rod;
          message('');
        } else if (item.book) {
          gui.close();
          openWorkshop();
        } else message(item.name);
      });
    }
    if (focus) document.getElementById(focus)?.focus({ preventScroll: true });
  }
  tips.hidden = true;
  gui.style.setProperty('--gui-world', 'url(' + $('#world').toDataURL() + ')');
  map.replaceChildren();
  gui.showModal();
  paint();
}
