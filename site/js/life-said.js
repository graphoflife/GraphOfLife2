// What the page Learn says: what happened in a picture, which rules decide it, and which part of the Python program belongs to it.
// The rules themselves are told by the table of the engine (engine/src/life/table.rs), the parts of a step by engine/src/life/story.rs.
import { OUTSIDE, AGENT, GROUND, AIR, LAID, HELD, POT, pair } from './life-slow.js';

const many = (n, one, more = `${one}s`) => `${n.toLocaleString('en-US')} ${n === 1 ? one : more}`;

/** What happened from one picture to the next, counted. Empty if nothing did. */
export function happened(was, now, links = false) {
  const sum = test => now.moves.filter(([k1, a1, , k2, a2]) => test(k1, k2, a1, a2)).reduce((s, m) => s + m[6], 0), said = [], say = (n, text) => { if (n) said.push(text); };
  const here = new Set(now.agents.map(a => a[0])), died = was.agents.filter(a => !here.has(a[0])).length;
  const old = new Set(was.links.map(l => pair(l[0], l[1]))), fresh = new Set(now.links.map(l => pair(l[0], l[1])));
  const cut = [...old].filter(k => !fresh.has(k)).length, made = [...fresh].filter(k => !old.has(k)).length;
  const walkers = new Set(now.walks.map(w => w[0])).size, own = now.minds.filter(m => m[0] === m[1]).length, moved = now.minds.length - own;
  say(now.choices.length, `${many(now.choices.length, 'move')} chosen by ${many(here.size, 'agent')}.`);
  const laid = sum((a, b) => b === LAID); say(laid, `${many(laid, 'token')} put down at neighbours.`);
  const pot = sum((a, b) => b === POT); say(pot, `${many(pot, 'token')} in ${many(now.pots.length, 'pot')}.`);
  say(died, `${many(died, 'agent')} ${died === 1 ? 'dies' : 'die'}.`);
  say(now.born.length, `${many(now.born.length, 'child is', 'children are')} born.`);
  say(walkers, `${many(walkers, 'agent looks', 'agents look')} around.`);
  say(now.won.length, links ? `${many(now.won.length, 'agent loses', 'agents lose')} to a neighbour.` : `${many(now.won.length, 'place is', 'places are')} won by somebody else.`);
  const back = sum((a, b, x, y) => a === LAID && b === AGENT && x === y); say(back, `${many(back, 'staked token goes', 'staked tokens go')} back.`);
  const stay = sum((a, b, x, y) => a === AGENT && b === AGENT && x === y); say(stay, `${many(stay, 'staked token stays', 'staked tokens stay')} with who staked ${stay === 1 ? 'it' : 'them'}.`);
  const child = new Set(now.born.map(b => b[0]));
  const gift = sum((a, b, x, y) => b === AGENT && child.has(y)); say(gift, `The newborn get ${many(gift, 'token')}.`);
  const paid = sum((a, b, x, y) => (a === AGENT || a === LAID) && b === AGENT && x !== y && !child.has(y)); say(paid, `${many(paid, 'token goes', 'tokens go')} to somebody else.`);
  const share = sum((a, b) => a === POT); say(share, `${many(share, 'token')} shared out.`);
  const wait = sum((a, b) => b === AIR && a !== OUTSIDE); say(wait, `${many(wait, 'token is', 'tokens are')} on the way.`);
  const come = sum((a, b) => a === AIR && b === AGENT); say(come, `${many(come, 'token arrives', 'tokens arrive')}.`);
  const falls = sum((a, b) => b === GROUND && a !== GROUND && a !== OUTSIDE); say(falls, `${many(falls, 'token falls', 'tokens fall')} to the ground.`);
  const runs = sum((a, b) => a === GROUND && b === GROUND); say(runs, `${many(runs, 'token runs', 'tokens run')} on over the ground.`);
  const eaten = sum((a, b) => a === GROUND && b === AGENT); say(eaten, `${many(eaten, 'token is', 'tokens are')} picked up.`);
  const fresh_ = sum((a, b) => a === OUTSIDE); say(fresh_, `${many(fresh_, 'token comes', 'tokens come')} into the world.`);
  const lost = sum((a, b) => b === OUTSIDE); say(lost, `${many(lost, 'token leaves', 'tokens leave')} the world.`);
  const bound = sum((a, b) => b === HELD); say(bound, `${many(bound, 'token')} bound in links.`);
  const free = sum((a, b) => a === HELD); say(free, `${many(free, 'token comes', 'tokens come')} free from links.`);
  say(made, `${many(made, 'new link')}.`);
  say(cut, `${many(cut, 'link ends', 'links end')}.`);
  say(moved, `${many(moved, 'mind moves', 'minds move')} in.`);
  say(own, `${many(own, 'mind changes', 'minds change')}.`);
  return said.join(' ');
}

