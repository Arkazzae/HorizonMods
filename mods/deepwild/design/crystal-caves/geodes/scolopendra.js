// The scolopendra of the page: how its rings follow the head, and the three scenes with it. Lengths are blocks.
const V = {
  add: (a, b, t = 1) => a.map((v, i) => v + b[i] * t),
  sub: (a, b) => a.map((v, i) => v - b[i]),
  dot: (a, b) => a.reduce((n, v, i) => n + v * b[i], 0),
  cross: (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]],
  mix: (a, b, t) => a.map((v, i) => v + (b[i] - v) * t),
  unit: (a) => { const l = Math.hypot(...a) || 1; return a.map((v) => v / l); },
};
const UP = [0, 1, 0];
const angle = (a, b) => ((((b - a) % (2 * Math.PI)) + 3 * Math.PI) % (2 * Math.PI)) - Math.PI;
/** The light at any place in the air, without steps from block to block. */
function soft(cave, p) {
  const low = p.map((v) => Math.floor(v - 0.5));
  const f = p.map((v, i) => v - 0.5 - low[i]);
  let [sum, all] = [0, 0];
  for (let i = 0; i < 8; i++) {
    const at = low.map((v, k) => v + ((i >> k) & 1));
    if (cave.kind(...at) === CUBE) continue;
    const share = f.reduce((n, v, k) => n * ((i >> k) & 1 ? v : 1 - v), 1);
    sum += cave.bright(...at) * share;
    all += share;
  }
  return lightOf(cave, Math.max(0.07, sum / Math.max(0.05, all)));
}

/** The way of the head. Every place has the side that its back is on. */
class Trail {
  static STEP = 1 / 16;
  points = [];
  constructor(keys) { this.extend(keys); }
  get long() { return (this.points.length - 1) * Trail.STEP; }
  /** Goes on through more places, `[place, back]` each, in one smooth line. */
  extend(keys) {
    const end = this.points.length - 1;
    const all = end > 0 ? [this.points[Math.max(0, end - 8)], this.points[end], ...keys] : [keys[0], ...keys];
    all.push(all.at(-1));
    const fine = [];
    for (let i = 1; i < all.length - 2; i++) for (let k = 0; k < 24; k++) {
      const t = k / 24;
      const [a, b, c, d] = [all[i - 1][0], all[i][0], all[i + 1][0], all[i + 2][0]];
      fine.push([b.map((v, j) => 0.5 * (2 * v + (c[j] - a[j]) * t + (2 * a[j] - 5 * v + 4 * c[j] - d[j]) * t * t + (3 * v - a[j] - 3 * c[j] + d[j]) * t * t * t)), V.mix(all[i][1], all[i + 1][1], ease(t))]);
    }
    fine.push(all.at(-1));
    if (!this.points.length) this.points.push(fine[0]);
    let last = this.points.at(-1)[0];
    let rest = Trail.STEP;
    for (const [p, n] of fine) {
      let gap = Math.hypot(...V.sub(p, last));
      while (gap >= rest) {
        last = V.add(last, V.unit(V.sub(p, last)), rest);
        this.points.push([last, n]);
        gap = Math.hypot(...V.sub(p, last));
        rest = Trail.STEP;
      }
      rest -= gap;
      last = p;
    }
    return this;
  }
  /** Forgets everything after a place, so that the head can go on from there. */
  cut(s) { this.points.length = Math.min(this.points.length, Math.max(2, Math.round(s / Trail.STEP) + 1)); return this; }
  at(s) {
    const f = s / Trail.STEP;
    const i = Math.min(this.points.length - 2, Math.max(0, Math.floor(f)));
    return [V.mix(this.points[i][0], this.points[i + 1][0], f - i), V.mix(this.points[i][1], this.points[i + 1][1], Math.min(1, Math.max(0, f - i)))];
  }
  frame(s) {
    const [p, back] = this.at(s);
    const t = V.unit(V.sub(this.at(s + 0.24)[0], this.at(s - 0.24)[0]));
    const n = V.unit(V.add(back, t, -V.dot(back, t)));
    const x = V.cross(n, t);
    return { p, n, t, m: new Float32Array([...x, 0, ...n, 0, ...t, 0, ...p.map((v) => v * 16), 1]) };
  }
}

