// New design studies use the same cuboid format and texel density as the source collection.
export function box(material, x, y, z, w, h, d) {
  const faces = [
    [d, h],
    [d, h],
    [w, d],
    [w, d],
    [w, h],
    [w, h],
  ].map(([u, v]) => ['block/gear_' + material, [0, 0, Math.min(16, u), Math.min(16, v)], 0]);
  return [[x, y, z], [x + w, y + h, z + d], null, faces];
}
function disc(tex, z, d, r = 5) {
  return [
    box(tex, 8 - r, 8 - r + 2, z, r * 2, r * 2 - 4, d),
    box(tex, 8 - r + 2, 8 - r, z, r * 2 - 4, r * 2, d),
    box(tex, 9 - r, 9 - r, z, r * 2 - 2, r * 2 - 2, d),
  ];
}
const yo = [box('walnut', 7, 7, 5, 2, 2, 6)];
for (const z of [4, 9])
  yo.push(
    ...disc('paint_red', z, 3),
    ...disc('cream', z === 4 ? 3.5 : 12, 0.5, 4),
    box('brass', 6, 6, z === 4 ? 3 : 12.5, 4, 4, 0.5),
  );
const sling = [
  box('walnut', 6.5, 0, 6.5, 3, 7, 3),
  box('paint_red', 6.3, 1, 6.3, 3.4, 3, 3.4),
  box('walnut', 4, 6, 7, 8, 2, 2),
];
for (const x of [2, 12])
  sling.push(
    box('walnut', x, 8, 7, 2, 7, 2),
    box('walnut', x === 2 ? 3 : 11, 7, 7, 2, 3, 2),
    box('brass', x - 0.15, 12, 6.85, 2.3, 2, 2.3),
  );
const boom = [box('brass', 6, 11, 7, 4, 3, 2)];
for (let i = 0; i < 6; i++)
  for (const side of [-1, 1])
    boom.push(
      box(i === 4 ? 'cream' : i > 2 ? 'paint_red' : 'walnut', 6.5 + side * (i + 2), 10 - i, 7, 3, 3, 2),
    );
const car = [
  box('paint_red', 0, 3, 4, 16, 3, 8),
  box('paint_red', 2, 6, 4, 10, 1, 8),
  box('teal', 3, 7, 5, 8, 3, 6),
  box('paint_red', 2, 10, 4, 10, 1, 8),
  box('cream', 6, 7, 4.9, 1, 3, 6.2),
  box('brass', 7.5, 11, 7.5, 1, 2, 1),
];
for (const x of [5, 8.5]) car.push(box('brass', x, 13, 7.5, 2.5, 2, 1));
for (const z of [5, 10]) car.push(box('paint_golden', 15.8, 4, z, 0.6, 1, 1));
for (const x of [3, 13])
  for (const z of [3, 11]) {
    car.push(
      box('bore', x - 2, 1, z, 4, 2, 2),
      box('bore', x - 1, 0, z, 2, 4, 2),
      box('steel', x - 1, 1, z - 0.15, 2, 2, 2.3),
    );
  }
export const concepts = { yoyo: yo, slingshot: sling, boomerang: boom, wind_up_car: car };
