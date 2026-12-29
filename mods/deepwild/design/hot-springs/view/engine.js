// A small WebGL2 renderer for box models and baked blocks. Lengths are pixels, sixteen to a block.
const RAD = Math.PI / 180;
const M = {
  mul(a, b) {
    const o = new Float32Array(16);
    for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) o[c * 4 + r] += a[k * 4 + r] * b[c * 4 + k];
    return o;
  },
  // Like the game: size first, then x, y and z.
  bone([x, y, z], [a, b, c], [sx, sy, sz]) {
    const [ca, sa, cb, sb, cc, sc] = [a, b, c].flatMap((v) => [Math.cos(v * RAD), Math.sin(v * RAD)]);
    return new Float32Array([
      cc * cb * sx, sc * cb * sx, -sb * sx, 0,
      (cc * sb * sa - sc * ca) * sy, (sc * sb * sa + cc * ca) * sy, cb * sa * sy, 0,
      (cc * sb * ca + sc * sa) * sz, (sc * sb * ca - cc * sa) * sz, cb * ca * sz, 0,
      x, y, z, 1,
    ]);
  },
  lens(fov, aspect, near, far) {
    const f = 1 / Math.tan((fov * RAD) / 2);
    return new Float32Array([f / aspect, 0, 0, 0, 0, f, 0, 0, 0, 0, (far + near) / (near - far), -1, 0, 0, (2 * far * near) / (near - far), 0]);
  },
  look(eye, at) {
    const sub = (a, b) => a.map((v, i) => v - b[i]);
    const unit = (a) => a.map((v) => v / Math.hypot(...a));
    const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    const z = unit(sub(eye, at));
    const x = unit(cross([0, 1, 0], z));
    const y = cross(z, x);
    return new Float32Array([x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -dot(x, eye), -dot(y, eye), -dot(z, eye), 1]);
  },
};

