// What may come in a random world of the new engine: a dice beside each menu, and a list of all limits. They are kept on this computer.
// All answers come from the table of the engine. `not` holds the answers that must not come, and `must` says that the setting has to mean something.
import { el } from './dom.js';
import { tip } from './rules.js';

const KEY = 'gol.life.limits';
/** Stands for "this phase is not played" among the answers of its question. */
export const NONE = '-';
const large = text => text.replace(/^./, c => c.toUpperCase());
export const nth = n => n === 1 ? 'every step' : `every ${n}${{ 2: 'nd', 3: 'rd' }[n] || 'th'} step`;

/** The answers of a menu a dice can choose from: how each stands in a number, and what it says. */
export function choices(table, s) {
  if (s.kind === 'order') return table.rhythms.map(r => ({ code: r, text: nth(+r) }));
  const phase = table.phases.find(p => p.large === s.name), own = s.answers.length ? s.answers.map(a => ({ code: a.code, text: a.text })) : s.offers.map((code, k) => ({ code, text: s.says[k] }));
  return phase ? [{ code: NONE, text: large(phase.missing) }, ...own] : own;
}
/** The size stays as the menu says, unless its dice says otherwise. So it alone can have a limit that excludes nothing. */
const SIZE = 'tokens';
export const label = s => (s.kind === 'order' ? 'How often a phase comes' : s.ask).replace('?', '');
/** Limits to begin with. Large nets are slow, and a number in which every phase has a rhythm of its own is hard to follow. */
const start = table => ({ order: { not: table.rhythms.filter(r => r !== '1') }, layers: { not: table.settings.find(s => s.name === 'layers').offers.filter(o => o.split('.').length > 1) } });

/** Only what the table still knows. A limit that leaves nothing, or excludes nothing, is none. */
export function clean(table, given) {
  return Object.fromEntries(table.settings.flatMap(s => {
    const mine = given?.[s.name], codes = choices(table, s).map(c => c.code), not = codes.filter(c => mine?.not?.includes(c)), must = !!mine?.must;
    return mine && s.name !== 'seed' && not.length < codes.length && (not.length || must || s.name === SIZE) ? [[s.name, { not, must }]] : [];
  }));
}
/** The limits as the engine reads them (engine/src/life/draw.rs). */
export const written = (table, limits) => table.settings.filter(s => limits[s.name]).map(s => `${s.name}=${choices(table, s).map(c => c.code).filter(c => !limits[s.name].not.includes(c)).join('|')}${limits[s.name].must ? '!' : ''}`).join(';');

export function limiting(table) {
  const stored = () => { try { const s = localStorage.getItem(KEY); return clean(table, s ? JSON.parse(s) : start(table)); } catch { return clean(table, start(table)); } };
  let limits = stored();
  const list = el('div', { class: 'limits' }), marks = new Map();
  /** A few words on what a limit says. */
  const words = s => {
    const all = choices(table, s), gone = all.filter(c => limits[s.name].not.includes(c.code)), stay = all.filter(c => !gone.includes(c));
    if (!gone.length) return s.name === SIZE ? 'any of the menu' : 'must mean something';
    const few = stay.map(a => a.text).join(' · ');
    return stay.length === 1 ? `only “${stay[0].text}”` : few.length < 40 ? few : gone.length <= 2 ? `not ${gone.map(a => `“${a.text}”`).join(', ')}` : `${stay.length} of ${all.length} answers`;
  };
  function keep(next) {
    limits = clean(table, next);
    try { localStorage.setItem(KEY, JSON.stringify(limits)); } catch { /* kept for the visit */ }
    show();
  }
  const set = (s, limit) => { const next = { ...limits }; if (limit) next[s.name] = limit; else delete next[s.name]; keep(next); };
  function show() {
    for (const [s, mark] of marks) {
      const on = !!limits[s.name];
      mark.classList.toggle('on', on);
      mark.setAttribute('aria-label', `What may come for “${label(s)}” in a random world${on ? `: ${words(s)}` : ''}`);
      mark.title = on ? `Random world: ${words(s)}` : 'What may come in a random world?';
    }
    const held = table.settings.filter(s => limits[s.name]);
    list.replaceChildren(el('p', { class: 'note' }, held.length ? 'A random world keeps to this:' : 'In a random world anything may come. A click on ⚄ beside a menu changes that.'),
      ...held.map(s => el('span', { class: 'limit' }, el('span', {}, `${label(s)}: `, el('b', {}, words(s))), el('button', { type: 'button', 'aria-label': `Let anything come for “${label(s)}”`, title: s.name === SIZE ? 'Keep to the menu' : 'Let anything come here', onclick: () => set(s, null) }, '×'))),
      ...held.length > 1 ? [el('button', { type: 'button', class: 'clear', onclick: () => keep({}) }, 'Remove all')] : []);
  }
  /** What may come for one menu: every answer can be ticked off, or be the only one. */
  function card(s) {
    const box = el('div'), all = choices(table, s), size = s.name === SIZE;
    const fill = () => {
      const limit = limits[s.name] || { not: [], must: false }, stay = all.filter(a => !limit.not.includes(a.code));
      const change = next => { set(s, next); fill(); };
      // "No" is also kept where a rule is not played at all. Any other answer means something only if it is.
      const only = a => change({ not: all.filter(b => b !== a).map(b => b.code), must: !(a.code === NONE || s.kind === 'order' || size || a.code === '0' && /^(no|none|never|nothing|it never does)\b/.test(a.text)) });
      box.replaceChildren(
        el('ul', { class: 'may' }, all.map(a => {
          const on = stay.includes(a), last = on && stay.length === 1;
          return el('li', {}, el('label', {}, el('input', { type: 'checkbox', checked: on, disabled: last, onchange: e => change({ ...limit, not: e.target.checked ? limit.not.filter(k => k !== a.code) : [...limit.not, a.code] }) }), a.text),
            el('button', { type: 'button', disabled: last, onclick: () => only(a) }, 'only this'));
        })),
        s.kind !== 'order' && !size && el('label', { class: 'must' }, el('input', { type: 'checkbox', checked: limit.must, onchange: e => change({ ...limit, must: e.target.checked }) }), 'Only worlds in which this menu is not locked'),
        el('p', {}, el('button', { type: 'button', disabled: !limits[s.name], onclick: () => change(null) }, size ? 'Keep what the menu says' : 'Anything may come'), size && !limits[s.name] && el('button', { type: 'button', onclick: () => change({ not: [], must: false }) }, 'Any of these')));
    };
    fill();
    return [el('b', {}, 'In a random world'), el('p', {}, `“${label(s)}” – what may come?`, size && ' The size stays as the menu says, until you change something here.'), box];
  }
  return { list, now: () => written(table, limits), show, dice: s => { const b = tip('', () => card(s), { sign: '⚄', name: 'dice' }); marks.set(s, b); return b; } };
}
