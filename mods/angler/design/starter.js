// One sheet for the replacement fishing rod. The two item models share the
// shaft, while the game renders the line and bobber itself after casting.
const starterTiles = {
  willow: [
    ...[
      '3211532143211532',
      '4311532143221532',
      '4311532143221532',
      '4321532143221532',
      '4321532143211532',
      '4321532143211532',
      '4311532143211532',
      '4311532143211532',
      '8888777788887777',
      '7777666677776666',
      '6666555566665555',
      '5555444455554444',
      '9999aaaabbbbcccc',
      'ddddeeeeffff0000',
      '9999bbbbddddeeee',
      '0011223344556677',
    ].join(''),
  ].map(
    (t) =>
      '#' +
      '241920 432919 694021 99632e c58b45 985836 c88445 eaa961 ffda8a 373240 687180 a8b0bc e4e7e3 b62723 f44736 fff5dd'.split(
        ' ',
      )[parseInt(t, 16)],
  ),
};
function starterModel(cast) {
  const elements = [];
  function box(x, y, z, w, h, d, uv, tilt = false) {
    const el = { from: [x, y, z], to: [x + w, y + h, z + d], faces: {} };
    for (const dir of ['north', 'south', 'east', 'west', 'up', 'down'])
      el.faces[dir] = { texture: '#willow', uv };
    if (tilt) el.rotation = { origin: [-1, -1, 8], axis: 'z', angle: -45 };
    elements.push(el);
  }
  const shade = (u, v) => [u, v, u + 1, v + 1];
  const wrap = [0, 8, 2, 12],
    wood = [0, 0, 3, 8],
    dark = shade(12, 13),
    red = shade(0, 13),
    white = shade(8, 13),
    steel = shade(8, 12);
  const pole = (y, l, w, uv) => box(-1 - w / 2, y - 1, 8 - w / 2, w, l, w, uv, true);
  pole(1, 6, 2.2, wood);
  pole(0, 1, 2.45, shade(1, 0));
  pole(1.2, 1.2, 2.38, wrap);
  pole(5.3, 1.72, 2.45, wrap);
  pole(7, 9.2, 1.6, [4, 0, 7, 8]);
  pole(17.45, 7.15, 1.14, [8, 0, 11, 8]);
  pole(16.2, 1.25, 1.92, wrap);
  pole(24.6, 1.4, 1.44, white);
  // Small hand winder attached to the grip.
  box(-0.1, 2.8, 7.37, 1.2, 1.05, 1.25, shade(0, 12), true);
  box(0.7, 1.85, 7.25, 1.65, 3, 1.5, shade(1, 0), true);
  box(0.6, 2.35, 7.1, 1.85, 2, 1.8, [0, 8, 1, 11], true);
  box(1.36, 3.8, 7.85, 0.25, 20.4, 0.3, dark, true);
  for (const y of [8, 15.4, 23.7]) box(-0.52, y, 7.65, 2.2, 0.53, 0.7, shade(4, 12), true);
  if (!cast) {
    const x = -1 + (24 + 2.5) * Math.SQRT1_2;
    box(x - 0.17, 7.7, 7.82, 0.34, -1 + 21.5 * Math.SQRT1_2 - 7.7, 0.36, dark);
    box(x - 0.3, 9.3, 7.7, 0.6, 1, 0.6, red);
    box(x - 1.08, 8.25, 6.92, 2.16, 1.05, 2.16, shade(4, 13));
    box(x - 1.08, 7.3, 6.92, 2.16, 0.95, 2.16, white);
    box(x - 0.32, 6.45, 7.68, 0.64, 0.85, 0.64, dark);
    box(x - 0.15, 3.2, 7.84, 0.3, 3.25, 0.32, dark);
    box(x - 0.4, 1, 7.65, 0.8, 2.4, 0.7, steel);
    box(x - 2.2, 0.35, 7.65, 2.6, 0.68, 0.7, shade(4, 12));
    box(x - 2.85, 1, 7.65, 0.8, 1.75, 0.7, steel);
    box(x - 2.05, 2, 7.65, 0.55, 0.55, 0.7, shade(12, 12));
  }
  return {
    textures: { willow: 'angler:item/willow', particle: '#willow' },
    gui_light: 'front',
    display: {
      gui: { rotation: [0, 0, 0], scale: [0.73, 0.73, 0.73] },
      ground: { translation: [0, 2, 0], scale: [0.47, 0.47, 0.47] },
      fixed: { scale: [0.75, 0.75, 0.75] },
      firstperson_righthand: { rotation: [0, -90, 25], translation: [1, 3, 1], scale: [0.68, 0.68, 0.68] },
      firstperson_lefthand: { rotation: [0, 90, -25], translation: [1, 3, 1], scale: [0.68, 0.68, 0.68] },
      thirdperson_righthand: { rotation: [0, -90, 40], translation: [0, 6, 1], scale: [0.8, 0.8, 0.8] },
      thirdperson_lefthand: { rotation: [0, 90, -40], translation: [0, 6, 1], scale: [0.8, 0.8, 0.8] },
    },
    elements,
  };
}
const starterForms = [starterModel(false), starterModel(true)];
