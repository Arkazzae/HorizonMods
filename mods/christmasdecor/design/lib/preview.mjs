const CORNERS = {
  up: ['xYz', 'XYz', 'XYZ', 'xYZ'], down: ['xyZ', 'XyZ', 'Xyz', 'xyz'], south: ['xYZ', 'XYZ', 'XyZ', 'xyZ'], north: ['XYz', 'xYz', 'xyz', 'Xyz'], west: ['xYz', 'xYZ', 'xyZ', 'xyz'], east: ['XYZ', 'XYz', 'Xyz', 'XyZ'],
};
export const cornersOf = (e, side) => CORNERS[side].map(k => [k[0] === 'x' ? e.from[0] : e.to[0], k[1] === 'y' ? e.from[1] : e.to[1], k[2] === 'z' ? e.from[2] : e.to[2]]);
