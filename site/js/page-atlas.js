// Every world played with this engine, as a map and a table. lab/export.py says which readings come along.
import { atlas } from './atlas-view.js';
import { data, el } from './dom.js';

/** Every reading: its name, whether it is best seen by doublings, and what it says. The page World shows some of them too. */
export const GROUPS = {
  Size: {
    tokens: ['Tokens', 1, 'How many tokens the world has.'],
    steps: ['Steps played', 1, 'After how many steps the world was read.'],
    all_agents: ['Agents', 1, 'How many agents live at the end.'],
    agents_per_token: ['Agents per token', 0, 'Near 1: almost every agent holds a single token. Near 0: a few agents hold many.'],
  },
  'The rules themselves': {
    lines: ['Lines of code', 0, 'How long the world is as a Python program, without empty lines and comments. The page World lets you download it. Fewer lines mean simpler rules.'],
    ms: ['Milliseconds per step', 1, 'How long one step took on average on the lab’s laptop, while other worlds were being played beside it. So it is a rough number.'],
  },
  'Pieces and links': {
    pieces: ['Pieces', 1, 'How many parts the network has that do not hang together. An agent without links is a piece.'],
    largest: ['Largest piece', 0, 'The share of all agents in the largest piece. Links, loops and shape are read in this piece alone.'],
    alone: ['Agents without links', 0, 'The share of all agents that have no link.'],
    links: ['Links per agent', 1, 'All links, shared out over the agents. A tree has just under 1.'],
    leaves: ['Agents with a single link', 0, 'The share of agents that hang on one link.'],
    hub: ['Largest hub', 1, 'The share of the others that the agent with the most links is linked with. 1: with everyone.'],
    uneven: ['Spread of links', 1, 'How unequal agents are in their number of links. 0: all have as many. About 1: handed out by chance. More: there are hubs.'],
    tail: ['Links of the best linked', 0, 'The share of all link ends held by the hundredth of agents with the most links.'],
  },
  Loops: {
    core_2: ['Agents in loops', 0, 'The share of agents that are on a loop or between two loops. The others hang on branches.'],
    core_3: ['Woven part', 0, 'The share of agents that are left when all with fewer than three links are taken away, again and again.'],
    clustering: ['Clustering', 0, 'How often two neighbours of the same agent are neighbours too.'],
    loops_4: ['Loops of four links', 1, 'For each agent.'],
    loops_5: ['Loops of five links', 1, 'For each agent.'],
    agent_cut: ['Weakest agent', 0, 'The largest share of agents that is cut off when one single agent goes.'],
    link_cut: ['Weakest link', 0, 'The largest share of agents that is cut off when one single link goes.'],
  },
  Shape: {
    way: ['Mean way', 1, 'How many links lie between two agents, on average.'],
    longest: ['Longest way', 1, 'Links on the longest of all shortest ways. In large networks it is the longest that was found, so the true one can be longer.'],
    dimension: ['Dimension by room', 0, 'How the room around an agent grows with the distance: 1 for a line, 2 for a plane, 3 for a space. Small worlds and trees have no true dimension.'],
    dimension_walk: ['Dimension by a walker', 0, 'How many dimensions the network has, told by how seldom somebody who walks at random comes back: 1 for a line, 2 for a plane, 3 for a space. Where this and the dimension by room differ much, the network is more like a tree than a space.'],
    waist_power: ['How hard to cut in two', 0, 'How many links must be cut to part the network in two halves, as a power of its size. 0 for a tree, about 0.5 for a plane, 0.67 for a space, 1 for pure chance.'],
    communities: ['Groups', 0, 'How well the network falls into groups with many links inside and few between. Near 1: very well.'],
    ratio: ['Clumping, world over twin', 1, 'How much links gather in some places and leave others, against a twin with the same number of links for everyone and otherwise chance. 1: no more than chance.'],
    kinds_2: ['Kinds of neighbourhood', 1, 'How many different surroundings of two steps there are.'],
    settled: ['Shape settled at step', 1, 'Since which step six numbers of the shape changed by less than a tenth. Worlds whose shape still changes have no such step and are not on the map.'],
  },
  'Its cousin in 3DWorldGen': {
    cousin: ['Distance to its cousin', 0, 'How far the most similar graph of 3DWorldGen is from the world. 0: every number is the same. About 0.08 is as near as two graphs with the same settings and other seeds.'],
    chance: ['Distance to pure chance', 0, 'How far a network with as many links, all placed by chance, is from the world. A world with a shape of its own is far from chance.'],
  },
  Life: {
    births: ['Births', 1, 'For each agent and step.'],
    deaths: ['Deaths', 1, 'For each agent and step.'],
    conquests: ['Places won', 1, 'How often another mind moves in, for each agent and step. Only where places are contested.'],
    links_made: ['Links made', 1, 'For each agent and step.'],
    links_cut: ['Links lost', 1, 'For each agent and step.'],
    moved: ['Tokens that change hands', 1, 'The share of all tokens in a step.'],
    median_age: ['Age of agents', 1, 'In steps. Half of the agents are older.'],
    gini: ['Inequality', 0, 'The Gini index of the tokens. 0: all have the same. 1: one has everything.'],
    richest: ['Share of the richest', 1, 'The share of all tokens that the richest agent holds.'],
    life_kinds: ['Kinds of lives', 1, 'Agents lead the same kind of life when their tokens, links and age lie within the same doubling. Counted as if all kinds were equally common.'],
    wealth_kinds: ['Kinds of wealth', 0, 'As kinds of lives, by tokens alone.'],
    links_kinds: ['Kinds of links', 0, 'As kinds of lives, by the number of links alone.'],
    age_kinds: ['Kinds of age', 0, 'As kinds of lives, by age alone.'],
  },
  Minds: {
    strategies: ['Kinds of mind', 1, 'How many different minds there are.'],
    strategy_bits: ['Variety of minds', 0, 'In bits. 1 more means twice as many kinds that are equally common.'],
    minds_changed: ['Minds changed', 1, 'How often a mind becomes another one, for each agent and step.'],
    median_mind_age: ['Age of minds', 1, 'For how many steps an agent has had its mind. Half have had it longer.'],
  },
};

