// The colours of the Storm Caves, from shadow to light. Rock and sand keep the colours of the game's desert. Only glass,
// a charge and the flower of the rain are cold.
import { GLASS, ROCKS } from './veins.mjs';

const named = (what, all) => Object.fromEntries(Object.entries(all).map(([k, v]) => [what + k, v]));
export const COMMON = {
  ...named('crack_', ROCKS),
  ...named('vein', GLASS),
  crust: '55402b 6e5439 8a6c4a a5865d bd9f72',
  // The scorched rim of the glass, in the colours of the rock around it.
  scorch_clay: '43241a 57301f 6d3f2b 85513a 9a6550',
  scorch_stone: '333335 454547 58585a 69696b 787878',
  scorch_slate: '1c1c20 27272b 333338 404045 4c4c52',
  glass: 'a59c84 c4bda4 dfdac5 f2efe0 ffffff',
  stem: '34402c 48583a 63774a 86995e acb97c',
  petal: '3c3f55 545974 737a99 99a2bd c4cadb eef0f6',
  husk: '4b4652 645e6a 837c86 a49ca3',
  warm: 'c08a4e e2b878 f8dfae fff4dc',
  bolt: 'b9771c e9ad2c ffdc5e fff6bd',
  pebble: '7a6654 968069 b29b80 cbb69a e0cfb4 f0e4cd',
  rose: '7d5a52 9d766a bd9585 d8b5a2 ecd2c0 f7e6d8',
  slit: '3a2f28 54453a',
  daisy: 'c9a83a f0d458 fff0a0 ffffff',
  redstone: '34100c 6a1912 b3271a e8432c ffa08a',
  dull: '4c463b 6a6354 8a826d a9a18a',
  copper: '7a3a22 9c4a2d c1613c e07c52 f7a47c',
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