const VERT = `#version 300 es
layout(location=0) in vec3 p; layout(location=1) in vec3 n; layout(location=2) in vec2 uv; layout(location=3) in vec4 tint;
layout(location=4) in float bone; layout(location=5) in vec3 guv;
uniform mat4 view, lens, bones[40]; uniform float time; uniform int kind;
out vec3 N, W, G; centroid out vec2 T; out vec4 C; out float D, B;
void main(){
  vec4 w = bones[int(bone)] * vec4(p, 1.);
  if(kind==2) w.y += sin(time*1.6 + w.x*.09 + w.z*.07)*.22;
  W=w.xyz; N=mat3(bones[int(bone)])*n; T=uv; C=tint; G=guv;
  vec4 v = view*w; D=-v.z; B=dot(mat3(view)*N, v.xyz); gl_Position = lens*v;
}`;
// kind: 0 a mob, 1 blocks with baked light, 2 water, 3 light and steam. Blocks and water can hold how much of the lights
// `sky`, `lamp` and `core` reaches them in `guv`, for a scene where these change.
const FRAG = `#version 300 es
precision highp float; precision highp int;
in vec3 N, W, G; centroid in vec2 T; in vec4 C; in float D, B; out vec4 o;
uniform sampler2D base, shine; uniform vec2 loop; uniform vec4 heart; uniform int kind; uniform float time; uniform vec3 ambient, fog, mark, sky, lamp, core; uniform vec4 pool[4]; uniform vec2 far;
// An atlas can have a row for every step of a loop. The loop runs outwards from the heart: heart.w steps later per pixel.
vec4 pick(vec2 t){
  if(loop.x < 1.5) return texture(base, t);
  float k = mod(loop.y - length(W - heart.xyz)*heart.w, loop.x);
  float a = floor(k);
  return mix(texture(base, vec2(t.x, (t.y + a)/loop.x)), texture(base, vec2(t.x, (t.y + mod(a + 1., loop.x))/loop.x)), k - a);
}
float h(vec2 q){ return fract(sin(dot(q, vec2(12.9898,78.233)))*43758.5453); }
// The net of light that water throws at a wall, as in pool_light.wgsl of Skyreach.
float net(vec2 a){
  float t = time;
  vec2 p = a + .45*sin(a.yx*vec2(.9,1.1)+t*vec2(.31,-.27)) + .22*sin(a.yx*vec2(2.3,1.9)+t*vec2(-.43,.39));
  float f = dot(sin(vec3(1.35*p.x+.55*p.y+t*.5, 1.9*p.y-.8*p.x-t*.62+1.3, 3.1*p.x+1.7*p.y+t*.9)), vec3(1.,.55,.25));
  float g = dot(sin(vec3(1.45*p.y-.5*p.x-t*.45+2.1, 2.*p.x+.9*p.y+t*.57+4., 2.6*p.y-2.3*p.x-t*.8)), vec3(1.,.55,.25));
  vec2 l = 1./(1.+10.*vec2(f*f, g*g));
  return max((.42*(l.x+l.y)+.75*l.x*l.y)*(.75+.25*sin(a.x*.7-a.y*.5+t*.2))-.04, 0.);
}
void main(){
  vec4 c;
  if(kind==3){ c = pick(T) * C; if(c.a<.004) discard; o = vec4(c.rgb*c.a, c.a*mark.x); return; }
  c = kind==0 ? texture(base, T) : pick(T); if(c.a<.1) discard;
  if(kind==0){
    vec3 n = normalize(N);
    float l = min(1., .42 + .62*max(dot(n, normalize(vec3(.35,1.,.75))),0.) + .3*max(dot(n, normalize(vec3(-.6,.5,-.7))),0.));
    vec3 lit = c.rgb*l*ambient*C.rgb;
    if(G.z>0.){ vec4 g = texture(shine, G.xy); if(g.a>.1) lit = max(lit, g.rgb*(.35+.65*G.z)); }
    c = vec4(lit, 1.);
  } else if(kind==1){
    if(mark.y>.5 && B>0.) discard;
    vec3 l = C.rgb + G.x*sky + G.y*lamp + G.z*core;
    if(N.y<.5) for(int i=0;i<4;i++) if(pool[i].w>0.){
      vec3 way = (floor(W+N*.01+.001)+.5-pool[i].xyz)/16.;
      float near = (1. - smoothstep(pool[i].w*.02, pool[i].w/16., length(way*vec3(1.,.75,1.)))) * step(0., way.y);
      if(near>0.) l += sky*vec3(.78,1.05,1.)*near*(.03+.62*net((way.xz+N.xz*way.y*.8)/(way.y*.035+.55)));
    }
    c = vec4(c.rgb*l, 1.);
  }
  else {
    vec2 q = floor(W.xz);
    float t = time*.8;
    float a = sin(q.x*.42+t)+sin(q.y*.5-t*.8)+sin((q.x+q.y)*.31+t*1.3);
    float s = step(abs(a - .7), .07) * step(.35, h(q)) * step(.4, N.y);
    vec3 l = G.z>0. ? vec3(.2) + G.x*sky + G.y*lamp : vec3(1.);
    c = vec4(c.rgb*C.rgb*l*(1. + s*.5), C.a*c.a + s*.16);
  }
  float f = clamp((D-far.x)/(far.y-far.x),0.,1.);
  c.rgb = mix(c.rgb, fog, f*f*.92);
  o = vec4(c.rgb*c.a, c.a);
}`;

const SIDES = [[1, 1, 0, 2], [1, 0, 0, 2], [0, 1, 2, 1], [0, 0, 2, 1], [2, 1, 0, 1], [2, 0, 0, 1]];
const STRIDE = 16;

