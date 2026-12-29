// The colours of the Hidden Oasis, from shadow to light. Dry things keep the colours of the game's sand, and everything
// that lives is green, turquoise or the magenta of prickly pears.
export const COMMON = {
  sand: 'b99f6b c6ae71 d1ba8a dacfa3 e3dbb0 e7e4bb',
  wet: '78613c 8a724a 9b8259 ab9269 bba47c',
  crust: '55402b 6e5439 8a6c4a a5865d bd9f72',
  glass: 'a59c84 c4bda4 dfdac5 f2efe0 ffffff',
  frond: '2b4a1f 3c6428 508034 6a9a42 8cb757 b4d47b',
  pear: '2f4f1c 41691f 527d26 649832 7fb14a a5cc6c',
  spine: 'c9b98a f0e6c0',
  fruit: '6f1540 9c2354 c43c6c e2658a f59bb0',
  reed: '35602c 4a7d38 659a49 88b85f b2d684 d9ecae',
  petal: 'a99fc4 cbc4de e6e2f1 f8f6fd ffffff',
  husk: '7a4a4a a56a5c cc9478',
  heart: 'b98a2c e6bf4c fdeb95',
};

/** Fulgurite at every hour of the day: the glass from shadow to light, how much the model glows, and the light of a lamp. Crops need 8 to stay in the ground at night. */
export const GLOW = {
  night: { ramp: '2c4890 4468bc 6c94e4 98bcfc c8e0ff', emission: 7, light: 8 },
  low: { ramp: '84405c ac5058 d87058 f0946c fcc09c', emission: 9, light: 9 },
  storm: { ramp: '5c6c80 7c8c9c a4b0bc c8d0d8 eef2f6', emission: 9, light: 10 },
  dusk: { ramp: 'b04c24 d06c2c ee903c fcb45c ffdc9c', emission: 11, light: 11 },
  high: { ramp: 'c47428 e09434 f8b44c fcd074 ffecb0', emission: 13, light: 13 },
  day: { ramp: 'cc8c2c e8ac3c fcc854 ffde80 fff4c4', emission: 15, light: 15 },
  flash: { ramp: 'b8d0ff d4e2ff ecf2ff ffffff ffffff', emission: 15, light: 15 },
};
/** The colour of the light that falls out of an open end, and how much of it one sees in the middle, of 255. */
export const BEAM = { night: [0x86a8ea, 26], low: [0xe08868, 26], storm: [0xb8c4d0, 18], dusk: [0xf4a860, 34], high: [0xfcd080, 36], day: [0xffe4a0, 38], flash: [0xf0f6ff, 90] };
