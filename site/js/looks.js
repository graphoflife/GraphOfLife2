// How a network looks: the colours of the stage, of few and many, and of the links.

const bytes = hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));

/** Dark stages go from dim to bright, light ones from pale to dark, so that "many" always stands out. */
export const LOOKS = {
  page: { name: 'As the page' },
  ember: { name: 'Ember', inner: '#1d0f14', outer: '#080406', ramp: ['#6b3a63', '#a83a62', '#e2583a', '#fba63f', '#fff3c4'], link: '#8a5560', hot: '#7fe9ff', glow: 1 },
  deep: { name: 'Deep sea', inner: '#0a2233', outer: '#030a12', ramp: ['#2f5b86', '#2580ad', '#2bb3bd', '#86e6c6', '#f6fff2'], link: '#43768d', hot: '#ff8f6b', glow: 0.9 },
  aurora: { name: 'Aurora', inner: '#161a38', outer: '#05060f', ramp: ['#5b4fa8', '#8f5bd6', '#35a9c4', '#63e496', '#f6ffa6'], link: '#5a5f9a', hot: '#ff6f9f', glow: 1.1 },
  gold: { name: 'Gold leaf', inner: '#1f1811', outer: '#080604', ramp: ['#66553f', '#93693b', '#c48f4b', '#ecc681', '#fffaea'], link: '#7a664c', hot: '#6fd6ff', glow: 0.8 },
  rainbow: { name: 'Rainbow', inner: '#17152a', outer: '#06060c', ramp: ['#7b4fe0', '#3d80f5', '#1cb9cf', '#3fd483', '#c3e34a', '#ffc13d', '#ff6a5e'], link: '#5d6390', hot: '#ffffff', glow: 0.9 },
  neon: { name: 'Neon', inner: '#150a2a', outer: '#030108', ramp: ['#4a35ff', '#a32bff', '#ff2bbd', '#ff6242', '#ffea2e'], link: '#5b3fa8', hot: '#3dffd8', glow: 1.3 },
  parrot: { name: 'Parrot', inner: '#07262b', outer: '#020b0e', ramp: ['#d0345f', '#ff7a3d', '#ffd23f', '#7be05a', '#3df0d8'], link: '#3f7f80', hot: '#ff9df5', glow: 0.9 },
  peacock: { name: 'Peacock', inner: '#0c1a3f', outer: '#030714', ramp: ['#5a3fc0', '#1f7fe0', '#10bfae', '#8be04e', '#ffe75a'], link: '#41679c', hot: '#ff6fae', glow: 1 },
  candy: { name: 'Candy', inner: '#2a1433', outer: '#0d0512', ramp: ['#5f7bff', '#a873ff', '#ff72cf', '#ff9a8a', '#ffe59a'], link: '#7f5c97', hot: '#74ffd0', glow: 1 },
  paper: { name: 'Ink on paper', inner: '#fffdf6', outer: '#efe5cf', ramp: ['#a9b8b8', '#5f9ca6', '#27698f', '#383a7c', '#8a1238'], link: '#8d8674', hot: '#e2470f', light: true },
  confetti: { name: 'Confetti', inner: '#ffffff', outer: '#f1eef8', ramp: ['#ffb91f', '#ff7a45', '#ef3f86', '#8a35cc', '#1f3fb8'], link: '#a59fb8', hot: '#00a37a', light: true },
};

const css = name => {
  const c = document.createElement('canvas').getContext('2d');
  c.fillStyle = getComputedStyle(document.documentElement).getPropertyValue(name).trim() || '#888';
  return bytes(c.fillStyle);
};
const bright = c => (c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114) / 255;
const mix = (a, b, t) => a.map((x, i) => x + (b[i] - x) * t);

/** A look ready to paint with: colours as three numbers up to 255, and the ramp as 256 of them in a row. */
export function look(key) {
  const l = LOOKS[key]?.ramp ? LOOKS[key] : null;
  const stage = l ? null : css('--stage'), light = l ? !!l.light : bright(stage) > 0.5;
  const stops = l ? l.ramp.map(bytes) : [css('--border-strong'), css('--accent'), css('--gold')];
  if (!l && !light) stops.push(mix(stops[2], [255, 255, 255], 0.55));
  const ramp = new Uint8Array(256 * 3);
  for (let i = 0; i < 256; i++) {
    const at = i / 255 * (stops.length - 1), k = Math.min(stops.length - 2, Math.floor(at));
    ramp.set(mix(stops[k], stops[k + 1], at - k).map(Math.round), i * 3);
  }
  return {
    light, ramp, stops, glow: light ? 0 : l?.glow ?? 0.8,
    inner: l ? bytes(l.inner) : light ? stage : mix(stage, css('--accent'), 0.07), outer: l ? bytes(l.outer) : stage,
    link: l ? bytes(l.link) : css('--muted'), hot: l ? bytes(l.hot) : css('--danger'),
  };
}

/** Colours for things without an order. All are as bright as each other to the eye (they lie on one circle of OKLCH). */
export function hues(light) {
  const out = new Uint8Array(256 * 3), L = light ? 0.55 : 0.76, C = light ? 0.15 : 0.135;
  for (let i = 0; i < 256; i++) {
    const h = i / 256 * 2 * Math.PI, a = C * Math.cos(h), b = C * Math.sin(h);
    const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3, m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3, s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
    const rgb = [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s];
    out.set(rgb.map(x => { const v = Math.min(1, Math.max(0, x)); return Math.round(255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055)); }), i * 3);
  }
  return out;
}

export const gradient = l => `linear-gradient(90deg, ${l.stops.map(c => `rgb(${c.map(Math.round)})`).join(', ')})`;
