// The rules of a world as menus, each with a question mark that says what is meant.
import { DIGITS, MINDS, MORE, GAMES, parse, text } from './law.js';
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
  options && el('ul', {}, options.map(([v, name, does]) => el('li', { class: v === now ? 'now' : '' }, el('span', {}, `${v}  ${name}`), does)))];

let ids = 0;
export const row = (name, control, mark) => { control.id = `rule${++ids}`; return el('div', { class: 'rule' }, el('label', { for: control.id }, name), mark, control); };

/** All menus for a world. `change` gets the new address; `fill` sets the menus to an address. */
export function menus(change, { sizes = true } = {}) {
  let now = null;
  const go = f => { const a = { ...now }; f(a); change(text(a)); };
  const digits = DIGITS.map(([letter, question, options, about, does], k) => {
    const s = el('select', { onchange: () => go(a => { a.law = a.law.slice(0, k) + s.value + a.law.slice(k + 1); a.d = 0; }) }, options.map((o, v) => el('option', { value: String(v) }, `${v}  ${o}`)));
    return { s, set: a => { s.value = a.law[k]; }, row: row(`${letter}  ${question}`, s, tip(question, () => meaning(question, about, options.map((o, v) => [v, o, does[v]]), +s.value))) };
  });
  const other = (key, label, options) => {
    const s = el('select', { onchange: () => go(a => { a[key] = +s.value; }) }, options.map(([v, t]) => el('option', { value: String(v) }, t)));
    const [title, about, does] = MORE[key];
    const r = row(label, s, tip(title, () => meaning(title, about, does?.map((d, v) => [v, MINDS[v], d]), +s.value)));
    return { s, row: r, set: a => {
      if (![...s.options].some(o => +o.value === a[key])) s.append(el('option', { value: String(a[key]) }, a[key].toLocaleString('en-US')));
      s.value = String(a[key]);
      if (key === 'g') r.hidden = a.law[0] !== '1';
      if ('yev'.includes(key)) r.hidden = a.law[0] !== '4';
      if (key === 'h') r.hidden = a.law[0] !== '3';
      if (key === 'p') r.hidden = !a.q;
      if (key === 'n') r.hidden = !a.law.startsWith('32');
      if (key === 'i') r.hidden = !'12'.includes(a.law[0]);
    } };
  };
  const others = [
    other('m', 'Mind', MINDS.map((m, i) => [i, m])),
    other('g', 'Game on each link', Array.from({ length: 51 }, (_, i) => [i, GAMES[i] ? `${i}  ${GAMES[i]}` : i])),
    other('u', 'A copied mind changes', [[63, 'never'], [2, 'one time in 4'], [3, 'one time in 8'], [4, 'one time in 16'], [5, 'one time in 32'], [6, 'one time in 64'], [8, 'one time in 256']]),
    other('y', 'Two trades', [[0, 'no, one food for all'], [4, 'yes, 1 child in 16 changes'], [6, 'yes, 1 child in 64 changes'], [8, 'yes, 1 child in 256 changes'], [63, 'yes, for ever']]),
    other('a', 'Old age', [[0, 'no'], [5, '1 in 32 dies in a step'], [7, '1 in 128 dies in a step'], [9, '1 in 512 dies in a step']]),
    other('b', 'Two parents', [[0, 'no, one'], [1, 'and any neighbour'], [2, 'and the richest neighbour']]),
    other('l', 'Living minds change', [[0, 'no, only copies do'], [6, '1 in 64 in a step'], [8, '1 in 256 in a step'], [10, '1 in 1,024 in a step']]),
    other('c', 'The smallest child', [[0, 'one token'], [5, '5 tokens'], [10, '10 tokens'], [20, '20 tokens']]),
    other('h', 'Home counts more', [[0, 'no'], [1, 'yes']]),
    other('n', 'A coalition counts heads', [[0, 'no, tokens'], [1, 'yes']]),
    other('i', 'Losers catch the winner’s mind', [[0, 'no'], [1, '1 time in 2'], [3, '1 time in 8'], [6, '1 time in 64']]),
    other('e', 'Springs', [[0, 'none'], [1, 'one'], [8, '8'], [64, '64']]),
    other('v', 'Links grow with use, like veins', [[0, 'no'], [1, 'yes']]),
    other('q', 'Links at the start', [[0, '2, a ring'], [4, '4'], [10, '10']]),
    other('p', 'Shortcuts at the start', [[0, 'none'], [20, '20 of 100 links'], [100, 'all links by chance']]),
    sizes && other('t', 'Tokens', [256, 1024, 2048, 4096, 8192, 16384, 32768, 65536].map(t => [t, t.toLocaleString('en-US')])),
  ].filter(Boolean);
  return { digits: digits.map(d => d.row), others: others.map(o => o.row), fill: address => { now = parse(address); for (const x of [...digits, ...others]) x.set(now); } };
}
