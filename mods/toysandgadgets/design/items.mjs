const rows = [
  [
    'grappling_hook',
    'Hak z liną',
    'Grappling Hook',
    'PPM wystrzeliwuje i zwija linę. Shift ją wydłuża, LPM puszcza, spacja wybija.',
    'Use to fire and reel in. Sneak to pay out, attack to release, jump to launch.',
  ],
  [
    'chain_grappling_hook',
    'Hak na łańcuchu',
    'Chain Grappling Hook',
    'Zasięg 40 bloków. Przytrzymaj PPM, żeby zwinąć łańcuch.',
    '40-block reach. Hold use to reel in the chain.',
  ],
  [
    'snow_launcher',
    'Śnieżkomiot',
    'Snow Launcher',
    'Przytrzymaj PPM. Zużywa zwykłe śnieżki.',
    'Hold use to fire snowballs from your inventory.',
  ],
  [
    'glider',
    'Lotnia',
    'Glider',
    'PPM w powietrzu otwiera lotnię. S hamuje, Shift składa.',
    'Use in midair to open. Move backwards to brake, sneak to fold.',
  ],
  [
    'hand_sonar',
    'Ręczny sonar',
    'Handheld Sonar',
    'PPM podświetla stworzenia przez ściany na 10 sekund.',
    'Use to highlight creatures through walls for 10 seconds.',
  ],
  [
    'ice_skates',
    'Łyżwy',
    'Ice Skates',
    'Załóż na stopy. Szybciej na lodzie, wolniej na lądzie.',
    'Equip on your feet. Faster on ice, slower on land.',
  ],
  [
    'slime_boots',
    'Buty slime',
    'Slime Boots',
    'Załóż na stopy, żeby odbijać się po upadku.',
    'Equip on your feet to bounce on landing.',
  ],
  [
    'musket',
    'Muszkiet',
    'Musket',
    'PPM strzela. Zużywa proch i samorodek żelaza.',
    'Use to fire. Consumes gunpowder and an iron nugget.',
  ],
];
export const items = rows.map(([id, name, en, tip, tipEn]) => ({
  id,
  name,
  en,
  tip,
  tipEn,
}));
export const footwear = ['ice_skates', 'slime_boots'];
