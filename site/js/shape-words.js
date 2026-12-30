// The numbers of a shape in simple words. What each one means in full stands in the engine's table (engine/src/shape.rs).
import { number } from './dom.js';

/** Name of the number: what a page calls it, and whether it is a share. */
export const WORDS = {
  nodes: ['Nodes'], alone: ['Nodes without a link', '%'], pieces: ['Pieces'], largest: ['Nodes in the largest piece', '%'],
  links: ['Links for each node'], leaves: ['Nodes with a single link', '%'], uneven: ['How unevenly links are spread'], tail: ['Links held by the best linked hundredth', '%'], hub: ['Nodes linked to the largest hub', '%'], spread: ['How many have few links, how many have many'],
  alike: ['Do nodes link with their like?'], clustering: ['Neighbours of a node that are linked too', '%'], clustering_node: ['The same, as a mean over all nodes', '%'], loops_4: ['Loops of four links, for each node'], loops_5: ['Loops of five links, for each node'],
  core_2: ['Nodes on a loop, or between loops', '%'], core_3: ['Nodes in the woven part', '%'], core_deepest: ['Links that even the densest part keeps'], way: ['Links from one node to another, on average'], way_spread: ['How much the ways between nodes differ'], longest: ['Links on the longest way'],
  dimension: ['Dimension, measured by room'], dimension_walk: ['Dimension, measured by a walker'], waist_power: ['How hard it is to cut in two'], communities: ['How well it falls into groups'],
};
/** The marks of `spread`: 1, 2, 4 ... links. */
export const MARKS = Array.from({ length: 17 }, (_, k) => 2 ** k);
/** Said of the whole network. All other numbers are about its largest piece alone. */
export const WHOLE = ['nodes', 'alone', 'pieces', 'largest'];

export function said(name, shape) {
  const v = shape[name], share = WORDS[name][1];
  // A small share must not look like none at all.
  if (share) return v > 0 && v < 0.0005 ? 'under 0.1%' : `${number(v * 100, 1)}%`;
  return `${name === 'longest' && !shape.longest_exact ? 'at least ' : ''}${number(v, Math.abs(v) < 1 ? 3 : 2)}`;
}

/** The numbers from the one that fits worst to the one that fits best. Of two that fit as well the weightier one is the better fit. */
export function sorted(parts, table) {
  const weight = Object.fromEntries(table.map(t => [t.name, t.weight]));
  return Object.keys(parts).sort((a, b) => parts[b] - parts[a] || weight[a] - weight[b]);
}
/** What a page tells first: the five that fit worst, and five that fit best. A match that says nothing is left out there: the size is chosen, and two networks in one piece agree on that three times. */
export function ends(parts, { table, target, cousin }, many = 5) {
  const all = sorted(parts, table), dull = target.pieces === 1 && cousin.pieces === 1 ? WHOLE : ['nodes'];
  return { all, worst: all.slice(0, many), best: all.slice(many).filter(k => !dull.includes(k)).slice(-many).reverse() };
}

/** In plain words: how alike? The first answer is a heading. */
export function verdict({ cousin, best, distance, nodes }) {
  if (!best) return ['Searching …', `The first graphs are being tried.${nodes > 20_000 ? ' With so many nodes it can take a minute or two until the first cousin stands here.' : ''}`];
  if (cousin === 'pieces') return ['Too many pieces to say', 'The graph is compared with the largest piece of the world, and most agents live elsewhere.'];
  if (cousin === 'good') return ['A good cousin', 'Its shape is much like that of the world, and clearly nearer to it than networks of chance.'];
  if (cousin === 'distant') return ['A distant cousin', 'Some of the shape is the same, and some is not. It is still clearly nearer than networks of chance.'];
  if (cousin === 'chance') return ['Chance does nearly as well', 'This graph is much like the world, but so is a network of pure chance. The world has little shape of its own.'];
  return distance > 0.2 ? ['No cousin so far', 'No graph tried so far looks much like this world.'] : ['No cousin so far', 'The best graph is somewhat like the world, but chance does nearly as well.'];
}
