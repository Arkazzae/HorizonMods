// The snow layer is independent of the hit targets and has no pointer capture.
(globalThis.FrostUI ??= {}).snow = (canvas, read) => {
  const ctx = canvas.getContext('2d');
  ctx.scale(2, 2);
  const bank = Array.from({ length: 160 }, () => Math.random() * 2),
    flakes = [];
  let from = null,
    mouse = null,
    then = performance.now();
  const scene = canvas.parentElement;
  scene.addEventListener('pointermove', (ev) => {
    const r = scene.getBoundingClientRect();
    mouse = [(480 * (ev.clientX - r.left)) / r.width, (270 * (ev.clientY - r.top)) / r.height];
  });
  scene.addEventListener('pointerleave', () => {
    mouse = from = null;
  });
  function tick(now) {
    const dt = Math.min(0.05, (now - then) / 1000);
    then = now;
    const cfg = read();
    ctx.clearRect(0, 0, 480, 270);
    requestAnimationFrame(tick);
    if (!cfg || !cfg.winter || !cfg.snow) return;
    while (flakes.length < cfg.snow)
      flakes.push({ x: Math.random() * 480, y: Math.random() * 270, d: Math.random(), u: 0, v: 0 });
    flakes.length = cfg.snow;
    const [mx, my] = mouse ?? [-100, -100],
      [px, py] = from ?? [mx, my];
    const dx = mx - px,
      dy = my - py,
      m = Math.hypot(dx, dy),
      r = cfg.push;
    const sweep = m > 0 && m < 200 && r > 0;
    from = mouse;
    ctx.fillStyle = '#effaff';
    for (const f of flakes) {
      if (sweep) {
        const t = Math.max(0, Math.min(1, ((f.x - px) * dx + (f.y - py) * dy) / (m * m)));
        const x = f.x - px - dx * t,
          y = f.y - py - dy * t,
          dist = Math.hypot(x, y);
        const impulse = Math.max(0, 1 - dist / r) * Math.min(m, 20) * 2;
        f.u = Math.max(-130, Math.min(130, f.u + (dx / m + x / Math.max(1, dist)) * impulse));
        f.v = Math.max(-90, Math.min(90, f.v + (dy / m + y / Math.max(1, dist)) * impulse));
      }
      f.u *= Math.exp(-3.2 * dt);
      f.v *= Math.exp(-3.2 * dt);
      f.y += (8 + f.d * 20 + f.v) * dt;
      f.x = (480 + f.x + (f.u + 3 + 6 * Math.sin(f.y * 0.06 + f.d * 10)) * dt) % 480;
      const i = Math.floor(f.x / 3);
      if (f.y > 270 - bank[i]) {
        bank[i] = Math.min(12, bank[i] + 0.3 + f.d);
        f.x = Math.random() * 480;
        f.y = -2;
        f.u = f.v = 0;
      }
      ctx.globalAlpha = 0.27 + f.d * 0.69;
      const s = 0.6 + 1.6 * f.d * f.d;
      ctx.fillRect(f.x, f.y, s, s);
    }
    for (let i = 0; i < bank.length - 1; i++) {
      const delta = (bank[i + 1] - bank[i]) * dt * 4;
      bank[i] += delta;
      bank[i + 1] -= delta;
    }
    if (sweep && my > 270 - Math.min(20, r)) {
      const edge = Math.max(0, Math.min(159, Math.floor(mx / 3) + (dx >= 0 ? 6 : -6)));
      bank.forEach((v, i) => {
        if (i !== edge && 3 * i >= Math.min(px, mx) - 9 && 3 * i <= Math.max(px, mx) + 9) {
          bank[i] -= v * 0.7;
          bank[edge] = Math.min(12, bank[edge] + v * 0.7);
        }
      });
    }
    ctx.globalAlpha = 1;
    ctx.fillStyle = '#daeefa';
    bank.forEach((h, i) => ctx.fillRect(3 * i, 270 - h, 3, h));
  }
  requestAnimationFrame(tick);
};
