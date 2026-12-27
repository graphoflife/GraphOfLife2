// All settings of all worlds in simple words, in one list. The engine plays them under the same names (engine/src/rules.rs).
// An address is a start, then what is different from it: B2,max_age=50,seed=3. One of our laws has a short one with nine digits.
// Which values a world has, and which of them matter there, the engine says itself.
import { el } from './dom.js';
import { DIGITS, MINDS, MORE, GAMES } from './law.js';
import { row, tip, meaning } from './rules.js';

export const STARTS = { law: 'one of our laws', B1: 'B1, large brains', B2: 'B2, small brains', 'gol-1': 'gol-1, before B1' };
const LAW = '321213222-g0-m3-u4';
const YES = [['off', 'no'], ['on', 'yes']];
const n = (...v) => v.map(x => [String(x), Number(x).toLocaleString('en-US')]);
/** A digit of our laws as a setting: the same question and options, under words. */
const digit = (letter, name, words, also) => {
  const [, question, options, about, does] = DIGITS.find(d => d[0] === letter);
  const own = words.map((w, k) => [w, options[k], does[k]]);
  return [name, `${letter}  ${question}`, also ? [also, ...own] : own, about];
};
const more = (key, name, label, values) => [name, label, values, MORE[key][1].replace(/ In an address this is the part .*$/, '')];
const FIRST = 'The first project';

/** The parts of a step. Each is played by one rule, of either project. */
const PARTS = ['How a step goes', [
  digit('C', 'contested', ['nothing', 'moves', 'links', 'places', 'food'], ['shares', 'places, by stakes in any shares', 'Everybody divides its tokens as it likes between its own place and those of its neighbours, and says how much of a stake is a revolt. This is the game of the first project. Its settings appear below.']),
  digit('B', 'births', ['enough', 'choice', 'win'], ['shares', 'whenever a parent gives enough', 'Everybody gives a child as many tokens as it likes, and says yes or no to each link of the child. Who gives nothing has none.']),
  digit('X', 'deaths', ['join_hands', 'one_heir', 'largest_piece', 'no_passage'], ['estate', 'as the settings below say', 'Age, the gap, broken-off pieces and what the dead leave each have a setting of their own.']),
  digit('L', 'links', ['stay', 'step_on', 'cut', 'step_on_and_cut', 'buy', 'buy_and_step_on', 'buy_and_cut', 'buy_step_on_and_cut'], ['lapse', 'links that nothing passed lapse', 'When and which ones, whether they cost something and whether agents look for new ones is said by the settings below.']),
  ['minds', 'Mind', [['brain', 'brain with real numbers', 'A neural net that looks at every neighbour and answers with numbers, so it can divide its tokens in any shares. Its size and what it sees are set below.'], ...MINDS.map((m, i) => [String(i), m, MORE.m[2][i]])], MORE.m[1]],
  ['round', 'What comes first', [['births_first', 'births', 'First the births, then the dead are cleared away. Then the contest, and again the dead.'], ['contest_first', 'the contest', 'First the contest, then the births, then links move. The dead are cleared away once, at the end.']], 'Both projects have births, a contest and deaths in every step. They only differ in the order.'],
]];

