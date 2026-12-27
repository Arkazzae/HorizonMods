import * as T from 'three';
import models from './assets/models.json' with { type: 'json' };
import textures from './assets/textures.json' with { type: 'json' };
import { box, concepts } from './concepts.mjs';
export const V = T.Vector3,
  rad = Math.PI / 180;
const materials = new Map(),
  pixels = new Map();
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
      if (name.startsWith('item/')) {
        const canvas = document.createElement('canvas'),
          ctx = canvas.getContext('2d');
        canvas.width = map.image.width;
        canvas.height = map.image.height;
        ctx.drawImage(map.image, 0, 0);
        pixels.set(name, ctx.getImageData(0, 0, canvas.width, canvas.height));
      }
    }),
  );
}
export function source(id) {
  return concepts[id] ? 'Nowy model' : models[id].sprite ? 'Ikona 2D' : 'Model 3D';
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
function icon(name) {
  const { data, width, height } = pixels.get(name),
    boxes = [];
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      if (data[4 * (x + y * width) + 3] < 64) continue;
      const a = 16 / width,
        b = 16 / height;
      boxes.push([
        [x * a, 16 - (y + 1) * b, 7.5],
        [(x + 1) * a, 16 - y * b, 8.5],
        null,
        Array(6).fill([name, [(x + 0.25) * a, (y + 0.25) * b, (x + 0.75) * a, (y + 0.75) * b], 0]),
      ]);
    }
  return boxes;
}
export function part(parent, id) {
  const g = group(parent),
    data = models[id];
  const boxes = concepts[id] || data.boxes || icon(data.sprite);
  for (const b of boxes) block(g, b);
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
function rod(parent, tex, w) {
  const mesh = block(parent, box(tex, -w / 2, -0.5, -w / 2, w, 1, w));
  return (a, b) => {
    const d = b.clone().sub(a);
    mesh.position.lerpVectors(a, b, 0.5);
    mesh.scale.y = d.length();
    mesh.quaternion.setFromUnitVectors(new V(0, 1, 0), d.normalize());
  };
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
  const sprite = !!models[id]?.sprite;
  const angle = {
    hook: [21, 117, -28],
    chain: [21, 117, -28],
    snow: [20, 117, -25],
    glide: [19, -26, 19],
    rock: [18, -57, 0],
    march: [16, id === 'wind_up_helper' ? 151 : -28, 0],
    sling: [15, -32, -12],
    drive: [18, -31, 0],
    yoyo: [16, -31, 0],
    return: [20, -18, 18],
  }[motion] || [sprite ? 9 : 22, sprite ? -15 : -30, 0];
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
  } else if (motion === 'jack') {
    const lid = part(offset, 'jack_in_the_box_open'),
      spring = pivot(lid, 5, 19, 8, 10, 8);
    run = (t) => {
      const k = window(t, 0.1, 0.33, 0.68, 0.9);
      body.visible = k < 0.01;
      lid.visible = !body.visible;
      spring.scale.y = 0.01 + k * (1 + 0.12 * Math.sin(t * tau * 5));
      move.scale.setScalar(1 - 0.47 * k);
      move.position.y = -5.4 * k;
    };
  } else if (motion === 'swap') {
    const variants = [
      body,
      ...(id === 'toy_mould' ? ['_full'] : ['_2', '_3']).map((s) => part(offset, id + s)),
    ];
    run = (t) => {
      const n = t * variants.length;
      variants.forEach((o, i) => (o.visible = i === Math.floor(n + 0.5) % variants.length));
      move.position.y = Math.abs(Math.sin(n * Math.PI)) * 1.6;
      move.rotation.y = Math.sin(t * tau) * 0.4;
    };
  } else if (motion === 'snow' || motion === 'sling') {
    const sling = motion === 'sling',
      ball = group(offset, 8, sling ? 13 : 10, 0);
    block(ball, box(sling ? 'iron' : 'snow', -1, -1, -1, 2, 2, 2));
    if (!sling) block(ball, box('snow', -1.3, -0.6, -0.6, 2.6, 1.2, 1.2));
    const bands = sling ? [rod(offset, 'leather', 0.4), rod(offset, 'leather', 0.4)] : [];
    run = (t) => {
      const k = window(t, 0, 0.32, 0.32, 0.4),
        flight = ease((t - 0.32) / 0.54);
      const z = sling ? 8 + 7 * k : -10;
      ball.position.z = z - 50 * flight;
      ball.visible = t < 0.86 && (sling || flight > 0);
      bands.forEach((link, i) => link(new V(i ? 13 : 3, 13, 7.8), new V(8, 13, z)));
      move.rotation.x = -0.19 * window(t, 0.32, 0.42, 0.42, 0.66);
      move.position.z = window(t, 0.32, 0.39, 0.39, 0.62) * 1.5;
    };
  } else if (motion === 'wave') {
    const rings = [0, 1, 2].map(() => {
      const m = new T.Mesh(
        new T.RingGeometry(1, 1.028, 40),
        new T.MeshBasicMaterial({ color: 0xe67834, side: T.DoubleSide, transparent: true }),
      );
      move.add(m);
      return m;
    });
    run = (t) => {
      rings.forEach((r, i) => {
        const u = Math.max(0, Math.min(1, (t - i * 0.13) / 0.68));
        r.quaternion.copy(tilt.quaternion).invert();
        r.scale.setScalar(3 + 7.5 * u);
        r.material.opacity = Math.sin(Math.PI * u) * 0.85;
      });
      body.rotation.z = Math.sin(t * tau * 9) * 0.026 * Math.sin(t * Math.PI);
    };
  } else if (motion === 'globe') {
    const flakes = Array.from({ length: 48 }, () => block(body, box('snow', 0, 0, 0, 0.34, 0.34, 0.34)));
    run = (t) => {
      move.rotation.z = 0.2 * Math.sin(t * tau * 5) * window(t, 0, 0.14, 0.29, 0.55);
      flakes.forEach((f, i) => {
        f.visible = t > 0 && t < 1;
        f.position.set(
          8 + 4.8 * Math.sin(i * 37 + t * 4),
          5.9 + ((i % 7) + 0.5) * window(t, 0, 0.32, 0.33, 0.75 + (i % 5) * 0.06),
          8 + 4.6 * Math.cos(21 * i + t * 3),
        );
      });
    };
  } else if (motion === 'yoyo') {
    const string = rod(tilt, 'walnut', 0.21);
    run = (t) => {
      const k = Math.sin(t * Math.PI);
      move.position.y = -k * 4;
      move.rotation.z = k * tau * 2;
      move.scale.setScalar(1 - 0.5 * k);
      string(new V(0, 4.7 * k, 0), new V(0.01, -4 * k, 0));
    };
  } else {
    const key = id === 'wind_up_helper' ? pivot(body, 30, 34, 8, 7, 13) : null;
    const arms = motion === 'hug' ? [pivot(body, 4, 5, 13, 7, 8), pivot(body, 3, 4, 3, 7, 8)] : [];
    const wheels =
      motion === 'drive'
        ? [
            pivot(body, 19, 22, 13, 2, 12),
            pivot(body, 16, 19, 13, 2, 4),
            pivot(body, 13, 16, 3, 2, 12),
            pivot(body, 10, 13, 3, 2, 4),
          ]
        : [];
    run = (t) => {
      const u = Math.sin(t * Math.PI),
        a = t * tau,
        b = Math.sin(a * 2) * u;
      switch (motion) {
        case 'rock':
          move.rotation.x = 0.22 * b;
          move.position.z = 2 * b;
          break;
        case 'swing':
          move.rotation.x = 0.55 * b;
          move.position.z = -center.y * Math.sin(0.55 * b);
          move.position.y = center.y * (1 - Math.cos(0.55 * b));
          break;
        case 'turn':
          move.rotation.y = ease(t) * tau;
          break;
        case 'key':
          move.rotation.z = ease(t) * tau * 2;
          break;
        case 'hug':
          arms.forEach((o) => (o.rotation.x = -1.52 * u));
          move.rotation.z = 0.12 * b;
          move.scale.setScalar(1 + 0.12 * u);
          break;
        case 'bounce':
          move.position.y = 3 * Math.abs(Math.sin(a * 1.5)) * (1 - t);
          move.scale.y = 1 - 0.12 * Math.sin(a * 3);
          break;
        case 'shake':
          move.rotation.z = 0.23 * Math.sin(a * 6) * u;
          break;
        case 'march':
          if (key) key.rotation.z = tau * 3 * ease(t * 2);
          move.position.y = Math.abs(Math.sin(4 * a)) * u * 1.4;
          move.rotation.z = 0.12 * Math.sin(4 * a) * u;
          move.rotation.y = u * 1.1;
          break;
        case 'drive':
        case 'slide':
          move.position.x = 5 * Math.sin(a);
          move.scale.setScalar(1 - 0.34 * u);
          wheels.forEach((w) => (w.rotation.z = -move.position.x / 2));
          break;
        case 'return':
          move.rotation.z = tau * 3 * t;
          move.scale.setScalar(1 - 0.6 * u);
          move.position.set(4 * Math.sin(a), 3 * u, 0);
          break;
        case 'shine':
          move.scale.setScalar(1 + 0.1 * u);
          move.rotation.y = a;
          break;
        default:
          move.rotation.y = tau * ease(t);
          move.rotation.x = 0.3 * u;
      }
    };
  }
  run(0);
  return { root, move, run, tilt, offset };
}
