// The order of a step: its phases in a row. Each can be moved by its handle, with the mouse, a finger or the arrow keys.
import { el } from './dom.js';
import { nth } from './life-limits.js';

const MOST = 16;
/** `cb2.1` is the contest in every step, then births in every second step, beginning with step 1. */
export const read = text => [...text.matchAll(/([a-z])(\d+)?(?:\.(\d+))?/g)].map(m => ({ letter: m[1], every: +(m[2] || 1), first: +(m[3] || 0) }));
export const write = beats => beats.map(b => b.letter + (b.every === 1 ? '' : b.first ? `${b.every}.${b.first}` : b.every)).join('');

/** `change` gets the new order as it stands in a number, and what was done in words. */
export function ordering(table, change) {
  const phase = letter => table.phases.find(p => p.letter === letter), row = el('ol', { class: 'beats' }), more = el('div', { class: 'row absent' });
  let beats = [], focus = -1;
  const give = (next, said, at = -1) => { if (write(next) === write(beats)) return; focus = at; change(write(next), said); };
  const move = (from, to) => {
    if (to < 0 || to >= beats.length || to === from) return;
    const next = beats.slice(), [b] = next.splice(from, 1);
    next.splice(to, 0, b);
    give(next, `“${phase(b.letter).title}” is now number ${to + 1} of ${next.length}.`, to);
  };
  const put = (k, b, said) => give(beats.map((x, i) => i === k ? b : x), said);
  /** A phase comes where it stands in the usual order of all phases. */
  const place = letter => { const at = l => table.phases.findIndex(p => p.letter === l), k = beats.findIndex(b => at(b.letter) > at(letter)); return k < 0 ? beats.length : k; };
  const add = letter => { const k = place(letter), next = beats.slice(); next.splice(k, 0, { letter, every: 1, first: 0 }); give(next, `“${phase(letter).title}” is played now, as number ${k + 1} of ${next.length}.`, k); };

  /** While a phase is pulled, a line shows where it would go. It moves when it is let go. */
  function pull(e, li, k) {
    if (e.button) return;
    e.preventDefault();
    const all = [...row.children], boxes = all.map(x => x.getBoundingClientRect()), from = [e.clientX, e.clientY];
    let to = k;
    const show = () => all.forEach((x, i) => { x.classList.toggle('before', i === to && to < k); x.classList.toggle('after', i === to && to > k); });
    const go = e => {
      li.classList.add('held');
      li.style.translate = `${e.clientX - from[0]}px ${e.clientY - from[1]}px`;
      const far = boxes.map(b => Math.hypot(e.clientX - (b.left + b.right) / 2, 2 * (e.clientY - (b.top + b.bottom) / 2)));
      to = far.indexOf(Math.min(...far));
      show();
    };
    const end = e => {
      for (const [name, f] of [['pointermove', go], ['pointerup', end], ['pointercancel', end], ['keydown', stop]]) removeEventListener(name, f);
      li.classList.remove('held'); li.style.translate = '';
      const at = e.type === 'pointerup' ? to : k;
      to = k; show();
      move(k, at);
    };
    const stop = e => { if (e.key === 'Escape') end(e); };
    for (const [name, f] of [['pointermove', go], ['pointerup', end], ['pointercancel', end], ['keydown', stop]]) addEventListener(name, f);
  }

  function beat(b, k) {
    const { title } = phase(b.letter), rhythms = [...new Set([...table.rhythms.map(Number), b.every])].sort((a, b) => a - b);
    const grip = el('button', { type: 'button', class: 'grip', 'aria-label': `${title}: number ${k + 1} of ${beats.length}. Move it with the arrow keys, or drag it`, title: 'Drag to move, or use the arrow keys',
      onkeydown: e => { const by = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[e.key]; if (by) { e.preventDefault(); move(k, k + by); } } }, el('span', { 'aria-hidden': 'true' }, '⠿'), el('i'), title);
    const often = el('select', { 'aria-label': `${title}: how often`, onchange: () => { const every = +often.value; put(k, { ...b, every, first: Math.min(b.first, every - 1) }, `“${title}” now comes in ${nth(every)}.`); } }, rhythms.map(r => el('option', { value: String(r), selected: r === b.every }, `in ${nth(r)}`)));
    const first = b.every > 1 && el('select', { 'aria-label': `${title}: the first step`, onchange: () => put(k, { ...b, first: +first.value }, `“${title}” now begins with step ${first.value}.`) }, Array.from({ length: Math.min(b.every, 64) }, (_, i) => el('option', { value: String(i), selected: i === b.first }, `from step ${i} on`)));
    const li = el('li', { 'data-phase': b.letter }, el('div', { class: 'top-line' }, grip, el('button', { type: 'button', class: 'away', disabled: beats.length === 1, 'aria-label': `Leave out ${title}`, title: 'Leave it out', onclick: () => give(beats.filter((_, i) => i !== k), `“${title}” is left out now.`) }, '×')), often, first);
    grip.addEventListener('pointerdown', e => pull(e, li, k));
    return li;
  }
  return {
    row, more, add,
    fill(text) {
      beats = read(text);
      row.replaceChildren(...beats.map(beat));
      const away = table.phases.filter(p => !beats.some(b => b.letter === p.letter)), here = table.phases.filter(p => !away.includes(p)), full = beats.length >= MOST;
      const again = el('select', { 'aria-label': 'Play a phase a second time', disabled: full, onchange: () => again.value && add(again.value) }, el('option', { value: '' }, 'a second time …'), here.map(p => el('option', { value: p.letter }, p.title)));
      more.replaceChildren(el('span', { class: 'note' }, away.length ? 'Not played:' : 'All phases are played.'), ...away.map(p => el('button', { type: 'button', 'data-phase': p.letter, disabled: full, title: `Play “${p.title}” too`, onclick: () => add(p.letter) }, '+ ', el('i'), p.title)), again);
      if (focus >= 0) row.children[focus]?.querySelector('.grip').focus({ preventScroll: true });
      focus = -1;
    },
  };
}