class Stage {
  constructor(canvas, frag = FRAG) {
    const gl = (this.gl = canvas.getContext('webgl2', { antialias: true, preserveDrawingBuffer: true, alpha: false }));
    if (!gl) throw Error('no WebGL2');
    this.canvas = canvas;
    const program = (this.program = gl.createProgram());
    for (const [kind, text] of [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, frag]]) {
      const s = gl.createShader(kind);
      gl.shaderSource(s, text);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(s));
      gl.attachShader(program, s);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(program));
    gl.useProgram(program);
    this.at = Object.fromEntries(Array.from({ length: gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS) }, (_, i) => gl.getActiveUniform(program, i).name.replace('[0]', '')).map((n) => [n, gl.getUniformLocation(program, n)]));
    gl.uniform1i(this.at.shine, 1);
    gl.enable(gl.DEPTH_TEST);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    this.still = new Float32Array(16 * 40);
    for (let b = 0; b < 40; b++) for (let i = 0; i < 4; i++) this.still[b * 16 + i * 5] = 1;
  }
  async texture(url) {
    const img = new Image();
    img.src = url;
    await img.decode();
    const { gl } = this;
    const t = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
    return t;
  }
  /** `verts` has position, normal, uv, tint, bone and glow for each corner, four corners to a face. */
  mesh(verts, dynamic = false) {
    const { gl } = this;
    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    const data = verts instanceof Float32Array ? verts : new Float32Array(verts);
    gl.bufferData(gl.ARRAY_BUFFER, data, dynamic ? gl.DYNAMIC_DRAW : gl.STATIC_DRAW);
    [3, 3, 2, 4, 1, 3].reduce((at, n, i) => (gl.enableVertexAttribArray(i), gl.vertexAttribPointer(i, n, gl.FLOAT, false, STRIDE * 4, at * 4), at + n), 0);
    const quads = data.length / STRIDE / 4;
    const index = new Uint32Array(quads * 6);
    for (let q = 0; q < quads; q++) index.set([0, 1, 2, 0, 2, 3].map((i) => q * 4 + i), q * 6);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, index, gl.STATIC_DRAW);
    return { vao, buffer, count: quads * 6 };
  }
  update(mesh, data) {
    const { gl } = this;
    gl.bindBuffer(gl.ARRAY_BUFFER, mesh.buffer);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, data);
  }
  begin({ eye, at, fov = 40, area, time = 0, ambient = [1, 1, 1], fog = [0.07, 0.08, 0.1], far = [1e5, 2e5], range = [2, 4000], loop = [1, 0], heart = [0, 0, 0, 0], clear = true }) {
    const { gl, canvas } = this;
    const [x, y, w, h] = area ?? [0, 0, canvas.width, canvas.height];
    gl.viewport(x, y, w, h);
    gl.enable(gl.SCISSOR_TEST);
    gl.scissor(x, y, w, h);
    if (clear) {
      gl.clearColor(...fog, 1);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    }
    gl.useProgram(this.program);
    gl.uniformMatrix4fv(this.at.view, false, M.look(eye, at));
    gl.uniformMatrix4fv(this.at.lens, false, M.lens(fov, w / h, ...range));
    gl.uniform1f(this.at.time, time);
    gl.uniform3fv(this.at.ambient, ambient);
    gl.uniform3fv(this.at.fog, fog);
    gl.uniform2fv(this.at.far, far);
    gl.uniform2fv(this.at.loop, loop);
    gl.uniform4fv(this.at.heart, heart);
  }
  /** The three lights that blocks and water share. `pools` are the middles of water that throws light around, and how far. Up to four. */
  lights({ sky, lamp, core, pools = [] }) {
    this.gl.uniform4fv(this.at.pool, Array.from({ length: 4 }, (_, i) => pools[i] ?? [0, 0, 0, 0]).flat());
    for (const [name, colour] of Object.entries({ sky, lamp, core })) this.gl.uniform3fv(this.at[name], colour);
  }
  draw(mesh, kind, base, { shine, bones, add = false, open = false, ambient, mark = open ? 1 : 0, power = 1 } = {}) {
    const { gl } = this;
    gl.uniform1i(this.at.kind, kind);
    gl.uniform3fv(this.at.mark, [add ? 0 : 1, mark, power]);
    if (ambient) gl.uniform3fv(this.at.ambient, ambient);
    gl.uniformMatrix4fv(this.at.bones, false, bones ?? this.still);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, shine ?? base);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, base);
    gl.depthMask(kind < 2);
    gl.bindVertexArray(mesh.vao);
    gl.drawElements(gl.TRIANGLES, mesh.count, gl.UNSIGNED_INT, 0);
    gl.depthMask(true);
  }
}