const RINGS = 20;
/** How far behind the neck the first ring is, and one ring behind the other. */
const [NECK, RING] = [5 / 16, 9 / 16];
const BODY = NECK + RING * (RINGS + 1);
class Scolopendra {
  constructor(stage) {
    this.stage = stage;
    [this.head, this.ring, this.tail] = DATA.scolopendra.map((m) => new Mob(stage, m));
  }
  async load() { await Promise.all([this.head, this.ring, this.tail].map((m) => m.load())); return this; }
  /** Bones with turns on top of how the model was built. */
  posed(mob, place, turns, sizes = {}) {
    const { bones } = mob.model;
    const out = new Float32Array(16 * 40);
    const all = [];
    bones.forEach((b, i) => {
      const parent = b.parent < 0 ? [0, 0, 0] : bones[b.parent].pivot;
      const s = sizes[b.name] ?? 1;
      const add = turns[b.name] ?? [0, 0, 0];
      all[i] = M.mul(b.parent < 0 ? place : all[b.parent], M.bone(b.pivot.map((v, j) => v - parent[j]), b.turn.map((v, j) => v + add[j]), [s, s, s]));
      out.set(all[i], i * 16);
    });
    return out;
  }
  /** The legs of one ring. They go in waves, and a foot stays where it stands. */
  legs(s, i, { fold = 0, curl = 0, pace = 1, time = 0, reach = 1 }) {
    const turns = {};
    for (const [name, side, half] of [['leg_l', 1, 0], ['leg_r', -1, Math.PI]]) {
      const phase = (s / 1.28) * 2 * Math.PI + i * 0.66 + half;
      const twitch = Math.max(0, Math.sin(time * (2.1 + rnd(i, side, 4)) + rnd(i, side) * 40) - 0.93) * 120 * (1 - fold);
      const swing = Math.sin(phase) * 23 * reach * (1 - fold);
      const lift = Math.max(0, Math.cos(phase)) * 17 * pace * (1 - fold) + twitch;
      turns[name + '_1'] = [0, side * (84 * fold - swing), side * (lift - 30 * fold - 34 * curl)];
      turns[name + '_2'] = [0, 0, side * (70 * fold - 22 * curl - lift * 0.5)];
      turns[name + '_3'] = [0, 0, side * (20 * fold - 26 * curl)];
    }
    return turns;
  }
  /** `o.open` opens the venom claws, `o.gape` the mouth, `o.feel` is how much it searches, and `o.tilt` turns its head. */
  draw(trail, s, o, skin, light) {
    const { time = 0, fold = 0, open = 0, gape = 0, feel = 1, tilt = [0, 0, 0] } = o;
    const ambient = ({ p, n }) => light(V.add(p, n, 0.45));
    const h = trail.frame(s);
    const turns = { body: tilt };
    for (const [name, side, k] of [['l', 1, 0], ['r', -1, 1.7]]) {
      turns['lip_' + name] = [0, side * 78 * gape, 0];
      turns['palp_' + name] = [Math.sin(time * 9 + k) * 9 * feel, side * 14 * gape, 0];
      turns['hook_' + name] = [0, side * (26 * open - 6 * fold), 0];
      turns['fang_' + name] = [0, side * 4 * open, 0];
      turns['tip_' + name] = [0, side * -8 * open, 0];
      for (let i = 0; i < 4; i++) {
        const wave = (speed, lag) => Math.sin(time * speed - i * lag + k * 2.3);
        // At rest they lie under the body.
        turns[`feel_${name}${i}`] = i ? [wave(3.1, 0.9) * 13 * feel, side * wave(2.3, 0.8) * 12 * feel, 0] : [wave(1.9, 0) * 17 * feel + 176 * fold, side * (wave(1.3, 0) * 15 * feel - 20 * fold), 0];
      }
    }
    // At rest the mouth and the claws are drawn in, and only the black plate shows.
    const out = ease((0.96 - fold) * 1.6) || 0.001;
    const grown = Object.fromEntries(['maw', 'lip_l', 'lip_r', 'hook_l', 'hook_r', 'palp_l', 'palp_r'].map((n) => [n, out]));
    this.head.draw(this.posed(this.head, h.m, turns, { ...grown, gema: 0.8, gemb: 0.8 }), skin, ambient(h));
    for (let i = 0; i <= RINGS; i++) {
      const f = trail.frame(s - NECK - RING * i - (i === RINGS ? 0.06 : 0));
      const last = i === RINGS;
      // Crystals grow on it here and there, and the plates show in between. Those near the ends are small.
      const size = Math.min(1, 0.4 + 0.15 * Math.min(i, RINGS - 1 - i)) * (0.62 + 0.45 * rnd(i, 3));
      const grown = [i % 3 === 1 || rnd(i, 8) > 0.86 ? size : 0, i % 3 === 2 || rnd(i, 5) > 0.7 ? size * 0.85 : 0, i % 3 === 0 || rnd(i, 6) > 0.6 ? size * 0.8 : 0];
      const sizes = last ? {} : Object.fromEntries(grown.flatMap((v, k) => [[`gem_${k}a`, v], [`gem_${k}b`, v]]));
      const legs = this.legs(s, i, last ? { ...o, curl: (o.curl ?? 0) * 0.3, reach: 0.35 } : o);
      if (last) for (const [n, side] of [['leg_l_1', 1], ['leg_r_1', -1]]) legs[n] = V.add(legs[n], [0, side * 52 * (1 - fold), side * -8]);
      const mob = last ? this.tail : this.ring;
      mob.draw(this.posed(mob, f.m, legs, sizes), skin, ambient(f));
    }
  }
}

