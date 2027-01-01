// The worlds the author marked, each beside what is left of it after every law went that the twelve numbers of O4 could spare. lab/simpler.py made the simple ones.
import { pair, network } from './pair.js';
import { helper } from './asking.js';
import { seg } from './views.js';
import { tip, meaning } from './rules.js';
import { el, data } from './dom.js';

const STEPS = [32, 100, 300, 1000], whole = n => n.toLocaleString('en-US');
/** So far from the marked world, a law counts as gone for good: too few seeds lived to be read. */
const DEAD = 9;

export async function show(page, [given, at]) {
  const { worlds } = await data('simpler');
  let which = Math.max(0, worlds.findIndex(w => String(w.world) === given)), until = STEPS.includes(+at) ? +at : 100, seed = 0, closed = false, turn = 0;
  const wrong = el('p', { class: 'wrong', role: 'alert' });
  const failed = e => { wrong.textContent = `The engine could not start: ${e.message || 'this browser cannot run it'}`; };
  const two = pair([['The marked world', 'The network of the marked world'], ['What is left of it', 'The network of the simple world']], wrong, failed), players = two.sides.map(() => helper('./cousin-worker.js', failed));

  const pick = el('select', { 'aria-label': 'Which world', onchange: () => { which = pick.selectedIndex; seed = 0; begin(); } }, worlds.map((w, k) => el('option', { value: String(k), selected: k === which }, `${w.said} (${w.lines[0]} → ${w.lines[1]} lines)`)));
  const heading = el('h2'), sure = el('p'), links = el('div'), went = el('div'), needed = el('div');
  const seeded = world => seed ? world.replace(/-S\d+$/, `-S${seed}`) : world;

  function tell(w) {
    heading.textContent = `${Math.round(100 * (1 - w.lines[1] / w.lines[0]))}% shorter`;
    sure.textContent = `${w.lines[0]} lines of code became ${w.lines[1]}. ${w.far !== null && w.far <= 1 ? 'With fresh seeds the twelve numbers still agree.' : 'With fresh seeds the twelve numbers lie a little too far apart, so here too much was taken away.'}`;
    links.replaceChildren(...[['The marked world', w.world], ['The simple world', w.simple]].map(([name, n]) => el('p', {}, el('a', { href: `#/world/${seeded(n)}` }, `${name} on the page World`), el('br'), el('code', {}, seeded(n)))));
    went.replaceChildren(
      w.phases.length ? el('p', {}, 'Whole phases: ', el('b', {}, w.phases.join(', ')), '.') : el('p', {}, 'No whole phase could go.'),
      el('dl', { class: 'said' }, w.changed.map(([ask, was, now]) => el('div', {}, el('dt', {}, ask), el('dd', {}, el('s', {}, was), ' ', now)))));
    needed.replaceChildren(el('dl', { class: 'said' }, w.needed.slice(0, 12).map(([far, ask, now, other]) => el('div', {}, el('dt', {}, now ? ask : `The phase “${ask}”`, now && el('span', { class: 'note' }, ` ${now}, not ${other}`)), el('dd', {}, far === DEAD ? 'it dies or freezes' : `${far.toFixed(1)} × the limit`)))));
  }

  /** Plays one side to the step, and shows its network. Whoever asks for something else in between ends it. */
  async function play(k, world, mine) {
    const s = two.sides[k], stale = () => closed || mine !== turn;
    s.told.textContent = 'Playing …';
    let is = await players[k].ask('world', world);
    while (!stale() && !is.wrong && is.step < until && !is.over && !is.many) {
      is = await players[k].ask('play', [until, 100]);
      if (!stale()) s.told.textContent = `Playing: step ${whole(is.step)} of ${whole(until)}`;
    }
    if (stale()) return;
    if (is.wrong) { s.told.textContent = `It could not be played: ${is.wrong}.`; return; }
    const net = await players[k].ask('net');
    if (stale()) return;
    s.stirs.textContent = ` at step ${whole(net.step)}${is.over ? ', died out' : ''}`;
    s.told.textContent = '';
    two.unfold(s, network(net.n, net.links));
  }
  function begin() {
    const w = worlds[which], mine = ++turn;
    wrong.textContent = '';
    history.replaceState(null, '', `#/simpler/${w.world}/${until}`);
    tell(w);
    play(0, seeded(w.world), mine);
    play(1, seeded(w.simple), mine);
  }

  page.append(
    el('div', { class: 'head' }, el('h1', {}, 'Simpler worlds')),
    el('p', { class: 'lead' }, 'The author marked some worlds as interesting. Here they are played by the new engine, which copies the old one only roughly. The lab took one law after another out of each, as long as twelve numbers of its shape and its movement stayed the same. Left is the marked world, right is what remained. Do the two look alike to you? Numbers cannot decide that. One seed can look quite unlike the next, so try a few.'),
    el('div', { class: 'top' }, el('div', { class: 'row' }, pick, el('span', { class: 'note' }, 'At step'), seg(STEPS.map(s => [s, whole(s)]), until, s => { until = s; begin(); }, 'At which step'),
      el('button', { title: 'The same two laws with other luck', onclick: () => { seed = 1 + Math.floor(Math.random() * 1e6); begin(); } }, 'Another seed')), wrong),
    el('div', { class: 'desk' },
      el('div', {}, two.stage, el('div', { class: 'row controls' }, two.view.colours, two.view.styles, el('div', { class: 'row' }, two.buttons)), el('div', { class: 'row controls' }, two.view.looks, two.view.legend), two.view.means),
      el('div', { class: 'side' },
        el('div', { class: 'panel verdict' }, heading, sure, links),
        el('div', { class: 'panel' }, el('h3', {}, 'What went'), went),
        el('div', { class: 'panel' }, el('h3', {}, 'What could not go ', tip('What could not go', () => meaning('What could not go', 'Without it, or with the simpler answer, the twelve numbers moved too far. The limit is how far three other seeds of the marked world lie from it, in 19 of 20 cases. What moved them most stands first, and at most twelve are shown.'))), needed))));
  two.start();
  begin();
  return () => { closed = true; two.close(); for (const p of players) p.close(); };
}
