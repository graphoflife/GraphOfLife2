// Draws a network on the graphics card: agents as discs, links as lines.
// Knows nothing of laws or steps; it is given spots, links and colours.

const AGENT = `#version 300 es
in vec3 at; in float size; in vec4 ink;
uniform mat4 view; uniform float scale; uniform float most;
out vec4 colour;
void main() {
  gl_Position = view * vec4(at, 1.0);
  gl_PointSize = clamp(size * scale / gl_Position.w, 1.5, most);
  colour = ink;
}`;
const DISC = `#version 300 es
precision mediump float;
in vec4 colour; uniform int style; out vec4 o;
void main() {
  vec2 p = gl_PointCoord * 2.0 - 1.0;
  float r = length(p), e = fwidth(r);
  if (style == 1) { float g = exp(-4.0 * r * r) * (1.0 - smoothstep(0.8, 1.0, r)); o = vec4(colour.rgb * g, g) * colour.a; return; }
  float a = 1.0 - smoothstep(1.0 - e * 1.5, 1.0, r);
  vec3 c = colour.rgb;
  if (style == 0) c *= 0.72 + 0.28 * sqrt(max(0.0, 1.0 - dot(p - vec2(-0.3, -0.35), p - vec2(-0.3, -0.35)) * 0.6));
  if (style == 2) a *= smoothstep(0.62 - e, 0.62, r) + 0.16;
  o = vec4(c * a, a) * colour.a;
}`;
const LINE = `#version 300 es
in vec3 at; in vec4 ink; uniform mat4 view; out vec4 colour;
void main() { gl_Position = view * vec4(at, 1.0); colour = ink; }`;
const INK = `#version 300 es
precision mediump float; in vec4 colour; out vec4 o; void main() { o = vec4(colour.rgb * colour.a, colour.a); }`;

function program(gl, a, b) {
  const p = gl.createProgram();
  for (const [kind, text] of [[gl.VERTEX_SHADER, a], [gl.FRAGMENT_SHADER, b]]) {
    const s = gl.createShader(kind);
    gl.shaderSource(s, text);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s));
    gl.attachShader(p, s);
  }
  gl.linkProgram(p);
  return p;
}

export const STYLES = { solid: 0, glow: 1, rings: 2 };

export class Graph {
  constructor(canvas, { keep = false, dpr = 2 } = {}) {
    this.canvas = canvas;
    this.dpr = dpr;
    const gl = this.gl = canvas.getContext('webgl2', { antialias: true, alpha: false, preserveDrawingBuffer: keep });
    if (!gl) throw new Error('This browser has no WebGL 2, which the picture needs.');
    this.agents = program(gl, AGENT, DISC);
    this.lines = program(gl, LINE, INK);
    this.buffers = {};
    this.count = this.linkCount = 0;
    this.turn = [0.5, 0.35];
    this.centre = [0, 0, 0];
    this.reach = 30;
    this.zoom = 1;
    this.slide = [0, 0];
    this.style = 'solid';
    this.stage = [0, 0, 0];
    this.fitted = false;
  }

