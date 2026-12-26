// The settings of the first Graph of Life in simple words. The engine plays them (engine/src/first), under the same names.
// Its worlds have an address of their own: a baseline, then what is different from it, as in B2,max_age=50,seed=3.
import { el } from './dom.js';
import { row, tip, meaning } from './rules.js';

export const BASES = { B1: 'B1, large brains', B2: 'B2, small brains and 13 more rules', 'gol-1': 'gol-1, before all baselines' };
const YES = [['off', 'no'], ['on', 'yes']];
const n = (...v) => v.map(x => [String(x), Number(x).toLocaleString('en-US')]);

/** Groups of settings: name, title, values with a word for each, and what is meant. */
export const GROUPS = [
  ['Size and start', [
    ['total_tokens', 'Tokens', n(1000, 2000, 5000, 10000, 20000, 40000, 100000), 'All tokens there are. Large worlds play more slowly.'],
    ['n_nodes', 'Founders', [['0', 'one for every 100 tokens'], ...n(50, 200, 500, 1000)], 'How many agents the world starts with. They share the tokens.'],
    ['k_neighbors', 'Links of a founder', [['0', '4, more in large worlds'], ...n(4, 6, 10, 20)], 'The founders stand on a ring, and each is linked to so many of its nearest.'],
    ['rewire_p', 'Shortcuts on the ring', [['0', 'none'], ['0.05', '5 of 100 links'], ['0.2', '20 of 100 links'], ['0.5', 'half of the links'], ['1', 'all links']], 'So many links of the ring lead to somebody drawn by chance instead.'],
    ['extinction_threshold', 'A world is over with', [['0', 'nobody'], ['5', '5 agents'], ['20', '20 agents'], ['50', '50 agents']], 'With so few agents or fewer the world stops.'],
  ]],
  ['The game', [
    ['game', 'Is there a game?', YES, 'In the game everybody stakes its tokens on its own place and on those of its neighbours. Who wins a place puts a copy of its brain there. Without the game there are only births and deaths.'],
    ['allocation', 'How tokens are staked', [['full', 'all at once'], ['weakest_first', 'one by one, all who have some'], ['strongest_first', 'one by one, the richest first']], 'One by one means: agents look at the board again before every token. That is much slower.'],
    ['contest', 'Who wins a place', [['largest', 'the largest stake'], ['lottery', 'a lottery']], 'In the lottery, twice the stake is twice the chance. Then there are no revolts.'],
    ['allow_revolutions', 'Revolts', YES, 'Brains can mark a part of a stake as a revolt. If the marked stakes of the small ones together are more than the largest stake, one of them wins the place.'],
    ['revolt_tokens', 'A marked token counts', [['both', 'as a stake and for the revolt'], ['separate', 'for the revolt only']], 'Whether a token can work for its owner and for the revolt at the same time.'],
    ['wealth_guard', 'A limit for the rich', [['off', 'none'], ['heads', 'a revolt counts heads'], ['limit', 'no stake above what the other has'], ['level', 'rich give to poor neighbours']], 'Three ways to keep the rich from winning everything. With the last one, one token passes over each link after a game, from the richer to the poorer.'],
    ['incumbency', 'A stake at home counts', [['1', 'once'], ['1.5', 'one and a half times'], ['2', 'twice'], ['4', 'four times']], 'Above one it is easier to keep a place than to take one.'],
    ['keep_home', 'Tokens that must stay home', [['0', 'none'], ['0.1', 'a tenth'], ['0.3', 'three tenths'], ['0.5', 'half']], 'This part of the tokens always defends the own place.'],
    ['pool', 'Stakes of relatives', [['off', 'count alone'], ['genotype', 'add up, for the same brain'], ['family', 'add up, for one family']], 'Relatives can win a place together. Who is of one family is said by a tag that children inherit.'],
    ['tag_rate', 'A new family begins', [['0', 'never'], ['0.05', '5 of 100 changed brains'], ['0.2', '20 of 100 changed brains'], ['1', 'every changed brain']], 'Used only if families add up their stakes.'],
    ['locks', 'Locks and keys', YES, 'Every brain carries a lock and a key, and both can change. An agent can stake only on places whose lock its key opens.'],
  ]],
  ['Births', [
    ['min_child', 'The smallest child', [['1', '1 token'], ['5', '5 tokens'], ['10', '10 tokens'], ['20', '20 tokens']], 'Who wants to give less than this has no child.'],
    ['child_floor', 'A child must also have', [['fixed', 'nothing more'], ['neighbours', 'as much as the middle neighbour']], 'With the second rule no child starts poorer than most agents around it.'],
    ['birth_links', 'Links to neighbours of the parent', n(0, 1, 2, 3, 5), 'A child is linked to its parent and to so many of the parent’s neighbours, drawn by chance. The parent’s brain can add more links. With 0 the brain alone decides.'],
    ['allow_handover', 'Parents hand links over', YES, 'The parent’s brain can give some of its own links to the child.'],
    ['mix_at_birth', 'Two parents', YES, 'A child’s brain is mixed from its parent’s and that of one of the parent’s neighbours.'],
    ['mix_mates', 'The second parent is', [['any', 'any neighbour'], ['parents', 'a neighbour with a living child']], 'Used only with two parents.'],
    ['mate_pays', 'The second parent pays too', YES, 'It gives the child as many tokens as the first one, as far as it can.'],
  ]],
  ['Death and tokens', [
    ['max_age', 'The oldest age', [['0', 'no limit'], ['20', '20 steps'], ['50', '50 steps'], ['100', '100 steps'], ['300', '300 steps']], 'At this age an agent dies, however rich it is.'],
    ['buy_life', 'The old can pay to live on', YES, 'One token for each step beyond the oldest age.'],
    ['redistribution', 'What the dead had goes to', [['uniform', 'anybody, by chance'], ['by_tokens', 'the rich, by what they have'], ['poorest', 'the poorest'], ['newborns', 'the newborn'], ['parents', 'the new parents'], ['children', 'their children'], ['local', 'their neighbours']], 'Tokens of the dead are never lost.'],
    ['mend_on_death', 'Neighbours of the dead join hands', YES, 'They are linked in a ring round the gap, so the network does not fall apart there.'],
    ['cull', 'Pieces that break off', [['largest', 'die, the largest lives on'], ['off', 'live on']], 'The first rule looks at the whole network at once. No agent could know it from where it stands.'],
    ['allow_gifting', 'Gifts', YES, 'Brains can give tokens to neighbours. A gift also keeps a link in use.'],
    ['tokens_created_per_phase', 'New tokens in each phase', n(0, 10, 100, 1000), 'With 0 the number of tokens never changes, unless agents pay to live.'],
    ['source', 'New tokens arrive', [['off', 'spread over all'], ['node', 'at one agent, a spring']], 'When the agent at the spring dies, its richest neighbour gets the spring.'],
    ['sink', 'Everybody pays to live', [['off', 'no'], ['agents', 'one token a step']], 'These tokens leave the world. It needs new ones, or it runs dry.'],
  ]],
  ['Links', [
    ['prune_after', 'Unused links are cut', [['blotto', 'after the game'], ['reproduction', 'after the births'], ['both', 'after both'], ['never', 'never']], 'A link is unused if no token went over it.'],
    ['inactive_window', 'Unused means', [['phase', 'in this phase'], ['iteration', 'in the last two phases']], 'A step has two phases, births and game.'],
    ['prune_needs', 'A link is cut only if', [['0', 'it is unused'], ['1', 'its ends also share a neighbour'], ['2', 'its ends also share 2 neighbours'], ['3', 'its ends also share 3 neighbours']], 'So a cut never tears the network apart.'],
    ['valence', 'The most links of an agent', [['0', 'no limit'], ...n(4, 6, 8, 16, 32)], 'Without a limit a few agents can become very large hubs.'],
    ['link_cut', 'Brains can cut links', [['off', 'no'], ['either', 'if one end wants it'], ['both', 'if both ends want it']], 'Besides the links that are cut because nobody used them.'],
    ['link_search', 'Agents look for strangers', [['off', 'no'], ['walk', 'by a scout, one step a turn'], ['jump', 'by a walk in one go'], ['reach', 'by a walk that costs nothing']], 'A walk goes from neighbour to neighbour. Each step costs a token, which stays where the walk goes. At its end two agents can be linked.'],
    ['link_steering', 'The walk is led by', [['random', 'chance'], ['looking', 'the brain']], 'Used only if agents look for strangers.'],
    ['link_consent', 'A new link needs', [['mutual', 'a yes from both'], ['forced', 'a yes from the searcher']], 'Used only if agents look for strangers.'],
    ['link_token', 'A link holds a token', YES, 'Who makes a link pays one token. It comes free when the link ends. So there can never be more links than tokens.'],
    ['link_upkeep', 'Links must be paid for', [['off', 'no'], ['paid_or_used', 'if they are not used'], ['paid_only', 'always']], 'Brains choose for which links they pay a token in each step. The others are cut.'],
    ['upkeep_to', 'That token goes to', [['end', 'the other end'], ['estate', 'anybody, like that of the dead']], 'Used only if links must be paid for.'],
    ['network', 'The network', [['free', 'changes'], ['fixed', 'never changes']], 'With the second, nobody is born or dies and no link moves. Only the game is left.'],
  ]],
  ['Brains and what they see', [
    ['brain_kind', 'Numbers in a brain', [['float', 'exact, 64 bits'], ['float16', 'coarse, 16 bits'], ['binary', 'only −1, 0 and 1']], 'A brain is a neural net. It looks at every neighbour in turn and at its own agent, and answers all questions: what to stake, whom to link, what to give a child.'],
    ['brain_bits', 'Steps on a scale', n(8, 16, 32), 'Only for brains of −1, 0 and 1. They see each amount as so many yes or no.'],
    ['hidden_layers', 'Layers of a brain', [['16', 'one, of 16'], ['32', 'one, of 32'], ['16-16', 'two, of 16'], ['50-45', 'two, of 50 and 45'], ['50-45-40-35-30', 'five, of 50 to 30']], 'Large brains take much more time.'],
    ['hidden_activation', 'How a unit answers', [['sigmoid', 'from 0 to 1'], ['tanh', 'from −1 to 1']], 'In deep brains the second passes changes on better.'],
    ['random_decisions', 'Brains are ignored', YES, 'All answers come from chance instead. A test: what looks the same with this rule was not done by the brains.'],
    ['exchange_messages', 'Messages', YES, 'Brains write numbers to each neighbour, which it reads next time.'],
    ['message_prepass', 'They write before they decide', YES, 'One more round of messages at the start of each phase. It takes twice the time.'],
    ['message_amount', 'Numbers in a message', n(1, 2, 4, 5, 8, 16, 30), 'More numbers can say more, and take more time.'],
    ['self_message', 'A message to oneself holds', [['own', 'what it wrote to itself'], ['largest', 'the largest it wrote to anybody']], 'An agent also writes to itself. That is its memory.'],
    ['random_input_amount', 'Random numbers it sees', n(0, 1, 2, 5, 10), 'They let one brain do different things in the same place.'],
    ['sense_time', 'Sees the time', YES, 'Which phase it is, and its own age.'],
    ['sense_last_game', 'Sees the last game', YES, 'Who took whose place, and what the two staked on each other.'],
    ['sense_gifts', 'Sees gifts', YES, 'What the two gave each other last time. Used only with gifts.'],
  ]],
  ['Mistakes in copies', [
    ['mutate_on_replication', 'A brain changes', [['off', 'at birth and after every game'], ['on', 'only when it is copied']], 'The second is how genes work.'],
    ['mutation_probability', 'How often', [['0', 'never'], ['0.05', '5 of 100 times'], ['0.2', '20 of 100 times'], ['0.5', 'half of the times'], ['1', 'always']], 'The chance that a brain changes at all.'],
    ['mutation_sparsity', 'How many of its numbers', [['0', 'none'], ['0.01', '1 of 100'], ['0.1', '10 of 100'], ['0.3', '30 of 100']], 'If it changes, so many of its numbers do.'],
    ['mutation_noise_std', 'How much', n(0, 0.05, 0.1, 0.2, 0.4), 'The size of a change, beside the size of a usual number in a new brain.'],
    ['mutation_numbers', 'Or exactly so many numbers', [['0', 'no, a part of all'], ...n(1, 10, 30, 100)], 'Instead of a part of all numbers.'],
    ['inherited_step', 'How many is inherited too', YES, 'Each brain carries how many of its numbers change. That doubles or halves with every change, so it can evolve.'],
  ]],
  ['Islands', [
    ['islands', 'Islands', YES, 'An agent can live on several linked places at once, with one brain for all.'],
    ['islands_births', 'A child', [['joined', 'joins the island'], ['mutant', 'leaves it if its brain changed'], ['always', 'always leaves it']], 'Who leaves begins an island of its own.'],
    ['islands_stakes', 'Stakes of one island', [['summed', 'add up'], ['alone', 'count alone']], 'On one place.'],
    ['islands_tokens', 'Tokens belong to', [['node', 'the place'], ['island', 'the whole island']], 'The whole island can stake all its tokens at one border.'],
    ['islands_keeps', 'If an island is cut in two, it stays', [['nodes', 'the part with more places'], ['tokens', 'the part with more tokens']], 'The other part becomes an island of its own.'],
    ['islands_split', 'The brain of the other part', [['changed', 'always changes'], ['chance', 'changes now and then']], 'As often as other brains do.'],
    ['islands_mutation', 'When else brains change', [['island', 'after a game, the whole island'], ['node', 'after a game, one place, which leaves'], ['births', 'only at births'], ['split', 'only when an island is cut']], 'All places of an island always have the same brain.'],
  ]],
];
export const SETTINGS = new Map(GROUPS.flatMap(g => g[1].map(s => [s[0], s])));