/* --------------------------------------------------------------- scenes */

/** How far it is through the air in one direction. */
function reach(cave, p, d, far = 24, fine = 0.25) { for (let s = 0; s < far; s += fine) if (cave.solid(...V.add(p, d, s))) return s; return far; }
/** Heights along a line, without the corners of single blocks. `low` keeps to the lower ones, for a roof. */
const even = (list, low) => list.map((_, i) => { const near = list.slice(Math.max(0, i - 2), i + 3); const edge = near.map((_, k) => { const at = list.slice(Math.max(0, i - 2 + k - 1), i - 2 + k + 2); return at.length ? (low ? Math.min(...at) : Math.max(...at)) : near[k]; }); return edge.reduce((a, b) => a + b, 0) / edge.length; });

/** How high the roof is above the eyes, some way ahead. */
function roofOver(cave, eye, way, d) {
  const p = V.add(eye, way, d);
  for (let k = 0.2; k > -2; k -= 0.4) if (!cave.solid(...V.add(p, UP, k))) return k + reach(cave, V.add(p, UP, k), UP, 12);
  return 1;
}

/** Meeting it face to face. The viewer is the prey: whoever moves while it feels around gets caught. */
class Meeting {
  static name = 'Spotkanie';
  constructor(cave) {
    this.cave = cave;
    cave.meeting ??= Meeting.find(cave);
    Object.assign(this, cave.meeting);
    const right = V.cross(this.way, UP);
    this.right = right;
    const roof = [];
    for (let d = 15; d >= 1.7; d -= 0.5) roof.push(d);
    const tops = even(roof.map((d) => this.roof(d)), true);
    this.trail = new Trail(roof.map((d, i) => [this.spot(d, tops[i], Math.sin(d * 0.75) * 0.5 * ease((d - 2) / 3)), [0, -1, 0]]));
    this.corner = this.trail.long;
    // It hangs down and bends towards the face of the prey, upside down.
    const top = tops.at(-1);
    this.trail.extend([[this.spot(1.72, Math.max(0.9, top - 0.55)), this.way], ...(top > 2 ? [[this.spot(1.74, (top + 0.5) / 2), this.way]] : []), [this.spot(1.9, 0.74), this.way], [this.spot(1.72, 0.37), V.unit(V.add([0, -1, 0], this.way, 0.5))], [this.spot(1.5, 0.33), [0, -1, 0]]]);
    this.start();
  }
  /** A place on the ground with room around it, a roof not too high, and level ground ahead. */
  static find(cave) {
    let [best, top] = [null, -1e9];
    const spots = [...cave.ground, ...Array.from({ length: 110 }, (_, i) => cave.route.at((cave.route.long * i) / 110))];
    for (const [x, y, z] of spots) {
      const feet = [Math.floor(x) + 0.5, Math.round(y), Math.floor(z) + 0.5];
      const eye = V.add(feet, UP, EYE);
      const high = reach(cave, eye, UP, 12);
      // Nobody else hangs there.
      if (cave.hang.some((h) => Math.hypot(...V.sub(h, eye)) < 15)) continue;
      if (high < 1.9 || high > 6 || cave.solid(...eye) || cave.away(...eye.map(Math.floor)) < 20) continue;
      for (let n = 0; n < 16; n++) {
        const way = [Math.sin((n * Math.PI) / 8), 0, Math.cos((n * Math.PI) / 8)];
        let score = -Math.abs(high - 2.8) * 1.5;
        for (let a = 0; a < 12; a++) for (const h of [-0.7, 0.3, 1.2]) score -= reach(cave, V.add(eye, UP, h), [Math.sin(a * 0.524), 0, Math.cos(a * 0.524)], 2.6) < 2.5 ? 1 : 0;
        // The whole row has to lie on a level roof, in the light, and in sight of whoever stands below.
        let above = high;
        for (let d = 1.5; d < 13.5; d++) {
          const roof = roofOver(cave, eye, way, d);
          const q = V.add(V.add(eye, way, d), UP, roof - 0.45);
          const line = V.sub(q, eye);
          const far = Math.hypot(...line);
          score += reach(cave, eye, V.unit(line), far) >= far - 0.3 ? 1.5 + soft(cave, q)[1] * 2.2 : -2;
          score -= Math.min(4, Math.abs(roof - above)) * (d < 10 ? 1.2 : 0.4) + (cave.solid(...V.add(eye, way, d)) ? 2 : Math.abs(reach(cave, V.add(eye, way, d), [0, -1, 0], 6) - EYE) * 0.3);
          above = roof;
        }
        if (score > top) [top, best] = [score, { feet, eye, way }];
      }
    }
    return best;
  }
  /** A place in front of the prey: how far, how high above its eyes, and to which side. */
  spot(d, h, side = 0) { return V.add(V.add(V.add(this.eye, this.way, d), UP, h), this.right, side); }
  roof(d) { return roofOver(this.cave, this.eye, this.way, d); }
  ground(p) { for (let k = 1.4; k > -5; k -= 0.25) if (this.cave.solid(...V.add(p, UP, k - 0.25)) && !this.cave.solid(...V.add(p, UP, k))) return p[1] + Math.floor(k) + (Math.ceil(p[1] + k) - p[1] - Math.ceil(k)); return this.feet[1]; }
  start() {
    this.stage = 'quiet';
    Object.assign(this, { time: 0, since: 0, s: this.corner - 3.4, fold: 1, curl: 0, open: 0, gape: 0, feel: 0, pace: 0, tilt: [0, 0, 0], shake: 0, hurt: 0, grey: 0, bites: 0, hits: 0, pause: 0, moved: false });
    this.yaw = Math.atan2(this.way[0], this.way[2]);
    this.pitch = 0.52;
  }
  to(stage) { this.stage = stage; this.since = 0; this.moved = false; }
  /** While it searches, every move counts. */
  get still() { return this.stage === 'feel' || this.stage === 'hang'; }
  get free() { return this.stage === 'quiet' || this.stage === 'wake' || this.stage === 'gone'; }
  get said() {
    return {
      quiet: 'Nad tobą wisi rząd kryształów.', wake: this.since < 0.9 ? 'Nad tobą wisi rząd kryształów.' : 'Kolory gasną. Jest blisko.', hang: 'Nie ruszaj się. Prawie nic nie widzi.', feel: 'Nie ruszaj się. Prawie nic nie widzi.',
      back: 'Nie znalazła cię. Poczekaj, aż przejdzie.', pass: this.pause > 0 ? 'Zamarła. Poczuła ruch.' : 'Nie znalazła cię. Poczekaj, aż przejdzie.', strike: '', hold: this.bites < 3 ? 'Uderz ją w głowę: kliknij.' : '', free: this.hits ? 'Trafiona w głowę puszcza.' : 'Ukąsiła trzy razy i puszcza.', gone: this.hits || this.bites ? 'Uciekła.' : 'Poszła dalej.',
    }[this.stage];
  }
  hit() { if (this.stage === 'hold' && this.since > 0.25) { this.hits++; this.hurt = 0; this.shake = 0.6; this.leave(); } }
  turnTo(dt, pitch) { const k = 1 - Math.exp(-dt * 3.2); this.yaw += angle(this.yaw, Math.atan2(this.way[0], this.way[2])) * k; this.pitch += (pitch - this.pitch) * k; }
  /** From where it is down to the ground and away. */
  pass() {
    const keys = [[this.spot(1.74, -0.3), this.way], [this.spot(1.78, -1.1), V.unit(V.add(this.way, UP, 0.25))]];
    for (let d = 2.3; d < 20; d += 0.8) { const p = V.add(V.add(this.feet, this.way, d), this.right, Math.sin((d - 2.3) * 0.5) * 0.7); keys.push([[p[0], this.ground(p), p[2]], UP]); }
    const level = even(keys.slice(2).map(([p]) => p[1]), false);
    level.forEach((y, i) => (keys[i + 2][0][1] = y));
    this.trail.cut(this.s).extend(keys);
  }
  /** Twice around the prey, and then up in front of its face. */
  coil() {
    const keys = [];
    const round = (a, r, h, n = 0) => { const out = V.unit(V.add(V.add([0, 0, 0], this.way, Math.cos(a)), this.right, Math.sin(a))); return [V.add(V.add(this.eye, out, r), UP, h), V.unit(V.add(out, UP, n))]; };
    for (const [a, r, h] of [[0.5, 1.5, 0.86], [1.25, 1.2, 0.72], [2, 1.12, 0.55], [2.8, 1.1, 0.4], [3.6, 1.1, 0.16], [4.4, 1.12, -0.14], [5.2, 1.18, -0.48], [6, 1.24, -0.74], [6.8, 1.2, -0.86], [7.6, 1.12, -0.92], [8.4, 1.1, -0.96], [9.2, 1.1, -1], [10, 1.1, -1.02], [10.8, 1.14, -1], [11.6, 1.24, -0.95], [12.2, 1.36, -0.78]]) keys.push(round(a, r, h));
    keys.push([this.spot(1.8, -0.68), this.way], [this.spot(1.68, -0.42), V.unit(V.add(UP, this.way, 0.7))], [this.spot(1.4, -0.33), UP]);
    this.trail.cut(this.s).extend(keys);
  }
  leave() {
    this.to('free');
    this.goal = this.s - 1.3;
  }
  step(dt) {
    this.time += dt;
    this.since += dt;
    const k = (speed) => 1 - Math.exp(-dt * speed);
    const go = (name, v, speed) => (this[name] += (v - this[name]) * k(speed));
    const before = this.s;
    const { since: t } = this;
    const near = { quiet: 0, wake: 0.75 * ease((t - 0.8) / 2.5), gone: 0 }[this.stage] ?? 0.8;
    go('grey', this.stage === 'pass' ? 0.8 - 0.8 * ease((t - 3.5) / 4) : near, 2);
    go('hurt', 0, 2.2);
    go('shake', 0, 6);
    switch (this.stage) {
      case 'quiet':
        if (t > 2.8) this.to('wake');
        break;
      case 'wake':
        // First the legs come out, all along the row.
        go('fold', 0, 3.4);
        go('feel', 1, 2);
        if (t > 1.5) this.s = Math.min(this.corner, this.s + dt * 2.3);
        if (t > 1.5) this.turnTo(dt, 0.34);
        if (this.s >= this.corner) this.to('hang');
        break;
      case 'hang':
        this.turnTo(dt, 0.06);
        this.s = Math.min(this.trail.long, this.s + dt * (this.s > this.trail.long - 1.2 ? 0.75 : 1.5));
        if (this.moved && this.s > this.trail.long - 1.4) this.strike();
        else if (this.s >= this.trail.long) this.to('feel');
        break;
      case 'feel': {
        this.turnTo(dt, 0.04);
        go('feel', 1.25, 2);
        go('open', 0.35 + 0.3 * Math.sin(t * 2.2), 4);
        go('gape', t > 2.6 && t < 3.9 ? 0.8 : 0, 4);
        const side = [0, 14, -18, 9, 0][Math.min(4, Math.floor(t * 1.05))];
        this.tilt = V.mix(this.tilt, [Math.sin(t * 1.7) * 4, side, side * 0.9], k(5));
        this.s = this.trail.long + Math.sin(t * 1.4) * 0.05 + 0.12 * ease((t - 2.4) / 0.8) - 0.12 * ease((t - 3.8) / 0.6);
        if (this.moved) this.strike();
        else if (t > 4.9) { this.goal = this.trail.long - 1.25; this.to('back'); }
        break;
      }
      case 'back':
        this.tilt = V.mix(this.tilt, [0, 0, 0], k(5));
        go('open', 0, 3); go('gape', 0, 5);
        this.s = Math.max(this.goal, this.s - dt * 1.3);
        if (this.s <= this.goal) { this.pass(); this.to('pass'); }
        break;
      case 'pass':
        if (this.moved && this.pause <= 0 && t < 5) this.pause = 1.5;
        this.moved = false;
        this.pause -= dt;
        go('feel', this.pause > 0 ? 0.15 : 1, 5);
        if (this.pause <= 0) this.s += dt * 2.7 * ease((t + 0.3) / 0.8);
        this.turnTo(dt, -0.16 * ease((t - 1) / 2));
        if (this.s > this.trail.long + BODY * 0.55) this.to('gone');
        break;
      case 'strike':
        this.turnTo(dt * 2.5, 0.02);
        this.tilt = V.mix(this.tilt, [0, 0, 0], k(12));
        go('open', 1, 12);
        if (this.goal !== null) {
          this.s = Math.max(this.goal, this.s - dt * 5);
          if (this.s <= this.goal) { this.goal = null; this.coil(); }
        } else {
          go('curl', 1, 2.6);
          go('shake', 0.5, 9);
          const left = this.trail.long - this.s;
          this.s = Math.min(this.trail.long, this.s + dt * Math.min(17, 1.1 + left * 5));
          if (left < 0.03) this.to('hold');
        }
        break;
      case 'hold': {
        go('curl', 1, 4);
        this.turnTo(dt, 0.02);
        const beat = (t - 2.1) / 1.15;
        const n = Math.floor(beat);
        const f = beat - n;
        // It looks first. Then it bites three times.
        const snap = beat > 0 && f < 0.2 ? Math.sin((f / 0.2) * Math.PI) : 0;
        this.s = this.trail.long + 0.16 * ease(t / 1.6) + snap * 0.24;
        go('gape', 0.35 + 0.65 * ease((t - 0.7) / 0.9), 5);
        go('open', snap > 0.3 ? 0 : 0.75 + 0.25 * Math.sin(t * 5), 14);
        this.tilt = V.mix(this.tilt, [Math.sin(t * 1.3) * 3, Math.sin(t * 0.9) * 5, t < 0.5 ? 0 : t < 1.5 ? 24 : -8], k(3.5));
        if (beat > 0 && n + 1 > this.bites && f > 0.08) { this.bites = n + 1; this.hurt = 1; this.shake = 1; }
        if (this.bites >= 3 && f > 0.5) this.leave();
        break;
      }
      case 'free':
        go('gape', 0, 6); go('open', 0.6, 6);
        this.tilt = V.mix(this.tilt, this.hits && t < 0.4 ? [-38, 20, 0] : [0, 0, 0], k(10));
        if (this.goal !== null) {
          this.s = Math.max(this.goal, this.s - dt * 5.5);
          if (this.s <= this.goal) {
            this.goal = null;
            const keys = [[this.spot(1.9, -1.15, 0.5), V.unit(V.add(UP, this.way, 0.6))]];
            for (let d = 2.8; d < 20; d += 0.8) { const p = V.add(V.add(this.feet, this.way, d), this.right, 0.9 + Math.sin(d * 0.5) * 0.5); keys.push([[p[0], this.ground(p), p[2]], UP]); }
            even(keys.slice(1).map(([p]) => p[1]), false).forEach((y, i) => (keys[i + 1][0][1] = y));
            this.trail.cut(this.s).extend(keys);
          }
        } else {
          go('curl', 0, 1.6);
          this.s += dt * 8 * ease(t / 0.9);
          if (this.s > this.trail.long + BODY * 0.55) this.to('gone');
        }
        this.turnTo(dt, -0.1);
        break;
      default:
    }
    const speed = Math.abs(this.s - before) / Math.max(dt, 1e-4);
    this.speed = speed;
    this.pace += (Math.min(1, speed / 1.2) - this.pace) * k(8);
  }
  strike() { this.goal = this.s - 0.7; this.to('strike'); }
  get camera() {
    const j = (a, b) => (Math.sin(this.time * a) + Math.sin(this.time * b)) * 0.5 * this.shake * 0.06;
    return { at: V.add(this.feet, [j(61, 83), j(71, 53) + Math.sin(this.time * 1.5) * 0.012, j(47, 91)]), yaw: this.yaw + j(57, 77) * 0.6, pitch: this.pitch + j(67, 43) * 0.6 };
  }
  get shown() { return this.stage !== 'gone'; }
}

