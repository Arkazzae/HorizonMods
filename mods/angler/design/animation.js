let lastFrame = 0,
  dirty = true;
function size() {
  dirty = true;
  const r = $('#scene').getBoundingClientRect(),
    s = Math.min(devicePixelRatio, 1.75);
  art.width = Math.round(r.width * s);
  art.height = Math.round(r.height * s);
  ctx.setTransform(s, 0, 0, s, 0, 0);
  landscape();
}
function draw(now) {
  if ($('#gameGui').open || $('#dlg').open || (!dirty && (paused || now - lastFrame < 30))) {
    requestAnimationFrame(draw);
    return;
  }
  const dt = Math.min(0.06, (now - lastFrame) / 1000);
  lastFrame = now;
  dirty = false;
  if (!paused) tm += dt;
  const w = art.clientWidth,
    h = art.clientHeight;
  ctx.clearRect(0, 0, w + 1, h + 1);
  if (!plain) {
    let R = rnd(81352);
    for (let n = 0; n < 40; n++) {
      let x = (R() * w + Math.cos(tm * 0.5 + n) * 8 + w) % w,
        y = (R() * h + h - ((tm * (dim === 1 ? 20 : 5)) % h)) % h;
      ctx.globalAlpha = 0.44 + 0.36 * Math.sin(tm * 2 + n);
      rect(ctx, x, y, n % 5 ? 2 : 4, n % 5 ? 2 : 4, ['#fde69b', '#ffca53', '#ecbdff'][dim]);
    }
    ctx.globalAlpha = 1;
  }
  {
    let obj = displayed(),
      angle = yaw + (drag ? 0 : Math.sin(tm * 0.9) * 0.055),
      y = h * 0.49 + Math.cos(tm * 1.65) * h * 0.009;
    if (!plain) {
      ctx.fillStyle = '#06152155';
      ctx.beginPath();
      ctx.ellipse(w * 0.5, h * 0.805, w * 0.215, h * 0.033, 0, 0, TAU);
      ctx.fill();
    }
    render(ctx, obj, w * 0.5, y, w * 0.7, h * 0.56, angle, tilt, zoom);
  }
  requestAnimationFrame(draw);
}
if (location.hash === '#bench' || ['#progression', '#enchants', '#gui'].includes(location.hash)) go(0, 5, 6);
else if (location.hash === '#records') go(0, 5, 2);
else if (location.hash === '#tackle') go(0, 5, 3);
else if (location.hash === '#rod') go(0, 1, starterRod.i);
else if (location.hash === '#fish') go(0, 0);
else go(0, 6);
if (location.hash === '#minigame') showFishingHud();
if (location.hash === '#progression') openWorkshop();
if (location.hash === '#enchants') {
  workshop.stage = 3;
  openWorkshop(starterRod);
}
new ResizeObserver(size).observe($('#scene'));
size();
requestAnimationFrame(draw);
if (location.hash === '#gui') openInventory();
if (location.hash === '#icons') showIcons();
