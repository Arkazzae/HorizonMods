// What daylight does as a signal: mirrors that turn a beam, the light catcher that makes redstone of it, and the sender
// that throws a signal as far as its glass is long. Copper and fulgurite, as the lights.
import { fromRows, ink } from '../../../../shared/mobs/rig.mjs';
import { box, on } from '../kit.mjs';
import { FLORA, key, shape, tile } from './fulgurite.mjs';

const art = (keys, ...rows) => fromRows(rows, keys);
const letters = (ramp, all) => Object.fromEntries([...all].map((c, i) => [c, ink(ramp, i)]));
const COPPER = key('copper');
const SILVER = art({ ...COPPER, ...letters('petal', 'abcdef') },
  '344444444442', '4ddeffeddcc1', '4deffeddccd1', '4effeddccdd1', '4ffeddccdde1', '4feddccddee1', '4eddccddeed1', '4ddccddeedd1', '4dccddeeddc1', '4ccddeeddcc1', '4cddeeddccb1', '211111111110');
const BACK = art(COPPER, '344444444442', '433333333321', '432222222321', '432333332321', '432322232321', '432324432321', '432324332321', '432322232321', '432333332321', '432222222221', '433333333321', '211111111110');
const EDGE = art(COPPER, '4443444434443444');
const ROD = art(COPPER, '42', '31', '42', '31', '42', '31', '42', '31', '42', '31', '42', '31');
tile('mirror', on([[0, 0, 12, 12, SILVER], [12, 0, 2, 12, ROD], [0, 12, 16, 1, EDGE], [0, 13, 16, 1, art(COPPER, '2221222212221222')]]));
tile('mirror_back', on([[0, 0, 12, 12, BACK], [12, 0, 2, 12, ROD], [0, 12, 16, 1, EDGE], [0, 13, 16, 1, art(COPPER, '2221222212221222')]]));
const foot = box([3, 0, 3], [13, 2, 13], { side: [0, 12, 10, 2], up: [1, 1, 10, 10], down: [1, 1, 10, 10] }, { tile: 'mirror_back' });
const post = (x, z, h = 10) => box([x, 2, z], [x + 2, h, z + 2], { side: [12, 0, 2, h - 2], up: [12, 0, 2, 2] });
const rim = { side: [0, 12, 12, 1], up: [0, 0, 12, 12], down: [0, 0, 12, 12] };
/** The plate with its silver on one side only. */
const plate = (from, to, silver, uvs, turn) => {
  const b = box(from, to, uvs, { turn });
  for (const [side, f] of Object.entries(b.faces)) if (side !== silver) f.texture = '#mirror_back';
  return b;
};
// Between light from above and light along the ground, and between two ways along the ground.
FLORA.mirror_up = shape('mirror_up', 'mirror', [foot, post(7, 0.6), post(7, 13.4), plate([2, 8.5, 2.7], [14, 9.5, 13.3], 'up', rim, [[8, 9, 8], { z: -45 }])]);
FLORA.mirror_side = shape('mirror_side', 'mirror', [foot, post(7, 7, 4), plate([2, 3, 7.5], [14, 15, 8.5], 'north', { side: [0, 0, 12, 12], up: [0, 12, 12, 1], down: [0, 13, 12, 1] })]);

// A round eye of glass in a copper case. The socket on its sides is dark until light falls in.
const EYE = ['5544444444444443', '5433333333333332', '4332222222222322', '4322111111112232', '432211aaaa112232', '43211aabbbaa1232', '4321aabccbba1232', '4321abcddcba1232', '4321abcddcba1232', '4321abbccbaa1232', '43211aabbaa11232', '432211aaaa112232', '4322111111112232', '4332222222222322', '4333333333333321', '3222222222222211'].map((r) => r.replaceAll('5', '4'));
const CASE = ['4444444444444443', '4333333333333332', '4322222222222231', '4323333333333231', '4323333333333231', '4323311111133231', '432331rrrr133231', '432331rssr133231', '432331rssr133231', '432331rrrr133231', '4323311111133231', '4323333333333231', '4323333333333231', '4322222222222231', '4333333333333321', '3222222222222211'];
const LENS = art(letters('warm', 'abcd'), '..abba..', '.abccba.', 'abcddcba', 'bcddddcb', 'bcddddcb', 'abcddcba', '.abccba.', '..abba..');
tile('catcher_eye', fromRows(EYE, { ...COPPER, ...letters('dull', 'abcd') }));
tile('catcher_case', fromRows(CASE, { ...COPPER, r: ink('redstone', 0), s: ink('redstone', 1) }));
tile('catcher_case_on', fromRows(CASE, { ...COPPER, r: ink('redstone', 2), s: ink('redstone', 4) }));
tile('catcher_lens', on([[0, 0, 8, 8, LENS]]));
const all = (w, h = 16) => [0, 0, w, h];
const lens = (z, y = 4) => ({ from: [4, y, z], to: [12, y + 8, z], faces: { south: { uv: [0, 0, 8, 8], texture: '#catcher_lens' } } });
for (const lit of [false, true]) {
  const name = lit ? '_on' : '';
  const body = (h) => box([0, 0, 0], [16, h, 16], { side: all(16, h), up: all(16), down: all(16) }, { tile: 'catcher_case' + name });
  const eye = body(16);
  eye.faces.south.texture = '#all';
  FLORA['light_catcher' + name] = shape('light_catcher' + name, 'catcher_eye', [eye, ...(lit ? [lens(16.05)] : [])]);
  // The sender has a barrel in front, and its glass stands on top of it.
  FLORA['light_sender' + name] = shape('light_sender' + name, 'catcher_eye', [
    body(14), box([3, 14, 3], [13, 16, 13], { side: [3, 0, 10, 2], up: [3, 3, 10, 10] }, { tile: 'catcher_case' + name }),
    box([2, 1, 16], [14, 13, 19], { side: [2, 0, 12, 2], up: [2, 0, 12, 2], down: [2, 13, 12, 2] }, { tile: 'catcher_case' }),
    { from: [2, 1, 19.03], to: [14, 13, 19.03], faces: { south: { uv: [2, 2, 14, 14], texture: '#all' } } }, ...(lit ? [lens(19.08, 3)] : []),
  ]);
}
