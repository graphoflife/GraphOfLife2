// What may come when a random world is drawn: a dice beside each menu, and a list of all limits. They are kept on this computer.
import { el } from './dom.js';
import { ROWS } from './settings.js';
import { said, START } from './draw.js';
import { tip } from './rules.js';

const KEY = 'gol.limits';
/** Only what the menus still know. A limit that leaves nothing, or excludes nothing, is none. */
const clean = given => Object.fromEntries(ROWS.flatMap(row => {
  const keys = row.options.map(o => o.key), not = keys.filter(k => given?.[row.id]?.not?.includes(k)), must = !!given?.[row.id]?.must;
  return not.length < keys.length && (not.length || must) ? [[row.id, { not, must }]] : [];
}));
const stored = () => { try { const s = localStorage.getItem(KEY); return clean(s ? JSON.parse(s) : START); } catch { return clean(START); } };

export function limiting() {
  let limits = stored();
  const list = el('div', { class: 'limits' }), marks = new Map();
  const left = row => said(row).filter(a => a.keys.some(k => !limits[row.id]?.not.includes(k)));
  /** A few words on what a limit says. */
  const words = row => {
    const all = said(row), stay = left(row), gone = all.filter(a => !stay.includes(a));
    if (!gone.length) return 'must mean something';
    const few = stay.map(a => a.text).join(' · ');
    return stay.length === 1 ? `only “${stay[0].text}”` : few.length < 40 ? few : gone.length <= 2 ? `not ${gone.map(a => `“${a.text}”`).join(', ')}` : `${stay.length} of ${all.length} answers`;
  };
  const set = (row, limit) => {
    const next = { ...limits };
    if (limit) next[row.id] = limit; else delete next[row.id];
    keep(next);
  };
  function keep(next) {
    limits = clean(next);
    try { localStorage.setItem(KEY, JSON.stringify(limits)); } catch { /* kept for the visit */ }
    show();
  }
  function show() {
    for (const [row, mark] of marks) {
      const on = !!limits[row.id];
      mark.classList.toggle('on', on);
      mark.setAttribute('aria-label', `What may come for “${row.label}” in a random world${on ? `: ${words(row)}` : ''}`);
      mark.title = on ? `Random world: ${words(row)}` : 'What may come in a random world?';
    }
    const held = ROWS.filter(r => limits[r.id]);
    list.replaceChildren(el('p', { class: 'note' }, held.length ? 'A random world keeps to this:' : 'In a random world anything may come. A click on ⚄ beside a menu changes that.'),
      ...held.map(row => el('span', { class: 'limit' }, el('span', {}, `${row.label.replace('?', '')}: `, el('b', {}, words(row))), el('button', { type: 'button', 'aria-label': `Let anything come for “${row.label}”`, title: 'Let anything come here', onclick: () => set(row, null) }, '×'))),
      ...held.length > 1 ? [el('button', { type: 'button', class: 'clear', onclick: () => keep({}) }, 'Remove all')] : []);
  }
  /** What may come for one menu: every answer can be ticked off, or be the only one. */
  function card(row) {
    const box = el('div');
    const fill = () => {
      const all = said(row), stay = left(row), limit = limits[row.id] || { not: [], must: false };
      const only = a => {
        // "No" is also kept where a rule is not played at all. Any other answer means something only if it is.
        const none = a.keys.every(k => ['off', '0', 'no', 'none', 'free'].includes(k));
        set(row, { not: all.filter(b => b !== a).flatMap(b => b.keys), must: !none });
        fill();
      };
      box.replaceChildren(
        el('ul', { class: 'may' }, all.map(a => {
          const on = stay.includes(a), last = on && stay.length === 1;
          return el('li', {}, el('label', {}, el('input', { type: 'checkbox', checked: on, disabled: last, onchange: e => { set(row, { not: e.target.checked ? limit.not.filter(k => !a.keys.includes(k)) : [...limit.not, ...a.keys], must: limit.must }); fill(); } }), a.text),
            el('button', { type: 'button', disabled: last, onclick: () => only(a) }, 'only this'));
        })),
        el('label', { class: 'must' }, el('input', { type: 'checkbox', checked: limit.must, onchange: e => { set(row, { not: limit.not, must: e.target.checked }); fill(); } }), 'Only worlds in which this menu is not locked'),
        el('button', { type: 'button', disabled: !limits[row.id], onclick: () => { set(row, null); fill(); } }, 'Anything may come'));
    };
    fill();
    return [el('b', {}, 'In a random world'), el('p', {}, `“${row.label}” – what may come?`), box];
  }
  return {
    list, now: () => limits, show,
    /** The dice of one menu. */
    dice: row => { const b = tip('', () => card(row), { sign: '⚄', name: 'dice' }); marks.set(row, b); return b; },
  };
}
