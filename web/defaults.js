// Canonical layout for both the offline editor and the native pack.
(() => {
  const button = (id, label, en, x, y, w = 134, h = 20, color = '#e31a2944', text = '#f2f7ff', size = 1) => ({
    id,
    label,
    en,
    x,
    y,
    w,
    h,
    color,
    text,
    size,
    visible: true,
  });
  const heading = (name, en, top) =>
    button('heading', name, en, 125, top, 230, 33, '#00000000', '#fff9ec', 3);
  const primary = ['#9beddb', '#143338'];
  globalThis.frostDefaults = {
    version: 1,
    winter: true,
    snow: 135,
    push: 42,
    blur: 6,
    background: '#151e42',
    landscape: true,
    title: [
      heading('HORIZON', 'HORIZON', 28),
      button('subtitle', 'KRAINA PÓŁNOCY', 'NORTHERN LANDS', 145, 62, 190, 14, '#00000000', '#ffdfb6', 1),
      button('worlds', 'Graj solo', 'Singleplayer', 173, 91, 134, 22, ...primary),
      button('servers', 'Wielu graczy', 'Multiplayer', 173, 118),
      button('create', 'Nowy świat', 'Create world', 173, 143),
      button('options', 'Opcje', 'Options', 173, 168, 65),
      button('mods', 'Mody', 'Mods', 242, 168, 65),
      button('quit', 'Wyjdź', 'Quit game', 173, 193),
      { ...button('vanilla', 'Menu gry', 'Original menu', 377, 239, 94), visible: false },
    ],
    pause: [
      heading('Pauza', 'Paused', 50),
      button('resume', 'Wróć do gry', 'Resume', 173, 104, 134, 22, ...primary),
      button('vanilla', 'Menu gry', 'Original menu', 173, 131),
      button('disconnect', 'Opuść świat', 'Leave world', 173, 156),
    ],
    hud: [
      button('chat', 'Czat', 'Chat', 0, 192, 200, 38),
      button('boss', 'Boss', 'Boss', 149, 2, 182, 15),
      {
        ...button('coords', 'X 128  Y 64  Z -29', 'X 128  Y 64  Z -29', 8, 8, 121, 16, '#99132234'),
        visible: false,
      },
      { ...button('clock', '12:00', '12:00', 423, 8, 49, 16, '#99132234'), visible: false },
    ],
  };
})();

// Menu layouts share their schema with older winter projects. Newly exported
// Vanilla projects defer unedited screens to the running game.
(() => {
  const button = (id, x, y, w = 200, h = 20) => ({
    id,
    x,
    y,
    w,
    h,
    visible: true,
    text: '#ffffff',
    color: '#808080',
    size: 1,
    en: words[id][0],
    label: words[id][1],
    translations: Object.fromEntries(
      ['de_de', 'fr_fr', 'es_es', 'ja_jp'].map((code, i) => [code, words[id][i + 2]]),
    ),
    game_label: !['vanilla', 'mods', 'submenu'].includes(id),
  });
  const title = (id, en, y, h, size) => ({
    id,
    en,
    label: en,
    x: 100,
    y,
    w: 280,
    h,
    size,
    visible: true,
    text: '#ffffff',
    color: '#00000000',
  });
  const words = {
    worlds: ['Singleplayer', 'Tryb jednoosobowy', 'Einzelspieler', 'Solo', 'Un jugador', 'シングルプレイ'],
    servers: [
      'Multiplayer',
      'Tryb wieloosobowy',
      'Mehrspieler',
      'Multijoueur',
      'Multijugador',
      'マルチプレイ',
    ],
    options: ['Options...', 'Ustawienia...', 'Optionen...', 'Options...', 'Opciones...', '設定...'],
    vanilla: ['Original menu', 'Menu gry', 'Originalmenü', 'Menu original', 'Menú original', '元のメニュー'],
    mods: ['Mods', 'Mody', 'Mods', 'Mods', 'Mods', 'Mod'],
    submenu: ['More...', 'Więcej...', 'Mehr...', 'Plus...', 'Más...', 'その他...'],
    quit: ['Quit Game', 'Wyjdź z gry', 'Spiel beenden', 'Quitter le jeu', 'Salir del juego', 'ゲームを終了'],
    create: [
      'Create New World',
      'Stwórz nowy świat',
      'Neue Welt erstellen',
      'Créer un monde',
      'Crear un mundo',
      'ワールド新規作成',
    ],
    back: ['Back', 'Wstecz', 'Zurück', 'Retour', 'Volver', '戻る'],
    resume: [
      'Back to Game',
      'Powrót do gry',
      'Zurück zum Spiel',
      'Reprendre la partie',
      'Volver al juego',
      'ゲームに戻る',
    ],
    disconnect: [
      'Save and Quit to Title',
      'Zapisz i wyjdź do menu',
      'Speichern und zurück zum Hauptmenü',
      'Sauvegarder et quitter',
      'Guardar y salir al menú',
      'セーブしてタイトルへ戻る',
    ],
    heading: ['Game Menu', 'Menu gry', 'Spielmenü', 'Menu du jeu', 'Menú del juego', 'ゲームメニュー'],
  };
  globalThis.frostWords = words;
  const submenu = [
    { ...button('submenu', 140, 44), id: 'heading', size: 2, color: '#00000000' },
    button('create', 140, 95),
    button('mods', 140, 119),
    button('options', 140, 143),
    button('back', 140, 191),
  ];
  const link = { ...button('submenu', 182, 220, 116), visible: false };
  const winter = globalThis.frostDefaults;
  Object.assign(winter, {
    classic: false,
    stock: false,
    stock_pause: false,
    panorama: false,
    submenu,
    video: 0,
    images: 0,
    click: false,
    hover: false,
    volume: 50,
  });
  winter.title.push(link);
  globalThis.vanillaDefaults = {
    ...structuredClone(winter),
    classic: true,
    stock: true,
    stock_pause: true,
    panorama: true,
    winter: false,
    landscape: false,
    title: [
      title('heading', 'Minecraft', 23, 46, 4),
      title('subtitle', 'RUST EDITION', 65, 15, 1.3),
      {
        ...title('splash-main', 'Hello, world!', 47, 26, 1.4),
        x: 304,
        w: 144,
        game_splash: true,
        motion: true,
        text: '#ffff55',
      },
      button('worlds', 140, 95),
      button('servers', 140, 119),
      button('vanilla', 140, 143),
      button('mods', 140, 167),
      { ...link, x: 190, y: 191, w: 100 },
      button('options', 140, 216, 98),
      button('quit', 242, 216, 98),
      { ...button('create', 140, 191), visible: false },
    ],
    pause: [
      { ...button('heading', 140, 32), color: '#00000000' },
      button('resume', 140, 94),
      button('vanilla', 140, 118),
      button('disconnect', 140, 166),
    ],
  };
})();