  buffer(name, data) {
    const gl = this.gl, b = this.buffers[name] ||= gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, b);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
  }

  /** spots: x y z each; sizes one each; inks r g b a each; links pairs; linkInks one r g b a for each link. */
  set(spots, sizes, inks, links, linkInks) {
    const n = sizes.length, m = links.length / 2;
    this.spots = spots;
    this.count = n;
    this.linkCount = m;
    const ends = new Float32Array(m * 6), tints = new Float32Array(m * 8);
    for (let k = 0; k < m; k++) {
      const a = links[2 * k] * 3, b = links[2 * k + 1] * 3;
      ends.set([spots[a], spots[a + 1], spots[a + 2], spots[b], spots[b + 1], spots[b + 2]], k * 6);
      for (let c = 0; c < 4; c++) tints[k * 8 + c] = tints[k * 8 + 4 + c] = linkInks[k * 4 + c];
    }
    this.buffer('at', spots); this.buffer('size', sizes); this.buffer('ink', inks);
    this.buffer('ends', ends); this.buffer('tints', tints);
    this.frame();
  }

  /** The camera eases to where the agents are, leaving out the farthest few. */
  frame() {
    const n = this.count, s = this.spots;
    if (!n) return;
    const c = [0, 0, 0];
    for (let i = 0; i < n; i++) for (let k = 0; k < 3; k++) c[k] += s[i * 3 + k] / n;
    const step = Math.max(1, Math.floor(n / 4000)), far = [];
    for (let i = 0; i < n; i += step) far.push(Math.hypot(s[i * 3] - c[0], s[i * 3 + 1] - c[1], s[i * 3 + 2] - c[2]));
    far.sort((a, b) => a - b);
    const reach = Math.max(2, far[Math.floor(far.length * 0.96)] * 1.12);
    const ease = this.fitted ? 0.08 : 1;
    for (let k = 0; k < 3; k++) this.centre[k] += (c[k] - this.centre[k]) * ease;
    this.reach += (reach - this.reach) * ease;
    this.fitted = true;
  }

  matrix() {
    const [a, b] = this.turn, w = this.canvas.width, h = this.canvas.height;
    const d = this.reach * 2.6 / this.zoom, f = 2.4;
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
    const c = this.canvas, d = Math.min(this.dpr, devicePixelRatio || 1);
    const w = Math.round(c.clientWidth * d), h = Math.round(c.clientHeight * d);
    if (w && h && (c.width !== w || c.height !== h)) { c.width = w; c.height = h; }
  }

  draw() {
    this.resize();
    const gl = this.gl, view = this.view = this.matrix();
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(...this.stage, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    if (!this.count) return;
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, this.style === 'glow' ? gl.ONE : gl.ONE_MINUS_SRC_ALPHA);
    const bind = (p, name, field, size) => {
      const at = gl.getAttribLocation(p, field);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.buffers[name]);
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, size, gl.FLOAT, false, 0, 0);
    };
    if (this.linkCount) {
      gl.useProgram(this.lines);
      gl.uniformMatrix4fv(gl.getUniformLocation(this.lines, 'view'), false, view);
      bind(this.lines, 'ends', 'at', 3); bind(this.lines, 'tints', 'ink', 4);
      gl.drawArrays(gl.LINES, 0, this.linkCount * 2);
    }
    const p = this.agents, u = n => gl.getUniformLocation(p, n);
    gl.useProgram(p);
    gl.uniformMatrix4fv(u('view'), false, view);
    gl.uniform1f(u('scale'), Math.min(this.canvas.width, this.canvas.height) * 1.2 * (this.style === 'glow' ? 2.6 : 1));
    gl.uniform1f(u('most'), Math.min(this.canvas.width, this.canvas.height) * 0.14);
    gl.uniform1i(u('style'), STYLES[this.style]);
    bind(p, 'at', 'at', 3); bind(p, 'size', 'size', 1); bind(p, 'ink', 'ink', 4);
    gl.drawArrays(gl.POINTS, 0, this.count);
  }

  /** The agent nearest to a point of the page, or -1. */
  pick(x, y) {
    const box = this.canvas.getBoundingClientRect(), m = this.view, s = this.spots;
    let best = 18 ** 2, found = -1;
    for (let i = 0; i < this.count; i++) {
      const [a, b, c] = [s[i * 3], s[i * 3 + 1], s[i * 3 + 2]];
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
    let moved = 0, apart = 0;
    c.style.touchAction = 'none';
    c.addEventListener('pointerdown', e => { down.set(e.pointerId, [e.clientX, e.clientY]); c.setPointerCapture(e.pointerId); if (down.size === 1) moved = 0; apart = 0; });
    c.addEventListener('pointermove', e => {
      const was = down.get(e.pointerId);
      if (!was) return;
      const dx = e.clientX - was[0], dy = e.clientY - was[1], unit = 2 / Math.min(c.clientWidth, c.clientHeight);
      moved += Math.abs(dx) + Math.abs(dy);
      down.set(e.pointerId, [e.clientX, e.clientY]);
      if (down.size === 2) {
        const [p, q] = [...down.values()], gap = Math.hypot(p[0] - q[0], p[1] - q[1]);
        if (apart) this.zoom = Math.min(60, Math.max(0.2, this.zoom * gap / apart));
        apart = gap;
        this.slide[0] += dx * unit / this.zoom / 2; this.slide[1] -= dy * unit / this.zoom / 2;
      } else if (e.shiftKey || this.flat) {
        this.slide[0] += dx * unit / this.zoom; this.slide[1] -= dy * unit / this.zoom;
      } else {
        this.turn[0] += dx * 0.006;
        this.turn[1] = Math.min(1.5, Math.max(-1.5, this.turn[1] + dy * 0.006));
      }
    });
    const up = e => { if (down.delete(e.pointerId) && !down.size && moved < 5 && e.type === 'pointerup') onPick?.(this.pick(e.clientX, e.clientY)); };
    c.addEventListener('pointerup', up);
    c.addEventListener('pointercancel', up);
    c.addEventListener('wheel', e => { e.preventDefault(); this.zoom = Math.min(60, Math.max(0.2, this.zoom * Math.exp(-e.deltaY * 0.0012))); }, { passive: false });
  }

  home() { this.zoom = 1; this.slide = [0, 0]; this.fitted = false; this.frame(); }
}

/** A colour of the page as three numbers from 0 to 1. */
export function rgb(name) {
  const c = document.createElement('canvas').getContext('2d');
  c.fillStyle = getComputedStyle(document.documentElement).getPropertyValue(name).trim() || '#888';
  const h = c.fillStyle;
  return [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16) / 255);
}
