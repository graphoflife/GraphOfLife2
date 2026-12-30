// Draws a network on the graphics card: agents as balls, links as thin tubes.
// Knows nothing of laws or steps; it is given spots, links and colours.
//
// Where the agents are and which colours they have lies in small pictures on
// the card. Links only say which two agents they join and look the rest up
// there, so no list of link ends is ever made on the page.

const SPOTS = `
uniform highp sampler2D now, old; uniform highp sampler2D ink;
uniform mat4 view; uniform float part, scale, near, deep, hazy, swell;
ivec2 cell(int i) { return ivec2(i & 1023, i >> 10); }
vec4 spot(int i) { vec4 s = mix(texelFetch(old, cell(i), 0), texelFetch(now, cell(i), 0), part); s.w *= swell; return s; }
float haze(float w) { return hazy * smoothstep(near, deep, w); }
`;
const AGENT = `#version 300 es
precision highp float;${SPOTS}
uniform float most; out vec4 colour; flat out float wide; out float far;
void main() {
  vec4 s = spot(gl_VertexID);
  gl_Position = view * vec4(s.xyz, 1.0);
  wide = clamp(s.w * scale / gl_Position.w, 1.5, most);
  gl_PointSize = wide;
  colour = texelFetch(ink, cell(gl_VertexID), 0);
  far = haze(gl_Position.w);
}`;
const BALL = `#version 300 es
precision highp float;
in vec4 colour; flat in float wide; in float far;
uniform int style; uniform bool light; uniform vec3 stage; out vec4 o;
void main() {
  vec2 p = gl_PointCoord * 2.0 - 1.0;
  float r = length(p), e = 2.0 / wide;
  if (r > 1.0) discard;
  vec3 c = colour.rgb;
  if (style == 1) {
    float g = exp(-5.0 * r * r) * (1.0 - smoothstep(0.75, 1.0, r)) * colour.a * (1.0 - 0.75 * far);
    float core = light ? 0.0 : exp(-60.0 * r * r) * 0.35;
    if (!light) g *= 0.42;
    o = vec4((c + core) * g, g);
    return;
  }
  float a = 1.0 - smoothstep(1.0 - e * 1.4, 1.0, r);
  if (style == 0) {
    // A lamp from the upper left, a soft sky, a small shine and a bright rim. Dots too small for that stay plain.
    vec3 n = vec3(p.x, -p.y, sqrt(max(0.0, 1.0 - r * r)));
    float lamp = max(0.0, dot(n, normalize(vec3(-0.45, 0.62, 0.64)))), sky = 0.5 + 0.5 * n.y;
    float shine = pow(max(0.0, dot(n, normalize(vec3(-0.25, 0.34, 0.9)))), 48.0), rim = pow(1.0 - n.z, 3.0);
    vec3 lit = light ? c * (0.62 + 0.42 * lamp + 0.12 * sky) + 0.35 * shine - 0.25 * rim * c
                     : c * (0.30 + 0.72 * lamp + 0.16 * sky) + 0.40 * shine + rim * 0.22 * (c + 0.15);
    c = mix(c * (light ? 1.0 : 0.92), lit, smoothstep(3.0, 9.0, wide));
  } else a *= smoothstep(0.66 - e, 0.66, r) + 0.14;
  c = mix(c, stage, far * 0.72);
  o = vec4(c * a, a) * colour.a;
}`;
const LINK = `#version 300 es
precision highp float;${SPOTS}
in uvec2 pair; in vec4 tint; in float fat;
uniform vec2 screen; uniform vec4 tone; uniform float own, thick, least, trim;
out vec4 colour; out float side; flat out float wide;
void main() {
  int i = int(pair.x), j = int(pair.y);
  float t = float(gl_VertexID >> 1), s = float(gl_VertexID & 1) * 2.0 - 1.0;
  vec4 a = spot(i), b = spot(j);
  // A tube ends where its ball begins.
  vec3 d = b.xyz - a.xyz; float len = max(1e-6, length(d));
  float ta = min(0.45, trim * a.w / len), tb = min(0.45, trim * b.w / len);
  vec4 A = view * vec4(a.xyz + d * ta, 1.0), B = view * vec4(b.xyz - d * tb, 1.0);
  float nearest = near * 0.02;
  if (A.w < nearest && B.w < nearest) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  if (A.w < nearest) A = mix(A, B, (nearest - A.w) / (B.w - A.w)); else if (B.w < nearest) B = mix(B, A, (nearest - B.w) / (A.w - B.w));
  vec2 along = (B.xy / B.w - A.xy / A.w) * screen; float run = length(along);
  along = run > 1e-3 ? along / run : vec2(1.0, 0.0);
  vec4 P = mix(A, B, t);
  float real = thick * fat * swell * scale / P.w;
  wide = max(real, least);
  float half_ = wide * 0.5 + 0.75;
  P.xy += vec2(-along.y, along.x) * s * half_ / screen * P.w;
  gl_Position = P;
  side = s * half_;
  vec4 ia = texelFetch(ink, cell(i), 0), ib = texelFetch(ink, cell(j), 0), mine = mix(ia, ib, t);
  colour = own > 0.5 ? tint : vec4(mix(tone.rgb, mine.rgb, 0.55), tone.a * min(ia.a, ib.a));
  colour.a *= clamp(real / least, 0.55, 1.0) * (1.0 - 0.8 * haze(P.w));
}`;
const TUBE = `#version 300 es
precision highp float;
in vec4 colour; in float side; flat in float wide; uniform bool light; out vec4 o;
void main() {
  float x = abs(side), h = wide * 0.5, a = colour.a * (1.0 - smoothstep(h - 0.6, h + 0.6, x));
  float round_ = clamp(1.0 - x * x / (h * h), 0.0, 1.0);
  vec3 c = colour.rgb * (light ? 1.0 : mix(1.0, 0.7 + 0.5 * round_, smoothstep(1.5, 4.0, wide)));
  o = vec4(c * a, a);
}`;
// What lies behind: brighter in the middle. A grain too fine to see keeps the dark from showing bands.
const BEHIND = `
uniform vec3 inner, outer; uniform vec2 shape;
vec3 behind(vec2 uv) { return mix(inner, outer, smoothstep(0.0, 0.8, length((uv - vec2(0.5, 0.53)) * shape))); }
float grain(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))) - 0.5; }
`;
const WHOLE = `#version 300 es
out vec2 uv; void main() { uv = vec2(gl_VertexID == 1 ? 2.0 : 0.0, gl_VertexID == 2 ? 2.0 : 0.0); gl_Position = vec4(uv * 2.0 - 1.0, 0.0, 1.0); }`;
const BACK = `#version 300 es
precision highp float; in vec2 uv; out vec4 o;${BEHIND}
void main() { o = vec4(behind(uv) + grain(gl_FragCoord.xy) / 255.0, 1.0); }`;
// Only what is brighter than what lies behind glows.
const BRIGHT = `#version 300 es
precision highp float; in vec2 uv; uniform sampler2D from; uniform vec2 dot_; uniform bool first; out vec4 o;${BEHIND}
void main() {
  vec3 c = vec3(0.0);
  for (int k = 0; k < 4; k++) c += texture(from, uv + dot_ * (vec2(float(k & 1), float(k >> 1)) * 2.0 - 1.0)).rgb * 0.25;
  if (first) { c = max(vec3(0.0), c - behind(uv)); c *= smoothstep(0.12, 0.6, max(c.r, max(c.g, c.b))); }
  o = vec4(c, 1.0);
}`;
const BLUR = `#version 300 es
precision highp float; in vec2 uv; uniform sampler2D from; uniform vec2 dot_; out vec4 o;
void main() {
  o = texture(from, uv) * 0.227027 + (texture(from, uv + dot_ * 1.384615) + texture(from, uv - dot_ * 1.384615)) * 0.316216
    + (texture(from, uv + dot_ * 3.230769) + texture(from, uv - dot_ * 3.230769)) * 0.070270;
}`;
const LAST = `#version 300 es
precision highp float; in vec2 uv; uniform sampler2D from, soft, wide_; uniform float glow; out vec4 o;
void main() {
  vec3 c = texture(from, uv).rgb;
  if (glow > 0.0) { vec3 g = glow * (0.45 * texture(soft, uv).rgb + 0.6 * texture(wide_, uv).rgb); c = c + g * (1.0 - c); }
  o = vec4(c, 1.0);
}`;