/** It pours over the beam that the viewer stands on. */
class Crossing {
  static name = 'Na belce';
  free = true;
  shown = true;
  hurt = 0;
  constructor(cave) {
    this.cave = cave;
    const best = (cave.beam ??= Crossing.find(cave));
    const { way, side, up, axis, out, stands } = best;
    const on = (t, q) => { const near = [-0.3, 0, 0.3].flatMap((k) => [-0.25, 0, 0.25].map((m) => out(t + k, q + m)[1])); const [d] = out(t, q); return [V.add(axis(t), d, Math.max(...near)), d]; };
    const keys = [];
    for (let t = 20; t > 5; t -= 1) keys.push(on(stands + t, Math.PI));
    for (let n = 0; n <= 16; n++) keys.push(on(stands + 5 - Math.sin((n / 16) * Math.PI) * 0.7, Math.PI + (n / 16) * 2 * Math.PI * 0.98));
    for (let t = 5.5; t < 22; t += 1) keys.push(on(stands + t, Math.PI * 2.98));
    this.trail = new Trail(keys);
    this.top = 15 + 1.1 * Math.PI * 2.2;
    let least = 1e9;
    for (let s = 12; s < this.trail.long - 10; s += 0.1) { const [, n] = this.trail.at(s); const d = 1 - V.dot(n, up); if (d < least) [least, this.top] = [d, s]; }
    const feet = V.add(axis(stands), up, 1.75);
    let y = Math.round(feet[1]) + 3;
    while (y > 1 && !cave.solid(feet[0], y - 1, feet[2])) y--;
    this.feet = [feet[0], y, feet[2]];
    this.yaw = Math.atan2(way[0], way[2]);
    this.pitch = -0.2;
    this.start();
  }
  /** The beam, and the place on it, with the most air around and below. */
  static find(cave) {
    const { tour } = cave.head;
    let [best, top] = [null, -1e9];
    for (const [a, b] of [[tour[3], tour[4]], [tour[5], tour[6]]]) {
      const way = V.unit(V.sub(b, a));
      const side = V.unit(V.cross(way, UP));
      const up = V.cross(side, way);
      const axis = (t) => V.add(V.add(a, way, t), up, -1.75);
      const out = (t, q) => { const d = V.add(V.add([0, 0, 0], up, Math.cos(q)), side, Math.sin(q)); let r = 1.2; while (r < 3.4 && cave.solid(...V.add(axis(t), d, r))) r += 0.1; return [d, r]; };
      for (let stands = 3; stands < Math.hypot(...V.sub(b, a)) - 10; stands += 1) {
        let score = 0;
        for (let t = stands - 1; t < stands + 14; t++) for (let q = 0; q < 8; q++) {
          const [d, r] = out(t, (q * Math.PI) / 4);
          const near = t < stands + 9 ? 1 : 0.4;
          const edge = V.add(axis(t), d, r + 0.5);
          score += near * (Math.min(6, reach(cave, edge, d, 6, 0.5)) * 0.2 + cave.bright(...edge.map(Math.floor)) * 2 - (r > 2.6 ? 2 : 0));
        }
        if (score > top) [top, best] = [score, { way, side, up, axis, out, stands }];
      }
    }
    return best;
  }
  start() { Object.assign(this, { time: 0, s: this.top - 9, grey: 0, feel: 1, pace: 1, open: 0.2, tilt: [0, 0, 0], speed: 0 }); }
  get said() { return this.s < this.top - 3.4 ? 'Jesteś na belce. Coś idzie pod spodem.' : this.s < this.top + BODY ? 'Ma ponad dwanaście bloków długości.' : 'Wróciła pod spód.'; }
  step(dt) {
    this.time += dt;
    const before = this.s;
    // In the middle of the beam it stops and feels for who stands there.
    const stop = this.wait === undefined && this.s >= this.top + 0.2;
    if (stop) this.wait = 2.2;
    if (this.wait > 0) {
      this.wait -= dt;
      this.tilt = V.mix(this.tilt, [0, this.wait > 0.4 ? -58 : 0, 0], 1 - Math.exp(-dt * 5));
    } else {
      this.tilt = V.mix(this.tilt, [0, 0, 0], 1 - Math.exp(-dt * 5));
      this.s += dt * (this.s < this.top ? 2.4 : 3);
    }
    if (this.s > this.top + BODY + 7) { this.start(); this.wait = undefined; }
    this.speed = Math.abs(this.s - before) / Math.max(dt, 1e-4);
    this.pace += (Math.min(1, this.speed) - this.pace) * (1 - Math.exp(-dt * 8));
    const goal = ease((this.s - this.top + 7) / 5) * (1 - ease((this.s - this.top - BODY) / 5)) * 0.65;
    this.grey += (goal - this.grey) * (1 - Math.exp(-dt * 2));
  }
  hit() {}
  get camera() { return { at: this.feet, yaw: this.yaw, pitch: this.pitch }; }
}

