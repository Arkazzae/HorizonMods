const $ = (s) => document.querySelector(s);
function rect(c, x, y, w, h, col) {
  c.fillStyle = col;
  c.fillRect(Math.floor(x), Math.floor(y), Math.ceil(w), Math.ceil(h));
}
const icons = {
  left: 'M10 3h3v2h-2v2H9v2H7v2h2v2h2v2h2v2h-3v-2H8v-2H6v-2H4V9h2V7h2V5h2z',
  right: 'M7 3h3v2h2v2h2v2h2v2h-2v2h-2v2h-2v2h-3v-2h2v-2h2v-2h2V9h-2V7H9V5H7z',
  grid: 'M2 2h7v7H2zM11 2h7v7h-7zM2 11h7v7H2zM11 11h7v7h-7z',
  play: 'M5 2h2v2h3v2h3v2h3v4h-3v2h-3v2H7v2H5z',
  pause: 'M5 3h4v14H5zM12 3h4v14h-4z',
  reset: 'M4 3h2v3h2V4h7v2h2v2h2v7h-2v2h-2v1H7v-2H5v-2H3v-2h3v2h2v1h6v-1h2V9h-2V7H9v2h2v2H2V3z',
  close: 'M3 3h3v2h2v2h4V5h2V3h3v3h-2v2h-2v4h2v2h2v3h-3v-2h-2v-2H8v2H6v2H3v-3h2v-2h2V8H5V6H3z',
  turn: 'M5 4h10v2h2v2h2v5h-2v2h-2v1h-3v-2h2v-2h2V9h-2V7H6v2H4v2h2v-1h2v7H1v-2h2v-2H1V8h2V6h2z',
  rod: 'M2 17h2v-2h2v-2h2v-2h2V9h2V7h2V5h2V3h4v11h-2V6h-1v1h-2v2h-2v2h-2v2H9v2H7v2H5v2H2z',
  fish: 'M1 7h3v1h2V6h3V4h5v2h3v2h2v4h-2v2h-3v2H9v-2H6v-2H4v1H1zM14 8v2h2V8z',
  gem: 'M6 2h8v3h3v3h2v4h-2v3h-3v3H6v-3H3v-3H1V8h2V5h3zM7 6v2H5v3h2V9h2V8h2V6z',
  scenery: 'M1 3h18v14H1zm2 2v9h1v-2h2v-2h2V8h2v2h2v2h2v2h3V5zM13 6v3h3V6z',
};
const ic = (k) =>
  '<svg aria-hidden="true" viewBox="0 0 20 20"><path fill-rule="evenodd" d="' + icons[k] + '"/></svg>';
function emblem() {
  const c = $('#logo').getContext('2d');
  const letters = [
    [14, 27, 27, 31, 27, 27, 27],
    [25, 29, 29, 31, 23, 23, 19],
    [15, 24, 24, 27, 25, 25, 15],
    [24, 24, 24, 24, 24, 24, 31],
    [31, 24, 24, 30, 24, 24, 31],
    [30, 27, 27, 30, 28, 30, 27],
  ];
  for (let i = 0; i < 6; i++)
    letters[i].forEach((bits, y) => {
      for (let x = 0; x < 5; x++)
        if (bits & (16 >> x)) {
          rect(c, 12 * i + 10 + x * 2, y * 2 + 6, 2, 2, '#32675f');
          rect(c, 12 * i + 10 + x * 2, y * 2 + 4, 2, 2, y < 5 ? '#fff6d8' : '#a3ebcd');
        }
    });
  for (const [x, y, w, h, col] of [
    [3, 0, 2, 20, '#ebe3bf'],
    [1, 5, 6, 9, '#ffd678'],
    [0, 7, 8, 7, '#ff815e'],
    [0, 11, 8, 3, '#fff5ce'],
    [1, 14, 6, 2, '#8bdac8'],
    [2, 16, 4, 2, '#55aba9'],
    [1, 7, 2, 3, '#fff6ed'],
  ])
    rect(c, x, y, w, h, col);
}
emblem();
let dim = 0,
  cat = 0,
  idx = 0,
  yaw = -0.38,
  tilt = 0.2,
  zoom = 1,
  paused = matchMedia('(prefers-reduced-motion: reduce)').matches,
  plain = false,
  drag = null,
  tm = 0;
