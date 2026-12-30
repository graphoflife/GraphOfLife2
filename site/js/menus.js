// The menus of the pages World and Learn. What they say and when they are locked stands in settings.js.
import { el } from './dom.js';
import { QUESTIONS } from './law.js';
import { row as line, tip, meaning } from './rules.js';
import { STARTS, GROUPS, answers, changed, locked } from './settings.js';

/** How to read the number of a world. */
export const numbered = () => tip('The number of a world', () => [...meaning('The number of a world', 'Every world has one number, and it says everything: the same number gives the same world on every computer. You need not learn it. The menus below write it for you, and the question mark beside each menu says where its value stands.', null),
  el('p', {}, el('b', {}, 'A capital letter'), ' asks a question, and the digit behind it is the answer. C3 means: what is contested? Answer number 3, places by equal stakes. '),
  el('p', {}, el('b', {}, 'Small letters'), ' behind a capital say more about it. C3i1.5 means: and a token at home counts one and a half times. What has its usual value is left out.'),
  el('p', {}, 'The letters are ', ...QUESTIONS.map(q => `${q[0]} ${q[2].replace('?', '').replace(/^./, c => c.toLowerCase())}, `), 'M what a mind knows, R what comes first and how the world starts, I islands, T the tokens and S the seed, which is the luck of this world. All settings are written this way.')]);

function menu(row, state, change, limits) {
  const s = el('select', { onchange: () => { const option = answers(row, state.is).list.find(o => o.key === s.value); if (option) change(changed(state.address, state.is, option.gives), { row, option }); } });
  const card = () => {
    const shut = locked(row, state.is), { now, list } = answers(row, state.is);
    const does = list.some(o => o.does || o.barred) && list.map(o => [o.key, '', [el('b', {}, o.text), o.does ? `. ${o.does}` : '', o.barred ? ` ${o.barred.how}` : '']]);
    return [...meaning(row.label, row.about, null), shut && el('p', { class: 'needs' }, `This menu is locked, because it changes nothing here. ${shut.how}`), ...does ? meaning('', '', does, now).slice(2) : [],
      el('p', { class: 'note' }, 'In the number: ', row.names.filter(k => state.is[k][1]).map(k => state.is[k][3]).join(', ') || 'left out here')];
  };
  const r = line(row.label, s, tip(row.label, card)), why = el('div', { class: 'shut', hidden: true });
  r.append(why);
  if (limits) r.querySelector('.tip').after(limits.dice(row));
  return { row, r, set: () => {
    const shut = locked(row, state.is), { now, other, list } = answers(row, state.is);
    // A locked menu cannot be opened. In its place stands why.
    s.disabled = s.hidden = !!shut;
    why.hidden = !shut;
    why.textContent = shut ? `locked: ${shut.say}` : '';
    s.replaceChildren(...shut ? [] : [...other ? [el('option', { value: '' }, other)] : [], ...list.map(o => el('option', { value: o.key, disabled: !!o.barred }, o.barred ? `${o.text} – ${o.barred.say}` : o.text))]);
    if (!shut) s.value = now;
    r.classList.toggle('locked', !!shut);
    r.classList.toggle('changed', !shut && row.names.some(k => state.is[k][2]));
    return { shut: shut?.say, unusual: !shut && row.names.some(k => state.is[k][2]) };
  } };
}

/** The menus: a world to begin with, then all settings by topic. The main questions are always in sight, the details stand open and can be folded. */
export function menus(change, { size = true, limits = null } = {}) {
  const state = { is: null, address: '' };
  const start = el('select', { onchange: () => start.value && change(size ? `${start.value};total_tokens=${state.is.total_tokens[0]},seed=${state.is.seed[0]}` : start.value) }, el('option', { value: '' }, 'choose a world'), STARTS.map(([k, t]) => el('option', { value: k }, t)));
  const groups = GROUPS.map(({ title, column, main, more }) => {
    const draw = list => list.filter(r => size || !['total_tokens', 'founders'].includes(r.id)).map(r => menu(r, state, change, limits));
    const top = draw(main), rest = draw(more), many = el('span', { class: 'note' });
    const details = el('details', { open: true }, el('summary', {}, main.length ? 'Details' : title, many), rest.map(m => m.r));
    return { column, all: el('section', {}, main.length > 0 && el('h3', {}, title), top.map(m => m.r), details), set: () => {
      for (const m of top) m.set();
      const now = rest.map(m => m.set()), shut = now.filter(x => x.shut), set = now.filter(x => x.unusual).length;
      const reasons = new Set(shut.map(x => x.shut)), all = shut.length === now.length;
      many.textContent = all ? reasons.size === 1 ? ` – ${[...reasons][0]}` : ' – all locked here' : [set && ` ${set} set`, shut.length && ` ${shut.length} of ${now.length} locked`].filter(Boolean).join(',');
      details.classList.toggle('locked', all);
    } };
  });
  const first = size && line('Begin with', start, tip('Worlds to begin with', () => meaning('Worlds to begin with', 'A few worlds that are unlike each other. Take one and change it with the menus below. Every world can be reached from every other one.')));
  return { all: [first, ...groups.map(g => g.all)].filter(Boolean), first,
    /** The groups in columns, for the page World. */
    columns: () => [...new Set(GROUPS.map(g => g.column))].sort().map(c => el('div', { class: 'column' }, groups.filter(g => g.column === c).map(g => g.all))),
    fill: (address, told) => {
      Object.assign(state, { address, is: told.is });
      start.value = '';
      for (const g of groups) g.set();
    } };
}
