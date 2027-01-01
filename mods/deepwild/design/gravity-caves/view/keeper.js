// The spider. Nothing here is a recorded clip: it looks for a way over the blocks, each foot feels for a hold with rays, and
// two joints bend so that the leg reaches it. The mod could do the same, since its mobs can have bones that code lays.
const HIPS = [[6.5, 4.5], [7, 1.5], [7, -1.5], [6.5, -4.5]];
const SPREAD = [[34, 29], [70, 27], [108, 27], [146, 30]];
const [HIP, THIGH, SHIN, FOOT] = [7, 17, 20, 11.5];

class Keeper {
  constructor(world, mob, cell, side = 1) {
    Object.assign(this, { world, mob, node: [...cell, side], path: [], along: 0, speed: 0, clock: 0, angry: false, strike: 0, loose: null });
    this.bones = Object.fromEntries(mob.model.bones.map((b, i) => [b.name, i]));
    const { at, up } = this.spot(this.node);
    Object.assign(this, { up, fwd: unit(cross(up, Math.abs(up[1]) > 0.5 ? [1, 0, 0] : [0, 1, 0])), ground: at, pos: add(at, up, 0.8), drift: [0, 0, 0] });
    this.legs = Array.from({ length: 8 }, (_, i) => { const hold = this.reach(i); return { foot: hold.at, normal: hold.normal, t: 1, from: hold.at, to: hold.at, held: hold.held }; });
  }
  /** A node is a free block and the side on which it has something to stand on. */
  spot([x, y, z, side]) { return { at: [x, y, z].map((v, i) => v + 0.5 + SIX[side][i] * 0.5), up: SIX[side].map((v) => 0 - v) }; }
  key([x, y, z, side]) { return this.world.id(x, y, z) * 6 + side; }
  fits([x, y, z, side]) {
    const { world } = this;
    const n = SIX[side];
    return world.inside(x, y, z) && world.open(x, y, z) && world.inside(x + n[0], y + n[1], z + n[2]) && !world.open(x + n[0], y + n[1], z + n[2]) && world.open(x - n[0], y - n[1], z - n[2]) && world.inside(x - n[0], y - n[1], z - n[2]);
  }
  steps([x, y, z, side]) {
    const { world } = this;
    const n = SIX[side];
    const out = [];
    SIX.forEach((t, way) => {
      if (way >> 1 === side >> 1) return;
      const [a, b, c] = [x + t[0], y + t[1], z + t[2]];
      if (!world.open(a, b, c)) out.push([x, y, z, way]);
      else if (!world.open(a + n[0], b + n[1], c + n[2])) out.push([a, b, c, side]);
      else out.push([a + n[0], b + n[1], c + n[2], way ^ 1]);
    });
    return out.filter((q) => this.fits(q));
  }
  /** Finds the shortest way over the blocks. Without a goal it takes some place that it can reach. */
  walk(goal, dice = 0) {
    const start = this.path.length ? this.path[Math.min(this.path.length - 1, Math.floor(this.along) + 1)] : this.node;
    const from = new Map([[this.key(start), null]]);
    const list = [start];
    const end = goal && this.key(goal);
    for (let i = 0; i < list.length && i < 9000; i++) {
      if (this.key(list[i]) === end) break;
      for (const q of this.steps(list[i])) { const k = this.key(q); if (!from.has(k)) { from.set(k, list[i]); list.push(q); } }
    }
    const far = list.slice(Math.floor(list.length * 0.25));
    let at = goal ? (from.has(end) ? goal : null) : far[Math.floor(dice * far.length)];
    if (!at) return false;
    const way = [];
    for (; at; at = from.get(this.key(at))) way.unshift(at);
    this.path = way;
    this.along = 0;
    this.node = way.at(-1);
    return true;
  }
  /** The ground at a place of the way, rounded off where it turns a corner. */
  trail(u) {
    const last = this.path.length - 1;
    let [at, up, sum] = [[0, 0, 0], [0, 0, 0], 0];
    for (let k = -4; k <= 4; k++) {
      const v = Math.min(last, Math.max(0, u + k * 0.34));
      const [i, f] = [Math.floor(v), v % 1];
      const [a, b] = [this.spot(this.path[i]), this.spot(this.path[Math.min(last, i + 1)])];
      const w = 1 - Math.abs(k) / 5.5;
      at = add(at, mix(a.at, b.at, f), w);
      up = add(up, mix(a.up, b.up, f), w);
      sum += w;
    }
    return { at: at.map((v) => v / sum), up: unit(up) };
  }
  hip(i) { const s = i < 4 ? 1 : -1; const [x, z] = HIPS[i % 4]; return add(add(this.pos, this.side, (s * x) / 16), this.fwd, z / 16); }
  get side() { return unit(cross(this.up, this.fwd)); }
  /** Where a foot wants to be: on a wall in front of it, on the ground, or around the edge. */
  reach(i) {
    const { world } = this;
    const s = i < 4 ? 1 : -1;
    const [angle, far] = SPREAD[i % 4];
    const hip = this.hip(i);
    const out = unit(add(this.side.map((v) => v * s * Math.sin(angle * RAD)), this.fwd, Math.cos(angle * RAD)));
    const ahead = add([0, 0, 0], this.drift, 0.16);
    const wall = world.ray(hip, out, far / 16);
    if (wall) return { at: add(wall.at, this.up, 0.1), normal: wall.normal, out, held: true };
    const tip = add(add(hip, out, far / 16), ahead);
    const down = this.up.map((v) => 0 - v);
    const floor = world.ray(add(tip, this.up, 0.3), down, 2.5);
    if (floor) return { at: floor.at, normal: floor.normal, out, held: true };
    const edge = world.ray(add(tip, down, 1.45), out.map((v) => 0 - v), far / 16 + 0.3);
    if (edge) return { at: edge.at, normal: edge.normal, out, held: true };
    return { at: add(add(tip, down, 0.75), out, -0.3), normal: this.up, out, held: false };
  }
  update(dt, { pace = 2.2, g = 1, look } = {}) {
    this.clock += dt;
    if (this.loose) { this.fall(dt, g); return; }
    const moving = this.path.length > 1 && this.along < this.path.length - 1;
    this.speed += ((moving ? pace : 0) - this.speed) * (1 - Math.exp(-dt * 6));
    if (moving) this.along = Math.min(this.path.length - 1, this.along + this.speed * dt);
    const here = this.path.length ? this.trail(this.along) : this.spot(this.node);
    const was = this.pos;
    // The body hangs between its legs: it follows late and leans to where they stand.
    const feet = this.legs.map((l) => dot(add(l.foot, here.at, -1), here.up));
    const level = feet.reduce((a, b) => a + Math.max(-0.5, Math.min(0.7, b)), 0) / 8;
    const lean = (feet.slice(0, 4).reduce((a, b) => a + b, 0) - feet.slice(4).reduce((a, b) => a + b, 0)) / 8;
    const high = 0.84 + level * 0.45 + 0.03 * Math.sin(this.clock * 1.9) - (this.angry ? 0.1 : 0);
    const k = 1 - Math.exp(-dt * 9);
    this.pos = mix(this.pos, add(here.at, here.up, high), k);
    this.up = unit(mix(this.up, add(here.up, this.side, -Math.max(-0.4, Math.min(0.4, lean)) * 0.5), 1 - Math.exp(-dt * 7)));
    let ahead = this.fwd;
    if (moving) { const next = this.trail(Math.min(this.path.length - 1, this.along + 0.9)).at; const d = add(next, here.at, -1); if (Math.hypot(...d) > 0.05) ahead = unit(d); }
    else if (look) ahead = unit(add(look, this.pos, -1));
    const flat = add(ahead, this.up, -dot(ahead, this.up));
    if (Math.hypot(...flat) > 0.08) this.fwd = mix(this.fwd, unit(flat), 1 - Math.exp(-dt * 5));
    this.fwd = unit(add(this.fwd, this.up, -dot(this.fwd, this.up)));
    this.drift = mix(this.drift, add(this.pos, was, -1).map((v) => v / Math.max(dt, 0.001)), 1 - Math.exp(-dt * 8));
    this.strike = Math.max(0, this.strike - dt);
    for (const [i, leg] of this.legs.entries()) {
      const want = this.reach(i);
      const off = Math.hypot(...add(leg.foot, want.at, -1));
      const turn = ((i < 4 ? i : i + 1) % 2) ^ 1;
      if (leg.t >= 1) {
        const others = this.legs.some((l, j) => l.t < 0.75 && ((j < 4 ? j : j + 1) % 2 ^ 1) !== turn);
        const beside = [i - 1, i + 1].some((j) => j >> 2 === i >> 2 && this.legs[j]?.t < 0.8);
        if ((off > 0.5 && !others && !beside) || off > 1.25 || (!leg.held && want.held)) Object.assign(leg, { t: 0, from: leg.foot, to: want.at });
        else if (!want.held) { leg.foot = mix(leg.foot, want.at, 1 - Math.exp(-dt * 6)); leg.held = false; }
      }
      if (leg.t < 1) {
        leg.t = Math.min(1, leg.t + dt / Math.max(0.11, 0.24 - this.speed * 0.022));
        leg.to = want.at;
        leg.normal = want.normal;
        leg.held = want.held;
        const f = ease(leg.t);
        leg.foot = add(mix(leg.from, leg.to, f), this.up, Math.sin(Math.PI * leg.t) * 0.42);
      }
      leg.out = want.out;
    }
  }
  /** Every piece of the spider: where it is and how it lies. */
  lay() {
    const { side, up, fwd } = this;
    const frame = (x, y, z, p) => new Float32Array([...x, 0, ...y, 0, ...z, 0, ...p.map((v) => v * 16), 1]);
    const along = (from, to, over) => { const z = unit(add(to, from, -1)); let x = cross(over, z); if (Math.hypot(...x) < 0.05) x = cross(fwd, z); x = unit(x); return frame(x, cross(z, x), z, from); };
    const all = {};
    const chest = (all.chest = frame(side, up, fwd, this.pos));
    const { clock: t } = this;
    const own = (name, parent, pivot, move, turn) => (all[name] = M.mul(all[parent], M.bone(add(pivot, move), turn, [1, 1, 1])));
    const pull = [side, up, fwd].map((v) => dot(this.drift, v));
    const sway = (v) => Math.max(-14, Math.min(14, v));
    own('belly', 'chest', [0, 1, -6], [0, 0.4 * Math.sin(t * 1.9), 0], [sway(pull[1] * 7) + 3 * Math.sin(t * 1.9 + 1) - (this.angry ? 12 : 4), sway(-pull[0] * 7), 0]);
    own('shell_up', 'belly', [0, 7, -7], [0, 0.5 + 0.5 * Math.sin(t * 2.2), 0], [0, 0, 0]);
    for (const [name, s] of [['l', 1], ['r', -1]]) {
      own('shell_' + name, 'belly', [s * 6, 1, -7], [s * (0.4 + 0.5 * Math.sin(t * 2.2 + 1)), 0, 0], [0, 0, 0]);
      own('jaw_' + name, 'chest', [s * 2, -2, 6.5], [0, 0, 0], [0, s * (this.angry ? 14 + 10 * Math.sin(t * 16) : 4 + 4 * Math.sin(t * 2.6)), 0]);
    }
    this.legs.forEach((leg, i) => {
      const hip = this.hip(i);
      let { foot } = leg;
      // It raises its front legs when it is angry, and brings them down when it strikes.
      if (i % 4 === 0 && this.angry && this.speed < 0.4) {
        const f = this.strike > 0 ? Math.sin(Math.PI * Math.min(1, this.strike / 0.35)) : 0;
        foot = add(add(add(hip, fwd, 1.1 + f * 0.9), up, 1.15 - f * 1.5 + 0.1 * Math.sin(t * 7 + i)), side, (i < 4 ? 1 : -1) * (0.5 - f * 0.3));
      }
      const flat = add(add(foot, hip, -1), up, -dot(add(foot, hip, -1), up));
      const out = unit(flat);
      const ankle = add(foot, unit(add(add(up.map((v) => v * 0.55), leg.normal, 0.5), out, -0.3)), FOOT / 16);
      const root = add(hip, unit(add(out, up, 0.35)), HIP / 16);
      const way = add(ankle, root, -1);
      const d = Math.hypot(...way);
      const [a, b] = [THIGH / 16, SHIN / 16];
      let knee;
      if (d >= a + b - 0.01) knee = add(root, way, a / (a + b));
      else {
        const x = (d * d + a * a - b * b) / (2 * d);
        const z = unit(way);
        const pole = unit(add(up, z, -dot(up, z)));
        knee = add(add(root, z, x), pole, Math.sqrt(Math.max(0, a * a - x * x)));
      }
      all['hip' + i] = along(hip, root, up);
      all['thigh' + i] = along(root, knee, up);
      all['shin' + i] = along(knee, ankle, add(up, out, 0.4));
      all['foot' + i] = along(ankle, foot, out);
    });
    return all;
  }
  /** What held it together lets go. */
  shatter() {
    const all = this.lay();
    this.loose = { t: 0, parts: Object.entries(all).map(([name, m], i) => ({ name, m, p: [m[12], m[13], m[14]], v: add(unit(add([m[12] / 16, m[13] / 16, m[14] / 16], this.pos, -1)).map((v) => v * (0.5 + rnd(i, 3) * 0.9)), [0, 0.3, 0]), axis: unit([rnd(i, 4) - 0.5, rnd(i, 5) - 0.5, rnd(i, 6) - 0.5]), spin: (rnd(i, 7) - 0.3) * 90, angle: 0 })) };
  }
  fall(dt, g) {
    const { world } = this;
    this.loose.t += dt;
    for (const q of this.loose.parts) {
      q.v[1] -= g * 2.6 * dt;
      q.v = q.v.map((v) => v * Math.exp(-dt * 0.35));
      const next = add(q.p, q.v, dt * 16);
      for (let i = 0; i < 3; i++) {
        const probe = q.p.map((v, k) => (k === i ? next[k] + Math.sign(q.v[k]) * 2 : v) / 16);
        if (world.open(...probe.map(Math.floor)) || !world.inside(...probe.map(Math.floor))) q.p[i] = next[i];
        else { q.v[i] *= -0.3; q.spin *= 0.7; if (i === 1 && Math.abs(g) > 0.3) { q.v[0] *= 0.8; q.v[2] *= 0.8; q.spin *= 0.8; } }
      }
      q.angle += q.spin * dt;
    }
  }
  /** It puts itself together again, which takes a moment. */
  mend() { if (this.loose) this.loose.back = this.loose.t; }
  draw(tint, skin = this.angry ? 1 : 0) {
    const all = this.loose ? {} : this.lay();
    if (this.loose) {
      const { back, t, parts } = this.loose;
      const f = back === undefined ? 0 : ease((t - back) / 1.5);
      const whole = f ? this.lay() : null;
      for (const q of parts) {
        const m = M.mul(new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, ...q.p, 1]), M.mul(twist(q.axis, q.angle * (1 - f)), new Float32Array([...q.m.slice(0, 12), 0, 0, 0, 1])));
        all[q.name] = f ? m.map((v, i) => v + (whole[q.name][i] - v) * f) : m;
      }
      if (f >= 1) this.loose = null;
    }
    const out = new Float32Array(16 * 40);
    for (const [name, m] of Object.entries(all)) out.set(m, this.bones[name] * 16);
    this.mob.draw(out, skin, tint);
  }
}
/** A turn around any axis. */
const twist = ([x, y, z], angle) => {
  const [c, s] = [Math.cos(angle * RAD), Math.sin(angle * RAD)];
  const t = 1 - c;
  return new Float32Array([t * x * x + c, t * x * y + s * z, t * x * z - s * y, 0, t * x * y - s * z, t * y * y + c, t * y * z + s * x, 0, t * x * z + s * y, t * y * z - s * x, t * z * z + c, 0, 0, 0, 0, 1]);
};