const selected = () => lists[dim][cat][idx];
let showItem = false,
  showCast = false;
const displayed = () =>
  selected() === starterRod && showCast ? starterRod.cast : showItem && cat === 0 ? selected().item : selected();
function setForm(item) {
  if (selected() === starterRod) showCast = item;
  else showItem = item;
  press($('#asItem'), item);
  press($('#asFish'), !item);
  reset();
}
$('#asFish').onclick = () => setForm(false);
$('#asItem').onclick = () => setForm(true);

function cube(i) {
  const colors = [
    ['#a7dc68', '#76a54a', '#845536', '#58392d'],
    ['#ff9454', '#c94827', '#88352d', '#4c1e28'],
    ['#f5e5b3', '#c1ac72', '#8c729a', '#554367'],
  ][i];
  return (
    '<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="' +
    colors[0] +
    '" d="M1 6 12 1l11 5-11 5z"/><path fill="' +
    colors[2] +
    '" d="M1 6l11 5v12L1 18z"/><path fill="' +
    colors[3] +
    '" d="m12 11 11-5v12l-11 5z"/><path fill="' +
    colors[1] +
    '" d="M1 6l11 5v4l-4-2v2l-3-1v-3L1 10zm11 5 11-5v3l-4 2v3l-3 1v-2l-4 2z"/><path fill="' +
    colors[0] +
    '" d="M4 13h2v2H4zm4 4h2v2H8zm10-2h2v2h-2z"/></svg>'
  );
}
const press = (b, on) => b.setAttribute('aria-pressed', String(!!on));
function button(parent, label, click, title) {
  const b = document.createElement('button');
  b.innerHTML = label;
  b.onclick = click;
  if (title) {
    b.title = title;
    b.setAttribute('aria-label', title);
  }
  $(parent).append(b);
  return b;
}
$('#prev').innerHTML = ic('left');
$('#next').innerHTML = ic('right');
$('#close').innerHTML = ic('close');
$('#sheet').innerHTML = ic('grid') + 'Wszystkie modele';
const toggleBg = button(
  '#stageTools',
  ic('scenery'),
  () => {
    dirty = true;
    plain = !plain;
    landscape();
    press(toggleBg, plain);
  },
  'Przełącz krajobraz i siatkę',
);
const pause = button(
  '#stageTools',
  '',
  () => {
    paused = !paused;
    pauseIcon();
  },
  'Animacja',
);
function pauseIcon() {
  pause.innerHTML = ic(paused ? 'play' : 'pause');
  pause.title = paused ? 'Wznów ruch' : 'Zatrzymaj ruch';
  pause.setAttribute('aria-label', pause.title);
}
pauseIcon();
button('#stageTools', ic('reset'), reset, 'Przywróć ustawienie modelu');
function reset() {
  dirty = true;
  yaw = { board: 0.16, bench: 0.49 }[selected().shape] ?? 0.27;
  tilt = pitchFor(displayed());
  zoom = 1;
}
const pct = (n) => n.toLocaleString('pl-PL') + '%';
const pad = (n) => String(n).padStart(2, '0');
function thumb(o) {
  const el = document.createElement('canvas');
  el.width = 284;
  el.height = 174;
  el.setAttribute('aria-hidden', 'true');
  render(el.getContext('2d'), o, 142, 88, 228, 124, 0.23, pitchFor(o), 0.96);
  return el;
}
const art = $('#art'),
  ctx = art.getContext('2d');
