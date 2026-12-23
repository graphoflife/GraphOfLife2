// How a network looks: the colours of the stage, of few and many, and of the links.

const bytes = hex => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16));

/** Dark stages go from dim to bright, light ones from pale to dark, so that "many" always stands out. */
export const LOOKS = {
  page: { name: 'As the page' },
  ember: { name: 'Ember', inner: '#1d0f14', outer: '#080406', ramp: ['#6b3a63', '#a83a62', '#e2583a', '#fba63f', '#fff3c4'], link: '#8a5560', hot: '#7fe9ff', glow: 1 },
  deep: { name: 'Deep sea', inner: '#0a2233', outer: '#030a12', ramp: ['#2f5b86', '#2580ad', '#2bb3bd', '#86e6c6', '#f6fff2'], link: '#43768d', hot: '#ff8f6b', glow: 0.9 },
  aurora: { name: 'Aurora', inner: '#161a38', outer: '#05060f', ramp: ['#5b4fa8', '#8f5bd6', '#35a9c4', '#63e496', '#f6ffa6'], link: '#5a5f9a', hot: '#ff6f9f', glow: 1.1 },
  gold: { name: 'Gold leaf', inner: '#1f1811', outer: '#080604', ramp: ['#66553f', '#93693b', '#c48f4b', '#ecc681', '#fffaea'], link: '#7a664c', hot: '#6fd6ff', glow: 0.8 },
  paper: { name: 'Ink on paper', inner: '#fffdf6', outer: '#efe5cf', ramp: ['#a9b8b8', '#5f9ca6', '#27698f', '#383a7c', '#8a1238'], link: '#8d8674', hot: '#e2470f', light: true },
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
