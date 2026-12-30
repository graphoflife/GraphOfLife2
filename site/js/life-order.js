// The order of a step: its phases in a row. Each can be moved by its handle, with the mouse, a finger or the arrow keys.
import { el } from './dom.js';

const MOST = 16;

/** `change` gets the new order as it stands in a number, and what was done in words. */
export function ordering(table, change) {
  const phase = letter => table.phases.find(p => p.letter === letter), row = el('ol', { class: 'beats' }), more = el('div', { class: 'row absent' });
  let beats = [], focus = -1;
  const give = (next, said, at = -1) => { if (next.join('') === beats.join('')) return; focus = at; change(next.join(''), said); };
  const move = (from, to) => {
    if (to < 0 || to >= beats.length || to === from) return;
    const next = beats.slice(), [letter] = next.splice(from, 1);
    next.splice(to, 0, letter);
    give(next, `“${phase(letter).title}” is now number ${to + 1} of ${next.length}.`, to);
  };
  /** A phase comes where it stands in the usual order of all phases. */
  const place = letter => { const at = l => table.phases.findIndex(p => p.letter === l), k = beats.findIndex(b => at(b) > at(letter)); return k < 0 ? beats.length : k; };
  const add = letter => { const k = place(letter), next = beats.slice(); next.splice(k, 0, letter); give(next, `“${phase(letter).title}” is played now, as number ${k + 1} of ${next.length}.`, k); };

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

  function beat(letter, k) {
    const { title } = phase(letter);
    const grip = el('button', { type: 'button', class: 'grip', 'aria-label': `${title}: number ${k + 1} of ${beats.length}. Move it with the arrow keys, or drag it`, title: 'Drag to move, or use the arrow keys',
      onkeydown: e => { const by = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[e.key]; if (by) { e.preventDefault(); move(k, k + by); } } }, el('span', { 'aria-hidden': 'true' }, '⠿'), el('i'), title);
    const li = el('li', { 'data-phase': letter }, el('div', { class: 'top-line' }, grip, el('button', { type: 'button', class: 'away', disabled: beats.length === 1, 'aria-label': `Leave out ${title}`, title: 'Leave it out', onclick: () => give(beats.filter((_, i) => i !== k), `“${title}” is left out now.`) }, '×')));
    grip.addEventListener('pointerdown', e => pull(e, li, k));
    return li;
  }
  return {
    row, more, add,
    fill(text) {
      beats = [...text];
      row.replaceChildren(...beats.map(beat));
      const away = table.phases.filter(p => !beats.includes(p.letter)), here = table.phases.filter(p => !away.includes(p)), full = beats.length >= MOST;
      const again = el('select', { 'aria-label': 'Play a phase a second time', disabled: full, onchange: () => again.value && add(again.value) }, el('option', { value: '' }, 'a second time …'), here.map(p => el('option', { value: p.letter }, p.title)));
      more.replaceChildren(el('span', { class: 'note' }, away.length ? 'Not played:' : 'All phases are played.'), ...away.map(p => el('button', { type: 'button', 'data-phase': p.letter, disabled: full, title: `Play “${p.title}” too`, onclick: () => add(p.letter) }, '+ ', el('i'), p.title)), again);
      if (focus >= 0) row.children[focus]?.querySelector('.grip').focus({ preventScroll: true });
      focus = -1;
    },
  };
}