art.oncontextmenu = (e) => {
  if (selected().shape === 'bench') {
    e.preventDefault();
    openInventory();
  }
};
art.onpointerdown = (e) => {
  if (e.button === 2 && selected().shape === 'bench') return;
  dirty = true;
  drag = [e.clientX, e.clientY, yaw, tilt];
  art.setPointerCapture(e.pointerId);
};
art.onpointermove = (e) => {
  if (drag) {
    dirty = true;
    yaw = drag[2] + (e.clientX - drag[0]) * 0.012;
    tilt = clamp(drag[3] + (e.clientY - drag[1]) * 0.012, -1.45, 1.45);
  }
};
art.onlostpointercapture = art.onpointerup = () => (drag = null);
art.addEventListener(
  'wheel',
  (e) => {
    e.preventDefault();
    dirty = true;
    zoom = clamp(zoom * Math.exp(-e.deltaY * 0.001), 0.45, 2.4);
  },
  { passive: false },
);
const biome = $('#biome');
button(
  '#stageTools',
  '+',
  () => {
    dirty = true;
    zoom = Math.min(2.4, zoom * 1.2);
  },
  'Przybliż',
);
button(
  '#stageTools',
  '−',
  () => {
    dirty = true;
    zoom = Math.max(0.45, zoom / 1.2);
  },
  'Oddal',
);
let visible = [],
  locationFilter = -1;
