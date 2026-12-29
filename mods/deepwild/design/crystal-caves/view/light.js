// Light that is followed through the blocks: the sun in the shaft, the rainbow of the great tree and a lamp behind crystals.
// The shader walks from every point of a surface towards the source. Rock stops the light and crystal colours it.
const SHAFT = { x: 55.5, z: 58.5, low: 55.5, r: 2.7 };
const PRISM = [70.5, 27, 60.5];
/** How much of the light is left after one block of crystal. */
const STAIN = [[0.6, 0.34, 1], [1, 0.3, 0.44], [1, 0.62, 0.14]];
const vec = (v) => `vec3(${v.map((n) => n.toFixed(4)).join()})`;

const LIT = `#version 300 es
precision highp float; precision highp int; precision highp usampler3D;
in vec3 N, W, G; centroid in vec2 T; in vec4 C; in float D; out vec4 o;
uniform sampler2D base, shine, rainbow; uniform usampler3D grid;
uniform int kind; uniform float time, dim, sea; uniform vec3 ambient, fog, mark, sun; uniform vec2 far, noon; uniform vec4 lamp;
const vec3 PRISM = ${vec(PRISM)};
const vec3 STAIN[3] = vec3[3](${STAIN.map(vec).join()});
const float R = ${SHAFT.r.toFixed(2)};

/** The light left between two points, in blocks. The great tree doesn't colour its own rainbow. */
vec3 left(vec3 a, vec3 b, bool own){
  vec3 d = b - a; float len = length(d); d /= len;
  d = mix(d, vec3(1e-5), lessThan(abs(d), vec3(1e-5)));
  ivec3 c = ivec3(floor(a)), way = ivec3(sign(d)), size = textureSize(grid, 0);
  vec3 step1 = abs(1./d), next = (floor(a) + step(0., d) - a)/d, light = vec3(1.);
  float t = 0.;
  for(int i=0; i<170; i++){
    float to = min(next.x, min(next.y, next.z));
    if(any(lessThan(c, ivec3(0))) || any(greaterThanEqual(c, size))) break;
    uint v = texelFetch(grid, c, 0).r;
    if(v == 4u) return vec3(0.);
    if(v > 0u && !(own && v == 2u)) light *= pow(STAIN[int(v) - 1], vec3(min(to, len) - t));
    if(to >= len) break;
    t = to;
    if(next.x <= to){ c.x += way.x; next.x += step1.x; }
    else if(next.y <= to){ c.y += way.y; next.y += step1.y; }
    else { c.z += way.z; next.z += step1.z; }
  }
  return light;
}
/** The sun reaches a point when a line back to it goes through both ends of the shaft. */
float inShaft(vec3 p){
  vec3 up = -sun; float top = float(textureSize(grid, 0).y);
  vec2 hole = vec2(${SHAFT.x.toFixed(2)}, ${SHAFT.z.toFixed(2)});
  vec2 a = p.xz + up.xz*max(0., ${SHAFT.low.toFixed(2)} - p.y)/up.y, b = p.xz + up.xz*(top - p.y)/up.y;
  return smoothstep(R + .3, R - .5, distance(a, hole))*smoothstep(R + .3, R - .5, distance(b, hole));
}
vec3 sunAt(vec3 p, vec3 n){
  vec3 up = -sun;
  float m = inShaft(p)*max(dot(n, up), 0.)*noon.y;
  if(m < .004) return vec3(0.);
  return vec3(1., .94, .82)*1.7*m*left(p + n*.03, p + up*(float(textureSize(grid, 0).y) - p.y)/up.y, false);
}
/** The rainbow is a picture on a sphere around the tree. It keeps the ground at the top. */
vec3 bowAt(vec3 p, vec3 n){
  vec3 d = p - PRISM; float r = length(d); d /= r;
  float face = smoothstep(-.05, .45, -dot(d, n));
  if(face <= 0. || r < 10.) return vec3(0.);
  vec3 c = texture(rainbow, vec2(atan(d.z, d.x)/6.283185 + time*.0035, acos(-d.y)/3.141593)).rgb;
  if(max(c.r, max(c.g, c.b)) < .01) return vec3(0.);
  return c*c*face*noon.x*(34./(12. + r))*mix(1., 3.2, smoothstep(.36, .32, -d.y))*left(p + n*.03, PRISM + d*9., true);
}
/** The flame has a size, so shadows get soft with distance. */
vec3 lampAt(vec3 p, vec3 n){
  vec3 sum = vec3(0.);
  for(int i=0; i<6; i++){
    float a = float(i)*2.4;
    vec3 q = lamp.xyz + vec3(cos(a), sin(a*1.7)*.8, sin(a))*.13*sqrt((float(i) + .5)/6.);
    vec3 d = q - p; float r = length(d);
    float face = dot(n, d)/r;
    // Close to the flame the eye gets used to it.
    if(face > 0.) sum += face*(.4 + .6*smoothstep(2., 16., r))*left(p + n*.03, q, false)/(1. + r*r*.007);
  }
  return sum/6.*lamp.w*vec3(1., .88, .7);
}
vec3 lights(vec3 p, vec3 n){
  vec3 sum = vec3(0.);
  if(noon.y > 0.) sum += sunAt(p, n);
  if(noon.x > 0.) sum += bowAt(p, n);
  if(lamp.w > 0.) sum += lampAt(p, n);
  return sum;
}
void main(){
  vec4 c; vec3 p = W/16.;
  float near = smoothstep(25., 6., distance(p, PRISM))*noon.x;
  if(kind==5){
    // Light in the air. It ends at the water, where the ring begins.
    if(W.y < sea) discard;
    o = vec4(C.rgb*C.a*mark.z*(T.x < 0. ? 1. : texture(base, T).a), 0.);
    return;
  }
  c = texture(base, T);
  if(kind==3){
    c *= C; if(c.a<.004) discard;
    vec3 more = vec3(0.);
    if(mark.y == 1.){
      // Crystal. The sun in the shaft makes the tree shimmer from within.
      vec3 film = .5 + .5*cos(6.2832*(dot(p, vec3(.045, .06, .03)) - time*.07 + vec3(0., .33, .67)));
      c.rgb = c.rgb*mix(dim, .86, near) + film*film*near*.15;
      vec3 n = normalize(N);
      if(noon.y > 0.) more = sunAt(p, vec3(-sun))*(.12 + .3*max(0., dot(n, -sun)));
      if(lamp.w > 0.) more = c.rgb*lampAt(p, n)*.24;
      c.rgb += more;
    } else if(mark.y == 2. && noon.x > 0.){
      // The lake holds the ring in texels of its own.
      vec2 q = floor(W.xz) + .5;
      float swell = sin(q.x*.11 + time*1.1) + sin(q.y*.13 - time*.9) + sin((q.x + q.y)*.07 + time*.7);
      vec3 at = vec3(q.x + swell*.8, W.y, q.y + swell*.8)/16.;
      more = bowAt(at, vec3(0., 1., 0.))*(.47 + .06*swell) + sunAt(at, vec3(0., 1., 0.))*.12;
      o = vec4(c.rgb*c.a + more, c.a); return;
    }
    o = vec4(c.rgb*c.a, c.a*mark.x); return;
  }
  if(c.a<.1) discard;
  vec3 n = normalize(N);
  vec3 extra = lights(p, n);
  if(kind==0){
    float l = min(1., .42 + .62*max(dot(n, normalize(vec3(.35,1.,.75))),0.) + .3*max(dot(n, normalize(vec3(-.6,.5,-.7))),0.));
    vec3 lit = c.rgb*(l*ambient*C.rgb*(dim + near*.5) + extra);
    if(G.z>0.){ vec4 g = texture(shine, G.xy); if(g.a>.1) lit = max(lit, g.rgb*(.35+.65*G.z)); }
    c = vec4(lit, 1.);
  } else c = vec4(c.rgb*(C.rgb*dim + extra) + extra*.035, 1.);
  // Strong light bends towards white and never cuts off.
  c.rgb = mix(c.rgb, 1. - .3*exp(-(c.rgb - .7)/.3), step(.7, c.rgb));
  float f = clamp((D-far.x)/(far.y-far.x),0.,1.);
  c.rgb = mix(c.rgb, fog*mix(1., dim, .6), f*f*.92);
  o = vec4(c.rgb, 1.);
}`;

