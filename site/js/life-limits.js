// What may come in a random world of the new engine: a dice beside each menu, and a list of all limits. They are kept in this browser, and as one line of text they can be saved and used anywhere.
// All answers come from the table of the engine. `not` holds the answers that must not come, and `must` says that the setting has to mean something.
// `weights` holds how many times as likely an answer is, where that is not once.
import { el } from './dom.js';
import { tip } from './rules.js';

const KEY = 'gol.life.limits';
/** Stands for "this phase is not played" among the answers of its question. */
export const NONE = '-';
const large = text => text.replace(/^./, c => c.toUpperCase());

/** The answers of a menu a dice can choose from: how each stands in a number, and what it says. */
export function choices(table, s) {
  if (s.kind === 'order') return [];
  const phase = table.phases.find(p => p.large === s.name), own = s.answers.length ? s.answers.map(a => ({ code: a.code, text: a.text })) : s.offers.map((code, k) => ({ code, text: s.says[k] }));
  return phase ? [{ code: NONE, text: large(phase.missing) }, ...own] : own;
}
/** The size stays as the menu says, unless its dice says otherwise. So it alone can have a limit that excludes nothing. */
const SIZE = 'tokens';
export const label = s => s.ask.replace('?', '');
/** Limits to begin with: large nets are slow. */
const start = table => ({ layers: { not: table.settings.find(s => s.name === 'layers').offers.filter(o => o.split('.').length > 1) } });

/** A weight somebody typed: between 0.01 and 1000, with two digits behind the point. Anything else counts as once. */
const weight = w => { const n = Math.round(Number(w) * 100) / 100; return n >= 0.01 && n <= 1000 ? n : 1; };
const weightOf = (limit, code) => limit?.weights?.[code] ?? 1;

/** Only what the table still knows. A limit that leaves nothing, or excludes and weighs nothing, is none. */
export function clean(table, given) {
  return Object.fromEntries(table.settings.flatMap(s => {
    const mine = given?.[s.name], codes = choices(table, s).map(c => c.code), not = codes.filter(c => mine?.not?.includes(c)), must = !!mine?.must;
    const heavy = codes.filter(c => !not.includes(c) && weight(weightOf(mine, c)) !== 1).map(c => [c, weight(mine.weights[c])]);
    return mine && s.name !== 'seed' && not.length < codes.length && (not.length || must || heavy.length || s.name === SIZE) ? [[s.name, { not, must, ...heavy.length && { weights: Object.fromEntries(heavy) } }]] : [];
  }));
}
/** The limits as the engine reads them (engine/src/life/draw.rs). */
export const written = (table, limits) => table.settings.filter(s => limits[s.name]).map(s => `${s.name}=${choices(table, s).map(c => c.code).filter(c => !limits[s.name].not.includes(c)).map(c => weightOf(limits[s.name], c) === 1 ? c : `${c}*${weightOf(limits[s.name], c)}`).join('|')}${limits[s.name].must ? '!' : ''}`).join(';');

/** Stands for no limit at all, so that this can be saved too. */
const ANY = 'anything';
export const text = (table, limits) => written(table, limits) || ANY;
/** Limits from a text somebody saved, on one line or on many. `odd` says what this site does not know, and the rest is used. */
export function read(table, saved) {
  const given = {}, odd = [], parts = saved.split('\n').filter(l => !l.trim().startsWith('#')).join(';').split(';').map(p => p.trim()).filter(Boolean);
  if (!parts.length) throw new Error('There is no text yet.');
  let known = 0;
  for (const part of parts) {
    if (part === ANY) { known++; continue; }
    const [, name, may, must] = /^(\w+)\s*=\s*(.*?)\s*(!?)$/.exec(part) || [], s = table.settings.find(s => s.name === name && name !== 'seed' && s.kind !== 'order');
    if (!s) { odd.push(`“${part.slice(0, 40)}”`); continue; }
    const codes = choices(table, s).map(c => c.code), told = may.split('|').map(c => c.split('*').map(p => p.trim())), stay = told.map(c => c[0]), strange = stay.filter(c => !codes.includes(c));
    if (strange.length) odd.push(`${strange.map(c => `“${c.slice(0, 20)}”`).join(', ')} for “${label(s)}”`);
    if (strange.length === stay.length) continue;
    known++;
    const light = told.filter(c => c.length > 1 && !(Number(c[1]) >= 0.01 && Number(c[1]) <= 1000));
    if (light.length) odd.push(`the weight ${light.map(c => `“${c[1].slice(0, 20)}”`).join(', ')} for “${label(s)}”`);
    given[name] = { weights: Object.fromEntries(told.filter(c => c.length > 1).map(c => [c[0], c[1]])), not: codes.filter(c => !stay.includes(c)), must: !!must };
  }
  if (!known) throw new Error('This text holds no limits. They look like this: births=1|2;winner=1!');
  return { limits: clean(table, given), odd };
}

