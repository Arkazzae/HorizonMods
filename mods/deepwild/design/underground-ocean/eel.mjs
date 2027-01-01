// The eel that lives in the cracks of the flooded caves.
import { middle } from './mobs.mjs';
import { hash, ink, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { during, filmed, wave } from './film.mjs';
import { slab } from './slab.mjs';

const out = new URL('../../mod/', import.meta.url);
const to = (id, rig, skins, clips, more) => save({ id, lift: middle(id), rig, skins, clips: Object.fromEntries(Object.entries(clips).map(([n, make]) => [n, make(rig)])), code: new URL('src/models/', out), assets: new URL('assets/deepwild/', out), source: 'design/underground-ocean/eel.mjs', ...more });
const rows = (art) => art.trim().split('\n').map((r) => r.trim());

{
  /* ---- the eel: 62 pixels from snout to tail ---- */
  const skins = { default: ramps({ skin: '2f2a22 3f382b 524936 675c42 7f7250', spot: 'a8925c c9b47a e0cf9a', belly: 'a2906a bdab82 d5c69f', mouth: '5a2c2c 7f4543 a5675f', eye: '14120f cfc9b4' }) };
  // Every spot has its place: `[pixels from the snout, row, shape]`. Row 5 is the belly.
  const SHAPES = { round: ['.ss.', 'stts', '.ss.'], slant: ['ss.', '.ts', '..s'], pair: ['ss', 'ts'], bean: ['.s', 'ss', 'ts', 's.'], dot: ['s'] };
  const SPOTS = [[9, 3, 'dot'], [13, 1, 'pair'], [17, 2, 'round'], [22, 0, 'pair'], [25, 2, 'bean'], [29, 1, 'slant'], [33, 3, 'pair'], [36, 0, 'round'], [41, 2, 'bean'], [44, 0, 'dot'], [45, 3, 'dot'], [47, 1, 'pair'], [51, 2, 'pair'], [54, 1, 'dot']];
  const FLANK = ['1', '2', '3', '3', '4', 'b'].map((c, v) => Array.from({ length: 58 }, (_, at) => { const n = hash(Math.floor((at + v) / 4), v, 8); return v === 5 ? (at % 7 === 3 ? 'c' : 'b') : n > 0.84 ? String(+c + 1) : n < 0.14 && c !== '1' ? String(+c - 1) : c; }));
  for (const [at, row, name] of SPOTS) SHAPES[name].forEach((line, v) => [...line].forEach((c, u) => { if (c !== '.' && row + v < 5) FLANK[row + v][at + u] = c; }));
  const BACK = ['2', '1', '2'].map((c, v) => Array.from({ length: 58 }, (_, at) => (v !== 1 && SPOTS.some(([from, row]) => row === 0 && (at === from || at === from + 1)) ? 's' : at > 9 && v !== 1 && at % 11 === (v ? 4 : 9) ? 's' : c)));
  const tone = (c) => (c === 's' ? ink('spot', 0) : c === 't' ? ink('spot', 2) : c === 'b' ? ink('belly', 1) : c === 'c' ? ink('belly', 2) : ink('skin', +c - 1));
  const hide = (u, v, w, h, side, [x, y, z]) => {
    const at = Math.min(57, Math.max(0, Math.floor(12 - z)));
    if (side === 'down') return ink('belly', at % 5 === 2 ? 0 : 1);
    if (side === 'up') return tone(BACK[Math.min(2, Math.floor((u / w) * 3))][at]);
    if (side === 'front' || side === 'back') return ink('skin', 2);
    return tone(FLANK[Math.min(5, Math.round((v / Math.max(1, h - 1)) * 5))][at]);
  };
  // A small milky eye in a dark ring, and a clean face.
  const head = (u, v, w, h, side, p) => {
    const z = Math.floor(p[2]), flank = side === 'left' || side === 'right';
    if (flank && p[2] < 7 && v < 3 && z > 2 && z < 6) return v === 1 && z === 4 ? ink('eye', 1) : (v === 1 || z === 4) ? ink('eye', 0) : ink('skin', 1);
    if (side === 'down') return ink('mouth', hash(u, v, 3) > 0.7 ? 0 : 1);
    if (flank) return v === h - 1 ? ink('belly', z % 3 === 1 ? 0 : 1) : ink('skin', v === 0 ? 1 : 2 + (v === 2 && z % 4 === 2 ? 1 : 0));
    if (side === 'up') return ink('skin', u === 0 || u === w - 1 ? 2 : 1);
    return ink('skin', v ? 3 : 2);
  };
  const jawed = (u, v, w, h, side) => (side === 'up' ? ink('mouth', u === 0 || u === w - 1 ? 2 : v % 4 === 1 ? 0 : 1) : side === 'down' ? ink('belly', 1) : ink('belly', v ? 1 : 2));
  // The fin runs along the whole back, dark with a pale hem.
  const fin = (u, v) => (v === 0 ? (u % 5 === 4 ? null : ink('spot', 0)) : ink('skin', u % 4 === 1 ? 2 : 1));
  const TAIL = rows(`
    sss.....
    22ss....
    2322ss..
    332222s.
    2322ss..
    22ss....
    sss.....`);
  const rig = new Rig();
  rig.bone('root', null, [0, 0, 0]);
  const body = rig.bone('body', 'root', [0, 0, -13.5]);
  slab(body, [-2.5, -3, -18], [2.5, 3, -9], hide); body.card(0, 0, [3, -18], [5, -9], fin);
  const neck = rig.bone('neck', 'body', [0, 0, -9]);
  slab(neck, [-2.5, -3, -9], [2.5, 3, 0], { rest: (u, v, w, h, side, p) => ((side === 'left' || side === 'right') && Math.floor(p[2]) === -2 && v === 3 ? ink('eye', 0) : hide(u, v, w, h, side, p)) }); neck.card(0, 0, [3, -9], [5, -2], fin);
  const face = rig.bone('head', 'neck', [0, 0, 0]);
  slab(face, [-2.5, -0.5, 0], [2.5, 3.5, 7], head); slab(face, [-2, -0.5, 7], [2, 2.5, 12], head);
  for (const s of [1, -1]) face.box(s > 0 ? [1, 2.5, 10] : [-2, 2.5, 10], s > 0 ? [2, 3.5, 11] : [-1, 3.5, 11], () => ink('spot', 1));
  const jaw = rig.bone('jaw', 'head', [0, -0.5, 0.5]);
  slab(jaw, [-2, -2.5, 0], [2, -0.5, 11], jawed);
  const parts = [['tail1', 'body', -18, -27, 2.5, 3], ['tail2', 'tail1', -27, -35, 2, 2.5], ['tail3', 'tail2', -35, -42, 1.5, 2]];
  for (const [name, parent, a, b, w, h] of parts) { const bone = rig.bone(name, parent, [0, 0, a]); slab(bone, [-w, -h, b], [w, h, a], hide); bone.card(0, 0, [h, b], [h + 2, a], fin); bone.card(0, 0, [-h - 1, b], [-h, a], () => ink('skin', 1)); }
  // The last piece is all fin, and ends in a point.
rig.bone('end', 'tail3', [0, 0, -42]).card(0, 0, [-3, -50], [4, -42], (u, v, w, h) => { const c = TAIL[v][w - 1 - u]; return c === '.' ? null : tone(c); });
  const pose = ({ t, pace = 1.6, wag = 1, open = 0, out: o = 0 }) => {
    const w = (i) => wave(t, pace, i * 0.17) * wag;
    return { turn: {
      body: [0, w(1) * 9, 0], neck: [o * (-10 + 5 * wave(t, 6)), -w(0) * 10 + o * 14 * wave(t, 6, 0.1), 0], head: [o * (16 + 6 * wave(t, 6, 0.2)), -w(-1) * 7 + o * 12 * wave(t, 3, 0.1), 0], jaw: [open, 0, 0],
      tail1: [0, w(2) * 20, 0], tail2: [0, w(3) * 26, 0], tail3: [0, w(4) * 30, 0], end: [0, w(5) * 32, 0],
    }, size: {}, move: {} };
  };
  const film = filmed(pose);
  to('crevice_eel', rig, skins, {
    swim: film(1.6, true, (t) => ({ t, open: 4 })),
    // Half out of its hole. It breathes through the mouth, so it always looks as if it was about to say something.
    peek: film(6, true, (t) => ({ t, wag: 0, out: 1, open: 9 + 8 * wave(t, 2) })),
    snap: film(0.6, false, (t) => ({ t, wag: 0, out: 1 - during(t, 0, 0.5, 0.15), open: 40 * during(t, 0.05, 0.35, 0.1) })),
  }, { scale: 1, pace: 2 });
}
