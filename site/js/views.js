// What the colours show and how a network is drawn: the same buttons on the pages World and Compare.
import { COLOURS, ENDS, MEANS, TRADE } from './world.js';
import { LOOKS, look, hues, gradient } from './looks.js';
import { el, number } from './dom.js';

// How the author or a visitor likes to see worlds is remembered on their own computer.
const KEY = 'gol.look';
const liked = () => { try { return { look: 'page', style: 'solid', ...JSON.parse(localStorage.getItem(KEY) || '{}') }; } catch { return { look: 'page', style: 'solid' }; } };
const like = l => { try { localStorage.setItem(KEY, JSON.stringify(l)); } catch { /* kept for the visit */ } };

/** Buttons side by side, of which one is pressed. */
export function seg(options, now, pick, label) {
  const box = el('div', { class: 'seg', role: 'group', 'aria-label': label });
  for (const [k, v] of options) box.append(el('button', { 'aria-pressed': String(k === now), onclick: e => { for (const b of box.children) b.setAttribute('aria-pressed', String(b === e.currentTarget)); pick(k); } }, v));
  return box;
}

const wheel = l => { const h = hues(l.light); return `linear-gradient(90deg, ${Array.from({ length: 17 }, (_, i) => { const k = 3 * Math.min(255, i * 16); return `rgb(${h[k]}, ${h[k + 1]}, ${h[k + 2]})`; }).join(', ')})`; };
const looped = rings => `${Math.floor(rings.share * 100)}%`;

/** The buttons for one world or for two beside each other. All worlds always look the same way, so that they can be compared. `kinds`: what the colours can show. */
export function views(worlds, stages, kinds = { COLOURS, ENDS, MEANS }) {
  const taste = liked(), first = worlds[0];
  if (!LOOKS[taste.look]) taste.look = 'page';
  const means = el('p', { class: 'note' });
  const bar = el('span', { class: 'bar' }), low = el('span'), high = el('span'), legend = el('div', { class: 'legend' }, low, bar, high);

  function explain() {
    const ends = kinds.ENDS[first.colour], rings = [...new Set(worlds.map(w => w.rings))];
    low.textContent = ends?.[0] || ''; high.textContent = ends?.[1] || '';
    const tone = k => `rgb(${first.look.ramp.slice(3 * TRADE[k], 3 * TRADE[k] + 3).join(', ')})`;
    bar.style.background = kinds.bar?.(first) || (first.colour === 'trades' ? `linear-gradient(90deg, ${tone(0)} 50%, ${tone(1)} 50%)` : ends ? gradient(first.look) : wheel(first.look));
    const now = !rings.every(Boolean) ? '' : rings.length > 1 ? ` Now ${looped(rings[0])} of the links are in a loop on the left, and ${looped(rings[1])} on the right.`
      : ` Now ${looped(rings[0])} of the links are in a loop. Half of these are in ${number(rings[0].half)} short ones or fewer. The most for one link is ${number(rings[0].top)}.`;
    means.textContent = kinds.MEANS[first.colour] + now;
  }
  const colours = seg(Object.entries(kinds.COLOURS), first.colour, c => { for (const w of worlds) { w.colour = c; if (w.last) w.paint(); } explain(); }, 'What the colours show');
  const styles = seg([['solid', 'Balls'], ['glow', 'Glow'], ['rings', 'Rings']], taste.style, s => { taste.style = s; for (const w of worlds) w.graph.style = s; like(taste); }, 'How agents are drawn');
  const looks = el('div', { class: 'looks', role: 'group', 'aria-label': 'Colours' }, Object.entries(LOOKS).map(([key, l]) =>
    el('button', { type: 'button', 'data-look': key, onclick: () => { taste.look = key; like(taste); wear(); } }, el('i'), l.name)));

  /** Puts the chosen look on. Also needed when the page changes its own colours. */
  function wear() {
    for (const b of looks.children) {
      const l = look(b.dataset.look);
      b.setAttribute('aria-pressed', String(b.dataset.look === taste.look));
      b.firstChild.style.background = `${gradient(l)} content-box, rgb(${l.outer.map(Math.round)})`;
    }
    for (const w of worlds) { w.retheme(taste.look); w.graph.style = taste.style; }
    const l = first.look, own = taste.look !== 'page', rgb = a => a.map(Math.round).join(', ');
    // Words on the picture take the colours of the look, so that they can be read on every stage.
    for (const stage of stages) {
      const c = (k, v) => stage.style.setProperty(k, own ? v : '');
      c('--stage', `rgb(${rgb(l.outer)})`); c('--halo-rgb', rgb(l.outer)); c('--muted', l.light ? '#5d5846' : '#b3bcc0'); c('--accent', `rgb(${rgb(l.stops.at(l.light ? -2 : -1))})`);
      c('--panel-rgb', rgb(l.outer)); stage.style.color = own ? (l.light ? '#2b2a24' : '#eef1f0') : '';
    }
    explain();
  }
  /** Trades are a colour only where there are two. */
  function trades(two) {
    colours.lastChild.hidden = !two;
    if (!two && first.colour === 'trades') colours.firstChild.click();
  }
  return { colours, styles, looks, legend, means, explain, wear, trades };
}
