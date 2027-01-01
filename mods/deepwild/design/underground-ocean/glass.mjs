// The glass fish of the currents: one can see its spine, and what it has eaten.
import { middle } from './mobs.mjs';
import { readFileSync, writeFileSync } from 'node:fs';
import { deflateSync, inflateSync, crc32 } from 'node:zlib';
import { ink, ramps, Rig, save } from '../../../../shared/mobs/rig.mjs';
import { filmed, wave } from './film.mjs';

const out = new URL('../../mod/', import.meta.url), rows = (art) => art.trim().split('\n').map((r) => r.trim());
// Colours ending in an odd blue are glass: they get an alpha of their own below.
const CLEAR = { 'c4c3b6': 44, 'd6d4c8': 78, '9c9a8e': 140, 'efece0': 168 };
const skins = { default: ramps({ glass: Object.keys(CLEAR).join(' '), bone: '7d564e a67a6d d3b2a3', sac: 'a59c86 d8d1bd f6f2e4', eye: '12161a 5c6a6c' }) };
const KEY = { a: ink('glass', 0), b: ink('glass', 1), c: ink('glass', 2), d: ink('glass', 3), s: ink('bone', 0), t: ink('bone', 1), u: ink('bone', 2), o: ink('sac', 1), p: ink('sac', 0), w: ink('sac', 2), k: ink('eye', 0), e: ink('eye', 1) };
const art = (text) => { const grid = rows(text); return (u, v) => { const c = grid[v]?.[u]; return !c || c === '.' ? null : KEY[c]; }; };
const flip = (paint) => (u, v, w, h) => paint(w - 1 - u, v, w, h);
const rig = new Rig();
rig.bone('root', null, [0, 0, 0]);
const body = rig.bone('body', 'root', [0, 0, 1]);
// Inside: the spine with its ribs, and the silver sac behind the head. The head is on the left of each drawing.
const SPINE = art(`
  ..u.u.u.u.
  .tt.t.t.t.
  ssssssssss
  .t.t.t.t.t
  .u.u.u.u..`);
body.card(0, 0, [-2, -3], [3, 7], flip(SPINE));
body.box([-0.5, -1.5, 2], [0.5, 0.5, 5], (u, v, w, h, side) => ink('sac', side === 'up' ? 2 : v ? 0 : 1));
const FLANK = art(`
  .cddbbbbbcc
  cdbbaaaaaac
  cbkkaaaaaaa
  cbkeaaaaaaa
  cbbbaaaaaac
  .ccbbbbbbcc`);
body.box([-1, -3, -3], [1, 3, 8], { left: flip(FLANK), right: FLANK, up: (u, v) => KEY[u ? 'c' : 'd'], down: () => KEY.b, front: () => KEY.c, back: null });
body.card(0, 0, [3, 1], [5, 4], flip(art(`
  .cc
  cbb`)));
// The long fin under the belly, which never stands still.
const hem = rig.bone('hem', 'body', [0, -3, 2]);
hem.card(0, 0, [-5, -5], [-3, 3], art(`
  bcbbcbbc
  .bcbbcbc`));
const tail = rig.bone('tail', 'body', [0, 0, -3]);
tail.card(0, 0, [-1, -7], [2, -3], flip(art(`
  .u.u
  ssss
  .t.t`)));
const STEM = art(`
  cbbc
  aaaa
  aaaa
  cbbc`);
tail.box([-0.75, -2, -7], [0.75, 2, -3], { left: flip(STEM), right: STEM, up: () => KEY.c, down: () => KEY.b, front: null, back: null });
const fan = rig.bone('fan', 'tail', [0, 0, -7]);
fan.card(0, 0, [-4, -12], [4, -7], flip(art(`
  ...cc
  .cbbc
  cbbc.
  bbc..
  bbc..
  cbbc.
  .cbbc
  ...cc`)));
for (const [name, s] of [['l', 1], ['r', -1]]) {
  rig.bone('feeler_' + name, 'body', [s * 0.8, 0, 8], [-12, s * 26, 0]).box([s > 0 ? 0.55 : -1.05, -0.25, 8], [s > 0 ? 1.05 : -0.55, 0.25, 13], () => KEY.c);
  rig.bone('fin_' + name, 'body', [s, -1, 4], [0, s * 30, 0]).card(1, -1, s > 0 ? [1, 2] : [-4, 2], s > 0 ? [4, 4] : [-1, 4], () => KEY.b);
}
const film = filmed(({ t, pace = 0.8, wag = 1 }) => ({ turn: { body: [0, 5 * wag * wave(t, pace), 0], tail: [0, 18 * wag * wave(t, pace, 0.18), 0], fan: [0, 24 * wag * wave(t, pace, 0.34), 0], hem: [0, 0, 16 * wave(t, pace / 2)], feeler_l: [6 * wave(t, 1.6), 6 * wave(t, 0.8), 0], feeler_r: [6 * wave(t, 1.6, 0.3), -6 * wave(t, 0.8), 0], fin_l: [0, 0, 24 * wave(t, 0.4)], fin_r: [0, 0, -24 * wave(t, 0.4)] }, size: {}, move: {} }));
save({ id: 'glass_fish', lift: middle('glass_fish'), rig, skins, clips: { swim: film(1.6, true, (t) => ({ t }))(rig), rest: film(1.6, true, (t) => ({ t, wag: 0.35, pace: 1.6 }))(rig) }, code: new URL('src/models/', out), assets: new URL('assets/deepwild/', out), source: 'design/underground-ocean/glass.mjs', scale: 1, pace: 2 });

// The kit writes full pictures only, so the glass gets thinner here, pixel by pixel.
const file = new URL('assets/deepwild/textures/entity/glass_fish.png', out), png = readFileSync(file), parts = [];
for (let at = 8; at < png.length; ) { const n = png.readUInt32BE(at); parts.push([png.toString('latin1', at + 4, at + 8), png.subarray(at + 8, at + 8 + n)]); at += n + 12; }
const [w] = [parts[0][1].readUInt32BE(0)], raw = inflateSync(Buffer.concat(parts.filter(([k]) => k === 'IDAT').map(([, d]) => d))), line = w * 4 + 1;
if (parts[0][1][9] !== 6) throw new Error('the picture is not RGBA');
for (let y = 0; y * line < raw.length; y++) { if (raw[y * line]) throw new Error('the picture is filtered'); for (let x = 0; x < w; x++) { const i = y * line + 1 + x * 4, clear = CLEAR[raw.toString('hex', i, i + 3)]; if (clear && raw[i + 3]) raw[i + 3] = clear; } }
const chunk = (kind, data) => { const b = Buffer.alloc(data.length + 12); b.writeUInt32BE(data.length, 0); b.write(kind, 4, 'latin1'); data.copy(b, 8); b.writeUInt32BE(crc32(b.subarray(4, data.length + 8)), data.length + 8); return b; };
writeFileSync(file, Buffer.concat([png.subarray(0, 8), chunk('IHDR', parts[0][1]), chunk('IDAT', deflateSync(raw)), chunk('IEND', Buffer.alloc(0))]));