function pitchFor(o) {
  if (o.shape === 'bench') return 0.4;
  if (o.shape === 'board') return 0.08;
  if (o.shape === 'eel' && !o.itemOf) return 0.53;
  return o.shape === 'ray' && !o.itemOf
    ? 0.89
    : o.shape === 'rod'
      ? 0.06
      : o.shape === 'book'
        ? 0.58
        : o.locations?.length
          ? 0.14
          : 0.19;
}
function describe(o) {
  const source = o.icon ? 'MerryChristmasCraft' : 'Minecraft';
  const equipment = lists[dim][1],
    lures = lists[dim][3],
    floats = bobbers[dim];
  switch (cat) {
    case 0: {
      const rod = rodFor(dim, o, locationFilter < 0 ? o.locations[0] : locationFilter);
      const rows = [
        ['Biomy', o.locations.map((n) => waters[dim][n]).join(' · ')],
        ['Długość', o.len + ' cm'],
        ['Przynęta', lures[o.b].name, 3, o.b],
        ['Wędka', equipment[rod].name, 1, rod],
      ];
      if (dim === 2)
        rows.unshift([
          'Łowisko',
          locationFilter < 0 && o.locations.some((i) => i < 2) && o.locations.some((i) => i >= 2)
            ? 'Woda i pustka'
            : rod
              ? 'Woda na wyspie'
              : 'Pustka',
        ]);
      return [rarity[o.r] + ' okaz', o.note, rows, ['Zobacz wędkę', 1, rod]];
    }
    case 1: {
      const note = [
        [
          'Lekki bambusowy kij z zielonymi omotkami. Mały kołowrotek dobrze leży w dłoni.',
          'Miedziane obejmy usztywniają dolnik i chronią go przy mocnym szarpnięciu.',
          'Oryginalna wędka z MerryChristmasCraft. Osiem segmentów, cztery przelotki, korkowy uchwyt i stalowa korbka z boku szpuli.',
          'Złote przelotki i błękitne oczko do precyzyjnych rzutów między liśćmi lilii.',
          'Pryzmarynowe żebra stabilizują kołowrotek podczas długich nurkowań.',
          'Błękitne kolce na szczytówce przypominają sople nad przeręblem.',
          'Zamiennik zwykłej wędki. Drewniany kij, ręczny nawój i biało-czerwony spławik. Po zarzuceniu gra wyświetla spławik w świecie.',
        ],
        [
          'Bazaltowy spławik i żaroodporna linka pozwalają zarzucać wprost do lawy.',
          'Spaczony uchwyt z turkusowym rdzeniem szybko oddaje ciepło.',
          'Ciemna, wzmocniona wędka do ciężkich okazów. Pomarańczowa obręcz sygnalizuje przeciążenie.',
        ],
        [
          'Perła utrzymuje spławik w pustce. Zarzuć za krawędź wyspy i obserwuj błyski na żyłce.',
          'Do łowienia w wodzie na wyspach Endu. Jasny kwarc otacza szpulę, a perłowy spławik unosi się na powierzchni.',
        ],
      ][dim][o.i];
      return [
        'Wędka',
        note,
        [
          ['Materiał', o.material],
          ['Łowisko', o.place],
          ['Atut', planFor(o).perk],
          ['Warsztat', stages[planFor(o).stage].name + ' · Modyfikuj', openWorkshop],
          ['Spławik', floats[o.float].name, 2, o.float],
        ],
        ['Zobacz spławik', 2, o.float],
      ];
    }
    case 2: {
      const rod = dim === 0 ? equipment[2] : equipment.find((r) => r.float === o.i);
      return [
        'Spławik',
        o.note,
        [
          ['Materiał', o.material],
          ['Łowisko', o.place],
          ['Wędka', rod.name, 1, rod.i],
        ],
        ['Zobacz wędkę', 1, rod.i],
      ];
    }
    case 3: {
      const matches = fish[dim].filter((f) => f.b === o.i);
      return [
        'Przynęta',
        o.shape === 'bait'
          ? 'Puszka z robakami. Podwaja wagę pasujących ryb przy losowaniu.'
          : 'Pasujące gatunki dostają podwójną wagę przy losowaniu. Jedna porcja wystarcza na jeden zarzut.',
        [
          ['Przyciąga', o.group],
          ['Czas do brania', '−45%'],
          ['Przykład', matches[0].name, 0, matches[0].i],
          ['Gatunki', matches.length],
          ['Pochodzenie', source],
        ],
        ['Zobacz pasujące ryby', 0, matches[0].i, matches],
      ];
    }
    case 4:
      return [
        o.chance < 2 ? 'Skarb' : 'Surowiec',
        'Jeden z możliwych łupów w tym wymiarze.',
        [
          ['Szansa', pct(o.chance)],
          ['Zastosowanie', o.use],
          ...(part
            ? [
                ['Za poziom', '+' + Math.round(part.rate * 100) + '%'],
                ['Montaż', 'Stół wędkarski', 5, 6],
              ]
            : []),
          ['Wymiar', dims[dim]],
        ],
        ['Kolejny łup', 4, (idx + 1) % lists[dim][4].length],
      ];
    case 6:
      return [
        'Model z MCC',
        o.note,
        [
          ['Łowisko', o.habitat],
          ['Źródło', 'MerryChristmasCraft'],
          ['Poza', 'Spoczynkowa'],
          ['Model', o.id],
        ],
        ['Zobacz wędkę MCC', 1, 2],
      ];
    case 5: {
      if (o.shape === 'bench')
        return [
          'Stanowisko',
          o.note,
          [
            ['Podstawa', '1 × 1 blok'],
            ['Przepis', '4 świerkowe deski, 2 sztabki miedzi, 1 sztabka żelaza'],
            ['Odblokowanie', '3 gatunki z Overworldu'],
            ['Plan rozwoju', 'Progresja i zaklęcia', () => openWorkshop()],
            ['Ekwipunek', 'Ikony 16 × 16', showIcons],
          ],
          ['Modyfikuj wędkę', 5, 6],
        ];
      const next = [1, 0, 0, 4, 5, 3][idx];
      const part = upgrades[idx - 3];
      return [
        idx === 2 ? 'Tablica ścienna' : 'Przedmiot',
        o.note,
        [
          ['Materiał', o.material],
          ['Zastosowanie', o.use],
          ...(part
            ? [
                ['Za poziom', '+' + Math.round(part.rate * 100) + '%'],
                ['Montaż', 'Stół wędkarski', 5, 6],
              ]
            : []),
          ...(idx === 2 ? [['Wymiary', '3 × 2 bloki']] : [['Dostępność', 'Wszystkie wymiary']]),
        ],
        [
          ['Otwórz album', 'Zamknij album', 'Zobacz album', 'Zobacz haczyk', 'Zobacz kołowrotek', 'Zobacz żyłkę'][
            idx
          ],
          5,
          next,
        ],
      ];
    }
  }
}
function go(d, c, i = 0, filter = -1) {
  if ($('#dlg').open) $('#dlg').close();
  if (c === 6) d = 0;
  dim = d;
  cat = c;
  locationFilter = filter;
  document.body.style.setProperty('--a', accent[d]);
  Array.from($('#worlds').children).forEach((b, j) => press(b, d === j));
  Array.from($('#categories').children).forEach((b, j) => {
    press(b, c === j);
    b.lastChild.textContent = lists[d][j].length;
  });
  biome.hidden = c !== 0;

  biome.replaceChildren(
    new Option('Wszystkie biomy', '-1'),
    ...waters[d].map((w, j) => new Option(w, String(j))),
  );
  biome.value = String(filter);
  visible = lists[d][c].filter((o) => filter < 0 || o.locations.includes(filter));
  $('#list').replaceChildren();
  visible.forEach((o) => item(o, '#list', () => select(o.i)));
  select(visible.some((o) => o.i === i) ? i : visible[0].i);
}
function item(o, parent, onclick) {
  const b = button(parent, '', () => {
    onclick();
    if (matchMedia('(max-width:780px)').matches) $('#board').scrollIntoView({ block: 'start' });
  });
  b.className = 'item';
  b.append(thumb(o));
  const span = document.createElement('span');
  span.textContent = o.name;
  b.append(span);
  press(b, o === selected());
}
function select(i) {
  idx = i;
  const o = selected(),
    [label, desc, rows, [action, c, n, matches]] = describe(o);
  reset();
  $('#form').hidden = cat !== 0 && o !== starterRod;
  $('#asFish').textContent = o === starterRod ? 'W dłoni' : 'Bryła 3D';
  $('#asItem').textContent = o === starterRod ? 'Po rzucie' : 'Przedmiot';
  press($('#asItem'), o === starterRod ? showCast : showItem);
  press($('#asFish'), o === starterRod ? !showCast : !showItem);
  $('#name').textContent = o.name;
  $('#desc').textContent = desc;
  $('#skin').hidden =
    !['rod', 'float', 'mob', 'album', 'pages', 'board', 'bench'].includes(o.shape) && cat !== 0 && !o.icon;
  const slot = itemArt[o.id] ?? itemArt[o.shape];
  $('#sprite').hidden = !slot && !o.icon;
  if (slot || o.icon) {
    $('#sprite').src = slot ? textureCanvas(slot).toDataURL() : o.icon;
    $('#sprite').title = slot ? 'Ikona ekwipunku · 16 × 16' : 'Ikona z MerryChristmasCraft';
  }
  $('#art').setAttribute(
    'aria-label',
    o.name +
      ', model 3D. Przeciągnij lub użyj strzałek, aby obrócić. Plus i minus zmieniają powiększenie, zero przywraca widok.',
  );
  $('#code').textContent =
    (cat === 0 ? (o.icon ? 'MCC · ' : 'Nowy gatunek · ') : '') +
    pad(visible.indexOf(o) + 1) +
    ' / ' +
    pad(visible.length);
  $('#rarity').innerHTML = ic('gem') + label;
  $('#rarity').style.color = cat === 0 ? rareColor[o.r] : accent[dim];
  $('#details').replaceChildren();
  for (const [key, value, group, id] of rows) {
    const row = document.createElement('div');
    row.innerHTML = '<dt>' + key + '</dt><dd></dd>';
    $('#details').append(row);
    if (typeof group === 'function') button('#details div:last-child dd', value, () => group(o));
    else if (group == null) row.lastChild.textContent = value;
    else button('#details div:last-child dd', value, () => go(dim, group, id));
  }
  $('#related').innerHTML =
    ic(o.shape === 'bench' ? 'rod' : c === 0 ? 'fish' : c === 1 ? 'rod' : 'right') + action;
  $('#related').onclick = () => (matches ? sheet(o.name, [[dim, 0, matches]]) : go(dim, c, n));
  if (o.shape === 'bench') $('#related').onclick = openInventory;
  press($('#bench'), o.shape === 'bench');
  press($('#album'), cat === 5 && i < 2);
  press($('#records'), cat === 5 && i === 2);
  Array.from($('#list').children).forEach((b, j) => press(b, visible[j] === o));
  const row = $('#list'),
    cell = row.children[visible.indexOf(o)],
    l = cell.getBoundingClientRect().left - row.getBoundingClientRect().left;
  if (l < 0 || l + cell.offsetWidth > row.clientWidth)
    row.scrollLeft += l - (row.clientWidth - cell.offsetWidth) / 2;
  landscape();
}
function sheet(label, groups) {
  $('#modalTitle').textContent = label;
  $('#content').replaceChildren();
  groups.forEach(([d, c, objects], j) => {
    $('#content').insertAdjacentHTML(
      'beforeend',
      '<h3>' +
        (c === 5 ? '' : dims[d] + ' · ') +
        cats[c] +
        ' (' +
        objects.length +
        ')</h3><div class="sheet" id="group' +
        j +
        '"></div>',
    );
    for (const o of objects) item(o, '#group' + j, () => go(d, c, o.i));
  });
  $('#dlg').showModal();
  $('#dlg').scrollTop = 0;
}
function move(step) {
  select(visible[(visible.indexOf(selected()) + step + visible.length) % visible.length].i);
}
dims.forEach((v, i) => button('#worlds', cube(i) + v, () => go(i, cat === 6 ? 0 : cat, cat === 5 ? idx : 0)));
cats.forEach((v, i) =>
  button('#categories', v + '<small></small>', () => go(dim, i, i === 1 && dim === 0 ? starterRod.i : 0)),
);
biome.onchange = () => go(dim, 0, idx, +biome.value);
$('#bench').onclick = () => go(dim, 5, 6);
$('#album').onclick = () => go(dim, 5, 0);
$('#records').onclick = () => go(dim, 5, 2);
$('#sheet').onclick = () =>
  sheet(
    'Wszystkie modele',
    lists
      .flatMap((groups, d) => groups.slice(0, 5).map((g, c) => [d, c, g]))
      .concat([
        [dim, 5, gear],
        [0, 6, swimmers],
      ]),
  );
