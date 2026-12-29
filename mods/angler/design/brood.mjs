// What lives in the acid of a brood nest, in Deepwild's Brood Warrens. One pixel here is one pixel of the item, and the
// body in the hand grows from the same rows. All of them look to the left, like the other fish.
const drawings = {
  // Skin like a gherkin, with bumps, a milky eye and a soft pale belly.
  pickled_carp: [
    { 0: '#27300f', 1: '#414f18', 2: '#5f7023', 3: '#7f9030', 4: '#a3ae45', 5: '#c8c86a', 6: '#e8e2a2', 7: '#8a6b22', 8: '#b8923a', e: '#f6f2dc', p: '#8f9a83' },
    `
......0110......
.....077821.....
...00122221.....
..0123322321..00
.01334323343.071
01e4433344332787
0pe4544433443281
.056554544443787
..0566655543.071
...01566554...00
.....0178.......
......071.......`,
  ],
  // More bones than fish. Two of its spines have caught a drop of acid.
  spinefish: [
    { 0: '#2a1a30', 1: '#4c3355', 2: '#72507a', 3: '#9a76a0', 4: '#8f7b62', 5: '#bda885', 6: '#e0d0a9', 7: '#f8efd2', a: '#9fbe1e', b: '#e2f35c' },
    `
....7.....7.....
....6..7..6..7..
.....6.6.6..6...
..000535355.5..6
.07775252525206.
077b752525252065
070076666666665.
.077751515151065
..06041414140.6.
...0.5.5.5.5...6
.....6..6..6....
....7...a...6...
........b.......`,
  ],
  // It drinks from the brood mother, and its belly shows how much.
  mothers_leech: [
    { 0: '#1b1024', 1: '#34203f', 2: '#4f3160', 3: '#704986', 4: '#9870ab', 5: '#c7a3cf', 6: '#6d8412', 7: '#a7c422', 8: '#def060', t: '#f4ead0', m: '#8e2f4c' },
    `
....000000......
..0033432200....
.034454324210.00
tm45432113221032
mm33200001123221
tmt00...01122110
t.t.....06878610
.........0688760
..........00000.`,
  ],
};
export const broodFish = Object.fromEntries(
  Object.entries(drawings).map(([id, [palette, text]]) => {
    const rows = text.slice(1).split('\n');
    const top = (16 - rows.length) >> 1;
    const icon = Array(256).fill(null);
    rows.forEach((row, y) =>
      [...row].forEach((c, x) => {
        if (c === '.') return;
        if (!palette[c] || x > 15) throw Error(id + ': ' + row);
        icon[(top + y) * 16 + x] = palette[c];
      }),
    );
    return [id, { rows, palette, icon }];
  }),
);