/** The colours of a rainbow, from red at 0 to violet at 1. */
const BOW = [[1, 0.1, 0.1], [1, 0.45, 0.05], [1, 0.88, 0.12], [0.2, 0.92, 0.25], [0.08, 0.78, 0.92], [0.18, 0.32, 1], [0.6, 0.2, 1]];
const spectrum = (t) => {
  const f = Math.min(1, Math.max(0, (t - 0.09) / 0.82)) * (BOW.length - 1);
  const i = Math.min(BOW.length - 2, Math.floor(f));
  return BOW[i].map((v, k) => mix(v, BOW[i + 1][k], f - i));
};
const soft = (t, edge) => ease(t / edge) * ease((1 - t) / edge);
// Angles are measured from straight down, in degrees: the ring on the lake, and a pale second one with its colours reversed.
const RINGS = [{ from: 37, to: 51, power: 1, turn: true }, { from: 57, to: 64.5, power: 0.42, turn: false }];
/** Rays gather and part along a ring, so it is made of light and not of paint. */
const streak = (turn) => {
  const wave = (n, s) => { const x = turn * n; const i = Math.floor(x); return mix(rnd(i % n, s), rnd((i + 1) % n, s), ease(x - i)); };
  return 0.5 + 0.34 * wave(23, 311) + 0.3 * wave(61, 312);
};
/** Small rainbows that the facets throw at the walls: direction, length and width in degrees. */
const SPOTS = [];
for (let down = 69, k = 0; down < 152; down += 6.5) {
  const n = Math.round(Math.sin(down * RAD) * 21);
  for (let i = 0; i < n; i++, k++) {
    if (rnd(k, 321) < 0.42) continue;
    SPOTS.push({ down: down + (rnd(k, 322) - 0.5) * 5, turn: (i + rnd(k, 323) * 0.8) / n, long: 5 + rnd(k, 324) * 5, wide: 1.8 + rnd(k, 325) * 2, power: 0.55 + rnd(k, 326) * 0.45 });
  }
}
function paintRainbow() {
  const [w, h] = [2048, 1024];
  const px = new Uint8Array(w * h * 4);
  const add = (x, y, c, v) => { const i = (y * w + ((x + w) % w)) * 4; for (let k = 0; k < 3; k++) px[i + k] = Math.min(255, px[i + k] + 255 * Math.sqrt(c[k] * v)); };
  for (const { from, to, power, turn } of RINGS)
    for (let y = Math.floor((from / 180) * h); y < (to / 180) * h; y++) {
      const t = ((y / h) * 180 - from) / (to - from);
      const c = spectrum(turn ? 1 - t : t);
      for (let x = 0; x < w; x++) add(x, y, c, power * soft(t, 0.16) * streak(x / w));
    }
  for (const s of SPOTS) {
    const wide = s.wide / Math.sin(s.down * RAD);
    for (let y = Math.floor(((s.down - s.long / 2) / 180) * h); y < ((s.down + s.long / 2) / 180) * h; y++) {
      const t = ((y / h) * 180 - s.down) / s.long + 0.5;
      const c = spectrum(t);
      const x0 = s.turn * w;
      const half = ((wide / 360) * w) / 2;
      for (let x = Math.floor(x0 - half); x <= x0 + half; x++) add(x, y, c, s.power * soft(t, 0.2) * soft((x - x0) / half / 2 + 0.5, 0.45));
    }
  }
  return { w, h, px };
}
/** The same light in the air: thin shells for the rings and thin crossed rays for the larger spots. They turn around the tree. */
function shafts() {
  const bag = new Bag();
  const at = (turn, down, r) => { const [a, d] = [turn * Math.PI * 2, down * RAD]; return [Math.cos(a) * Math.sin(d) * r * 16, -Math.cos(d) * r * 16, Math.sin(a) * Math.sin(d) * r * 16]; };
  const none = Array(4).fill([-1, 0]);
  const strip = (a, b, c, near, far) => bag.quad([a[0], a[1], b[1], b[0]], SIX[0], none, [[...c, near], [...c, near], [...c, far], [...c, far]]);
  for (const { from, to, power, turn } of RINGS)
    for (let k = 0; k < 13; k++) {
      const c = spectrum(turn ? 1 - k / 12 : k / 12);
      const down = mix(from, to, (k + 0.5) / 13);
      for (let i = 0; i < 122; i++) {
        const v = [i, i + 1].map((n) => power * 0.03 * soft((k + 0.5) / 13, 0.16) * streak((n % 122) / 122) ** 2);
        for (const [r0, r1, f0, f1] of [[8, 15, 0, 1], [15, 60, 1, 0.6]]) {
          const [a, b] = [r0, r1].map((r) => [i, i + 1].map((n) => at(n / 122, down, r)));
          bag.quad([a[0], a[1], b[1], b[0]], SIX[0], none, [[...c, v[0] * f0], [...c, v[1] * f0], [...c, v[1] * f1], [...c, v[0] * f1]]);
        }
      }
    }
  SPOTS.forEach((s, n) => {
    if (n % 7) return;
    for (let k = 0; k < 5; k++) {
      const c = spectrum(k / 4);
      const down = s.down + ((k + 0.5) / 5 - 0.5) * s.long;
      const w = s.wide / 720 / Math.sin(down * RAD);
      strip([at(s.turn, down, 10), at(s.turn, down, 10)], [at(s.turn - w, down, 85), at(s.turn + w, down, 85)], c, 0.05 * s.power, 0.014 * s.power);
      strip([at(s.turn, down, 10), at(s.turn, down, 10)], [at(s.turn, down - s.long / 10, 85), at(s.turn, down + s.long / 10, 85)], c, 0.05 * s.power, 0.014 * s.power);
    }
  });
  return bag.full;
}

