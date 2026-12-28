// Canonical layout for both the offline editor and the native pack.
(() => {
  const hudRow = (id, label, en, x, y, w = 134, h = 20, color = '#e31a2944', text = '#f2f7ff', size = 1) => ({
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
  const shared = {
    hud: [
      hudRow('chat', 'Czat', 'Chat', 0, 192, 200, 38),
      hudRow('boss', 'Boss', 'Boss', 149, 2, 182, 15),
      {
        ...hudRow('coords', 'X 128  Y 64  Z -29', 'X 128  Y 64  Z -29', 8, 8, 121, 16, '#99132234'),
        visible: false,
      },
      { ...hudRow('clock', '12:00', '12:00', 423, 8, 49, 16, '#99132234'), visible: false },
    ],
  };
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
    realms: Array(6).fill('Minecraft Realms'),
    friends: ['Friends', 'Znajomi', 'Freunde', 'Amis', 'Amigos', 'フレンド'],
    language: ['Language', 'Język', 'Sprache', 'Langue', 'Idioma', '言語'],
    accessibility: [
      'Accessibility',
      'Dostępność',
      'Barrierefreiheit',
      'Accessibilité',
      'Accesibilidad',
      'アクセシビリティ',
    ],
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
  globalThis.vanillaDefaults = {
    ...shared,
    version: 1,
    snow: 135,
    push: 42,
    blur: 6,
    background: '#151e42',
    submenu,
    video: 0,
    images: 0,
    click: false,
    hover: false,
    volume: 50,
    classic: true,
    java_title: true,
    alpine: false,
    stock: true,
    stock_pause: true,
    panorama: true,
    winter: false,
    landscape: false,
    title: [
      { ...title('heading', 'Minecraft', 30, 44, 4), x: 112, w: 256 },
      { ...title('subtitle', 'JAVA EDITION', 67, 14, 1.3), x: 176, w: 128 },
      {
        ...title('splash-main', 'Hello, world!', 47, 34, 1.4),
        x: 290,
        w: 150,
        game_splash: true,
        motion: true,
        text: '#ffff55',
      },
      button('worlds', 140, 115),
      button('servers', 140, 139),
      button('realms', 140, 163),
      ...['friends', 'language', 'accessibility'].map((id, i) => ({
        ...button(id, 206 + i * 24, 187, 20),
        en: '',
        label: '',
        translations: {},
        game_label: false,
      })),
      { ...title('version', 'Minecraft 26.3', 260, 9, 1), x: 2, w: 72, game_label: true },
      {
        ...title('copyright', 'Copyright Mojang AB. Do not distribute!', 260, 9, 1),
        x: 282,
        w: 196,
        game_label: true,
      },
      { ...button('mods', 350, 115, 98), visible: false },
      { ...link, x: 348, y: 187, w: 100 },
      button('options', 140, 211, 98),
      button('quit', 242, 211, 98),
      { ...button('create', 140, 235), visible: false },
    ],
    pause: [
      { ...button('heading', 140, 32), color: '#00000000' },
      button('resume', 140, 94),
      button('vanilla', 140, 118),
      button('disconnect', 140, 166),
    ],
  };
})();

// A self-contained, editable preset with its own artwork and captions.
(() => {
  const layout = structuredClone(globalThis.vanillaDefaults);
  Object.assign(layout, { alpine: true, java_title: false, stock: false });
  const update = (id, en, label = en, extra = {}) =>
    Object.assign(
      layout.title.find((w) => w.id === id),
      { en, label, game_label: false, ...extra },
    );
  update('heading', 'FROST UI');
  update('subtitle', 'ALPINE EDITION', 'ALPINE EDITION', { y: 74 });
  update('splash-main', 'Above the clouds!', 'Ponad chmurami!', {
    game_splash: false,
    size: 1.55,
    x: 307,
    y: 56,
  });
  update('version', 'Frost UI 0.1.0', 'Frost UI 0.1.0', { w: 84 });
  update('copyright', 'Alpine Edition', 'Edycja alpejska', { x: 373, w: 105 });
  globalThis.alpineDefaults = layout;
})();
