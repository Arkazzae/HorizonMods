function textureCanvas(colors, width = 16, height = 16) {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext('2d');
  colors.forEach((c, i) => {
    if (c) rect(ctx, i % width, Math.floor(i / width), 1, 1, c);
  });
  return canvas;
}
$('#skin').onclick = () => {
  const o = selected();
  $('#modalTitle').textContent = o.name + ' · tekstury 16 × 16';
  const container = $('#content');
  container.innerHTML =
    '<p>Kliknij teksturę, aby pobrać PNG w oryginalnym rozmiarze.</p><div class="tiles"></div>';
  for (const [name, colors] of Object.entries(materialTiles(o))) {
    const canvas = textureCanvas(colors);
    const link = document.createElement('a');
    link.download = name + '.png';
    link.href = canvas.toDataURL();
    link.append(canvas, name);
    $('.tiles').append(link);
  }
  $('#dlg').showModal();
  $('#dlg').scrollTop = 0;
};

function showFishingHud() {
  $('#modalTitle').textContent = 'Tekstury minigry';
  const content = $('#content');
  content.innerHTML =
    '<div class="hud-tools"><label><input id="example" type="checkbox" checked /> Pokaż przykładowy połów</label><span>PNG · 300 × 94 px</span></div><div id="panels"></div>';
  for (const [d, [id, label]] of fishingScenes.entries()) {
    const layers = fishingHud(d),
      row = document.createElement('section');
    const heading = document.createElement('h3');
    heading.textContent = label;
    const images = {};
    const downloads = document.createElement('div');
    for (const [key, name] of Object.entries({
      preview: 'Podgląd',
      background: 'Tło',
      border: 'Rama',
      action: 'Połów',
    })) {
      const canvas = textureCanvas(layers[key], 300, 94);
      images[key] = canvas;
      const link = document.createElement('a');
      link.href = canvas.toDataURL();
      link.download = id + '_' + key + '.png';
      link.textContent = name;
      link.setAttribute('aria-label', 'Pobierz PNG · ' + label + ' · ' + name);
      downloads.append(link);
    }
    const panel = document.createElement('canvas');
    panel.width = 300;
    panel.height = 94;
    panel.setAttribute('aria-label', label);
    function paint() {
      const g = panel.getContext('2d');
      g.clearRect(0, 0, 300, 94);
      for (const key of ['background', 'border', 'action'])
        if (key !== 'action' || $('#example').checked) g.drawImage(images[key], 0, 0);
    }
    row.append(heading, panel, downloads);
    $('#panels').append(row);
    $('#example').addEventListener('change', paint);
    paint();
  }
  $('#dlg').showModal();
  $('#dlg').scrollTop = 0;
}
$('#hud').onclick = showFishingHud;

for (const [id, key] of [
  ['bench', 'bench'],
  ['hud', bobbers[0][0].id],
  ['album', 'album'],
  ['records', 'trophy'],
])
  $('#' + id + ' img').src = textureCanvas(itemArt[key]).toDataURL();

function showIcons() {
  $('#modalTitle').textContent = 'Ikony ekwipunku · 16 × 16';
  const content = $('#content');
  content.innerHTML = '<p>Kliknij ikonę, aby pobrać PNG z przezroczystym tłem.</p>';
  const entries = [
    ['Wędki', [starterRod, ...lists.flatMap((g) => g[1]).filter((r) => r !== starterRod)]],
    [
      'Akcesoria i skróty',
      [
        ...gear.slice(3, 6),
        { id: 'bait', name: bait[0][0][0] },
        gear[0],
        gear[6],
        ...bobbers.flat(),
        gear[2],
        { id: 'trophy', name: 'Rekordy' },
      ],
    ],
    ['Ryby', fish.flat()],
  ];
  for (const [title, group] of entries) {
    const row = document.createElement('div'),
      label = document.createElement('h3');
    label.textContent = title;
    row.className = 'icon-grid';
    for (const { id, name } of group) {
      const canvas = textureCanvas(itemArt[id]);
      const link = document.createElement('a');
      link.download = id + '.png';
      link.href = canvas.toDataURL();
      link.append(canvas, name);
      row.append(link);
    }
    content.append(label, row);
  }
  $('#dlg').showModal();
  $('#dlg').scrollTop = 0;
}