/** Groups of settings: name, title, values with a word for each and sometimes what it does, and what is meant. */
export const GROUPS = [
  ['Size', [
    ['total_tokens', 'Tokens', n(1000, 2000, 5000, 10000, 20000, 40000, 100000), 'All tokens there are. Large worlds play more slowly.'],
  ]],
  PARTS,
  ['The contest', [
    digit('D', 'winner', ['larger', 'lottery', 'coalition']),
    digit('F', 'lost', ['back', 'winner', 'ground', 'neighbours']),
    more('g', 'game_of_moves', 'Game on each link', Array.from({ length: 51 }, (_, i) => [String(i), GAMES[i] ? `${i}  ${GAMES[i]}` : String(i)])),
    more('h', 'home_counts', 'Home counts more', [['0', 'no'], ['1', 'yes']]),
    more('n', 'heads_count', 'A coalition counts heads', [['0', 'no, tokens'], ['1', 'yes']]),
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
  ['Food that runs downhill', [
    ['wear', 'Tokens wear off', [['3', '1 in 8 each step'], ['5', '1 in 32 each step'], ['6', '1 in 64 each step'], ['8', '1 in 256 each step']], 'Food is not eaten up for ever: in each step every token falls to the ground with this chance, and can be found again. What is not renewed is lost, so nobody can only sit on what it has.'],
    more('y', 'trades', 'Two trades', [['0', 'no, one food for all'], ['4', 'yes, 1 child in 16 changes'], ['6', 'yes, 1 child in 64 changes'], ['8', 'yes, 1 child in 256 changes'], ['63', 'yes, for ever']]),
    more('e', 'springs', 'Springs', [['0', 'none'], ['1', 'one'], ['8', '8'], ['64', '64']]),
    more('v', 'veins', 'Links grow with use, like veins', [['0', 'no'], ['1', 'yes']]),
  ]],
  ['Births', [
    digit('H', 'child_links', ['parent', 'handed_over', 'one_more', 'many', 'chosen']),
    more('b', 'two_parents', 'Two parents', [['0', 'no, one'], ['1', 'and any neighbour'], ['2', 'and the richest neighbour']]),
    more('c', 'least_child', 'The smallest child', [['0', 'one token'], ['5', '5 tokens'], ['10', '10 tokens'], ['20', '20 tokens']]),
    ['min_child', 'The smallest child', [['1', '1 token'], ['5', '5 tokens'], ['10', '10 tokens'], ['20', '20 tokens']], 'Who wants to give less than this has no child.'],
    ['child_floor', 'A child must also have', [['fixed', 'nothing more'], ['neighbours', 'as much as the middle neighbour']], 'With the second rule no child starts poorer than most agents around it.'],
    ['birth_links', 'Links to neighbours of the parent', n(0, 1, 2, 3, 5), 'A child is linked to its parent and to so many of the parent’s neighbours, drawn by chance. The parent’s brain can add more links. With 0 the brain alone decides.'],
    ['allow_handover', 'Parents hand links over', YES, 'The parent’s brain can give some of its own links to the child.'],
    ['mix_at_birth', 'Two parents', YES, 'A child’s brain is mixed from its parent’s and that of one of the parent’s neighbours.'],
    ['mix_mates', 'The second parent is', [['any', 'any neighbour'], ['parents', 'a neighbour with a living child']], 'Used only with two parents.'],
    ['mate_pays', 'The second parent pays too', YES, 'It gives the child as many tokens as the first one, as far as it can.'],
  ]],
  ['Death and tokens', [
    more('a', 'die_by_chance', 'Old age', [['0', 'no'], ['5', '1 in 32 dies in a step'], ['7', '1 in 128 dies in a step'], ['9', '1 in 512 dies in a step']]),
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
    digit('K', 'link_cost', ['room', 'locked', 'nothing']),
    digit('P', 'passes', ['nothing', 'tokens', 'signals', 'both']),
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
    more('u', 'mistakes', 'A copied mind changes', [['63', 'never'], ['2', 'one time in 4'], ['3', 'one time in 8'], ['4', 'one time in 16'], ['5', 'one time in 32'], ['6', 'one time in 64'], ['8', 'one time in 256']]),
    more('l', 'living_minds', 'Living minds change', [['0', 'no, only copies do'], ['6', '1 in 64 in a step'], ['8', '1 in 256 in a step'], ['10', '1 in 1,024 in a step']]),
    more('i', 'catch_minds', 'Losers catch the winner’s mind', [['0', 'no'], ['1', '1 time in 2'], ['3', '1 time in 8'], ['6', '1 time in 64']]),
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
  ['Start', [
    ['founders', 'Founders', [['0', 'one for every 4 tokens'], ...n(3, 32, 100, 1000)], 'How many agents the world starts with. They share the tokens.'],
    more('q', 'ring_links', 'Links at the start', [['0', '2, a ring'], ['4', '4'], ['10', '10']]),
    more('p', 'ring_moved', 'Shortcuts at the start', [['0', 'none'], ['20', '20 of 100 links'], ['100', 'all links by chance']]),
    ['rival', 'Every second founder has another mind', [['none', 'no'], ...MINDS.map((m, i) => [String(i), m])], 'Two kinds of minds start side by side. Which one spreads?'],
    ['n_nodes', 'Founders', [['0', 'one for every 100 tokens'], ...n(50, 200, 500, 1000)], 'How many agents the world starts with. They share the tokens.'],
    ['k_neighbors', 'Links of a founder', [['0', '4, more in large worlds'], ...n(4, 6, 10, 20)], 'The founders stand on a ring, and each is linked to so many of its nearest.'],
    ['rewire_p', 'Shortcuts on the ring', [['0', 'none'], ['0.05', '5 of 100 links'], ['0.2', '20 of 100 links'], ['0.5', 'half of the links'], ['1', 'all links']], 'So many links of the ring lead to somebody drawn by chance instead.'],
    ['extinction_threshold', 'A world is over with', [['0', 'nobody'], ['5', '5 agents'], ['20', '20 agents'], ['50', '50 agents']], 'With so few agents or fewer the world stops.'],
  ]],
  ['Trials', [
    ['trial', 'Another rule on trial', [['0', 'none'], ['1', 'a piece that breaks off is tied on again'], ['2', 'its tokens stay where it broke off'], ['3', 'a link that may not go makes its ends one'], ['4', 'who hangs on one link is taken in'], ['5', 'who stands in no triangle is taken in'], ['6', 'the same, and its neighbours join hands'],
      ['8', 'chance picks with whom, the mind how many'], ['9', 'pieces that break off live on'], ['10', 'the same, and who is alone meets a stranger'], ['11', 'the two trades are names only'], ['12', 'nobody has looks']], 'Rules that were tried in single experiments. Each goes only with some of the others. The branches A, C, H, I and Q on the page Research tree say what came of them.'],
    ['strangers_meet', 'Everybody meets anybody', [['0', 'no'], ...[16, 64, 256, 1024].map(v => [String(v), `with a chance of ${v} in 65,536`])], 'In each step every agent meets one other out of all with this chance, and the two are linked. It goes with trial 9.'],
    ['crumbs', 'Small pieces die', [['0', 'no'], ...[2, 8, 32].map(v => [String(v), `with ${v} agents or fewer`])], 'A piece that breaks off dies if it is that small. It goes with trial 9.'],
  ]],
];
export const SETTINGS = new Map(GROUPS.flatMap(g => g[1].map(s => [s[0], s])));

/** Rules of the first project that go together. Who chooses the first gets the others too, for without them there is no such world. */
const NO_REVOLT = { allow_revolutions: 'off', revolt_tokens: 'both' }, WHOLE = { allocation: 'full' };
const WITH = {
  'contest=lottery': NO_REVOLT, 'allow_revolutions=on': { contest: 'largest' }, 'allow_revolutions=off': { revolt_tokens: 'both' }, 'revolt_tokens=separate': { allow_revolutions: 'on', contest: 'largest' },
  'wealth_guard=heads': { allow_revolutions: 'on', contest: 'largest', ...WHOLE }, 'wealth_guard=limit': WHOLE, 'wealth_guard=level': WHOLE, 'pool=genotype': { tag_rate: '0', islands: 'off', ...WHOLE }, 'pool=family': { tag_rate: '0.05', islands: 'off', ...WHOLE },
  'pool=off': { tag_rate: '0' }, 'tag_rate=0': { pool: 'off' }, 'locks=on': { islands: 'off', ...WHOLE }, 'exchange_messages=off': { message_prepass: 'off' }, 'message_prepass=on': { exchange_messages: 'on' },
  'link_search=off': { link_steering: 'random', link_consent: 'mutual' }, 'mix_at_birth=off': { mix_mates: 'any', mate_pays: 'off' }, 'mix_mates=parents': { mix_at_birth: 'on' }, 'mate_pays=on': { mix_at_birth: 'on' }, 'max_age=0': { buy_life: 'off' },
  'allow_gifting=off': { sense_gifts: 'off' }, 'sense_gifts=on': { allow_gifting: 'on' }, 'link_upkeep=off': { upkeep_to: 'end' }, 'upkeep_to=estate': { link_upkeep: 'paid_or_used' },
  'brain_kind=binary': { hidden_activation: 'sigmoid', inherited_step: 'off', mutation_numbers: '0' }, 'inherited_step=on': { mutation_numbers: '0' }, 'islands=on': { mutate_on_replication: 'off', pool: 'off', tag_rate: '0', locks: 'off', mix_at_birth: 'off', mix_mates: 'any', mate_pays: 'off', ...WHOLE },
  'mutate_on_replication=on': { islands: 'off' }, 'islands_births=joined': { islands_mutation: 'island' }, 'islands_mutation=births': { islands_births: 'mutant' }, 'islands_mutation=split': {},
  'minds=brain': { hidden_layers: '16', message_amount: '8', message_prepass: 'off' },
  'game=off': { prune_after: 'reproduction', wealth_guard: 'off', pool: 'off', tag_rate: '0', islands: 'off', source: 'off', sink: 'off', locks: 'off', network: 'free', ...WHOLE }, 'game=on': { prune_after: 'blotto' },
  'network=fixed': { game: 'on', prune_after: 'never', link_cut: 'off', link_search: 'off', link_steering: 'random', link_consent: 'mutual', link_upkeep: 'off', upkeep_to: 'end', link_token: 'off', islands: 'off', max_age: '0', buy_life: 'off', allow_gifting: 'off', sense_gifts: 'off', mix_at_birth: 'off', mix_mates: 'any', mate_pays: 'off', source: 'off', sink: 'off', tokens_created_per_phase: '0' },
};
for (const v of ['weakest_first', 'strongest_first']) WITH[`allocation=${v}`] = { wealth_guard: 'off', pool: 'off', tag_rate: '0', islands: 'off', locks: 'off' };
for (const [k, v] of [['link_steering', 'looking'], ['link_consent', 'forced']]) WITH[`${k}=${v}`] = { link_search: 'walk' };
for (const [name, , values] of GROUPS.find(g => g[0] === 'Islands')[1].slice(1)) for (const [v] of values.slice(1)) WITH[`${name}=${v}`] = { ...WITH['islands=on'], ...WITH[`${name}=${v}`], islands: 'on' };

/** How to read the number of a world. */
export const numbered = () => tip('The number of a world', () => [...meaning('The number of a world', 'Every world has one number, and it says everything: the same number gives the same world on every computer. You need not learn it. The menus below write it for you, and the question mark beside each menu says where its value stands.', null),
  el('p', {}, el('b', {}, 'The first nine digits'), ' are the law: what is contested, who wins, where lost tokens go, what else passes, when a child is born, its links, who dies, how links move, what a link costs. A 5 in the first place, a 3 in the fifth, a 4 in the seventh and an 8 in the eighth stand for the rules of the first project.'),
  el('p', {}, el('b', {}, 'Small letters'), ' are our other settings: m the mind, u how often children change, t the tokens, s the seed.'),
  el('p', {}, el('b', {}, 'Capital letters'), ' are the settings of the first project in blocks: S the start, C the contest, B births, X deaths, L links, M minds, I islands. Behind each stand digits for its menus, then letters for its amounts. What has its usual value is left out.')]);

/** The same world with one setting changed. What must change with it is wished for too, and the engine leaves out what has no meaning any more. */
export function changed(address, is, name, value) {
  const at = k => is[k]?.[0], wish = { [name]: value, ...WITH[`${name}=${value}`] };
  if (name === 'tag_rate' && value !== '0') Object.assign(wish, { pool: 'family', islands: 'off', ...WHOLE });
  if (name === 'mutation_numbers' && value !== '0') Object.assign(wish, { inherited_step: 'off' }, at('brain_kind') === 'binary' && { brain_kind: 'float16' });
  if ((name === 'inherited_step' && value === 'on' || name === 'hidden_activation' && value === 'tanh') && at('brain_kind') === 'binary') wish.brain_kind = 'float16';
  if (name === 'buy_life' && value === 'on' && at('max_age') === '0') wish.max_age = '100';
  if (name === 'source' && value === 'node' && at('tokens_created_per_phase') === '0') wish.tokens_created_per_phase = '100';
  const will = k => wish[k] ?? at(k);
  if ((will('contest') === 'lottery' || will('allow_revolutions') === 'off') && will('wealth_guard') === 'heads') wish.wealth_guard = 'off';
  if (will('islands') === 'on' && will('islands_births') === 'joined') Object.assign(wish, { mix_at_birth: 'off', mix_mates: 'any', mate_pays: 'off' }, will('islands_mutation') === 'births' && { islands_mutation: 'island' });
  // Small minds answer fewer questions than a brain.
  if (will('minds') !== 'brain' && will('births') === 'shares') Object.assign(wish, { allow_handover: 'off', allow_gifting: 'off', sense_gifts: 'off', link_search: 'off', link_steering: 'random', link_consent: 'mutual', link_upkeep: 'off', upkeep_to: 'end', link_cut: 'off' });
  if (will('minds') !== 'brain' && will('contested') === 'shares') Object.assign(wish, WHOLE, { pool: 'off', tag_rate: '0', locks: 'off' });
  // Only what is another value now, and what this world will read.
  const parts = ['contested', 'births', 'deaths', 'links', 'minds', 'round'];
  const list = Object.entries(wish).filter(([k, v]) => k === name || is[k] && at(k) !== v);
  return `${address};${list.sort(([a], [b]) => parts.includes(b) - parts.includes(a)).map(([k, v]) => `${k}=${v}`).join(',')}`;
}

/** One setting changed by chance, from those that matter and do not make a world larger or slower. */
export function chance(address, is) {
  const slow = ['total_tokens', 'n_nodes', 'founders', 'allocation', 'hidden_layers', 'message_amount', 'extinction_threshold', 'tokens_created_per_phase', 'sink', 'random_decisions', 'network', 'game', 'trial', 'strangers_meet', 'crumbs', 'rival'];
  const names = [...SETTINGS.keys()].filter(k => !slow.includes(k) && is[k]?.[1] && !(k === 'minds' && is.round[0] === 'births_first'));
  const name = names[Math.floor(Math.random() * names.length)], other = SETTINGS.get(name)[2].filter(v => v[0] !== is[name][0]);
  return [changed(address, is, name, other[Math.floor(Math.random() * other.length)][0]), name];
}

/** The menus: where to start, then all settings in groups that can be opened. Only those that matter in this world are shown. */
export function menus(change) {
  let now = null, address = '';
  const start = el('select', { onchange: () => change(`${start.value === 'law' ? LAW : start.value};total_tokens=${now.is.total_tokens[0]},seed=${now.is.seed[0]}`) }, Object.entries(STARTS).map(([k, t]) => el('option', { value: k }, t)));
  const said = el('p', { class: 'note' });
  const groups = GROUPS.map(([title, list]) => {
    const many = el('span', { class: 'note' }), always = title === 'Size' || title === PARTS[0];
    const rows = list.map(([name, label, values, about]) => {
      const option = ([v, t]) => el('option', { value: v }, t);
      const ours = title === PARTS[0] && name !== 'round';
      const s = el('select', { onchange: () => change(changed(address, now.is, name, s.value)) },
        ours ? [el('optgroup', { label: FIRST }, option(values[0])), el('optgroup', { label: 'Ours' }, values.slice(1).map(option))] : values.map(option));
      const does = values.some(v => v[2]) && values.map(([v, t, d]) => [v, t, d ?? '']);
      const r = row(label, s, tip(label, () => [...meaning(label.replace(/^[A-Z] {2}/, ''), about, does ? does.map(([v, t, d]) => [v, '', `${t}. ${d}`]) : null, s.value), el('p', {}, 'In the number: ', now.is[name][3])]));
      return { name, r, set: () => {
        const [v, matters, differs] = now.is[name];
        if (![...s.options].some(o => o.value === v)) s.append(el('option', { value: v }, v));
        s.value = v;
        r.classList.toggle('changed', differs);
        r.hidden = !matters;
      } };
    });
    const inside = rows.map(r => r.r);
    const all = always ? el('div', { class: 'always' }, title !== 'Size' && el('h3', {}, title), ...inside) : el('details', {}, el('summary', {}, title, many), ...inside);
    return { all, set: () => {
      for (const r of rows) r.set();
      const k = rows.filter(r => now.is[r.name][2]).length;
      many.textContent = k ? ` ${k} changed` : '';
      all.hidden = rows.every(r => r.r.hidden);
    } };
  });
  return { all: [row('Begin with', start, tip('The start', () => meaning('The start', 'Every world is a start, and what is different from it. One of our laws: small minds, and all rules are ours. B1 and B2 are the two worlds from which the first project began its experiments. B1 is the plain algorithm. B2 has 13 settings changed, chosen so that worlds last. From each start you can reach any world.'))), said, ...groups.map(g => g.all)],
    get is() { return now?.is; },
    fill: (a, told) => {
      address = a; now = told;
      const law = /^\d/.test(now.start), k = Object.values(now.is).filter(v => v[2]).length;
      start.value = law ? 'law' : now.start;
      said.textContent = now.ours ? 'All rules are ours.' : k ? `${k} setting${k > 1 ? 's' : ''} changed from ${law ? `our law ${now.start.slice(0, 9)}` : now.start}.` : `This is ${now.start} itself.`;
      for (const g of groups) g.set();
    } };
}
