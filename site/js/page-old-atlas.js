// The archive: every world that was played with the old engine, until 30 December 2026.
import { QUESTIONS, answer } from './law.js';
import { atlas } from './atlas-view.js';
import { data } from './dom.js';

// Each reading: its name, whether its axis starts out logarithmic, and what it says.
const GROUPS = {
  Size: {
    tokens: ['Tokens', 1, 'How many tokens the world has. They never change in number.'],
    steps: ['Steps played', 1, 'After how many steps the world was read.'],
    agents: ['Agents', 1, 'How many agents live at the end.'],
    agents_per_token: ['Agents per token', 0, 'Near 1: almost every agent holds a single token. Near 0: a few agents hold many.'],
    links: ['Links', 1, 'How many links there are at the end.'],
  },
  'Links and loops': {
    links_per_agent: ['Links per agent', 1, 'All links, shared out over all agents. A tree has just under 1.'],
    top_hub: ['Largest hub', 1, 'The most links one agent has, as a share of all agents. 1: it is linked with everyone.'],
    degree_tail: ['How rare hubs are', 0, 'How fast the number of agents falls with the number of their links, among the tenth with the most. Near 2 to 3: a few very large hubs. High: no large hubs.'],
    degree_spread: ['Spread of links', 1, 'How unequal agents are in their number of links. About 1 when links are handed out by chance, more when there are hubs.'],
    loops_per_agent: ['Loops per agent', 1, 'How many links are more than a tree would need, for each agent. 0: a tree, without any loop.'],
    in_core: ['Agents in loops', 0, 'The share of agents that are in a loop or between two loops. The others hang on branches.'],
    clustering: ['Clustering', 0, 'How often two neighbours of the same agent are neighbours too.'],
    agent_cut: ['Weakest agent', 0, 'The largest share of agents that is cut off when one single agent goes. Read only since 23 December 2026.'],
    link_cut: ['Weakest link', 0, 'The largest share of agents that is cut off when one single link goes. Read only since 23 December 2026.'],
  },
  'Shape and order': {
    distance: ['Typical distance', 1, 'How many links lie between two agents, on average.'],
    width: ['Width', 1, 'The longest way found from some agents drawn by chance.'],
    dimension: ['Dimension', 0, 'How the room around an agent grows with the distance: 1 for a line, 2 for a plane. Small worlds have no true dimension and read high.'],
    ratio: ['Clumping, world over twin', 1, 'How much links gather in some places and leave others, against a twin with the same number of links for everyone and otherwise chance. 1: no more than chance.'],
    order: ['Power of clumping', 0, 'Whether clumping still grows as one looks at larger and larger surroundings. 0 or less: order ends somewhere.'],
    centres_64: ['Centres', 1, 'How many places are richer in links than all their surroundings, seen from 64 steps by chance. One great core has a single one. Read only since 21 December 2026.'],
    levels: ['Levels', 0, 'How often agents can be joined into groups, and groups into larger groups, before too few are left.'],
    kinds_2: ['Kinds of neighbourhood', 1, 'How many different surroundings of two steps there are.'],
    shared: ['Order over all sizes', 0, 'How much one half of a region tells about its other half, added up over all sizes of region.'],
  },
  Life: {
    births: ['Births', 1, 'For each agent and step.'],
    conquests: ['Places won', 1, 'How often another mind moves in, for each agent and step. Only in laws where places are contested.'],
    links_made: ['Links made', 1, 'For each agent and step.'],
    links_cut: ['Links lost', 1, 'For each agent and step.'],
    moved: ['Tokens that change hands', 1, 'The share of all tokens in a step.'],
    culled: ['Tokens of dropped pieces', 1, 'The share of all tokens in a step that was in pieces cut off from the largest one. Only in laws where the largest piece lives on.'],
    median_age: ['Age of agents', 1, 'In steps. Half of the agents are older.'],
    gini: ['Inequality', 0, 'The Gini index of the tokens. 0: all have the same. 1: one has everything.'],
    richest: ['Share of the richest', 1, 'The share of all tokens that the richest agent holds.'],
    life_kinds: ['Kinds of lives', 1, 'Agents lead the same kind of life when their tokens, links and age are about the same: within the same doubling. Counted as if all kinds were equally common. Read only since 23 December 2026.'],
    wealth_kinds: ['Kinds of wealth', 0, 'As kinds of lives, by tokens alone. Read only since 23 December 2026.'],
    links_kinds: ['Kinds of links', 0, 'As kinds of lives, by the number of links alone. Read only since 23 December 2026.'],
    trade_rarer: ['The rarer trade', 0, 'The share of agents with the rarer of two trades. At most 0.5. Only in worlds with two trades.'],
    trade_mixed: ['Links between trades', 1, 'How many links join the two trades, over what blind mixing would give. Over 1: they seek each other. Under 1: each trade keeps to itself.'],
    age_kinds: ['Kinds of age', 0, 'As kinds of lives, by age alone. Read only since 23 December 2026.'],
  },
  Minds: {
    strategies: ['Kinds of mind', 1, 'How many minds give different answers.'],
    strategy_bits: ['Variety of minds', 0, 'In bits. 1 more means twice as many kinds that are equally common.'],
    kept_changes: ['Changes kept', 1, 'Changes in answers that are used, over changes in answers that never are. Under 1: selection throws changes out. Over 1: it takes them up.'],
    median_mind_age: ['Age of minds', 1, 'For how many steps an agent has had its mind. Half have had it longer.'],
  },
};
const COLUMNS = ['agents', 'links_per_agent', 'ratio', 'order', 'clustering', 'dimension', 'gini'];

export async function show(page) {
  const { runs, readings, made } = await data('atlas');
  atlas(page, {
    title: 'The old Atlas', lead: 'Worlds of the old engine. It was replaced on 30 December 2026. They can still be watched here, on the old page World.',
    runs: runs.map(([a, t, e, n, ...r]) => ({ a, t, e, n, r: { tokens: t, steps: n, ...Object.fromEntries(readings.map((k, i) => [k, r[i]])) } })),
    groups: GROUPS, columns: COLUMNS, x: 'links_per_agent', y: 'ratio', likes: 'gol2.likes', link: a => `#/old-world/${a}`,
    rules: QUESTIONS.map(([, , q, answers]) => [q, answers.map(([, t], v) => [String(v), t])]), answer: (r, k) => String(answer(r.a, QUESTIONS[k][0])),
    foot: `Read from the lab on ${made}. Press “Only living ones” to see also those that died or stood still, with their last reading.`,
  });
}