/** The rules with these names, as question and answer. `off` are those that say no. */
export function answers(table, told, names) {
  const rows = names.map(name => {
    const s = table.settings.find(s => s.name === name), now = told[name], answer = s.answers.find(a => a.code === now.is);
    // Some questions say themselves what a no means. That is worth reading, so it does not count as off.
    const off = now.is === '0' && /^(no|none|never|nothing|no such limit|it never does)\b/.test(now.says) && !/\bIf not\b/.test(s.about);
    return { name, ask: s.ask, answer: now.says, about: answer?.about || (answer && !/\bIf not\b/.test(s.about) ? '' : s.about), off };
  });
  return { on: rows.filter(r => !r.off), off: rows.filter(r => r.off) };
}
/** The rules of the world that belong to no phase: how minds are, what holds for all links, and how it begins. */
export const besides = (table, told) => table.groups.map((g, k) => ({ title: g.title, names: g.phase || !g.column ? [] : table.settings.filter(s => s.group === k && !told[s.name].idle).map(s => s.name) })).filter(g => g.names.length);

// ---------------------------- the program

export const code = text => text.split('\n').filter(l => l.trim() && !l.trim().startsWith('#')).length;
/** Cuts a program into its pieces: functions, classes, tables and titles, each with the names it brings and those it uses. */
export function pieces(text) {
  const out = [];
  let blank = true;
  for (const line of text.split('\n')) {
    if (blank && line && line[0] !== ' ') out.push([]);
    blank = !line;
    (out.at(-1) || out[out.push([]) - 1]).push(line);
  }
  return out.map(lines => {
    const body = lines.map(l => l.replace(/(^|\s)#.*$/, '')).join('\n');
    return { text: lines.join('\n'), names: [...body.matchAll(/^(?:def |class )?(\w+)(?=\(|:| =)/gm)].map(m => m[1]), uses: new Set(body.replace(/"[^"\n]*"/g, '').match(/[A-Za-z_]\w*/g)) , rule: /^(def|class) /m.test(body) };
  });
}
/** Which pieces belong to a phase and to no other one, first the one that is the phase itself. `beat` is its place in the step, as `play` counts it. */
export function belongs(all, beat, more = []) {
  const main = all.find(p => p.names.includes('main')), calls = [...(main?.text.matchAll(/play\((\d+), (\w+)\)/g) || [])].map(m => ({ beat: +m[1], name: m[2] }));
  const roots = [...calls.filter(c => c.beat === beat).map(c => c.name), ...more], by = name => all.find(p => p.rule && p.names.includes(name));
  const reach = names => { const seen = new Set(), open = names.map(by).filter(Boolean); while (open.length) { const p = open.pop(); if (seen.has(p) || p === main) continue; seen.add(p); for (const u of p.uses) { const q = by(u); if (q && !seen.has(q)) open.push(q); } } return seen; };
  const others = reach([...calls.map(c => c.name).filter(n => !roots.includes(n)), 'begin', 'play']), mine = reach(roots);
  const root = p => roots.some(r => p.names.includes(r)), own = all.filter(p => mine.has(p) && (!others.has(p) || root(p)));
  return new Set([...own.filter(root), ...own.filter(p => !root(p))]);
}