/** The whole animal on a round piece of the cave, to look at from all sides. */
class Model {
  static name = 'Z bliska';
  free = true;
  shown = true;
  hurt = 0;
  grey = 0;
  turn = [0.7, 0.62];
  zoom = 1;
  constructor(cave) {
    const size = [21, 9, 21];
    const names = ['Air', 'Basalt', 'Calcite', 'Small(Cluster, 0, true)', 'Small(Druse, 0, false)', 'Small(Bud, 0, false)', 'Small(Base, 0, false)', 'Small(Frustum, 0, false)', 'Small(Tip, 0, true)', 'Tuff', 'Crystal(Deep, Y, true)'];
    const cells = new Uint8Array(size[0] * size[1] * size[2]);
    const put = (x, y, z, v) => (cells[(y * size[2] + z) * size[0] + x] = v);
    for (let x = 1; x < 20; x++) for (let z = 1; z < 20; z++) for (let y = 1; y < 4; y++) {
      const far = Math.hypot(x - 10, z - 10) + (rnd(x, z, 6) - 0.5) * 1.1;
      if (far < 6.9 - (3 - y) * 1.3) put(x, y, z, y === 3 && rnd(x >> 1, z >> 1, 2) > 0.72 ? 2 : rnd(x, y, z) > 0.86 ? 9 : 1);
    }
    for (const [x, z, v] of [[10, 10, 3], [9, 10, 4], [10, 11, 5], [11, 9, 4], [5, 13, 4], [15, 8, 5]]) put(x, 4, z, v);
    for (const [x, z, n] of [[11, 10, 3], [9, 11, 2]]) for (let i = 0; i < n; i++) put(x, 4 + i, z, i === n - 1 ? 8 : i === n - 2 ? 7 : 6);
    this.cave = new Cave({ size, names, hue: cave.hue }, cells);
    const keys = [];
    for (let a = 0; a < 2 * Math.PI * 26; a += 0.3) { const r = 4.3 + Math.sin(a * 3) * 0.55; keys.push([[10.5 + Math.cos(a) * r, 4, 10.5 + Math.sin(a) * r], UP]); }
    this.trail = new Trail(keys);
    this.start();
  }
  start() { Object.assign(this, { time: 0, s: 14, fold: 1, feel: 0, pace: 0, open: 0, gape: 0, tilt: [0, 0, 0], speed: 0 }); }
  get said() { const t = this.time % 20; return t < 4 ? 'Udaje rząd kryształów.' : t < 15 ? 'Idzie.' : 'Grozi.'; }
  step(dt) {
    this.time += dt;
    const t = this.time % 20;
    const k = (speed) => 1 - Math.exp(-dt * speed);
    const go = (name, v, speed) => (this[name] += (v - this[name]) * k(speed));
    go('fold', t < 3.6 || t > 19.2 ? 1 : 0, 3);
    go('feel', t < 3.6 || t > 19.2 ? 0 : 1, 3);
    const speed = t > 5 && t < 15 ? 2.3 : 0;
    go('speed', speed, 5);
    this.s += this.speed * dt;
    if (this.s > this.trail.long - 4) this.s -= Math.floor((this.trail.long - 30) / 26.9) * 26.9;
    this.pace = Math.min(1, this.speed);
    const threat = t > 15.4 && t < 19;
    go('open', threat ? 0.8 + 0.2 * Math.sin(this.time * 6) : 0, 6);
    go('gape', threat ? 1 : 0, 5);
    this.tilt = V.mix(this.tilt, threat ? [-24, Math.sin(this.time * 1.4) * 18, 0] : [0, 0, 0], k(4));
  }
  hit() {}
  get camera() { return null; }
}
const SCENES = { meet: Meeting, beam: Crossing, look: Model };

