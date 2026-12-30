// What the laptop plays now, and why.
import { data, el, local, number } from './dom.js';

export async function show(page) {
  const mine = await local(), box = el('div');
  let timer = 0, gone = false;
  page.append(el('h1', {}, 'Lab'), el('p', { class: 'lead' }, 'Four worlds at a time, at the lowest priority. Every run is listed here with its reason.'), box);
  async function look() {
    const s = mine ? await (await fetch('api/lab')).json() : (await data('lab'));
    if (gone) return;
    const runs = (title, list, last) => el('div', { class: 'panel scroll', style: 'margin-top:14px' }, el('h2', {}, title), list.length ? el('table', {}, el('thead', {}, el('tr', {}, ['World', 'Branch', 'Why', last].map(t => el('th', {}, t)))),
      el('tbody', {}, list.map(r => el('tr', {}, el('td', {}, el('a', { href: `#/world/${r.address}` }, r.address)), el('td', {}, r.branch), el('td', {}, r.why), el('td', {}, r.note))))) : el('p', { class: 'note' }, 'None.'));
    box.replaceChildren(...[el('div', { class: 'row' }, el('span', {}, `${s.playing.length} playing, ${number(s.waiting)} waiting, ${number(s.done)} done. ${s.paused ? 'Paused.' : ''}`),
      mine ? el('button', { onclick: async () => { await fetch('api/pause', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ paused: !s.paused }) }); look(); } }, s.paused ? 'Go on' : 'Pause') : el('span', { class: 'note' }, `As of ${s.made}.`)),
      runs('Playing now', s.playing, 'For'), runs('Next', s.next, 'Steps'), runs('Just finished', s.last, 'End'),
      s.beside.length > 0 && el('div', { class: 'panel scroll', style: 'margin-top:14px' }, el('h2', {}, 'Larger questions'), el('p', { class: 'note' }, 'Their worlds are played outside the list above.'),
        el('table', {}, el('thead', {}, el('tr', {}, ['Branch', 'Why', 'Done', 'Of'].map(t => el('th', {}, t)))), el('tbody', {}, s.beside.map(b => el('tr', {}, el('td', {}, b.branch), el('td', {}, b.why), el('td', {}, number(b.done)), el('td', {}, number(b.all))))))),
      el('div', { class: 'panel scroll', style: 'margin-top:14px' }, el('h2', {}, 'Processor time by branch'), el('table', {}, el('thead', {}, el('tr', {}, ['Branch', 'Worlds', 'Minutes'].map(t => el('th', {}, t)))), el('tbody', {}, s.ledger.map(l => el('tr', {}, el('td', {}, l.branch), el('td', {}, number(l.worlds)), el('td', {}, number(l.minutes, 1)))))))].filter(Boolean));
    if (mine) timer = setTimeout(look, 3000);
  }
  await look();
  return () => { gone = true; clearTimeout(timer); };
}