/** A program with its places for numbers looked up once. */
function program(gl, a, b) {
  const p = gl.createProgram();
  for (const [kind, text] of [[gl.VERTEX_SHADER, a], [gl.FRAGMENT_SHADER, b]]) {
    const s = gl.createShader(kind);
    gl.shaderSource(s, text);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS) && !gl.isContextLost()) throw new Error(gl.getShaderInfoLog(s));
    gl.attachShader(p, s);
  }
  gl.linkProgram(p);
  const at = {};
  for (let k = 0, n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS) || 0; k < n; k++) { const { name } = gl.getActiveUniform(p, k); at[name] = gl.getUniformLocation(p, name); }
  return { p, at };
}

export const STYLES = { solid: 0, glow: 1, rings: 2 };
const WIDTH = 1024; // agents in a row of the pictures that hold them
const unit = c => c.map(x => x / 255);

export class Graph {
  constructor(canvas, { keep = false, dpr = 2 } = {}) {
    this.canvas = canvas;
    this.dpr = dpr;
    const gl = this.gl = canvas.getContext('webgl2', { antialias: false, alpha: false, depth: false, preserveDrawingBuffer: keep, powerPreference: 'high-performance' });
    if (!gl) throw new Error('This browser has no WebGL 2, which the picture needs.');
    this.count = this.linkCount = 0;
    this.turn = [0.5, 0.35];
    this.centre = [0, 0, 0]; this.goal = [0, 0, 0];
    this.reach = this.goalReach = 30;
    this.zoom = this.seen = 1;
    this.slide = [0, 0];
    this.whirl = [0, 0];
    this.spin = false;
    this.style = 'solid';
    this.strength = 0.4;
    this.fitted = false;
    this.version = 0;
    this.sharp = 1;
    this.held = 0;
    this.dress({ inner: [0, 0, 0], outer: [0, 0, 0], link: [128, 128, 128], glow: 0, light: false });
    this.init();
    // A graphics card may be taken away for a moment. Then everything is laid out on it again.
    canvas.addEventListener('webglcontextlost', e => e.preventDefault());
    canvas.addEventListener('webglcontextrestored', () => { this.init(); this.upload(); });
  }