/** Its sounds: many small claws on stone, and a heart. Made on the spot, so the page needs no files. */
class Sounds {
  on = false;
  due = 0;
  beat = 0;
  toggle() {
    this.on = !this.on;
    if (!this.on) return void this.air?.suspend();
    if (!this.air) {
      this.air = new AudioContext();
      const { sampleRate } = this.air;
      this.noise = this.air.createBuffer(1, sampleRate * 0.2, sampleRate);
      const data = this.noise.getChannelData(0);
      for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
    }
    this.air.resume();
  }
  tap(pitch, loud, long, side = 0) {
    const { air } = this;
    const [from, tone, level, pan] = [air.createBufferSource(), air.createBiquadFilter(), air.createGain(), air.createStereoPanner()];
    from.buffer = this.noise;
    Object.assign(tone, { type: 'bandpass' }).frequency.value = pitch;
    tone.Q.value = 5;
    pan.pan.value = side;
    level.gain.setValueAtTime(loud, air.currentTime);
    level.gain.exponentialRampToValueAtTime(0.0005, air.currentTime + long);
    from.connect(tone).connect(level).connect(pan).connect(air.destination);
    from.start(0, Math.random() * 0.1, long + 0.02);
  }
  thump() {
    const { air } = this;
    for (const [at, loud] of [[0, 0.5], [0.17, 0.34]]) {
      const [from, level] = [air.createOscillator(), air.createGain()];
      const t = air.currentTime + at;
      from.frequency.setValueAtTime(64, t);
      from.frequency.exponentialRampToValueAtTime(38, t + 0.14);
      level.gain.setValueAtTime(loud, t);
      level.gain.exponentialRampToValueAtTime(0.001, t + 0.18);
      from.connect(level).connect(air.destination);
      from.start(t);
      from.stop(t + 0.2);
    }
  }
  step(scene, dt) {
    if (!this.on || !scene.shown) return;
    const near = scene.grey ?? 0;
    this.due -= dt * Math.min(46, scene.speed * 11);
    while (this.due < 0) { this.due += 0.6 + Math.random() * 0.8; this.tap(2300 + Math.random() * 2600, 0.05 + 0.12 * near, 0.03 + Math.random() * 0.02, Math.random() * 1.4 - 0.7); }
    this.beat -= dt;
    if (near > 0.5 && this.beat < 0) { this.beat = scene.stage === 'hold' || scene.stage === 'strike' ? 0.5 : 0.95; this.thump(); }
    if (scene.bites > (this.bites ?? 0)) this.tap(420, 1.2, 0.16);
    this.bites = scene.bites ?? 0;
  }
}