/** Pictures laid with crystals, eight blocks wide. `#` is rock. */
const PICTURES = [
  ['vvvvvrvv', 'vrvvvvvv', 'v##vv##v', 'v##vv##r', 'vvv##vvv', 'vv####vv', 'rv####vv', 'vv#vv#rv'],
  ['#hh##hh#', 'hrrhhrrh', 'hrvrrrrh', 'hrrrrrrh', '#hrrrrh#', '##hrrh##', '###hh###', '########'],
  ['rrhhhhrr', 'rvhhhhvr', 'v#vhhv#v', 'vvh##hvv', 'rhhhhhhr', 'rh#hh#hr', 'rrh##hrr', 'rrrrrrrr'],
];
/** A dark room with a lamp in a box. The box has one window, and what is laid in it lands on the far wall. */
class Booth extends Room {
  constructor(rows) {
    super(25, 18, 28);
    const fill = ([a, b, c], [d, e, f], v) => { for (let x = a; x <= d; x++) for (let y = b; y <= e; y++) for (let z = c; z <= f; z++) this.set(x, y, z, v); };
    const wall = (x, y, z) => (noise(x / 6, y / 4, z / 6, 3) > 0.62 ? TUFF : SLATE);
    for (let x = 0; x < 25; x++) for (let y = 0; y < 18; y++) for (let z = 0; z < 28; z++) if (x === 0 || y === 0 || y === 17) this.set(x, y, z, y === 0 ? BASALT : wall(x, y, z));
    fill([0, 0, 0], [24, 17, 0], CALCITE);
    fill([9, 1, 12], [18, 2, 23], COBBLE);
    fill([9, 11, 12], [18, 11, 23], COBBLE);
    fill([9, 1, 12], [9, 11, 23], COBBLE);
    fill([9, 1, 12], [18, 11, 12], COBBLE);
    this.panes = [];
    rows.forEach((row, i) => [...row].forEach((c, k) => {
      const hue = 'vrh'.indexOf(c);
      const [x, y] = [10 + k, 10 - i];
      this.set(x, y, 12, hue < 0 ? BASALT : CRYSTAL + hue);
      if (hue >= 0) this.panes.push([x, y, hue]);
    }));
  }
}
const HOOK = [14, 11, 0];
/** The coloured light between the window and the wall, as thin slanted boxes. */
function beams(target, panes, [lx, ly, lz]) {
  let n = 0;
  for (const [x, y, hue] of panes) {
    const near = [[x, y], [x + 1, y], [x + 1, y + 1], [x, y + 1]];
    const on = ([a, b], z) => { const f = (z - lz) / (12.5 - lz); return [(lx + (a - lx) * f) * 16, (ly + (b - ly) * f) * 16, z * 16]; };
    for (let k = 0; k < 4; k++) {
      const [a, b] = [near[k], near[(k + 1) % 4]];
      [on(a, 12), on(b, 12), on(b, 1), on(a, 1)].forEach((p, i) => {
        const at = n * STRIDE;
        target.set(p, at);
        target.set([-1, 0, ...LIGHT[hue], i < 2 ? 0.055 : 0.012], at + 6);
        n++;
      });
    }
  }
  target.fill(0, n * STRIDE);
}
/** The game's lantern on its chain. The hook is at zero and the flame `long` pixels below it. */
function lantern(long) {
  const bag = new Bag();
  const box = (from, to, uvs) => uvs.forEach((uv, side) => uv && bag.quad(sideOf(from, to, side), SIX[side], uvOf('lantern', uv[0], uv[1], uv[2] - uv[0], uv[3] - uv[1]), [1.25, 1.25, 1.25, 1]));
  const y = -long - 3.5;
  const [side, cap] = [[0, 2, 6, 9], [1, 0, 5, 2]];
  box([-3, y, -3], [3, y + 7, 3], [[0, 9, 6, 15], [0, 9, 6, 15], side, side, side, side]);
  box([-2, y + 7, -2], [2, y + 9, 2], [[1, 10, 5, 14], null, cap, cap, cap, cap]);
  for (let top = 0; top > y + 9; top -= 16) {
    const h = Math.min(16, top - y - 9);
    for (const [u, dx, dz] of [[0, 1.06, 1.06], [3, 1.06, -1.06]]) bag.quad([[-dx, top, -dz], [dx, top, dz], [dx, top - h, dz], [-dx, top - h, -dz]], SIX[4], uvOf('iron_chain', u, 0, 3, h), [0.75, 0.75, 0.8, 1]);
  }
  return bag.full;
}
/** The blocks as the shader sees them: 0 lets light through, 1 to 3 are crystals and 4 is solid. */
function gridOf(stage, room) {
  const { gl } = stage;
  const { w, h, l } = room;
  // The texture runs x, y, z, and the room keeps y last.
  const data = new Uint8Array(w * h * l);
  for (let y = 0; y < h; y++) for (let z = 0; z < l; z++) for (let x = 0; x < w; x++) { const v = room.get(x, y, z); data[(z * h + y) * w + x] = v === AIR ? 0 : crystal(v) ? v - CRYSTAL + 1 : 4; }
  const t = gl.createTexture();
  gl.activeTexture(gl.TEXTURE2);
  gl.bindTexture(gl.TEXTURE_3D, t);
  gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
  gl.texImage3D(gl.TEXTURE_3D, 0, gl.R8UI, w, h, l, 0, gl.RED_INTEGER, gl.UNSIGNED_BYTE, data);
  for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_3D, k, gl.NEAREST);
  gl.activeTexture(gl.TEXTURE0);
  return t;
}
function bowOf(stage) {
  const { gl } = stage;
  const { w, h, px } = paintRainbow();
  const t = gl.createTexture();
  gl.activeTexture(gl.TEXTURE3);
  gl.bindTexture(gl.TEXTURE_2D, t);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, px);
  for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.REPEAT], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
  gl.activeTexture(gl.TEXTURE0);
  return t;
}