export function limiting(table) {
  const stored = () => { try { const s = localStorage.getItem(KEY); return clean(table, s ? JSON.parse(s) : start(table)); } catch { return clean(table, start(table)); } };
  let limits = stored();
  const list = el('div', { class: 'limits' }), marks = new Map();
  const field = el('textarea', { rows: '3', spellcheck: 'false', autocomplete: 'off', 'aria-label': 'All limits as one line of text', oninput: () => { said.textContent = ''; use.disabled = field.value.trim() === text(table, limits); } }), said = el('p', { class: 'note', role: 'status' });
  const use = el('button', { type: 'button', disabled: true, onclick: () => take(field.value) }, 'Use this text');
  const file = el('input', { type: 'file', accept: '.txt,text/plain', hidden: true, 'aria-label': 'A text file with limits', onchange: async () => { const f = file.files[0]; file.value = ''; if (f) take(await f.text()); } });
  function take(saved) {
    try {
      const { limits: next, odd } = read(table, saved), n = Object.keys(next).length;
      keep(next);
      said.textContent = `${n ? `${n} ${n === 1 ? 'limit is' : 'limits are'} set.` : 'Anything may come now.'}${odd.length ? ` Left out, because this site does not know it: ${odd.join('; ')}.` : ''}`;
    } catch (e) { field.value = saved; said.textContent = e.message; }
  }
  async function copy() {
    try { await navigator.clipboard.writeText(text(table, limits)); said.textContent = 'Copied.'; } catch { field.value = text(table, limits); field.focus(); field.select(); said.textContent = 'The browser did not allow it. The text is marked now, so you can copy it with the keyboard.'; }
  }
  const save = () => { const a = el('a', { href: URL.createObjectURL(new Blob([`${text(table, limits)}\n`], { type: 'text/plain' })), download: 'graph-of-life-limits.txt' }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000); said.textContent = 'Saved as graph-of-life-limits.txt.'; };
  const box = el('details', { class: 'saved' }, el('summary', {}, 'Save or load all limits as text'),
    el('p', { class: 'note' }, 'This line holds all limits you set with ⚄. Keep it, and bring it back at any time: paste it here, or open the file. This browser also remembers your last limits by itself. If this site gets new answers later, a menu that has a limit does not use them until you tick them.'),
    field, el('div', { class: 'row' }, use, el('button', { type: 'button', onclick: copy }, 'Copy'), el('button', { type: 'button', onclick: save }, 'Save as a file'), el('button', { type: 'button', onclick: () => file.click() }, 'Open a file'), file), said);
  /** A few words on what a limit says. */
  const words = s => {
    const all = choices(table, s), gone = all.filter(c => limits[s.name].not.includes(c.code)), stay = all.filter(c => !gone.includes(c));
    const heavy = stay.filter(a => weightOf(limits[s.name], a.code) !== 1).map(a => `“${a.text}” × ${weightOf(limits[s.name], a.code)}`);
    if (heavy.length && stay.length > 1) return `${gone.length ? `${stay.length} of ${all.length} answers, ` : ''}${heavy.length <= 2 ? heavy.join(', ') : `${heavy.length} weights`}`;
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
    field.value = text(table, limits); use.disabled = true; said.textContent = '';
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
  /** What may come for one menu: every answer can be ticked off, be the only one, or get a weight. */
  function card(s) {
    const box = el('div'), all = choices(table, s), size = s.name === SIZE;
    const fill = () => {
      const limit = limits[s.name] || { not: [], must: false }, stay = all.filter(a => !limit.not.includes(a.code));
      const change = next => { set(s, next); fill(); };
      // "No" is also kept where a rule is not played at all. Any other answer means something only if it is.
      const only = a => change({ not: all.filter(b => b !== a).map(b => b.code), must: !(a.code === NONE || size || a.code === '0' && /^(no|none|never|nothing|it never does)\b/.test(a.text)) });
      box.replaceChildren(
        el('ul', { class: 'may' }, all.map(a => {
          const on = stay.includes(a), last = on && stay.length === 1;
          const heavy = el('input', { type: 'number', class: 'weight', min: 0, max: 1000, step: 'any', value: on ? weightOf(limit, a.code) : 0, disabled: last, title: 'How many times as likely as an answer with 1. With 0 it never comes.', 'aria-label': `How many times as likely “${a.text}” is`, onchange: () => {
            const w = Number(heavy.value), off = heavy.value.trim() !== '' && w === 0;
            change({ ...limit, not: off ? [...limit.not, a.code] : limit.not.filter(k => k !== a.code), weights: { ...limit.weights, [a.code]: w } });
          } });
          return el('li', {}, el('label', {}, el('input', { type: 'checkbox', checked: on, disabled: last, onchange: e => change({ ...limit, not: e.target.checked ? limit.not.filter(k => k !== a.code) : [...limit.not, a.code] }) }), a.text), el('span', { class: 'times-of' }, '×', heavy),
            el('button', { type: 'button', disabled: last, onclick: () => only(a) }, 'only this'));
        })),
        !size && el('label', { class: 'must' }, el('input', { type: 'checkbox', checked: limit.must, onchange: e => change({ ...limit, must: e.target.checked }) }), 'Only worlds in which this menu is not locked'),
        el('p', {}, el('button', { type: 'button', disabled: !limits[s.name], onclick: () => change(null) }, size ? 'Keep what the menu says' : 'Anything may come'), size && !limits[s.name] && el('button', { type: 'button', onclick: () => change({ not: [], must: false }) }, 'Any of these')));
    };
    fill();
    return [el('b', {}, 'In a random world'), el('p', {}, `“${label(s)}” – what may come, and how often? × 5 makes an answer five times as likely as one with × 1.`, size && ' The size stays as the menu says, until you change something here.'), box];
  }
  return { list, box, now: () => written(table, limits), show, dice: s => { const b = tip('', () => card(s), { sign: '⚄', name: 'dice' }); marks.set(s, b); return b; } };
}
