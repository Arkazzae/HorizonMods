import * as T from 'three';
import models from './assets/models.json' with { type: 'json' };
import textures from './assets/textures.json' with { type: 'json' };
import { pair } from './boots.mjs';
models.ice_skates = { boxes: pair(false) };
models.slime_boots = { boxes: pair(true) };
export const V = T.Vector3,
  rad = Math.PI / 180;
const materials = new Map();
const loader = new T.TextureLoader();
export async function load() {
  await Promise.all(
    Object.entries(textures).map(async ([name, data]) => {
      const map = await loader.loadAsync('data:image/png;base64,' + data);
      map.colorSpace = T.SRGBColorSpace;
      map.magFilter = T.NearestFilter;
      map.minFilter = T.NearestMipmapLinearFilter;
      map.wrapS = map.wrapT = T.RepeatWrapping;
      const glass = (name.includes('glass') && !name.includes('eyes')) || name === 'block/little_bottle';
      materials.set(
        name,
        new T.MeshStandardMaterial({
          map,
          roughness: 0.92,
          alphaTest: 0.025,
          transparent: glass,
          depthWrite: !glass,
        }),
      );
    }),
  );
}
export function source(id) {
  return ['slime_boots', 'ice_skates'].includes(id) ? 'Nowy model 3D' : 'Model 3D';
}
export function group(parent, x = 0, y = 0, z = 0) {
  const g = new T.Group();
  parent.add(g);
  g.position.set(x, y, z);
  return g;
}
function block(parent, [a, b, r, faces]) {
  const size = b.map((v, i) => Math.max(v - a[i], 0.001));
  const geo = new T.BoxGeometry(...size),
    mats = [];
  const uv = geo.attributes.uv;
  for (let i = 0; i < 6; i++) {
    const face = faces[i];
    if (!face) {
      geo.groups[i].count = 0;
      mats.push(null);
      continue;
    }
    const [name, [u, v, end, bottom], turn] = face;
    mats.push(materials.get(name));
    for (let n = 0; n < 4; n++) {
      let x = n % 2,
        y = n >> 1;
      for (let j = 0; j < turn / 90; j++) [x, y] = [y, 1 - x];
      uv.setXY(4 * i + n, (x ? end : u) / 16, 1 - (y ? bottom : v) / 16);
    }
  }
  const mesh = new T.Mesh(geo, mats);
  mesh.position.set(...a.map((v, i) => (v + b[i]) / 2));
  if (r) {
    const origin = new V(...r.origin);
    mesh.rotation.set(...['x', 'y', 'z'].map((k) => (r.axis === k ? r.angle : r[k] || 0) * rad), 'ZYX');
    mesh.position.sub(origin).applyEuler(mesh.rotation).add(origin);
  }
  parent.add(mesh);
  return mesh;
}
export function part(parent, id) {
  const g = group(parent),
    data = models[id];
  for (const b of data.boxes) block(g, b);
  return g;
}
function pivot(source, from, to, ...p) {
  const moving = group(source, ...p);
  for (const mesh of source.children.slice(from, to)) {
    moving.add(mesh);
    mesh.position.sub(moving.position);
  }
  return moving;
}
export function buildModel(item) {
  const { id, motion } = item;
  const root = new T.Group(),
    tilt = group(root),
    move = group(tilt),
    offset = group(move),
    body = part(offset, id);
  const bounds = new T.Box3().setFromObject(body);
  const center = bounds.getCenter(new V());
  offset.position.copy(center).negate();
  const angle = {
    hook: [21, 117, -28],
    chain: [21, 117, -28],
    snow: [20, 117, -25],
    glide: [19, -26, 19],
    musket: [20, 115, -24],
  }[motion] || [19, -30, 0];
  tilt.rotation.set(...angle.map((k) => k * rad), 'ZXY');
  const tau = 2 * Math.PI;
  const ease = (x) => {
    x = Math.max(0, Math.min(1, x));
    return x * x * (3 - 2 * x);
  };
  const window = (t, a, b, c, d) => ease((t - a) / (b - a)) * (1 - ease((t - c) / (d - c)));
  let run = () => {};
  if (motion === 'hook' || motion === 'chain') {
    const chain = motion === 'chain';
    const head = pivot(body, 28, 49, 8, 9, -3);
    const winch = pivot(body, 15, 28, 8, 9, 8);
    const line = group(offset);
    // Keep individual links rigid. Feed them out of the brass muzzle
    // as the distance to the head increases, alternating by a quarter turn.
    const links = Array.from({ length: 32 }, (_, i) => {
      const link = group(line);
      const piece = part(link, chain ? 'chain_link' : i % 2 ? 'rope_light' : 'rope_dark');
      piece.position.set(-8, -8, 0);
      return link;
    });
    run = (t) => {
      const range = chain ? 34 : 28;
      const shot = window(t, 0.07, 0.29, 0.52, chain ? 0.83 : 0.91);
      const length = range * shot;
      head.position.z = -3 - length;
      head.position.y = 2 * Math.sin(Math.PI * shot) * (1 - ease((t - 0.3) * 4)) + 9;
      winch.rotation.x = -shot * tau * 2;
      line.visible = length > 5;
      const loosen = (1 - ease((t - 0.28) * 4)) * shot + Math.sin(shot * Math.PI) * 0.38;
      const sag = (chain ? 0.7 : 2.5) * loosen;
      const point = (u) =>
        new V(8, 9 + (head.position.y - 9) * u - 4 * sag * u * (1 - u), -3 - (length - 5) * u);
      const step = chain ? 1.26 : 1;
      const distance = Math.max(0.001, length - 5);
      links.forEach((link, i) => {
        const start = i * step;
        link.visible = start < distance;
        if (!link.visible) return;
        const a = point(1 - start / distance),
          b = point(Math.max(0, 1 - (start + step) / distance));
        const direction = b.sub(a);
        link.position.copy(a);
        link.scale.set(0.47, 0.47, chain ? 0.47 : direction.length() / 16 + 0.002);
        link.quaternion.setFromUnitVectors(new V(0, 0, 1), direction.normalize());
        if (chain && i % 2) link.rotateZ(Math.PI / 2);
      });
      const recoil = window(t, 0.06, 0.12, 0.12, 0.25);
      const size = 1 / (1 + length / 24);
      move.scale.setScalar(size);
      move.position.set(0, -0.8 * shot * size, (length * 0.49 + recoil) * size);
    };
  } else if (motion === 'glide') {
    const wing = group(offset);
    for (const name of ['bar', 'keel']) part(wing, 'glider_' + name);
    const sails = [-1, 1].map((s) => {
      const strut = part(wing, 'glider_strut');
      strut.position.set(s * 7, 0, 0);
      const sail = group(wing, 8, 31, 8);
      part(sail, 'glider_sail' + (s < 0 ? '_left' : '')).position.set(-8, -31, -8);
      return sail;
    });
    run = (t) => {
      const k = window(t, 0.02, 0.35, 0.72, 0.99);
      wing.visible = k > 0.015;
      body.visible = !wing.visible;
      wing.scale.y = 0.12 + 0.88 * k;
      wing.position.y = 8 * (1 - wing.scale.y);
      sails.forEach((s, i) => (s.rotation.z = (i ? -1 : 1) * rad * (80 - 70 * k)));
      move.scale.setScalar(1 - 0.48 * k);
      move.position.y = -6 * k;
      move.rotation.set(0.37 * k, 0, -0.3 * k + 0.18 * Math.sin(t * tau * 2) * k);
    };
  } else if (motion === 'snow') {
    const pump = pivot(body, 25, 30, 8, 9, 8);
    const ball = part(offset, 'snow_ball');
    run = (t) => {
      const flight = ease((t - 0.32) / 0.54);
      ball.position.set(4.3, -2.8, -16 - 50 * flight);
      ball.visible = t < 0.86 && flight > 0;
      pump.position.z = 8 + 3 * window(t, 0.43, 0.58, 0.64, 0.83);
      const kick = window(t, 0.32, 0.4, 0.4, 0.61);
      move.rotation.x = -0.19 * kick;
      move.position.z = kick * 1.5;
    };
  } else if (motion === 'musket') {
    const rod = pivot(body, 42, 45, 8, 8, 8);
    const hammer = pivot(body, 36, 41, 10.9, 9.8, 11);
    const flash = group(offset, 8, 11, -19);
    part(flash, 'flash').position.set(-8, -8, -8);
    flash.rotation.y = Math.PI;
    run = (t) => {
      const kick = window(t, 0.09, 0.15, 0.15, 0.31);
      flash.visible = t > 0.09 && t < 0.18;
      flash.scale.setScalar(0.15 + kick * 0.65);
      hammer.rotation.x = 0.83 * window(t, 0.08, 0.115, 0.85, 0.96);
      move.rotation.x = 0.24 * kick + 0.64 * window(t, 0.28, 0.42, 0.8, 0.96);
      move.position.z = kick * 2;
      rod.position.z = 8 - 8 * window(t, 0.44, 0.55, 0.72, 0.84) * (1 + 0.25 * Math.sin(t * tau * 9));
    };
  } else if (motion === 'wave') {
    const dish = pivot(body, 18, 23, 11, 16, 8);
    const rings = [0, 1, 2].map(() => {
      const m = new T.Mesh(
        new T.RingGeometry(1, 1.028, 40),
        new T.MeshBasicMaterial({ color: 0x2cccaa, side: T.DoubleSide, transparent: true }),
      );
      move.add(m);
      return m;
    });
    run = (t) => {
      dish.rotation.y = tau * ease(t);
      rings.forEach((r, i) => {
        const u = Math.max(0, Math.min(1, (t - i * 0.13) / 0.68));
        r.quaternion.copy(tilt.quaternion).invert();
        r.scale.setScalar(3 + 7.5 * u);
        r.material.opacity = Math.sin(Math.PI * u) * 0.85;
      });
      body.rotation.z = Math.sin(t * tau * 9) * 0.026 * Math.sin(t * Math.PI);
    };
  } else if (motion === 'slide') {
    const half = body.children.length / 2;
    const b = pivot(body, half, half * 2, 10.9, 4, 8.65),
      a = pivot(body, 0, half, 5.1, 4, 7.35);
    run = (t) => {
      const stride = Math.sin(t * tau * 2) * Math.sin(t * Math.PI);
      b.position.z = 8.65 + stride * 3;
      a.position.z = 7.35 - stride * 3;
      a.rotation.y = 0.23 * stride;
      b.rotation.y = -0.23 * stride;
      a.rotation.x = -Math.max(0, stride) * 0.35;
      b.rotation.x = Math.min(0, stride) * 0.35;
      move.rotation.z = 0.13 * stride;
    };
  } else if (motion === 'bounce') {
    run = (t) => {
      const jump =
        (t < 0.62 ? 4.1 : 1.75) * Math.abs(Math.sin(Math.PI * (t < 0.62 ? t / 0.62 : (t - 0.62) / 0.38)));
      const squash =
        window(t, 0, 0.055, 0.055, 0.14) +
        window(t, 0.55, 0.62, 0.62, 0.72) +
        0.5 * window(t, 0.91, 0.965, 0.965, 1);
      move.scale.set(1 + 0.12 * squash, 1 - 0.23 * squash, 1 + 0.12 * squash);
      move.position.y = jump - 1.6 * squash;
      move.rotation.z = 0.045 * jump;
    };
  }
  run(0);
  return { root, move, run, tilt, offset };
}
