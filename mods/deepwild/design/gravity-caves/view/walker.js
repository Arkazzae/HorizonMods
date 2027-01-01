// Walking through the hall in the first person. Whoever falls up turns over and walks on the roof.
class Walker {
  constructor(world, [x, y, z], yaw = 0) {
    Object.assign(this, { world, p: [x, y, z], v: [0, 0, 0], yaw, pitch: 0, roll: 0, ground: false, lift: 0, keys: new Set() });
  }
  hits([x, y, z]) {
    for (let a = Math.floor(x - 0.3); a <= Math.floor(x + 0.3); a++) for (let b = Math.floor(y); b <= Math.floor(y + 1.8); b++) for (let c = Math.floor(z - 0.3); c <= Math.floor(z + 0.3); c++) if (!this.world.open(a, b, c)) return true;
    return false;
  }
  turn(dx, dy) {
    const s = this.roll > 90 ? -1 : 1;
    this.yaw -= dx * s;
    this.pitch = Math.max(-1.5, Math.min(1.5, this.pitch - dy * s));
  }
  get ahead() { return [Math.sin(this.yaw) * Math.cos(this.pitch), Math.sin(this.pitch), Math.cos(this.yaw) * Math.cos(this.pitch)]; }
  update(dt, g) {
    const s = g < -0.25 ? -1 : 1;
    const still = Math.abs(g) < 0.25;
    if (!still) this.roll += ((s < 0 ? 180 : 0) - this.roll) * (1 - Math.exp(-dt * 4));
    const on = (...names) => names.some((n) => this.keys.has(n));
    const go = [(on('KeyD', 'ArrowRight') ? 1 : 0) - (on('KeyA', 'ArrowLeft') ? 1 : 0), (on('KeyW', 'ArrowUp') ? 1 : 0) - (on('KeyS', 'ArrowDown') ? 1 : 0)];
    const over = this.roll > 90 ? -1 : 1;
    const right = [-Math.cos(this.yaw) * over, 0, Math.sin(this.yaw) * over];
    const front = still && !this.ground ? this.ahead : [Math.sin(this.yaw), 0, Math.cos(this.yaw)];
    const wish = [0, 1, 2].map((i) => right[i] * go[0] + front[i] * go[1]);
    const jump = on('Space');
    if (still) {
      // Nothing to stand on: a push from the rock carries far, and arms help only a little.
      const grip = this.ground ? 9 : 2.4;
      for (let i = 0; i < 3; i++) this.v[i] += wish[i] * grip * dt;
      if (jump) this.v[1] += (this.ground ? 3.2 : 2.4 * dt) * over;
      if (on('ShiftLeft')) this.v[1] -= 2.4 * dt * over;
      this.v = this.v.map((v) => v * Math.exp(-dt * 0.5));
    } else {
      const k = 1 - Math.exp(-dt * (this.ground ? 12 : 2.2));
      this.v[0] += (wish[0] * 4.6 - this.v[0]) * k;
      this.v[2] += (wish[2] * 4.6 - this.v[2]) * k;
      if (jump && this.ground) this.v[1] = 7.4 * s;
      this.v[1] = Math.max(-16, Math.min(16, this.v[1] - g * 9.5 * dt));
    }
    this.ground = false;
    for (const i of [1, 0, 2]) {
      const q = [...this.p];
      const step = this.v[i] * dt;
      q[i] += step;
      if (!this.hits(q)) { this.p = q; continue; }
      if (i === 1) { if (still || Math.sign(step) === -s) this.ground = true; this.v[1] = 0; continue; }
      // One block high: it steps up by itself.
      const up = [...q];
      up[1] = s > 0 ? Math.floor(this.p[1] + 0.01) + 1.001 : Math.ceil(this.p[1] + 1.79) - 1 - 1.801;
      if (!still && !this.hits(up) && Math.abs(up[1] - this.p[1]) < 1.1) { this.lift += this.p[1] - up[1]; this.p = up; } else this.v[i] = 0;
    }
    if (still && this.hits([this.p[0], this.p[1] - 0.06, this.p[2]])) this.ground = true;
    this.lift *= Math.exp(-dt * 11);
    if (this.p[1] < -3 || this.p[1] > this.world.H + 3) { this.p = [...this.home ?? [58, 12, 44]]; this.v = [0, 0, 0]; }
  }
  /** The eyes are in the head, whichever way that is. */
  get eye() { const f = ease(this.roll / 180); return [this.p[0], this.p[1] + 1.62 * (1 - f) + 0.18 * f + this.lift, this.p[2]]; }
}