$('#close').onclick = () => $('#dlg').close();
$('#dlg').onclick = (e) => {
  if (e.target === $('#dlg')) $('#dlg').close();
};
$('#prev').onclick = () => move(-1);
$('#next').onclick = () => move(1);
document.addEventListener('keydown', (e) => {
  if ($('#dlg').open || $('#gameGui').open || e.target === biome) return;
  if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
    e.preventDefault();
    const step = e.key === 'ArrowLeft' ? -1 : 1;
    if (e.target === art) {
      dirty = true;
      yaw += (step * Math.PI) / 12;
    } else move(step);
    return;
  }
  if (e.target === art && ['+', '=', '-', '0', 'ArrowUp', 'ArrowDown'].includes(e.key)) {
    e.preventDefault();
    dirty = true;
    if (e.key === '0') reset();
    else if (e.key.startsWith('Arrow')) tilt = clamp(tilt + (e.key === 'ArrowUp' ? -0.1 : 0.1), -1.45, 1.45);
    else zoom = clamp(zoom * (e.key === '-' ? 0.9 : 1.1), 0.45, 2.4);
  }
});
press($('#asFish'), true);
$('#download').onclick = () => download();
$('#hint').innerHTML =
  ic('turn') +
  (matchMedia('(pointer:coarse)').matches
    ? 'Przeciągnij, aby obrócić'
    : 'Przeciągnij, aby obrócić &nbsp; • &nbsp; Kółko przybliża');
