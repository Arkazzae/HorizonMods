// Configuration preview only. All material totals count one complete build from level 0.
const workshop = { stage: 1, rod: lists[0][1][1], levels: [1, 0, 0], place: 0, lure: -1 };
function openWorkshop(rod) {
  const state = workshop;
  const spells = (state.spells ??= {});
  function choose(item) {
    state.rod = item;
    const plan = planFor(item);
    state.place = plan.bonus.where?.[0] ?? plan.places[0];
    state.lure = -1;
  }
  if (rod) {
    state.stage = Math.max(state.stage, planFor(rod).stage);
    choose(rod);
  }
  $('#modalTitle').textContent = 'Warsztat wędkarski';
  $('#content').innerHTML = `<section id="workshop">
   <div id="steps"></div>
   <div class="gui-jump"><div id="unlock"></div><button id="gameView">Otwórz stół</button></div>
   <div class="workgrid">
    <div>
      <label>Wędka<select id="blank"></select></label>
      <div id="rig"></div>
      <div id="recipe"></div>
      <div class="waters"><label>Biom<select id="spot"></select></label><label>Przynęta<select id="lure"></select></label></div>
      <div id="timing"></div>
    </div>
    <div>
     <div class="budget"><b id="used"></b><span id="sockets"></span><button id="clearParts">Zdejmij części</button></div>
     <div id="parts"></div>
     <div class="bill"><b>Materiały na części od zera</b><div id="bill"></div></div>
    </div>
   </div>
   <details id="magic"><summary>Zaklęcia · 5 klasycznych i 2 nowe</summary>
     <div class="enchant-grid">
       <label>Przynęta<select id="magicLure"></select></label>
       <label>Morska fortuna<select id="luck"></select></label>
       <label>Nowe zaklęcie<select id="special"><option value="">Brak</option><option value="album">Wyławianie I</option><option value="trophy">Trofeista I</option></select></label>
       <label id="targetLabel">Brakujący wpis<select id="target"></select></label>
     </div>
     <p id="effects" aria-live="polite"></p>
     <p>Przynęta skraca oczekiwanie o 8% na poziom, do średnio 1,80 s. Morska fortuna przenosi 0,5 punktu procentowego na poziom ze zwykłych materiałów na skarby.</p>
     <p>Niezniszczalność III, Naprawa I i Klątwa znikania działają jak w grze. Nie zajmują miejsc na części. Przy zmianie kija zachowujesz zaklęcia.</p>
     <p>Propozycje z albumu można nałożyć w kowadle. Po 7 gatunkach z Overworldu dostajesz Wyławianie I, po 3 kolejnych z Netheru Trofeistę I. Wybierz jedno z nich na wędkę.</p>
   </details>
   <details id="chances"><summary>Szanse połowu i zasady montażu</summary>
     <div id="odds"></div>
     <p>Przynęta skraca oczekiwanie o 45% i podwaja wagę pasujących ryb. Łupy zachowują 20%. Jedna porcja wystarcza na jeden zarzut. Połów bez przynęty jest zawsze możliwy.</p>
     <p>Każdy poziom zajmuje jedno miejsce. Żyłka i haczyk zyskują po 22% za poziom, kołowrotek 8%. Metale w kosztach części liczymy w sztabkach. Moduły możesz przekładać między kijami. Złożenie wyższego poziomu zużywa poprzedni. Koszt wędki i stołu liczysz osobno. Spławik powstaje razem z kijem.</p>
     <p>Album liczy różne gatunki w każdym wymiarze, a wcześniejsze wymagania pozostają w mocy. Po skompletowaniu 24 wpisów odblokujesz złoty podpis na tablicy rekordów.</p>
   </details>
 </section>`;
  for (const selector of ['#magicLure', '#luck'])
    ['Brak', 'I', 'II', 'III'].forEach((label, i) => $(selector).add(new Option(label, i)));
  for (const selector of ['#magicLure', '#luck', '#special', '#target']) $(selector).onchange = refresh;
  $('#gameView').onclick = () => {
    $('#dlg').close();
    openInventory();
  };
  for (const name of ['magicLure', 'luck', 'special']) if (spells[name]) $('#' + name).value = spells[name];
  const format = (n, unit = ' s') =>
    n.toLocaleString('pl-PL', { minimumFractionDigits: unit === '%' ? 0 : 2, maximumFractionDigits: 2 }) + unit;
  const bill = (cost) =>
    Object.entries(cost)
      .map(([k, n]) => n + ' × ' + k.toLowerCase())
      .join(' · ');
  const total = () => state.levels.reduce((a, b) => a + b, 0);
  function refresh() {
    const step = stages[state.stage];
    const { d, perk, cost, stage } = planFor(state.rod);
    const special = $('#special');
    special.options[1].disabled = state.stage < 2;
    special.options[2].disabled = state.stage < 3;
    if (special.selectedOptions[0].disabled) special.value = '';
    const picker = $('#target'),
      prior = picker.value || spells.target;
    const candidates = fish[d].filter((f) => f.locations.includes(state.place));
    picker.replaceChildren(...candidates.map((f) => new Option(f.name, f.id)));
    if (candidates.some((f) => f.id === prior)) picker.value = prior;
    const album = special.value === 'album';
    for (const name of ['magicLure', 'luck', 'special', 'target']) spells[name] = $('#' + name).value;
    $('#targetLabel').hidden = !album;
    const [, , , book, treasure] = treasureTable(d, +$('#luck').value);
    const detail = album
      ? 'Wyławianie · wybrany gatunek ma wagę ×1,5 do pierwszego wpisu.'
      : special.value === 'trophy'
        ? 'Trofeista · 25% szans na drugi pomiar. Zostaje dłuższy okaz w granicach gatunku.'
        : '';
    const { stats, wait, strike } = rodStats(
      state.rod,
      state.levels,
      state.place,
      state.lure >= 0,
      +$('#magicLure').value,
    );
    $('#effects').textContent =
      [
        'Branie ' + format(wait),
        book[0] + ' ' + format(book[1], '%'),
        treasure[0] + ' ' + format(treasure[1], '%'),
      ].join(' · ') +
      '. ' +
      detail;
    $('#used').textContent = 'Montaż ' + total() + ' / ' + step.cap;
    $('#sockets').innerHTML = Array.from(
      { length: step.cap },
      (_, j) => '<i' + (j < total() ? ' class="filled"' : '') + '></i>',
    ).join('');
    $('#clearParts').disabled = total() === 0;
    $('#rig').replaceChildren(thumb(state.rod));
    const text = document.createElement('span');
    text.textContent = perk;
    $('#rig').append(text);
    $('#recipe').textContent = (stage === 0 ? 'Crafting · ' : 'Wędka startowa + ') + cost;
    $('#timing').textContent = 'Śr. czas do brania ' + format(wait) + ' · Zacięcie ' + format(strike);
    upgrades.forEach((part, i) => {
      const n = state.levels[i];
      const row = $('#part' + i);
      row.querySelector('output').textContent = n;
      row.querySelector('.effect').textContent = part.label + ' · ' + format(stats[i], part.unit);
      row.querySelector('small').textContent =
        n === 3
          ? 'Najwyższy poziom'
          : n === step.max
            ? 'Kolejny poziom od etapu „' + stages[stages.findIndex((s) => s.max > n)].name + '”'
            : 'Poz. ' + (n + 1) + ' · ' + bill(part.cost[n]);
      row.querySelector('.less').disabled = !n;
      row.querySelector('.more').disabled = n === step.max || total() === step.cap;
    });
    $('#bill').textContent = bill(buildCost(state.levels)) || 'Brak zamontowanych części';
    $('#odds').replaceChildren();
    for (const [name, chance] of catchTable(d, state.place, state.lure, album ? picker.value : undefined)) {
      const row = document.createElement('div');
      row.innerHTML =
        '<span>' +
        name +
        '</span><div><i style="width:' +
        chance +
        '%"></i></div><b>' +
        format(chance, '%') +
        '</b>';
      $('#odds').append(row);
    }
  }
  function populate() {
    const { d, places } = planFor(state.rod);
    $('#spot').replaceChildren(...places.map((i) => new Option(waters[d][i], i)));
    $('#spot').value = state.place;
    $('#lure').replaceChildren(
      new Option('Bez przynęty', -1),
      ...lists[d][3].map((o, i) => new Option(o.name, i)),
    );
    $('#lure').value = state.lure;
    refresh();
  }
  function rebuild() {
    const step = stages[state.stage];
    const options = lists.flatMap((group) => group[1]).filter((item) => planFor(item).stage <= state.stage);
    $('#blank').replaceChildren(
      ...options.map((item) => new Option(item.name + ' · ' + dims[planFor(item).d], item.id)),
    );
    $('#blank').value = state.rod.id;
    $('#blank').onchange = (e) => {
      choose(options.find((o) => o.id === e.target.value));
      populate();
    };
    Array.from($('#steps').children).forEach((el, i) => press(el, i === state.stage));
    const names = options.filter((item) => planFor(item).stage === state.stage).map((item) => item.name);
    $('#unlock').textContent =
      step.gate +
      (state.stage === 4 ? ' (węgorz i koi)' : '') +
      '  •  ' +
      (step.max ? 'Części do poz. ' + step.max : 'Bez części') +
      '  •  ' +
      names.join(', ');
    populate();
  }
  stages.forEach((s, i) =>
    button('#steps', '<span>0' + (i + 1) + '</span>' + s.name, () => {
      state.stage = i;
      const [d, n] = s.rod;
      choose(lists[d][1][n]);
      state.levels = state.levels.map((n) => Math.min(n, s.max));
      while (total() > s.cap) state.levels[state.levels.lastIndexOf(Math.max(...state.levels))]--;
      rebuild();
    }),
  );
  upgrades.forEach((part, i) => {
    const row = document.createElement('div');
    row.id = 'part' + i;
    const icon = textureCanvas(itemArt[gear[3 + i].shape]);
    row.innerHTML =
      '<div><b>' +
      part.name +
      '</b><div class="effect"></div><small></small></div><div class="controls"><button class="less" aria-label="' +
      part.name +
      ' −">−</button><output></output><button class="more" aria-label="' +
      part.name +
      ' +">+</button></div>';
    row.prepend(icon);
    for (const dir of [-1, 1])
      row.querySelector(dir === 1 ? '.more' : '.less').onclick = () => {
        const next = state.levels.slice();
        next[i] += dir;
        if (validBuild(state.stage, state.rod, next)) {
          state.levels = next;
          refresh();
        }
      };
    $('#parts').append(row);
  });
  $('#spot').onchange = (e) => {
    state.place = +e.target.value;
    refresh();
  };
  $('#lure').onchange = (e) => {
    state.lure = +e.target.value;
    refresh();
  };
  $('#clearParts').onclick = () => {
    state.levels = [0, 0, 0];
    refresh();
  };
  rebuild();
  if (location.hash === '#enchants') $('#magic').open = true;
  $('#dlg').showModal();
  $('#dlg').scrollTop = 0;
}
