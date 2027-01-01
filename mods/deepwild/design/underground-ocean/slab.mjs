/** A box of any size. A face of the format has at most 16 pixels on a side, so a bigger one is made of pieces. */
export const slab = (bone, from, to, paint) => {
  const cuts = [0, 1, 2].map((k) => { const n = Math.ceil((to[k] - from[k]) / 16 - 1e-6); return Array.from({ length: n + 1 }, (_, i) => (i === n ? to[k] : from[k] + Math.round(((to[k] - from[k]) * i) / n))); });
  const parts = typeof paint === 'function' ? { rest: paint } : paint;
  const get = (side) => (side in parts ? parts[side] : parts.rest) ?? null;
  for (let i = 0; i + 1 < cuts[0].length; i++) for (let j = 0; j + 1 < cuts[1].length; j++) for (let k = 0; k + 1 < cuts[2].length; k++) {
    const last = [i, j, k].map((v, a) => v + 2 === cuts[a].length);
    bone.box([cuts[0][i], cuts[1][j], cuts[2][k]], [cuts[0][i + 1], cuts[1][j + 1], cuts[2][k + 1]], {
      up: last[1] ? get('up') : null, down: j ? null : get('down'), left: last[0] ? get('left') : null, right: i ? null : get('right'), front: last[2] ? get('front') : null, back: k ? null : get('back'),
    });
  }
  return bone;
};