/** A mob: its mesh, its pictures and its clips. */
class Mob {
  constructor(stage, model) {
    Object.assign(this, { stage, model });
    const verts = [];
    const uvs = ([x, y, w, h], tile, [cols, rows]) => {
      const e = 0.02;
      const at = (u, v) => [((tile % cols) * 16 + u) / (cols * 16), (((tile / cols) | 0) * 16 + v) / (rows * 16)];
      return [at(x + e, y + e), at(x + w - e, y + e), at(x + w - e, y + h - e), at(x + e, y + h - e)];
    };
    model.bones.forEach((b, i) => {
      for (const { from, to, faces } of b.cubes)
        faces.forEach((f, side) => {
          if (!f) return;
          const [normal, out, across, down] = SIDES[side];
          const level = (out ? to : from)[normal];
          const [d0, d1] = down === 1 ? [to[1], from[1]] : [from[2], to[2]];
          const uv = uvs(f.window, f.tile, model.atlas);
          const glow = f.glow ? uvs(f.window, f.glow[0], model.glowAtlas) : null;
          [[from[across], d0], [to[across], d0], [to[across], d1], [from[across], d1]].forEach(([a, d], k) => {
            const p = [0, 0, 0];
            p[normal] = level - b.pivot[normal];
            p[across] = a - b.pivot[across];
            p[down] = d - b.pivot[down];
            const n = [0, 0, 0];
            n[normal] = out ? 1 : -1;
            verts.push(...p, ...n, ...uv[k], 1, 1, 1, 1, i, ...(glow ? [...glow[k], f.glow[1] / 15] : [0, 0, 0]));
          });
        });
    });
    this.mesh = stage.mesh(verts);
  }
  async load() {
    this.skins = await Promise.all(this.model.pictures.map((pair) => Promise.all(pair.map((url) => this.stage.texture(url)))));
    return this;
  }
  /** `place` is a matrix, `look` turns the head on top of the clip. */
  pose(name, seconds, place, { hidden = [], look = 0 } = {}) {
    const { bones, clips } = this.model;
    const clip = clips[name];
    const t = clip.loop ? seconds % clip.length : Math.min(seconds, clip.length);
    const add = bones.map(() => ({ rotation: [0, 0, 0], position: [0, 0, 0], scale: [1, 1, 1] }));
    for (const { bone, target, keyframes: k } of clip.animations) {
      let i = 0;
      while (i < k.length - 2 && k[i + 1].timestamp <= t) i++;
      const [a, b] = [k[i], k[i + 1] ?? k[i]];
      const f = b === a ? 0 : Math.min(1, Math.max(0, (t - a.timestamp) / (b.timestamp - a.timestamp)));
      add[bones.findIndex((x) => x.name === bone)][target] = a.target.map((v, j) => v + (b.target[j] - v) * f);
    }
    const out = new Float32Array(16 * 40);
    const all = [];
    bones.forEach((b, i) => {
      const parent = b.parent < 0 ? [0, 0, 0] : bones[b.parent].pivot;
      const { rotation, position, scale } = add[i];
      if (b.name === 'head') rotation[1] += look;
      const m = M.bone(b.pivot.map((v, j) => v - parent[j] + position[j]), b.turn.map((v, j) => v + rotation[j]), hidden.includes(b.name) ? [0, 0, 0] : scale);
      all[i] = M.mul(b.parent < 0 ? place : all[b.parent], m);
      out.set(all[i], i * 16);
    });
    this.last = all;
    return out;
  }
  draw(bones, skin = 0, ambient) {
    const [base, shine] = this.skins[skin];
    this.stage.draw(this.mesh, 0, base, { shine, bones, ambient });
  }
  /** Where a point of the model is after the last pose. */
  point(name, p) {
    const i = this.model.bones.findIndex((b) => b.name === name);
    const m = this.last[i];
    const q = p.map((v, j) => v - this.model.bones[i].pivot[j]);
    return [0, 1, 2].map((r) => m[r] * q[0] + m[4 + r] * q[1] + m[8 + r] * q[2] + m[12 + r]);
  }
}
const place = ([x, y, z], yaw = 0, size = 1) => M.bone([x, y, z], [0, yaw, 0], [size, size, size]);
