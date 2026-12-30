// The menus of the page World. Everything they say comes from the table of the engine (engine/src/life/table.rs and menu.rs).
import { el } from './dom.js';
import { row as line, tip, meaning } from './rules.js';
import { ordering } from './life-order.js';

const large = text => text.replace(/^./, c => c.toUpperCase());
/** How to read the number of a world. */
export const numbered = table => tip('The number of a world', () => [...meaning('The number of a world', 'Every world has one number, and it says everything: the same number gives the same world on every computer. You need not learn it. The menus below write it for you, and the question mark beside each menu says where its value stands.', null),
  el('p', {}, el('b', {}, 'O'), ' is the order of a step, with one small letter for each phase: ', table.phases.map(p => `${p.letter} ${p.title.replace(/^./, c => c.toLowerCase())}`).join(', '), '. b2 means that births come in every second step.'),
  el('p', {}, 'Every other ', el('b', {}, 'capital letter'), ' asks a question, and the digit behind it is the answer. ', el('b', {}, 'Small letters'), ' behind a capital say more about it. What has its usual value is left out, and so is what means nothing in this world.'),
  el('p', {}, 'T are the tokens. S is the seed, which is the luck of this world.')]);

/** Three dots at the same height for all at once, and three on a stair for one after another. */
export const TURNS = {
  once: ['All at once', 'Everybody acts on what was there before.', [[2, 5], [6, 5], [10, 5]]],
  turn: ['One after another', 'Each sees what those before it did.', [[2, 8], [6, 5], [10, 2]]],
};
export function sign(kind) {
  const box = el('span', { class: 'turns', role: 'img', 'aria-label': TURNS[kind][0], title: `${TURNS[kind][0]}. ${TURNS[kind][1]}` });
  box.innerHTML = `<svg viewBox="0 0 12 10" aria-hidden="true">${TURNS[kind][2].map(([x, y]) => `<circle cx="${x}" cy="${y}" r="1.7"/>`).join('')}</svg>`;
  return box;
}
/** How a rule is decided in this world. Nothing for what is no rule of a step. */
export const decided = (s, told) => s.mark === 'Still' ? null : told[s.name].turn ? 'turn' : 'once';

/** What stands in a number for a setting, as told by the engine. */
const letters = (s, now) => now.idle ? 'left out here, because it means nothing' : now.usual && s.at.length > 1 ? `left out, because it is usual (else ${s.at}${now.is})` : `${s.at}${now.is}`;

function menu(s, state, change, limits, group) {
  const list = s.answers.length > 0, offers = list ? s.answers.map(a => [a.code, a.text]) : s.offers.map((o, k) => [o, s.says[k]]);
  const select = el('select', { onchange: () => { if (select.value === 'other') type(true); else change(s, select.value, offers.find(o => o[0] === select.value)?.[1]); } });
  const hint = s.kind === 'part' ? 'from 0 to 1: 0.05 is 5%' : s.kind === 'many' ? '100, or 1:20 for one for every 20 tokens' : s.kind === 'layers' ? '16, or 16.8 for two layers' : `from ${s.range[0]} to ${s.range[1].toLocaleString('en-US')}`;
  const field = el('input', { 'aria-label': `${s.ask} Another value`, placeholder: hint, title: hint, spellcheck: 'false', autocomplete: 'off', onchange: () => { if (field.value.trim()) change(s, field.value.trim()); else type(false); }, onkeydown: e => { if (e.key === 'Escape') type(false); } });
  const free = s.offers.length === 0 && !list, turns = el('span', { class: 'turns-of' }), why = el('div', { class: 'shut', hidden: true });
  function type(on) { field.hidden = !on; select.hidden = on; if (on) { field.value = ''; field.focus(); } else set(); }
  const card = () => {
    const now = state.told[s.name], how = decided(s, state.told);
    return [el('b', {}, s.ask), s.about && el('p', {}, s.about), now.idle && el('p', { class: 'needs' }, `This is locked, because it changes nothing here: ${now.idle}.`),
      how && el('p', { class: 'how' }, sign(how), `${TURNS[how][0]}. ${TURNS[how][1]}`),
      list && s.answers.some(a => a.about) && el('ul', {}, s.answers.map(a => el('li', { class: !now.idle && a.code === now.is ? 'now' : '' }, el('b', {}, large(a.text)), a.about && `. ${a.about}`))),
      !list && s.usual && el('p', { class: 'note' }, `Other values can be typed: ${hint}.`),
      el('p', { class: 'note' }, `In the number: ${letters(s, now)}`)].filter(Boolean);
  };
  const r = line(s.ask, free ? field : select, tip(s.ask, card));
  // The sign stays beside the last word.
  const [, words, end] = /^(.* )?(\S+)$/.exec(s.ask);
  r.querySelector('label').replaceChildren(words || '', el('span', { class: 'end' }, end, turns));
  if (!free) { field.hidden = true; r.append(field); } else r.classList.add('plain');
  r.append(why);
  if (limits && s.name !== 'seed') r.querySelector('.tip').after(limits.dice(s));
  function set() {
    const now = state.told[s.name], how = decided(s, state.told);
    // The title of the group has a sign already. Here only what is different from it.
    turns.replaceChildren(...how && !now.idle && how !== group?.(state.told) ? [sign(how)] : []);
    if (free) { field.value = now.is; return; }
    field.hidden = true;
    select.hidden = select.disabled = !!now.idle;
    if (now.idle) return;
    select.replaceChildren(...(offers.some(o => o[0] === now.is) ? offers : [[now.is, now.says], ...offers]).map(([v, t]) => el('option', { value: v }, t)), ...list ? [] : [el('option', { value: 'other' }, 'another value …')]);
    select.value = now.is;
  }
  return { s, r, fill(above, asleep) {
    const now = state.told[s.name];
    set();
    // The same reason is said once for all menus below each other.
    why.hidden = !now.idle || now.idle === above || now.idle === asleep;
    why.textContent = now.idle ? `locked: ${now.idle}` : '';
    r.title = now.idle ? `Locked: ${now.idle}` : '';
    r.classList.toggle('locked', !!now.idle);
    r.classList.toggle('changed', !now.idle && !now.usual && s.at.length > 1);
    return now.idle;
  } };
}