/** What the baselines have. `node tests/first.mjs` compares this with the engine. */
const FROZEN = {
  total_tokens: '10000', n_nodes: '0', k_neighbors: '0', rewire_p: '0.2', extinction_threshold: '20', game: 'on', allocation: 'full', contest: 'largest', allow_revolutions: 'on', revolt_tokens: 'both', wealth_guard: 'off',
  incumbency: '1', keep_home: '0', pool: 'off', tag_rate: '0', locks: 'off', min_child: '1', child_floor: 'fixed', birth_links: '0', allow_handover: 'on', mix_at_birth: 'off', mix_mates: 'any', mate_pays: 'off', max_age: '0', buy_life: 'off',
  redistribution: 'uniform', mend_on_death: 'off', cull: 'largest', allow_gifting: 'off', tokens_created_per_phase: '0', source: 'off', sink: 'off', prune_after: 'blotto', inactive_window: 'phase', prune_needs: '0', valence: '0', link_cut: 'off',
  link_search: 'off', link_steering: 'random', link_consent: 'mutual', link_token: 'off', link_upkeep: 'off', upkeep_to: 'end', network: 'free', brain_kind: 'float', brain_bits: '16', hidden_layers: '50-45-40-35-30', hidden_activation: 'sigmoid',
  random_decisions: 'off', exchange_messages: 'on', message_prepass: 'on', message_amount: '5', self_message: 'own', random_input_amount: '5', sense_time: 'off', sense_last_game: 'off', sense_gifts: 'off', mutate_on_replication: 'off',
  mutation_probability: '0.5', mutation_sparsity: '0.1', mutation_noise_std: '0.2', mutation_numbers: '0', inherited_step: 'off', islands: 'off', islands_births: 'joined', islands_stakes: 'summed', islands_tokens: 'node', islands_keeps: 'nodes',
  islands_split: 'changed', islands_mutation: 'island',
};
const B1 = { ...FROZEN, brain_kind: 'float16', message_amount: '30', mutation_probability: '0.2' };
export const HAVE = { 'gol-1': FROZEN, B1, B2: { ...B1, hidden_layers: '16', message_amount: '8', message_prepass: 'off', allow_handover: 'off', mutate_on_replication: 'on', incumbency: '1.5', birth_links: '2', mend_on_death: 'on', prune_needs: '2', valence: '8', keep_home: '0.3', max_age: '100', min_child: '10' } };

