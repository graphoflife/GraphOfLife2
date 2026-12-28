// A whole world drawn by chance, within the limits somebody set. `fit` reads a world without building it: it gives its number and its
// settings, or nothing if there is no such world. Used by the page World (in the engine's worker) and by tests/draw.mjs.
//
// Limits: for the id of a menu, `not` holds the keys of the answers that must not come, and `must` says that the menu has to mean
// something in the world, so that it is not locked there.
import { ROWS, LOCKS, STARTS, answers, changed, chosen, locked, holds, met, unmet } from './settings.js';

const PARTS = ['round', 'contested', 'births', 'deaths', 'links', 'minds'], SIZE = ['total_tokens', 'founders'];
const TRIES = 40, CHANGES = 120;
/** The limits to begin with, for sizes only: no small worlds, and none that play slowly. */
export const START = { total_tokens: { not: ['1000', '2000', '20000', '40000', '65536', '100000'] }, hidden_layers: { not: ROWS.find(r => r.id === 'hidden_layers').options.map(o => o.key).filter(k => k.split('-').length > 2 || +k > 50) } };

export const allowed = (limits, row, option) => !limits[row.id]?.not?.includes(option.key);
/** The answers of a menu as somebody reads them: those with the same words are one, whatever world they stand in. */
const SAID = new Map(ROWS.map(row => [row, [...new Set(row.options.map(o => o.text))].map(text => ({ text, keys: row.options.filter(o => o.text === text).map(o => o.key) }))]));
export const said = row => SAID.get(row);
/** Whether a world keeps the limit of a menu. Where a menu is locked its rule is not played, so nothing that was excluded can be there. */
export function keeps(limits, row, is) {
  if (!limits[row.id]) return true;
  if (locked(row, is)) return !limits[row.id].must;
  const now = chosen(row, is);
  return !!now && allowed(limits, row, now);
}

/** One world, or the menus that could not be brought together. */
export function draw(fit, limits = {}, luck = Math.random) {
  const pick = list => list[Math.floor(luck() * list.length)];
  const mix = list => { const all = [...list]; for (let k = all.length - 1; k > 0; k--) { const j = Math.floor(luck() * (k + 1)); [all[k], all[j]] = [all[j], all[k]]; } return all; };
  const bound = ROWS.filter(r => limits[r.id]), failed = new Map();
  const open = (row, is) => answers(row, is).list.filter(o => allowed(limits, row, o));
  // Detours may need detours themselves. So each try has only so many changes.
  let left = 0;
  const give = (world, row, option) => { left--; const next = fit(changed(world.address, world.is, option.gives)); return next && !locked(row, next.is) && chosen(row, next.is)?.text === option.text ? next : null; };
  /** Another answer to one of the six large questions: the way out where nothing says what else is needed. */
  const jolt = world => { const row = pick(ROWS.filter(r => PARTS.includes(r.id))), list = open(row, world.is).filter(o => !o.barred); return list.length && give(world, row, pick(list)) || world; };
  /** Changes a world until a rule about it holds. */
  const suit = (world, rule, deep) => {
    for (const c of rule.all) {
      const ways = c.test ? [] : Array.isArray(c[0]) ? c : [c];
      if (c.test ? c.test(world.is) : ways.some(w => holds(w, world.is))) continue;
      const roads = ways.filter(w => !w.test).flatMap(([name, ...values]) => {
        const no = name[0] === '!', key = no ? name.slice(1) : name;
        return ROWS.filter(r => r.names.includes(key)).flatMap(row => open(row, world.is).filter(o => o.gives[key] !== undefined && values.includes(o.gives[key]) !== no).map(o => [row, o]));
      });
      if (!roads.length) { world = jolt(world); continue; }
      const [row, option] = pick(roads);
      world = lead(world, row, deep + 1, option);
    }
    return world;
  };
  /** Leads a world to one answer of a menu, or to any that is allowed. What stands in the way is changed first. */
  const lead = (world, row, deep = 0, one = null) => {
    const there = is => one ? !locked(row, is) && chosen(row, is)?.text === one.text : keeps(limits, row, is);
    for (let k = 0; k < 6 && !there(world.is); k++) {
      if (deep > 4 || left < 0) return world;
      const shut = row.needs && !met(row.needs, world.is) ? row.needs : row.names.map(n => unmet(LOCKS[n], world.is)).find(Boolean);
      if (locked(row, world.is) && shut) { world = suit(world, shut, deep); continue; }
      const list = one ? answers(row, world.is).list.filter(o => o.text === one.text) : open(row, world.is);
      if (!list.length) { world = jolt(world); continue; }
      const option = pick(list);
      if (option.need && !met(option.need, world.is)) { world = suit(world, option.need, deep); continue; }
      world = give(world, row, option) || jolt(world);
    }
    return world;
  };
  for (let k = 0; k < TRIES; k++) {
    left = CHANGES;
    const seed = 1 + Math.floor(luck() * 9999);
    let world = fit(`${pick(STARTS)[0]};total_tokens=${pick(ROWS.find(r => r.id === 'total_tokens').options.filter(o => allowed(limits, { id: 'total_tokens' }, o))).key},seed=${seed}`);
    if (!world) continue;
    // First the six large questions, for they decide which others mean something. Then whatever is limited. Then all the rest.
    for (const id of mix(PARTS)) { const row = ROWS.find(r => r.id === id), list = locked(row, world.is) ? [] : open(row, world.is).filter(o => !o.barred); if (list.length) world = give(world, row, pick(list)) || world; }
    for (let turn = 0; turn < 3; turn++) for (const row of mix(bound)) world = lead(world, row);
    if (bound.every(r => keeps(limits, r, world.is))) {
      const large = PARTS.map(p => world.is[p][0]).join(), done = new Set([...PARTS, 'total_tokens']);
      // What another answer opens is asked in a second round.
      for (let turn = 0; turn < 2; turn++) for (const row of mix(ROWS)) {
        if (done.has(row.id) || locked(row, world.is)) continue;
        done.add(row.id);
        const list = open(row, world.is).filter(o => !o.barred);
        if (!list.length) continue;
        const next = give(world, row, pick(list));
        if (next && PARTS.map(p => next.is[p][0]).join() === large && bound.every(r => keeps(limits, r, next.is))) world = next;
      }
    }
    const lost = bound.filter(r => !keeps(limits, r, world.is));
    if (!lost.length) return { address: world.address, is: world.is };
    for (const r of lost) failed.set(r, (failed.get(r) || 0) + 1);
  }
  return { failed: [...failed].sort((a, b) => b[1] - a[1]).slice(0, 3).map(([r]) => r.label.replace('?', '')) };
}