/** All settings, each once: the order of a step, and the others in columns by phase. `change` gets a setting, its new value, and what it says. */
export function menus(table, change, limits = null) {
  const by = name => table.settings.find(s => s.name === name), state = { told: null };
  const order = by('order'), phases = ordering(table, (value, said) => change(order, value, null, said));
  const groups = table.groups.map((g, k) => {
    if (!g.column) return null;
    const phase = table.phases.find(p => p.letter === g.phase), all = table.settings.filter(s => s.group === k);
    // All at once or not: the first question of a phase speaks for the group.
    const how = phase && (told => decided(all[0], told)), order = el('span', { class: 'turns-of' }), mine = all.map(s => menu(s, state, change, limits, how));
    const off = phase && el('p', { class: 'off' }, `Not played: ${phase.missing}. `, el('button', { type: 'button', onclick: () => phases.add(phase.letter) }, 'Play it'));
    const box = el('section', { class: 'group', 'data-phase': g.phase || null }, el('h3', {}, g.title, order), off, mine.map(m => m.r));
    return { ...g, box, fill() {
      const played = !phase || state.told.order.is.includes(phase.letter);
      if (off) off.hidden = played;
      box.classList.toggle('asleep', !played);
      order.replaceChildren(...how && played ? [sign(how(state.told))] : []);
      let above = null;
      for (const m of mine) above = m.fill(above, played ? null : phase.missing);
    } };
  }).filter(Boolean);
  const start = el('select', { onchange: () => start.value && change(null, start.value, start.selectedOptions[0].textContent) }, el('option', { value: '' }, 'choose a world'), table.examples.map(e => el('option', { value: e[2] }, e[1])));
  const about = tip('The order of a step', () => [el('b', {}, order.ask), el('p', {}, order.about), el('p', {}, 'Drag a phase by its handle, or move it with the arrow keys. A cross leaves it out.'), el('p', { class: 'note' }, `In the number: O${state.told.order.is}`)]);
  return {
    first: line('Begin with', start, tip('Worlds to begin with', () => meaning('Worlds to begin with', 'A few worlds that are unlike each other. Take one and change it with the menus below. Every world can be reached from every other one.'))),
    order: el('section', { class: 'step' }, el('div', { class: 'row' }, el('h3', {}, table.groups[order.group].title), about, limits?.dice(order), el('span', { class: 'legend-turns note' }, sign('once'), 'all at once', sign('turn'), 'one after another')), phases.row, phases.more),
    columns: el('div', { class: 'columns' }, [...new Set(groups.map(g => g.column))].sort((a, b) => a - b).map(c => el('div', { class: 'column' }, groups.filter(g => g.column === c).map(g => g.box)))),
    fill(told) { state.told = told; start.value = ''; phases.fill(told.order.is); for (const g of groups) g.fill(); },
  };
}

/** Changes one thing by chance: another answer to an open menu, or another place for a phase. */
export function another(table, told, luck = Math.random) {
  const pick = list => list[Math.floor(luck() * list.length)], open = table.settings.filter(s => !['tokens', 'seed'].includes(s.name) && !told[s.name].idle);
  const s = pick(open);
  if (s.kind === 'order') {
    const beats = told.order.is.match(/[a-z][\d.]*/g), [b] = beats.splice(Math.floor(luck() * beats.length), 1);
    beats.splice(Math.floor(luck() * (beats.length + 1)), 0, b);
    return { s, value: beats.join(''), text: null, said: `Changed: “${table.phases.find(p => p.letter === b[0]).title}” has another place in the step.` };
  }
  const [value, text] = pick((s.answers.length ? s.answers.map(a => [a.code, a.text]) : s.offers.map((o, k) => [o, s.says[k]])).filter(o => o[0] !== told[s.name].is));
  return { s, value, text, said: `Changed: “${s.ask.replace('?', '')}” is now “${text}”.` };
}

/** What a change opened and locked besides, in one sentence. */
export function besides(table, was, now, changed) {
  if (!was) return '';
  const all = table.settings.filter(s => s !== changed), names = list => list.slice(0, 2).map(s => `“${s.ask.replace('?', '')}”`).join(', ') + (list.length > 2 ? ` and ${list.length - 2} more` : '');
  const opened = all.filter(s => was[s.name].idle && !now[s.name].idle), shut = all.filter(s => !was[s.name].idle && now[s.name].idle);
  return [opened.length && `New to choose: ${names(opened)}.`, shut.length && `Locked now: ${names(shut)}.`].filter(Boolean).join(' ');
}
