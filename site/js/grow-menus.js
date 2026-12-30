// The menus of the page 3DWorldGen. Everything they say comes from the table of the engine (engine/src/geo/number.rs).
import { el } from './dom.js';
import { row, tip, meaning } from './rules.js';

/** How to read the number of a graph. */
export const numbered = table => tip('The number of a graph', () => [...meaning('The number of a graph', 'Every graph has one number, and it says everything: the same number gives the same graph on every computer. You need not learn it, the menus write it for you.', null),
  el('p', {}, 'It begins with a ', el('b', {}, 'G'), '. Then each ', el('b', {}, 'capital letter'), ' asks a question, and what stands behind it is the answer. K2 means: who is linked? Answer number 2, the closest. ', el('b', {}, 'Small letters'), ' say more about it: K2n8 means the closest 8. What has its usual value is left out.'),
  el('p', {}, 'The letters are ', table.filter(s => s.at.length === 1).map((s, k, all) => `${s.at} ${s.label.replace('?', '').replace(/^./, c => c.toLowerCase())}${k < all.length - 1 ? ', ' : '.'}`))]);

/** Sliders go by doublings where the most is far more than the least, so that small values have room. */
const STEPS = 400;
function scale({ range: [low, all, step], name }) {
  // More points than this can be typed, but no slider should end there by a slip: the picture gets slow.
  const high = name === 'number' ? 200_000 : all;
  const wide = low > 0 && high / low >= 50, tidy = v => Math.min(high, Math.max(low, +(Math.round(v / step) * step).toFixed(4)));
  const round = v => { if (name !== 'number') return tidy(v); const ten = 10 ** Math.max(0, Math.floor(Math.log10(v)) - 1); return tidy(Math.round(v / ten) * ten); };
  return wide ? { from: v => Math.min(STEPS, STEPS * Math.log(v / low) / Math.log(high / low)), to: p => round(low * (high / low) ** (p / STEPS)) }
    : { from: v => STEPS * (v - low) / (high - low), to: p => tidy(low + (high - low) * p / STEPS) };
}

function menu(s, state, change) {
  const about = el('span'), list = s.words.length > 0;
  const card = () => {
    const [now, , letters, shut] = state.told[s.name];
    return [...meaning(s.label, s.about, null), shut && el('p', { class: 'needs' }, `This is locked, because it changes nothing here: ${shut}.`),
      list && el('ul', {}, s.words.map(([word, text, does]) => el('li', { class: word === now ? 'now' : '' }, el('b', {}, text), `. ${does}`))),
      !list && el('p', { class: 'note' }, `From ${s.range[0]} to ${s.range[1].toLocaleString('en-US')}. Usual is ${s.usual}.`),
      el('p', { class: 'note' }, shut ? 'In the number: left out here' : `In the number: ${letters}`)].filter(Boolean);
  };
  let control, set;
  if (list) {
    control = el('select', { onchange: () => change(s.name, control.value) }, s.words.map(([word, text]) => el('option', { value: word }, text)));
    set = now => { control.value = now; };
  } else {
    const [low, high, step] = s.range, { from, to } = scale(s);
    const field = el('input', { type: 'number', min: String(low), max: String(high), step: s.name === 'open' ? '0.0001' : String(step), onchange: () => { if (field.value !== '' && field.checkValidity()) change(s.name, field.value); else set(state.told[s.name][0]); } });
    const slider = el('input', { type: 'range', min: '0', max: String(STEPS), step: 'any', 'aria-label': `${s.label}: slider`, oninput: () => { field.value = to(+slider.value); change(s.name, field.value); } });
    control = field;
    set = now => { if (document.activeElement !== field) field.value = now; if (document.activeElement !== slider || +now !== to(+slider.value)) slider.value = from(+now); };
    if (s.name !== 'seed') about.append(slider);
  }
  const r = row(s.label, control, tip(s.label, card)), why = el('div', { class: 'shut', hidden: true });
  r.classList.toggle('plain', s.name === 'seed');
  if (about.children.length) { r.classList.add('amount'); r.append(about); }
  r.append(why);
  return { s, r, fill: () => {
    const [now, unusual, , shut] = state.told[s.name];
    control.hidden = control.disabled = about.hidden = !!shut;
    why.hidden = !shut; why.textContent = `locked: ${shut}`;
    r.classList.toggle('locked', !!shut); r.classList.toggle('changed', !shut && unusual && s.group !== 'Size');
    if (!shut) set(now);
    return shut;
  } };
}

/** The settings in columns, one for each group. A question and its details stand together, and what means nothing here stands below and can be folded away. */
export function menus(table, change) {
  const state = { told: null }, all = table.map(s => menu(s, state, change)), groups = [...new Set(table.map(s => s.group))];
  const columns = groups.map(group => {
    const mine = all.filter(m => m.s.group === group), shut = el('details', { open: true }, el('summary', {}, 'Mean nothing here', el('span', { class: 'note' })));
    const open = el('div');
    return { box: el('div', { class: 'column' }, el('section', {}, el('h3', {}, group), open, shut)), fill: () => {
      const away = mine.filter(m => m.fill()), key = away.map(m => m.s.name).join();
      if (shut.dataset.key === key) return;
      shut.dataset.key = key;
      // Only what changes its side is moved, so that a slider that is held is not let go.
      let before = null;
      for (const m of mine.toReversed()) { if (away.includes(m)) continue; if (m.r.parentNode !== open || m.r.nextSibling !== before) open.insertBefore(m.r, before); before = m.r; }
      shut.append(...away.map(m => m.r));
      shut.hidden = !away.length;
      shut.querySelector('.note').textContent = ` ${away.length}`;
    } };
  });
  return { box: el('div', { class: 'columns' }, columns.map(c => c.box)), fill: told => { state.told = told; for (const c of columns) c.fill(); } };
}