/** Rules that go together. Who chooses the first gets the others too, for without them there is no such world. */
const NO_REVOLT = { allow_revolutions: 'off', revolt_tokens: 'both' }, WHOLE = { allocation: 'full' };
const WITH = {
  'contest=lottery': NO_REVOLT, 'allow_revolutions=on': { contest: 'largest' }, 'allow_revolutions=off': { revolt_tokens: 'both' }, 'revolt_tokens=separate': { allow_revolutions: 'on', contest: 'largest' },
  'wealth_guard=heads': { allow_revolutions: 'on', contest: 'largest', ...WHOLE }, 'wealth_guard=limit': WHOLE, 'wealth_guard=level': WHOLE, 'pool=genotype': { tag_rate: '0', islands: 'off', ...WHOLE }, 'pool=family': { tag_rate: '0.05', islands: 'off', ...WHOLE },
  'pool=off': { tag_rate: '0' }, 'tag_rate=0': { pool: 'off' }, 'locks=on': { islands: 'off', ...WHOLE }, 'exchange_messages=off': { message_prepass: 'off' }, 'message_prepass=on': { exchange_messages: 'on' },
  'link_search=off': { link_steering: 'random', link_consent: 'mutual' }, 'mix_at_birth=off': { mix_mates: 'any', mate_pays: 'off' }, 'mix_mates=parents': { mix_at_birth: 'on' }, 'mate_pays=on': { mix_at_birth: 'on' }, 'max_age=0': { buy_life: 'off' },
  'allow_gifting=off': { sense_gifts: 'off' }, 'sense_gifts=on': { allow_gifting: 'on' }, 'link_upkeep=off': { upkeep_to: 'end' }, 'upkeep_to=estate': { link_upkeep: 'paid_or_used' },
  'brain_kind=binary': { hidden_activation: 'sigmoid', inherited_step: 'off', mutation_numbers: '0' }, 'inherited_step=on': { mutation_numbers: '0' }, 'islands=on': { mutate_on_replication: 'off', pool: 'off', tag_rate: '0', locks: 'off', mix_at_birth: 'off', mix_mates: 'any', mate_pays: 'off', ...WHOLE },
  'mutate_on_replication=on': { islands: 'off' }, 'islands_births=joined': { islands_mutation: 'island' }, 'islands_mutation=births': { islands_births: 'mutant' }, 'islands_mutation=split': {},
  'game=off': { prune_after: 'reproduction', wealth_guard: 'off', pool: 'off', tag_rate: '0', islands: 'off', source: 'off', sink: 'off', locks: 'off', network: 'free', ...WHOLE }, 'game=on': { prune_after: 'blotto' },
  'network=fixed': { game: 'on', prune_after: 'never', link_cut: 'off', link_search: 'off', link_steering: 'random', link_consent: 'mutual', link_upkeep: 'off', upkeep_to: 'end', link_token: 'off', islands: 'off', max_age: '0', buy_life: 'off', allow_gifting: 'off', sense_gifts: 'off', mix_at_birth: 'off', mix_mates: 'any', mate_pays: 'off', source: 'off', sink: 'off', tokens_created_per_phase: '0' },
};
for (const v of ['weakest_first', 'strongest_first']) WITH[`allocation=${v}`] = { wealth_guard: 'off', pool: 'off', tag_rate: '0', islands: 'off', locks: 'off' };
for (const [k, v] of [['link_steering', 'looking'], ['link_consent', 'forced']]) WITH[`${k}=${v}`] = { link_search: 'walk' };
for (const [name, , values] of GROUPS.find(g => g[0] === 'Islands')[1].slice(1)) for (const [v] of values.slice(1)) WITH[`${name}=${v}`] = { ...WITH['islands=on'], ...WITH[`${name}=${v}`], islands: 'on' };

