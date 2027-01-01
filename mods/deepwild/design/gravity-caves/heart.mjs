// The Heart of the Ring (Serce Pierścienia): a lump of nothing with splinters of foreign rock around it. It is a block, and the splinters move.
import { hash, ink, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { out } from './blocks.mjs';
import { filmed, wave } from './film.mjs';
import { COMMON } from './palette.mjs';
import { inner, stone } from './stone.mjs';

const both = { stone: COMMON.umbra, core: COMMON.core, dust: COMMON.dust };
const skins = { default: ramps({ ...both, light: COMMON.silver }), down: ramps({ ...both, light: COMMON.sink }), up: ramps({ ...both, light: COMMON.lift }) };
const dark = (u, v, w, h, side, [x, y, z]) => (hash(Math.floor(x + 9), Math.floor(y) * 5 + Math.floor(z + 9) * 11, 6) > 0.93 ? ink('dust', 2, 10) : ink('core', hash(u >> 1, v, 3) > 0.6 ? 1 : 0));
const corner = (i) => [i & 1, (i >> 1) & 1, i >> 2].map((v) => (v ? 1 : -1));
const rig = new Rig();
rig.bone('root', null, [0, 8, 0]);
rig.bone('core', 'root', [0, 8, 0]).box([-3.5, 4.5, -3.5], [3.5, 11.5, 3.5], dark);
// Plain cubes, as the game builds its crystals, large and small by turns.
const SIZES = [5, 4, 4, 5, 4, 5, 5, 4].map((v) => [v, v, v]);
for (const [i, size] of SIZES.entries()) {
  const at = corner(i).map((s, k) => (k === 1 ? 8 : 0) + s * 5.5);
  const [x, y, z] = corner(i);
  const paint = (out) => (out ? stone(3) : inner);
  rig.bone('piece' + i, 'root', at).box(at.map((v, k) => v - size[k] / 2), at.map((v, k) => v + size[k] / 2), { up: paint(y > 0), down: paint(y < 0), left: stone(2), right: stone(2), front: stone(2), back: stone(2) });
}
/** `gap` is how far the pieces are from their places, `slide` how far all of them are pulled up or down. */
const posed = ({ t, gap = 0.5, slide = 0, spin = 0 }) => {
  const turn = { core: [spin * 0.5, spin, 0] };
  const move = {};
  for (let i = 0; i < 8; i++) {
    const beat = gap + 0.5 * wave(t, 3, i * 0.13);
    move['piece' + i] = corner(i).map((s, k) => s * beat + (k === 1 ? slide : 0));
  }
  return { turn, size: {}, move };
};
const film = filmed(posed);
const CLIPS = {
  down: film(3, true, (t) => ({ t, gap: 0.2, slide: -0.6, spin: t * 120 })),
  still: film(3, true, (t) => ({ t, gap: 2, spin: t * 120 })),
  up: film(3, true, (t) => ({ t, gap: 1, slide: 1.4, spin: t * 120 })),
};
save({ id: 'ring_heart', rig, skins, clips: Object.fromEntries(Object.entries(CLIPS).map(([name, make]) => [name, make(rig)])), code: new URL('src/models/', out), assets: new URL('assets/deepwild/', out), source: 'design/gravity-caves/heart.mjs' });
