// A menu in a row, with a question mark that says what is meant.
import { el } from './dom.js';

/** A question mark. Hover, focus or tap it, and `fill` says what is meant. */
let card = null, owner = null;
function hide() { card?.remove(); card = null; owner?.setAttribute('aria-expanded', 'false'); owner = null; }
addEventListener('keydown', e => { if (e.key === 'Escape') hide(); });
addEventListener('hashchange', hide);
addEventListener('scroll', e => { if (e.target !== card) hide(); }, { capture: true, passive: true });
addEventListener('pointerdown', e => { if (!e.target.closest?.('.tip, .tip-card')) hide(); });
export function tip(about, fill) {
  const show = () => {
    if (owner === b) return;
    hide();
    owner = b;
    b.setAttribute('aria-expanded', 'true');
    card = el('div', { class: 'tip-card', id: 'tipCard', role: 'tooltip' }, fill());
    document.body.append(card);
    const at = b.getBoundingClientRect(), w = card.offsetWidth, h = card.offsetHeight;
    card.style.left = `${Math.max(8, Math.min(document.documentElement.clientWidth - w - 8, at.left + at.width / 2 - w / 2))}px`;
    card.style.top = `${at.bottom + h + 14 < innerHeight ? at.bottom + 6 : Math.max(8, at.top - h - 6)}px`;
  };
  const b = el('button', { type: 'button', class: 'tip', 'aria-label': `What is meant: ${about}`, 'aria-expanded': 'false', 'aria-describedby': 'tipCard',
    onpointerenter: e => { if (e.pointerType === 'mouse') show(); }, onpointerleave: e => { if (e.pointerType === 'mouse' && document.activeElement !== b) hide(); },
    onfocus: show, onblur: hide, onclick: show }, '?');
  return b;
}
export const meaning = (title, about, options, now) => [el('b', {}, title), el('p', {}, about),
  options && el('ul', {}, options.map(([v, name, does]) => el('li', { class: v === now ? 'now' : '' }, name && el('span', {}, name), does)))];

let ids = 0;
export const row = (name, control, mark) => { control.id = `rule${++ids}`; return el('div', { class: 'rule' }, el('label', { for: control.id }, name), mark, control); };
