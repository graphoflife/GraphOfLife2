// A menu in a row, with a question mark that says what is meant.
import { el } from './dom.js';

/** A question mark. Hover, focus or tap it, and `fill` says what is meant. */
let card = null, owner = null, wait = 0;
/** Closes a moment later, unless the mouse is on the mark or on what it says by then. So the text can be reached, scrolled and read. */
function soon() { clearTimeout(wait); wait = setTimeout(() => { if (card && !card.matches(':hover') && !owner.matches(':hover') && document.activeElement !== owner) hide(); }, 180); }
/** Beside its mark, never over it: under the mouse the text would close itself again and again. */
function place() {
  const at = owner.getBoundingClientRect(), wide = document.documentElement.clientWidth, w = card.offsetWidth, h = card.offsetHeight, gap = 11, edge = 8;
  const under = innerHeight - at.bottom - gap - edge, over = at.top - gap - edge, fit = (x, size, room) => Math.max(edge, Math.min(room - size - edge, x));
  const left = at.left - gap - w, right = at.right + gap;
  let x = fit(at.left + at.width / 2 - w / 2, w, wide), y;
  if (h <= under) y = at.bottom + gap;
  else if (h <= over) y = at.top - gap - h;
  else if (left >= edge || right + w + edge <= wide) { x = left >= edge ? left : right; y = fit(at.top + at.height / 2 - h / 2, h, innerHeight); }
  else { const room = Math.max(under, over); card.style.maxHeight = `${room}px`; y = room === under ? at.bottom + gap : at.top - gap - Math.min(h, room); }
  card.style.left = `${x}px`;
  card.style.top = `${y}px`;
}
function hide() { clearTimeout(wait); card?.remove(); card = null; owner?.setAttribute('aria-expanded', 'false'); owner = null; }
addEventListener('keydown', e => { if (e.key === 'Escape') hide(); });
addEventListener('hashchange', hide);
addEventListener('scroll', e => { if (e.target !== card) hide(); }, { capture: true, passive: true });
addEventListener('pointerdown', e => { if (!e.target.closest?.('.tip, .tip-card')) hide(); });
export function tip(about, fill) {
  const show = () => {
    clearTimeout(wait);
    if (owner === b) return;
    hide();
    owner = b;
    b.setAttribute('aria-expanded', 'true');
    card = el('div', { class: 'tip-card', id: 'tipCard', role: 'tooltip', onpointerleave: e => { if (e.pointerType === 'mouse') soon(); } }, fill());
    document.body.append(card);
    place();
  };
  const b = el('button', { type: 'button', class: 'tip', 'aria-label': `What is meant: ${about}`, 'aria-expanded': 'false', 'aria-describedby': 'tipCard',
    onpointerenter: e => { if (e.pointerType === 'mouse') show(); }, onpointerleave: e => { if (e.pointerType === 'mouse') soon(); },
    onfocus: show, onblur: soon, onclick: show }, '?');
  return b;
}
export const meaning = (title, about, options, now) => [el('b', {}, title), el('p', {}, about),
  options && el('ul', {}, options.map(([v, name, does]) => el('li', { class: v === now ? 'now' : '' }, name && el('span', {}, name), does)))];

let ids = 0;
export const row = (name, control, mark) => { control.id = `rule${++ids}`; return el('div', { class: 'rule' }, el('label', { for: control.id }, name), mark, control); };
