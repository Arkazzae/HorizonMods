// One texel grid shared by the worn pieces, the item pair and the 3D catalog.
export function box(material, x, y, z, w, h, d) {
  const faces = [
    [d, h],
    [d, h],
    [w, d],
    [w, d],
    [w, h],
    [w, h],
  ].map(([u, v]) => ['block/' + material, [0, 0, Math.min(16, u), Math.min(16, v)], 0]);
  return [[x, y, z], [x + w, y + h, z + d], null, faces];
}
export function boot(slime) {
  const boxes = [];
  function add(tex, x, y, z, w, h, d) {
    boxes.push(box(tex, 8 + x - w / 2, y, 8 + z - d / 2, w, h, d));
  }
  if (slime) {
    add('gel_dark', 0, 0, 0.5, 4.7, 0.76, 5.75);
    add('gel', 0, 0.76, 0.5, 4.6, 2.4, 5.65);
    add('gel', 0, 3.16, 0, 4.5, 2.5, 4.55);
    add('gel_light', 0, 5.15, 0, 4.78, 1.08, 4.82);
    add('gel_dark', 0, 6.23, 0, 3.85, 0.02, 3.85);
    for (const x of [-1.12, 1.12]) {
      add('gel_eye', x, 1.89, 3.35, 0.76, 0.81, 0.11);
      add('gel_light', x + 0.18, 2.38, 3.42, 0.25, 0.25, 0.06);
    }
    add('gel_dark', 0, 1.33, 3.35, 0.62, 0.48, 0.12);
    for (const side of [-1, 1]) {
      add('gel_light', side * 2.28, 1.16, 1.55, 0.14, 0.67, 0.67);
      add('gel_light', side * 2.25, 3.43, -1.23, 0.14, 0.48, 0.48);
      add('gel_light', side * 1.72, 2.71, 3.36, 0.42, 0.27, 0.12);
    }
  } else {
    add('gear_steel', 0, 0, 0.45, 0.6, 0.54, 6.65);
    add('gear_iron', 0, 0.54, 0.52, 0.62, 0.22, 6.3);
    add('gear_steel', 0, 0.32, 3.81, 0.61, 0.53, 0.6);
    for (const z of [-1.33, 2.03]) add('gear_iron', 0, 0.76, z, 0.78, 0.87, 1.09);
    add('gear_bore', 0, 1.6, 0.48, 4.62, 0.65, 5.99);
    add('gear_walnut', 0, 2.25, 0.48, 4.53, 0.39, 5.9);
    add('skate_red', 0, 2.64, 0.42, 4.45, 1.7, 5.66);
    add('skate_red', 0, 4.34, 0, 4.43, 2.16, 4.55);
    add('gear_cream', 0, 6.5, 0, 4.75, 0.9, 4.82);
    add('gear_bore', 0, 7.4, 0, 3.74, 0.06, 3.85);
    add('gear_cream', 0, 2.77, 3.29, 4.36, 1.22, 0.19);
    add('gear_leather', 0, 4.34, 2.35, 1.56, 2.16, 0.22);
    for (const y of [4.52, 5.34, 6.12]) {
      add('gear_cream', 0, y, 2.52, 1.92, 0.32, 0.23);
      for (const x of [-1.09, 1.09]) add('gear_brass', x, y - 0.05, 2.34, 0.4, 0.42, 0.23);
    }
    for (const x of [-2.22, 2.22]) add('gear_cream', x, 4.9, -0.35, 0.12, 0.44, 2.28);
  }
  return boxes;
}
export function pair(slime) {
  return [-1, 1].flatMap((side) =>
    boot(slime).map(([a, b, r, faces]) => {
      const move = ([x, y, z]) => [x + 2.9 * side, y + 4, z + side * 0.65];
      return [move(a), move(b), r, faces];
    }),
  );
}