export const isFirst = address => /^(gol-1|B1|B2)(,|\s|$)/.test(address || '');

export function parseFirst(address) {
  const [base, ...rest] = address.trim().split(/[,\s]+/);
  const a = { base, seed: 1, is: { ...HAVE[base] } };
  for (const w of rest) { const k = w.indexOf('='), name = w.slice(0, k), v = w.slice(k + 1); if (name === 'seed') a.seed = +v; else { a.is[name] = v; if (name.startsWith('islands_')) a.is.islands = 'on'; } }
  return a;
}
/** Only what differs from the baseline is written down. */
export const textFirst = a => [a.base, ...different(a).map(k => `${k}=${a.is[k]}`), `seed=${a.seed}`].join(',');
export const different = a => Object.keys(a.is).filter(k => a.is[k] !== HAVE[a.base][k] && !(k.startsWith('islands_') && a.is.islands !== 'on'));
/** The same world with one setting changed, and what must change with it. */
export function changed(a, name, value) {
  const is = { ...a.is, [name]: value, ...WITH[`${name}=${value}`] };
  if (name === 'tag_rate' && value !== '0') Object.assign(is, { pool: 'family', islands: 'off', ...WHOLE });
  if (name === 'mutation_numbers' && value !== '0') Object.assign(is, { inherited_step: 'off', brain_kind: is.brain_kind === 'binary' ? 'float16' : is.brain_kind });
  if ((name === 'inherited_step' && value === 'on' || name === 'hidden_activation' && value === 'tanh') && is.brain_kind === 'binary') is.brain_kind = 'float16';
  if (name === 'buy_life' && value === 'on' && is.max_age === '0') is.max_age = '100';
  if (name === 'source' && value === 'node' && is.tokens_created_per_phase === '0') is.tokens_created_per_phase = '100';
  if (is.contest === 'lottery' && is.wealth_guard === 'heads' || is.allow_revolutions === 'off' && is.wealth_guard === 'heads') is.wealth_guard = 'off';
  if (is.islands === 'on' && is.islands_births === 'joined') Object.assign(is, { mix_at_birth: 'off', mix_mates: 'any', mate_pays: 'off', islands_mutation: is.islands_mutation === 'births' ? 'island' : is.islands_mutation });
  return { ...a, is };
}
/** One setting changed by chance, from those that do not make a world larger or slower. */
export function chance(a) {
  const names = [...SETTINGS.keys()].filter(k => !['total_tokens', 'n_nodes', 'allocation', 'hidden_layers', 'message_amount', 'extinction_threshold', 'tokens_created_per_phase', 'sink', 'random_decisions', 'network', 'game'].includes(k) && !(k.startsWith('islands_') && a.is.islands !== 'on'));
  const name = names[Math.floor(Math.random() * names.length)], other = SETTINGS.get(name)[2].filter(v => v[0] !== a.is[name]);
  return [changed(a, name, other[Math.floor(Math.random() * other.length)][0]), name];
}

