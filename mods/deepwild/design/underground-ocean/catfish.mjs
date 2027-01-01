// The whiskered giant of the rivers, and the blind fish. Both lost their eyes and most of their colour in the dark.
import { middle } from './mobs.mjs';
import { hash, ink, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { during, filmed, wave } from './film.mjs';
import { slab } from './slab.mjs';

const out = new URL('../../mod/', import.meta.url);
const to = (id, rig, skins, clips, more) => save({ id, lift: middle(id), rig, skins, clips: Object.fromEntries(Object.entries(clips).map(([n, make]) => [n, make(rig)])), code: new URL('src/models/', out), assets: new URL('assets/deepwild/', out), source: 'design/underground-ocean/catfish.mjs', ...more });
{
  const skins = { default: ramps({ skin: '6c5f62 82747a 9a8a8c b1a09d c8b8b0 dccfc3', belly: 'b9a79d cfc0b4 e2d6c9 efe6da', blot: '4f474d 635860 776a70', mouth: '5b2f33 7c4548', fin: '7a6a6d 94827f b09c95' }) };
  const skin = (n) => ink('skin', n);
  const run = (a, b, s) => { const n = hash(Math.floor((a + 90 + (Math.floor(b) & 1)) / 3), Math.floor(b), s); return n > 0.8 ? 1 : n < 0.2 ? -1 : 0; };
  /** Blots on the back, drawn where they are: `[x, z, half width, half length]`. */
  const BLOTS = [[-3, 12, 2, 2.4], [4, 9, 1.6, 2], [-1, 2, 2.4, 2], [3, -4, 1.6, 2.6], [-3, -8, 1.8, 2.2], [1, -14, 1.5, 2.6], [-1, -22, 1.2, 2.4]];
  const blot = (x, z) => BLOTS.some(([a, b, w, l]) => ((x - a) / w) ** 2 + ((z - b) / l) ** 2 < 1 + 0.5 * (hash(Math.floor(x), Math.floor(z), 4) - 0.5));
  const hide = (u, v, w, h, side, [x, y, z]) => {
    if (side === 'down') return ink('belly', 2 + run(x, z, 3));
    if (side === 'up') return blot(x, z) ? ink('blot', 1 + run(x, z, 5)) : skin(2 + run(x, z, 1) + (Math.abs(x) < 1 ? 1 : 0));
    if (v >= h - 2) return ink('belly', v === h - 1 ? 1 : 0);
    if (v < 2 && blot(x, z)) return ink('blot', 1);
    return skin(3 - (v < h / 3 ? 1 : 0) + run(z + x, y, 2));
  };
  const head = (u, v, w, h, side, p) => {
    if ((side === 'left' || side === 'right') && Math.floor(p[1]) === 2 && (Math.floor(p[2]) === 15 || Math.floor(p[2]) === 14)) return skin(1);
    if (side === 'front') return v > h - 2 ? ink('mouth', 1) : skin(4 - (v ? 1 : 0));
    return hide(u, v, w, h, side, p);
  };
  const lip = (u, v, w, h, side, p) => (side === 'up' ? ink('mouth', hash(u, v, 6) > 0.6 ? 1 : 0) : side === 'down' ? ink('belly', 2) : ink('belly', v ? 1 : 3));
  const whisker = (u, v, w, h, side) => skin(side === 'down' ? 1 : 4);
  const fan = (u, v, w, h, side) => (v === 0 && u % 3 === 1 ? null : ink('fin', u % 3 === 0 ? 0 : v < 2 ? 2 : 1));
  const rig = new Rig();
  rig.bone('root', null, [0, 0, 0]);
  const body = rig.bone('body', 'root', [0, 0, 2]);
  slab(body, [-6, -4, -6], [6, 5, 8], hide);
  slab(body, [-4, 5, -5], [4, 6, 7], { rest: hide, down: null });
  body.card(0, 0, [6, -3], [12, 4], fan);
  const face = rig.bone('head', 'body', [0, 0, 7]);
  slab(face, [-8, -1, 7], [8, 5, 19], head);
  slab(face, [-7, -1, 19], [7, 3, 22], head);
  const jaw = rig.bone('jaw', 'head', [0, -1, 8]);
  slab(jaw, [-7.5, -4, 8], [7.5, -1, 21], lip);
  for (const [name, s] of [['l', 1], ['r', -1]]) {
    const span = (a, b) => (s > 0 ? [a, b] : [-b, -a]);
    const w1 = rig.bone('whisker_' + name, 'head', [s * 7, 0.5, 20], [0, s * 28, 0]);
    { const [p, q] = span(7, 15); w1.box([p, 0, 19.5], [q, 1, 20.5], whisker); }
    const w2 = rig.bone('tip_' + name, 'whisker_' + name, [s * 15, 0.5, 20], [0, s * 24, 0]);
    { const [p, q] = span(15, 24); w2.box([p, 0.2, 19.7], [q, 0.8, 20.3], whisker); }
    const c1 = rig.bone('chin_' + name, 'jaw', [s * 3.5, -4, 18], [20, 0, s * 12]);
    { const [p, q] = span(3, 4); c1.box([p, -11, 17.5], [q, -4, 18.5], whisker); }
    const fin = rig.bone('fin_' + name, 'body', [s * 6, -2, 4], [0, s * 34, s * -14]);
    { const [p, q] = span(6, 14); fin.card(1, -2, [p, -2], [q, 5], (u, v) => ink('fin', (v % 3 === 0 ? 0 : 1) + ((s > 0 ? u : 7 - u) > 5 ? 1 : 0))); }
  }
  const tail1 = rig.bone('tail1', 'body', [0, 0, -5]);
  slab(tail1, [-4.5, -3.5, -18], [4.5, 4, -5], hide);
  tail1.card(0, 0, [-7, -18], [-3, -6], (u, v, w, h) => fan(u, h - 1 - v));
  const tail2 = rig.bone('tail2', 'tail1', [0, 0, -17]);
  slab(tail2, [-2.5, -2.5, -30], [2.5, 3, -17], hide);
  tail2.card(0, 0, [-6, -30], [-2, -18], (u, v, w, h) => fan(u, h - 1 - v));
  const end = rig.bone('tail3', 'tail2', [0, 0, -29]);
  end.card(0, 0, [-6, -41], [6, -28], (u, v, w, h) => (Math.abs(v - 5.5) > 5.8 - Math.max(0, (Math.abs(u - 7) - 4) * 0.8) ? null : ink('fin', v % 3 === 0 ? 0 : 1 + ((u + v) % 7 === 0 ? 1 : 0))));
  const posed = ({ t = 0, pace = 2.4, wag = 1, feel = 1, open = 0 }) => {
    const w = (i) => wave(t, pace, i * 0.15) * wag;
    return { turn: { body: [0, w(0) * 4, 0], head: [-open * 6, -w(0) * 5, 0], jaw: [open * 20, 0, 0], tail1: [0, w(1) * 12, 0], tail2: [0, w(2) * 17, 0], tail3: [0, w(3) * 22, 0], whisker_l: [0, 9 * feel * wave(t, 3.1), 6 * wave(t, 2.3)], whisker_r: [0, -9 * feel * wave(t, 3.1, 0.3), -6 * wave(t, 2.3, 0.2)], tip_l: [0, 12 * feel * wave(t, 3.1, 0.2), 0], tip_r: [0, -12 * feel * wave(t, 3.1, 0.5), 0], chin_l: [8 * wave(t, 2.7), 0, 0], chin_r: [8 * wave(t, 2.7, 0.3), 0, 0], fin_l: [0, 0, 12 * wave(t, pace)], fin_r: [0, 0, -12 * wave(t, pace)] }, size: {}, move: {} };
  };
  const film = filmed(posed);
  to('catfish', rig, skins, { swim: film(12, true, (t) => ({ t })), eat: film(1.2, false, (t) => ({ t, open: during(t, 0.1, 0.8, 0.2) })) }, { scale: 1.3, pace: 2 });
}
{
  const skins = { default: ramps({ skin: 'b88f8c cfa8a2 e3c2b9 f0d9cf fbeee6', bone: '9a6a6c b07f7e', fin: 'd6b3ab ead0c6' }) };
  const skin = (n) => ink('skin', n);
  const side = (u, v, w, h, s, [x, y, z]) => (s === 'up' ? skin(1) : s === 'down' ? skin(4) : v === 1 && z < 2 ? ink('bone', Math.floor(z) & 1) : skin(v === 0 ? 1 : v === h - 1 ? 4 : 2 + (hash(Math.floor(z), v, 3) > 0.6 ? 1 : 0)));
  const fin = (u, v) => ((u + v) % 4 === 3 ? null : ink('fin', u % 2));
  const rig = new Rig();
  rig.bone('root', null, [0, 0, 0]);
  const body = rig.bone('body', 'root', [0, 0, 1]);
  body.box([-1.5, -2, -2], [1.5, 2, 4], side).box([-1, -1, 4], [1, 1.5, 6], side);
  body.card(0, 0, [2, -1], [4, 2], fin);
  const tail = rig.bone('tail', 'body', [0, 0, -2]);
  tail.box([-0.75, -1, -5], [0.75, 1.5, -2], side).card(0, 0, [-2, -9], [3, -5], (u, v) => (u > 1 && v === 2 ? null : ink('fin', v % 2)));
  for (const [name, s] of [['l', 1], ['r', -1]]) rig.bone('fin_' + name, 'body', [s * 1.5, -0.5, 2], [0, s * 30, 0]).card(1, -0.5, s > 0 ? [1.5, 0] : [-4.5, 0], s > 0 ? [4.5, 2] : [-1.5, 2], fin);
  const film = filmed(({ t, wag = 1, pace = 0.6 }) => ({ turn: { body: [0, wave(t, pace) * 8 * wag, 0], tail: [0, wave(t, pace, 0.2) * 26 * wag, 0], fin_l: [0, 0, 20 * wave(t, pace)], fin_r: [0, 0, -20 * wave(t, pace)] }, size: {}, move: {} }));
  to('blind_fish', rig, skins, { swim: film(0.6, true, (t) => ({ t })), rest: film(2.4, true, (t) => ({ t, wag: 0.4, pace: 2.4 })) }, { scale: 1, pace: 2 });
}