  init() {
    const gl = this.gl;
    this.programs = { agents: program(gl, AGENT, BALL), links: program(gl, LINK, TUBE), back: program(gl, WHOLE, BACK), bright: program(gl, WHOLE, BRIGHT), blur: program(gl, WHOLE, BLUR), last: program(gl, WHOLE, LAST) };
    this.pictures = {}; this.targets = null; this.size = '';
    this.empty = gl.createVertexArray();
    this.pairs = gl.createBuffer(); this.tints = gl.createBuffer(); this.fats = gl.createBuffer();
    this.wires = gl.createVertexArray();
    gl.bindVertexArray(this.wires);
    const pair = gl.getAttribLocation(this.programs.links.p, 'pair'), tint = this.tintAt = gl.getAttribLocation(this.programs.links.p, 'tint'), fat = this.fatAt = gl.getAttribLocation(this.programs.links.p, 'fat');
    gl.bindBuffer(gl.ARRAY_BUFFER, this.pairs); gl.enableVertexAttribArray(pair); gl.vertexAttribIPointer(pair, 2, gl.UNSIGNED_INT, 0, 0); gl.vertexAttribDivisor(pair, 1);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.tints); gl.vertexAttribPointer(tint, 4, gl.UNSIGNED_BYTE, true, 0, 0); gl.vertexAttribDivisor(tint, 1);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.fats); gl.vertexAttribPointer(fat, 1, gl.FLOAT, false, 0, 0); gl.vertexAttribDivisor(fat, 1);
    gl.bindVertexArray(null);
  }

  /** The colours of the stage, as looks.js gives them. */
  dress(l) { this.look = { inner: unit(l.inner), outer: unit(l.outer), link: unit(l.link), glow: l.glow, light: l.light }; this.version++; }

  picture(name, inside, kind, data) {
    const gl = this.gl, high = data.length / 4 / WIDTH, t = this.pictures[name] ||= { t: gl.createTexture(), high: 0 };
    gl.bindTexture(gl.TEXTURE_2D, t.t);
    if (t.high === high) { gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, WIDTH, high, gl.RGBA, kind, data); return; }
    t.high = high;
    gl.texImage2D(gl.TEXTURE_2D, 0, inside, WIDTH, high, 0, gl.RGBA, kind, data);
    for (const f of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, f, gl.NEAREST);
  }

  /** Room for so many agents in whole rows, a quarter to spare, and never less than before. */
  rows(n) { if (!this.room || this.room < n) this.room = Math.ceil(n * 1.25 / WIDTH) * WIDTH; return this.room * 4; }

  /**
   * spots: x y z and size of each; inks: r g b a of each up to 255; links: pairs; linkInks: r g b a for each link, or none, and then a link takes after its two agents; thick: how thick each link is, or none if all are 1.
   * ids: a small whole number that stays with an agent, and fresh: 1 for who is new. With these, agents glide from where they were, and newcomers grow out of a neighbour.
   */
  set({ spots, inks, links, linkInks = null, thick = null, ids = null, fresh = null }) {
    const n = spots.length / 4, m = links.length / 2, clock = performance.now(), size = this.rows(n);
    const was = this.now, before = this.old, part = this.part(clock), where = this.where;
    const now = was?.length === size && this.spare ? this.spare : new Float32Array(size), old = new Float32Array(size);
    now.set(spots); old.set(spots);
    if (ids) {
      if (where && was && this.fitted) for (let i = 0; i < n; i++) {
        const o = i * 4, j = ids[i] < where.length && !fresh?.[i] ? where[ids[i]] : -1;
        if (j < 0) { old[o + 3] = 0; continue; }
        for (let k = 0, q = j * 4; k < 4; k++, q++) old[o + k] = before[q] + (was[q] - before[q]) * part;
      }
      if (where && fresh && this.fitted) for (let k = 0; k < links.length; k += 2) for (const [a, b] of fresh[links[k]] ? [[links[k], links[k + 1]]] : fresh[links[k + 1]] ? [[links[k + 1], links[k]]] : []) {
        if (fresh[b] || fresh[a] === 2) continue;
        fresh[a] = 2;
        for (let c = 0; c < 3; c++) old[a * 4 + c] = old[b * 4 + c];
      }
      let top = 0;
      for (let i = 0; i < n; i++) if (ids[i] > top) top = ids[i];
      this.where = this.where?.length > top ? this.where.fill(-1) : new Int32Array(top * 1.25 + 1 | 0).fill(-1);
      for (let i = 0; i < n; i++) this.where[ids[i]] = i;
    } else this.where = null;
    if (this.came) this.every += (Math.min(120, Math.max(16, clock - this.came)) - this.every) * 0.2; else this.every = 33;
    this.came = clock;
    this.spare = was?.length === size ? was : null;
    this.now = now; this.old = old; this.inks = inks; this.links = links; this.linkInks = linkInks; this.thick = thick;
    this.spots = spots; this.count = n; this.linkCount = m;
    this.faded = false;
    for (let i = 3; i < inks.length; i += 4) if (inks[i] < 255) { this.faded = true; break; }
    this.upload();
    this.frame();
    this.version++;
  }

  upload() {
    if (!this.now) return;
    const gl = this.gl, size = this.now.length;
    if (this.paint?.length !== size) this.paint = new Uint8Array(size);
    this.paint.set(this.inks);
    this.picture('now', gl.RGBA32F, gl.FLOAT, this.now); this.picture('old', gl.RGBA32F, gl.FLOAT, this.old); this.picture('ink', gl.RGBA8, gl.UNSIGNED_BYTE, this.paint);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.pairs); gl.bufferData(gl.ARRAY_BUFFER, this.links, gl.STREAM_DRAW);
    if (this.linkInks) { gl.bindBuffer(gl.ARRAY_BUFFER, this.tints); gl.bufferData(gl.ARRAY_BUFFER, this.linkInks, gl.STREAM_DRAW); }
    if (this.thick) { gl.bindBuffer(gl.ARRAY_BUFFER, this.fats); gl.bufferData(gl.ARRAY_BUFFER, this.thick, gl.STREAM_DRAW); }
  }

  /** How far the agents have glided from where they were to where they are. */
  part(clock) { return this.came && this.where ? Math.min(1, (clock - this.came) / this.every) : 1; }

  /** Where the camera should be: around the agents, leaving out the farthest few. */
  frame() {
    const n = this.count, s = this.spots;
    if (!n) return;
    const c = [0, 0, 0];
    for (let i = 0; i < n; i++) for (let k = 0; k < 3; k++) c[k] += s[i * 4 + k] / n;
    const step = Math.max(1, Math.floor(n / 2000)), far = new Float32Array(Math.ceil(n / step));
    for (let i = 0, k = 0; i < n; i += step, k++) far[k] = Math.hypot(s[i * 4] - c[0], s[i * 4 + 1] - c[1], s[i * 4 + 2] - c[2]);
    far.sort();
    this.goal = c;
    let sum = 0;
    for (let i = 0; i < n; i += step) sum += s[i * 4 + 3];
    this.usual = sum / far.length;
    this.goalReach = Math.max(2, far[Math.floor(far.length * 0.96)] * 1.12);
    if (!this.fitted) { this.centre = [...c]; this.reach = this.goalReach; this.seen = this.zoom; }
    this.fitted = true;
  }

  matrix() {
    const [a, b] = this.turn, w = this.canvas.width, h = this.canvas.height;
    const d = this.distance = this.reach * 2.6 / this.seen, f = 2.4;
    const ca = Math.cos(a), sa = Math.sin(a), cb = Math.cos(b), sb = Math.sin(b);
    const r = [[ca, 0, -sa], [sa * sb, cb, ca * sb], [sa * cb, -sb, ca * cb]];
    const [x, y, z] = this.centre, aspect = Math.max(1, w / h), tall = Math.max(1, h / w);
    const near = d * 0.02, deep = d * 6;
    const m = new Float32Array(16), rows = [];
    for (const v of r) rows.push([...v, -(v[0] * x + v[1] * y + v[2] * z)]);
    rows[0][3] += this.slide[0] * this.reach; rows[1][3] += this.slide[1] * this.reach; rows[2][3] -= d;
    for (let k = 0; k < 4; k++) {
      m[k * 4] = rows[0][k] * f / aspect;
      m[k * 4 + 1] = rows[1][k] * f / tall;
      m[k * 4 + 2] = -rows[2][k] * (deep + near) / (deep - near) - (k === 3 ? 2 * deep * near / (deep - near) : 0);
      m[k * 4 + 3] = -rows[2][k];
    }
    return m;
  }

  resize() {
    const c = this.canvas, d = Math.min(this.dpr, devicePixelRatio || 1) * this.sharp;
    const w = Math.round(c.clientWidth * d), h = Math.round(c.clientHeight * d);
    if (w && h && (c.width !== w || c.height !== h)) { c.width = w; c.height = h; }
  }

  /** The hidden pictures that a frame is put together from: the scene with smooth edges, the scene, and two sizes of glow. */
  prepare() {
    const gl = this.gl, w = this.canvas.width, h = this.canvas.height;
    if (this.size === `${w} ${h}`) return;
    this.size = `${w} ${h}`;
    for (const t of Object.values(this.targets || {})) { gl.deleteFramebuffer(t.f); if (t.t) gl.deleteTexture(t.t); for (const r of t.r || []) gl.deleteRenderbuffer(r); }
    const flat = (w, h) => {
      const t = gl.createTexture(), f = gl.createFramebuffer();
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, w, h);
      for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
      gl.bindFramebuffer(gl.FRAMEBUFFER, f);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0);
      return { f, t, w, h };
    };
    const small = k => [Math.max(1, Math.ceil(w / k)), Math.max(1, Math.ceil(h / k))];
    const samples = Math.min(4, gl.getParameter(gl.MAX_SAMPLES)), f = gl.createFramebuffer(), r = [];
    gl.bindFramebuffer(gl.FRAMEBUFFER, f);
    for (const [inside, at] of [[gl.RGBA8, gl.COLOR_ATTACHMENT0], [gl.DEPTH_COMPONENT24, gl.DEPTH_ATTACHMENT]]) {
      const b = gl.createRenderbuffer();
      gl.bindRenderbuffer(gl.RENDERBUFFER, b);
      gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, inside, w, h);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, at, gl.RENDERBUFFER, b);
      r.push(b);
    }
    this.targets = { rough: { f, r }, scene: flat(w, h), soft: flat(...small(4)), soft2: flat(...small(4)), wide: flat(...small(14)), wide2: flat(...small(14)) };
  }

  /** The camera eases to where it should be. Says whether anything still moves. */
  move(clock) {
    const gone = Math.min(1, (clock - (this.drawn ?? clock)) / 1000), dt = Math.min(0.1, gone), k = 1 - Math.exp(-gone * 3), quick = 1 - Math.exp(-gone * 14);
    this.drawn = clock;
    let left = 0;
    for (let c = 0; c < 3; c++) { const d = this.goal[c] - this.centre[c]; this.centre[c] += d * k; left = Math.max(left, Math.abs(d) / this.reach); }
    left = Math.max(left, Math.abs(this.goalReach / this.reach - 1), Math.abs(this.zoom / this.seen - 1));
    this.reach += (this.goalReach - this.reach) * k;
    this.seen *= (this.zoom / this.seen) ** quick;
    if (!this.held && !this.flat) {
      if (this.spin) { this.turn[0] += 0.12 * dt; left = 1; }
      const whirl = Math.hypot(...this.whirl);
      if (whirl > 1e-3) { this.turn[0] += this.whirl[0] * dt; this.turn[1] = Math.min(1.5, Math.max(-1.5, this.turn[1] + this.whirl[1] * dt)); left = 1; }
      for (const c of [0, 1]) this.whirl[c] *= Math.exp(-dt * 4);
    }
    return left > 5e-4;
  }

  /** If pictures come too slowly for a while, they are drawn with fewer dots. */
  pace(clock) {
    const took = clock - (this.paced ?? clock);
    this.paced = clock;
    if (took <= 0 || took > 150) { this.slow = 0; return; }
    this.slow = took > 34 ? (this.slow || 0) + 1 : Math.max(0, (this.slow || 0) - 2);
    if (this.slow > 45 && this.sharp > 0.55) { this.sharp *= 0.8; this.slow = 0; }
  }

  draw() {
    const gl = this.gl, clock = performance.now();
    if (gl.isContextLost()) return;
    this.resize();
    const moves = this.move(clock), part = this.part(clock);
    const key = [this.version, this.style, this.canvas.width, this.canvas.height, ...this.turn, ...this.slide, this.zoom].join();
    // Where nothing changed the last picture stands, and the graphics card rests.
    if (!moves && key === this.key && this.shown === 1) { this.paced = undefined; return; }
    this.pace(clock);
    this.key = key; this.shown = part;
    const view = this.view = this.matrix(), { width: w, height: h } = this.canvas, { inner, outer, link, light, glow } = this.look;
    if (!w || !h) return;
    this.prepare();
    const { rough, scene, soft, soft2, wide, wide2 } = this.targets, glows = this.style === 'glow', least = Math.min(w, h);
    const use = (name, numbers) => {
      const { p, at } = this.programs[name];
      gl.useProgram(p);
      for (const [k, v] of Object.entries(numbers)) {
        const u = at[k];
        if (!u) continue;
        if (typeof v === 'boolean') gl.uniform1i(u, v ? 1 : 0);
        else if (typeof v === 'number') gl.uniform1f(u, v);
        else if (v.whole !== undefined) gl.uniform1i(u, v.whole);
        else if (v.length === 16) gl.uniformMatrix4fv(u, false, v);
        else gl[`uniform${v.length}fv`](u, v);
      }
    };
    const behind = { inner, outer, shape: [Math.max(1, w / h), Math.max(1, h / w)] };
    const onto = t => { gl.bindFramebuffer(gl.FRAMEBUFFER, t ? t.f : null); gl.viewport(0, 0, t ? t.w : w, t ? t.h : h); };
    const read = (k, t) => { gl.activeTexture(gl.TEXTURE0 + k); gl.bindTexture(gl.TEXTURE_2D, t); };

    gl.bindFramebuffer(gl.FRAMEBUFFER, rough.f);
    gl.viewport(0, 0, w, h);
    gl.disable(gl.BLEND); gl.disable(gl.DEPTH_TEST);
    gl.bindVertexArray(this.empty);
    use('back', behind);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    if (this.count) {
      const d = this.distance, names = ['now', 'old', 'ink'];
      names.forEach((name, k) => read(k, this.pictures[name].t));
      // A usual ball is a few dots wide when the whole network is in view, however wide that is. In crowds it is smaller.
      const px = w / Math.max(1, this.canvas.clientWidth), scale = least * 1.2;
      const swell = Math.max(1, Math.min(9, Math.max(2.4, 260 / Math.sqrt(this.count))) * px * this.reach * 2.6 / (this.usual * scale));
      const common = { swell, now: { whole: 0 }, old: { whole: 1 }, ink: { whole: 2 }, view, part, near: Math.max(d * 0.05, d - this.reach), deep: d + this.reach, hazy: this.flat ? 0 : 1, light, scale };
      const agents = () => {
        use('agents', { ...common, scale: scale * (glows ? (light ? 1.8 : 2.6) : 1), most: least * 0.14, style: { whole: STYLES[this.style] }, stage: inner.map((x, c) => (x + outer[c]) / 2) });
        gl.bindVertexArray(this.empty);
        gl.drawArrays(gl.POINTS, 0, this.count);
      };
      // Balls hide what is behind them. Everything one can see through is laid on top.
      const hides = this.style === 'solid' && !this.faded;
      if (hides) {
        gl.enable(gl.DEPTH_TEST); gl.depthMask(true); gl.clear(gl.DEPTH_BUFFER_BIT);
        gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
        agents();
        gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE); gl.depthMask(false);
      }
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, glows && !light ? gl.ONE : gl.ONE_MINUS_SRC_ALPHA);
      if (this.linkCount) {
        gl.bindVertexArray(this.wires);
        if (this.linkInks) gl.enableVertexAttribArray(this.tintAt); else gl.disableVertexAttribArray(this.tintAt);
        if (this.thick) gl.enableVertexAttribArray(this.fatAt); else { gl.disableVertexAttribArray(this.fatAt); gl.vertexAttrib1f(this.fatAt, 1); }
        use('links', { ...common, screen: [w / 2, h / 2], tone: [...link, this.strength], own: this.linkInks ? 1 : 0, thick: 0.16, least: Math.max(1, 0.9 * px), trim: hides ? 0.46 : 0 });
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, this.linkCount);
      }
      if (!hides) agents();
      gl.disable(gl.BLEND); gl.disable(gl.DEPTH_TEST); gl.depthMask(true);
      gl.bindVertexArray(this.empty);
    }
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, rough.f); gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, scene.f);
    gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.bindFramebuffer(gl.FRAMEBUFFER, rough.f);
    gl.invalidateFramebuffer(gl.FRAMEBUFFER, [gl.COLOR_ATTACHMENT0, gl.DEPTH_ATTACHMENT]);
    const from = { whole: 0 };
    if (glow > 0) {
      for (const [source, a, b, first] of [[scene, soft, soft2, true], [soft, wide, wide2, false]]) {
        onto(a); read(0, source.t); use('bright', { ...behind, from, first, dot_: [0.5 / a.w, 0.5 / a.h] }); gl.drawArrays(gl.TRIANGLES, 0, 3);
        onto(b); read(0, a.t); use('blur', { from, dot_: [1 / a.w, 0] }); gl.drawArrays(gl.TRIANGLES, 0, 3);
        onto(a); read(0, b.t); use('blur', { from, dot_: [0, 1 / a.h] }); gl.drawArrays(gl.TRIANGLES, 0, 3);
      }
    }
    onto(null);
    read(0, scene.t); read(1, soft.t); read(2, wide.t);
    use('last', { from, soft: { whole: 1 }, wide_: { whole: 2 }, glow: glows ? glow * 0.6 : glow });
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    for (const k of [2, 1, 0]) read(k, null);
  }

  /** The agent nearest to a point of the page, or -1. */
  pick(x, y) {
    const box = this.canvas.getBoundingClientRect(), m = this.view, s = this.spots;
    let best = 18 ** 2, found = -1;
    if (!m) return found;
    for (let i = 0; i < this.count; i++) {
      const [a, b, c] = [s[i * 4], s[i * 4 + 1], s[i * 4 + 2]];
      const w = m[3] * a + m[7] * b + m[11] * c + m[15];
      if (w <= 0) continue;
      const px = box.left + ((m[0] * a + m[4] * b + m[8] * c + m[12]) / w + 1) / 2 * box.width;
      const py = box.top + (1 - (m[1] * a + m[5] * b + m[9] * c + m[13]) / w) / 2 * box.height;
      const d = (px - x) ** 2 + (py - y) ** 2;
      if (d < best) { best = d; found = i; }
    }
    return found;
  }

  /** Drag to turn, with Shift or two fingers to slide, wheel or pinch to come nearer. */
  steer(onPick) {
    const c = this.canvas, down = new Map();
    let moved = 0, apart = 0, when = 0;
    c.style.touchAction = 'none';
    c.addEventListener('pointerdown', e => { down.set(e.pointerId, [e.clientX, e.clientY]); c.setPointerCapture(e.pointerId); if (down.size === 1) moved = 0; apart = 0; this.held = down.size; this.whirl = [0, 0]; });
    c.addEventListener('pointermove', e => {
      const was = down.get(e.pointerId);
      if (!was) return;
      const dx = e.clientX - was[0], dy = e.clientY - was[1], unit = 2 / Math.min(c.clientWidth, c.clientHeight);
      moved += Math.abs(dx) + Math.abs(dy);
      down.set(e.pointerId, [e.clientX, e.clientY]);
      if (down.size === 2) {
        const [p, q] = [...down.values()], gap = Math.hypot(p[0] - q[0], p[1] - q[1]);
        if (apart) this.zoom = Math.min(60, Math.max(0.45, this.zoom * gap / apart));
        apart = gap;
        this.slide[0] += dx * unit / this.zoom / 2; this.slide[1] -= dy * unit / this.zoom / 2;
      } else if (e.shiftKey || this.flat) {
        this.slide[0] += dx * unit / this.zoom; this.slide[1] -= dy * unit / this.zoom;
      } else {
        // Let go in the middle of a turn, and it glides on a little.
        const now = performance.now(), dt = Math.max(0.008, Math.min(0.1, (now - when) / 1000));
        when = now;
        this.whirl = [dx, dy].map((v, k) => this.whirl[k] * 0.5 + v * 0.006 / dt * 0.5);
        this.turn[0] += dx * 0.006;
        this.turn[1] = Math.min(1.5, Math.max(-1.5, this.turn[1] + dy * 0.006));
      }
    });
    const up = e => { const was = down.delete(e.pointerId); this.held = down.size; if (performance.now() - when > 80) this.whirl = [0, 0]; if (was && !down.size && moved < 5 && e.type === 'pointerup') onPick?.(this.pick(e.clientX, e.clientY)); };
    c.addEventListener('pointerup', up);
    c.addEventListener('pointercancel', up);
    c.addEventListener('wheel', e => { e.preventDefault(); this.zoom = Math.min(60, Math.max(0.45, this.zoom * Math.exp(-e.deltaY * 0.0012))); }, { passive: false });
  }

  home() { this.zoom = 1; this.slide = [0, 0]; this.whirl = [0, 0]; this.sharp = 1; }
}