/** The menus: which baseline, then all settings in groups that can be opened. */
export function firstMenus(change) {
  let now = null;
  const base = el('select', { onchange: () => change(`${base.value},total_tokens=${now.is.total_tokens},seed=${now.seed}`) }, Object.entries(BASES).map(([k, t]) => el('option', { value: k }, t)));
  const said = el('p', { class: 'note' });
  const groups = GROUPS.map(([title, list]) => {
    const many = el('span', { class: 'note' });
    const rows = list.map(([name, label, values, about]) => {
      const s = el('select', { onchange: () => change(textFirst(changed(now, name, s.value))) }, values.map(([v, t]) => el('option', { value: v }, t)));
      const r = row(label, s, tip(label, () => [...meaning(label, about), el('p', {}, 'In an address: ', el('code', {}, `${name}=${s.value}`))]));
      return { name, r, set: () => {
        const v = now.is[name];
        if (![...s.options].some(o => o.value === v)) s.append(el('option', { value: v }, v));
        s.value = v;
        r.classList.toggle('changed', different(now).includes(name));
        r.hidden = name.startsWith('islands_') && now.is.islands !== 'on';
      } };
    });
    return { all: el('details', {}, el('summary', {}, title, many), rows.map(r => r.r)), set: () => {
      for (const r of rows) r.set();
      const k = different(now).filter(d => rows.some(r => r.name === d)).length;
      many.textContent = k ? ` ${k} changed` : '';
    } };
  });
  groups[1].all.open = true;
  return { all: [row('Begin with', base, tip('Baselines', () => meaning('Baselines', 'The first project began every experiment with one of these worlds, and changed a few settings. B1 is the plain algorithm. B2 has 13 settings changed, chosen so that worlds last longer.'))), said, ...groups.map(g => g.all)],
    fill: address => {
      now = parseFirst(address);
      base.value = now.base;
      const k = different(now).filter(d => d !== 'total_tokens').length;
      said.textContent = k ? `${k} setting${k > 1 ? 's' : ''} changed from ${now.base}.` : `This is ${now.base} itself.`;
      for (const g of groups) g.set();
    } };
}
