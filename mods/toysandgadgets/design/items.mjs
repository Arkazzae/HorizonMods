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
    'PPM na ziemi zakłada lotnię. Naciśnij spację podczas spadania. S hamuje, Shift składa.',
    'Use on the ground to equip. Press jump while falling to open, back to brake and sneak to fold.',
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
    'Na lodzie W rozpędza, A i D skręcają, S hamuje. Puść W, żeby się ślizgać.',
    'On ice, move forward to push off, left or right to turn and back to brake. Release to glide.',
  ],
  [
    'slime_boots',
    'Buty slime',
    'Slime Boots',
    'Odbijają przy lądowaniu. Przytrzymaj Shift, żeby wylądować bez odbicia.',
    'Bounce on landing. Hold sneak to land without bouncing.',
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