export async function show(page) {
  const { runs: rows, readings, questions, experiments, made } = await data('worlds');
  const runs = rows.map(([a, t, e, n, large, b, mean, ...r]) => ({ a, t, e, n, b, mean, large: large.split(' '), r: { tokens: t, steps: n, ...Object.fromEntries(readings.map((k, i) => [k, r[i]])) } }));
  const waiting = runs.filter(r => r.e === 'asked' && !r.mean).length;
  if (!runs.length) {
    page.append(el('h1', {}, 'Atlas'), el('p', { class: 'lead' }, 'The new engine has only just begun. The first 1,000 worlds are being played, and they will stand here soon.'), el('p', {}, el('a', { href: '#/old-atlas' }, 'Worlds of the old engine')));
    return;
  }
  atlas(page, {
    lead: 'Each point is a world that was played. What it shows are means over the second half of its life, and not one moment. Open a world to watch it again: its number is all it takes.', runs, experiments, groups: GROUPS,
    columns: ['all_agents', 'links', 'core_2', 'way', 'dimension', 'life_kinds', 'cousin', 'lines'], x: 'lines', y: 'life_kinds', likes: 'gol.likes', link: a => `#/world/${a}`,
    rules: questions, answer: (r, k) => r.large[k],
    foot: el('span', {}, `A living world is read 16 times, evenly over the second half of its steps, and the Atlas shows the mean. Births, deaths and all else that is told for each step are counted in every step of that half.${waiting ? ` ${waiting.toLocaleString('en-US')} living worlds are still waiting to be played again for this. Until then they show their last step.` : ''} Read from the lab on ${made}. Press “Only living ones” to see also those that died or stood still, with their last reading. Worlds of the old engine stand in `, el('a', { href: '#/old-atlas' }, 'the old Atlas'), '.'),
  });
}
