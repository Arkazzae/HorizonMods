// Turns bones with painted boxes into the garments of an outfit, with an atlas of their own. The body has the measures of a
// player in skin pixels, with the feet at y = 0 and the front towards +z.
import { writeFileSync } from 'node:fs';
import { Rig, clamp } from '../../../shared/mobs/rig.mjs';
import { encodePng, texturePng } from '../../furnitureanddecor/design/lib/png.mjs';

const LIMBS = { head: 'Head', body: 'Body', arm_l: 'LeftArm', arm_r: 'RightArm', leg_l: 'LeftLeg', leg_r: 'RightLeg' };
/** The limbs of a player. Every piece hangs on one of them. */
export function player() {
  const rig = new Rig();
  rig.bone('root', null, [0, 0, 0]);
  rig.bone('body', 'root', [0, 12, 0]);
  rig.bone('head', 'body', [0, 24, 0]);
  rig.bone('arm_l', 'body', [5, 22, 0]);
  rig.bone('arm_r', 'body', [-5, 22, 0]);
  rig.bone('leg_l', 'root', [2, 12, 0]);
  rig.bone('leg_r', 'root', [-2, 12, 0]);
  return rig;
}
/** Sixteen rows of letters as pixels of `#rrggbb` or null. A letter stands for a ramp and a step on it. */
export const icon = (name, rows, letters, ramps) => {
  if (rows.length !== 16 || rows.some((row) => row.length !== 16)) throw Error('The icon of ' + name + ' is not 16 pixels wide and high');
  return rows.flatMap((row) => [...row].map((c) => (c === '.' ? null : '#' + ramps[letters[c][0]][letters[c][1]].toString(16).padStart(6, '0'))));
};

const SIZE = 256;
const art = (path, data) => writeFileSync(new URL(`../mod/assets/wardrobe/textures/${path}.png`, import.meta.url), data);
/** Which picture of a box goes on its front, back, sides, top and bottom, and whether it is seen in a mirror there. */
const SEEN = [[4, 'front', 0, 0], [5, 'back', 1, 0], [3, 'right', 0, 0], [0, 'up', 0, 0], [1, 'down', 0, 1]];
/**
 * Writes the atlas, the inventory pictures and the pattern. `pieces` lists the bones of every piece; what hangs on them belongs
 * to it as well. `sways` says how a bone moves.
 */
export class Tailor {
  atlas = Buffer.alloc(SIZE * SIZE * 4);
  // The first pixel stays empty, for faces that nobody sees.
  shelf = { x: 1, y: 0, high: 1 };
  places = new Map();
  pattern = {};
  constructor(name, { rig, pieces, sways = {} }) {
    Object.assign(this, { name, rig, pieces, sways });
  }
  /** Puts a picture on the atlas and returns its window. Equal pictures share a place. */
  window(w, h, colours) {
    const { shelf, places } = this;
    const key = w + ' ' + colours.join();
    if (places.has(key)) return places.get(key);
    if (shelf.x + w > SIZE) Object.assign(shelf, { x: 0, y: shelf.y + shelf.high, high: 0 });
    const at = [shelf.x, shelf.y, w, h];
    shelf.x += w;
    shelf.high = Math.max(shelf.high, h);
    if (shelf.y + shelf.high > SIZE) throw Error('The atlas is full');
    colours.forEach((c, i) => c !== null && this.atlas.writeUInt32BE(c * 256 + 255, ((at[1] + ((i / w) | 0)) * SIZE + at[0] + (i % w)) * 4));
    places.set(key, at);
    return at;
  }
  cuboid({ from, to, paint }, ramp) {
    const long = from.map((v, i) => clamp(Math.round(to[i] - v), 1, 16));
    let glow = 0, visible = false;
    const windows = SEEN.map(([index, side, across, down]) => {
      const picture = paint[index];
      if (!picture) return [0, 0, 1, 1];
      const [w, h] = { up: [long[0], long[2]], down: [long[0], long[2]], right: [long[2], long[1]] }[side] ?? [long[0], long[1]];
      const inks = Array.from({ length: w * h }, (_, i) => {
        const [u, v] = [i % w, (i / w) | 0];
        return picture(across ? w - 1 - u : u, down ? h - 1 - v : v, w, h, side);
      });
      visible ||= inks.some(Boolean);
      glow = Math.max(glow, ...inks.map((c) => c?.glow ?? 0));
      return this.window(w, h, inks.map((c) => (c ? ramp[c.ramp][clamp(c.step, 0, ramp[c.ramp].length - 1)] : null)));
    });
    if (!visible) throw Error(`Invisible box in ${this.name} from ${from} to ${to}`);
    return { glow, box: [from, to, 0, ...windows] };
  }
  chain = (bone) => (bone ? [...this.chain(this.rig.bones[bone.parent]), bone.name] : []);
  /** A piece in one colour as parts of the pattern. */
  parts(roots, ramp) {
    const bones = this.rig.bones.filter((b) => this.chain(b).some((name) => roots.includes(name)));
    return bones.flatMap((b) => {
      const cubes = b.cubes.map((cube) => this.cuboid(cube, ramp));
      const limb = this.chain(b).findLast((name) => name in LIMBS);
      const parent = bones.indexOf(this.rig.bones[b.parent]);
      const glow = Math.max(...cubes.map((c) => c.glow));
      // Buttons shine too little to light up the whole coat.
      const shines = cubes.every((c) => c.glow);
      return { bone: LIMBS[limb], ...(parent >= 0 && { parent }), pivot: b.pivot, rotation: b.turn, ...(b.name in this.sways && { sway: this.sways[b.name] }), ...(shines && { glow }), boxes: cubes.map((c) => c.box) };
    });
  }
  /** Sews the piece for a slot from cloth in the colours of `ramp`, with a picture for the inventory. */
  sew(slot, ramp, picture, colour = '') {
    const name = `${this.name}_${slot}${colour && '_' + colour}`;
    this.pattern[name] = this.parts(this.pieces[slot], ramp);
    art('item/' + name, texturePng([picture]));
  }
  finish() {
    art('entity/' + this.name, encodePng(SIZE, SIZE, this.atlas));
    writeFileSync(new URL(this.name + '.json', import.meta.url), JSON.stringify(this.pattern) + '\n');
    console.log(`${this.name} outfit: ${Object.keys(this.pattern).length} garments, ${this.shelf.y + this.shelf.high} rows of the atlas`);
  }
}
