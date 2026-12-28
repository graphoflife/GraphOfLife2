// All settings of all worlds in simple words, in one list. The engine plays them under the same names (engine/src/names.rs).
// Which values a world has, which of them matter there, and how they stand in its number, the engine says itself.
import { el } from './dom.js';
import { QUESTIONS, MINDS, GAMES } from './law.js';
import { row, tip, meaning } from './rules.js';

/** Worlds to begin with. From each one every other world can be reached. */
export const STARTS = [
  ['C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1', 'Small minds on a cut network'], ['B2', 'Small brains, every gap is closed'], ['B1', 'Large brains that send messages'], ['gol-1', 'Large brains that always change'],
  ['C1F1P0-B1H3-X2-L0K1-M2-T4096-S2', 'Rock, paper, scissors on links'], ['C4e8v1F2P3-B1H3-X0-L5K0-M3-T4096-S2', 'Food in rivers'], ['C4w7y6F3P2-B0H4-X3-L0K0-M3-T4096-S1', 'Two trades that feed each other'], ['C0P3-B0H3-X0-L1K0-M2-T4096-S1', 'No contest at all'],
];
const YES = [['off', 'no'], ['on', 'yes']];
const n = (...v) => v.map(x => [String(x), Number(x).toLocaleString('en-US')]);
/** What is alike stands side by side in the menu, whatever its place in the number. */
const beside = answers => { const last = answers.find(a => a[0] === 'shares'), k = answers.findIndex(a => a[0] === 'places' || a[0] === 'choice'); return last ? [...answers.slice(0, k + 1), last, ...answers.slice(k + 1).filter(a => a !== last)] : answers; };
const question = letter => { const [, name, label, answers, about] = QUESTIONS.find(q => q[0] === letter); return [name, label, beside(answers), about]; };
const LAW = 'The rules of a step';

/** Groups of settings: name, title, values with a word for each and sometimes what it does, and what is meant. */
export const GROUPS = [
  ['Size', [
    ['total_tokens', 'Tokens', n(1000, 2000, 4096, 5000, 10000, 16384, 20000, 40000, 65536, 100000), 'All tokens there are. Large worlds play more slowly.'],
  ]],
  [LAW, [
    ...[...'CDFPBHXLK'].map(question),
    ['minds', 'What does a mind know?', [...MINDS.map(([m, does], i) => [String(i), m, does]), ['brain', 'brain with real numbers', 'A neural net that looks at every neighbour and answers with numbers, so it can divide its tokens in any shares. Its size and what it sees are set below.']], 'A mind is a list of answers, one for each situation it can tell apart. Nobody trains it. It is copied, now and then with a mistake, and what survives, survives.'],
    ['round', 'What comes first?', [['contest_first', 'the contest', 'First the contest, then the births, then links move. The dead are cleared away once, at the end.'], ['births_first', 'births', 'First the births, then the dead are cleared away. Then the contest, and again the dead.'], ['births_only', 'only births, without a contest', 'The second half of the step is left out. Only where nothing is contested.']], 'The order within one step.'],
  ]],
  ['The contest', [
    ['incumbency', 'A stake at home counts', [['1', 'once'], ['1.5', 'one and a half times'], ['2', 'twice'], ['4', 'four times']], 'Only where places are contested. Above one it is easier to keep a place than to take one.'],
    ['keep_home', 'Tokens that must stay home', [['0', 'none'], ['0.1', 'a tenth'], ['0.3', 'three tenths'], ['0.5', 'half']], 'Only where places are contested. This part of the tokens always defends the own place.'],
    ['wealth_guard', 'A limit for the rich', [['off', 'none'], ['heads', 'a coalition counts heads'], ['limit', 'no stake above what the other has'], ['level', 'rich give to poor neighbours']], 'Three ways to keep the rich from winning everything. Heads: in a coalition everybody counts one, whatever they stake, and so does the largest stake. So two who join take a place from anybody. The other two are only for stakes of any size. With the last one, one token passes over each link after the contest, from the richer to the poorer.'],
    ['revolt_tokens', 'A token for a coalition counts', [['both', 'as a stake too'], ['separate', 'for the coalition only']], 'Whether a token can work for its owner and for the coalition at the same time.'],
    ['allocation', 'How tokens are staked', [['full', 'all at once'], ['weakest_first', 'one by one, all who have some'], ['strongest_first', 'one by one, the richest first']], 'One by one means: agents look at the board again before every token. That is much slower.'],
    ['pool', 'Stakes of relatives', [['off', 'count alone'], ['genotype', 'add up, for the same brain'], ['family', 'add up, for one family']], 'Relatives can win a place together. Who is of one family is said by a tag that children inherit.'],
    ['tag_rate', 'A new family begins', [['0', 'never'], ['0.05', '5 of 100 changed brains'], ['0.2', '20 of 100 changed brains'], ['1', 'every changed brain']], 'Used only if families add up their stakes.'],
    ['locks', 'Locks and keys', YES, 'Every brain carries a lock and a key, and both can change. An agent can stake only on places whose lock its key opens.'],
    ['game_of_moves', 'Game on each link', Array.from({ length: 51 }, (_, i) => [String(i), GAMES[i] ? `${i}  ${GAMES[i]}` : String(i)]), 'Used only if links are contested by a small game. There are 51 different games of who beats whom: 2 with two moves, 7 with three and 42 with four. Number 8 is rock, paper, scissors. The page Learn shows the table of the one you chose.'],
  ]],
  ['Food that runs downhill', [
    ['wear', 'Tokens wear off', [['3', '1 in 8 each step'], ['5', '1 in 32 each step'], ['6', '1 in 64 each step'], ['7', '1 in 128 each step'], ['8', '1 in 256 each step']], 'In each step every token that somebody holds falls to the ground with this chance and is food again. So nobody can only sit on what it has.'],
    ['trades', 'Two trades', [['0', 'no, one food for all'], ['4', 'yes, 1 child in 16 changes'], ['6', 'yes, 1 child in 64 changes'], ['8', 'yes, 1 child in 256 changes'], ['63', 'yes, for ever']], 'Every agent has one of two trades, and there are two kinds of food. What wears off one trade is food for the other trade only. So each needs what only the other one leaves, and neither can live alone. A child has the trade of its parent, and now and then the other one. The colour Trades shows who has which.'],
    ['springs', 'Springs', [['0', 'none'], ['1', 'one'], ['8', '8'], ['64', '64']], 'All that wears off, anywhere, comes up again at a few places, as rain feeds springs.'],
    ['veins', 'Links grow with use, like veins', YES, 'A link carries as many tokens as it is wide. One that is full grows wider, one that is not grows narrower. The picture shows wide links thicker. Slime moulds find short ways like this.'],
  ]],
  ['Births', [
    ['two_parents', 'Two parents', [['no', 'no, one'], ['any', 'and any neighbour'], ['richest', 'and the richest neighbour'], ['parents', 'and a neighbour with a living child']], 'The mind of a child is mixed from two: its parent’s and that of one of the parent’s neighbours. The richest goes only with births that are not of any number of tokens, the last one only with those.'],
    ['least_child', 'The smallest child', [['1', '1 token'], ['5', '5 tokens'], ['10', '10 tokens'], ['20', '20 tokens']], 'A child is born with at least so many tokens. Who has no more than that, or wants to give less, has no child.'],
    ['parent_keeps', 'A parent keeps a token', YES, 'Then no parent can give away all it has and die of it.'],
    ['child_floor', 'A child must also have', [['fixed', 'nothing more'], ['neighbours', 'as much as the middle neighbour']], 'With the second rule no child starts poorer than most agents around it.'],
    ['allow_handover', 'Can the parent give its links away?', [['off', 'no, it only copies them'], ['on', 'yes, it copies or gives away each']], 'The parent’s brain is asked about each of its neighbours. It can always copy a link: then parent and child are both linked to that neighbour. With yes it is asked a second question for each: whether to give the link away. Then the child has it and the parent does not any more. If it says yes to both, the link is given away.'],
    ['birth_links', 'Links the child gets by chance', [['0', 'none, the brain alone chooses'], ['1', 'its parent and 1 neighbour of it'], ['2', 'its parent and 2 neighbours of it'], ['3', 'its parent and 3 neighbours of it'], ['5', 'its parent and 5 neighbours of it']], 'Nobody chooses these. The child is linked to its parent for certain, and to so many of the parent’s neighbours, drawn by chance. After that the parent’s brain can add more. With none the brain chooses every link, also whether the child is linked to the parent itself.'],
    ['mate_pays', 'The second parent pays too', YES, 'It gives the child as many tokens as the first one, as far as it can.'],
  ]],
  ['Death and tokens', [
    ['die_by_chance', 'Dying by chance', [['0', 'no'], ['5', '1 in 32 dies in a step'], ['7', '1 in 128 dies in a step'], ['9', '1 in 512 dies in a step']], 'Every agent dies with this chance in each step, however rich it is. Its neighbours share its tokens. Without this only those die who have no token left.'],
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
    ['prune_after', 'Unused links are cut', [['contest', 'after the contest'], ['births', 'after the births'], ['both', 'after both'], ['never', 'never']], 'A link is unused if no token went over it.'],
    ['inactive_window', 'Unused means', [['phase', 'in this phase'], ['iteration', 'in the last two phases']], 'A step has two phases, births and contest.'],
    ['prune_needs', 'A link is cut only if', [['0', 'it is unused'], ['1', 'its ends also share a neighbour'], ['2', 'its ends also share 2 neighbours'], ['3', 'its ends also share 3 neighbours']], 'So a cut never tears the network apart.'],
    ['valence', 'The most links of an agent', [['0', 'no limit'], ...n(4, 6, 8, 16, 32)], 'Without a limit a few agents can become very large hubs.'],
    ['link_cut', 'Brains can cut links', [['off', 'no'], ['either', 'if one end wants it'], ['both', 'if both ends want it']], 'Besides the links that are cut because nobody used them.'],
    ['link_search', 'Agents look for strangers', [['off', 'no'], ['walk', 'by a scout, one step a turn'], ['jump', 'by a walk in one go'], ['reach', 'by a walk that costs nothing']], 'A walk goes from neighbour to neighbour. Each step costs a token, which stays where the walk goes. At its end two agents can be linked.'],
    ['link_steering', 'The walk is led by', [['random', 'chance'], ['looking', 'the brain']], 'Used only if agents look for strangers.'],
    ['link_consent', 'A new link needs', [['mutual', 'a yes from both'], ['forced', 'a yes from the searcher']], 'Used only if agents look for strangers.'],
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
    ['mistakes', 'A copied mind changes', [['63', 'never'], ['2', 'one time in 4'], ['3', 'one time in 8'], ['4', 'one time in 16'], ['5', 'one time in 32'], ['6', 'one time in 64'], ['8', 'one time in 256']], 'How often a copied mind differs from the one it was copied from. This is the only source of anything new.'],
    ['living_minds', 'Living minds change', [['0', 'no, only copies do'], ['6', '1 in 64 in a step'], ['8', '1 in 256 in a step'], ['10', '1 in 1,024 in a step']], 'The mind of a living agent changes in one point with this chance in each step.'],
    ['catch_minds', 'Losers catch the winner’s mind', [['0', 'no'], ['1', '1 time in 2'], ['3', '1 time in 8'], ['6', '1 time in 64']], 'Only where links are contested. Who loses takes over the mind of the one it lost most to, with this chance. So a mind can spread and nobody has to die.'],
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
    ['founders', 'Founders', [['1:4', 'one for every 4 tokens'], ['1:100', 'one for every 100 tokens'], ...n(3, 32, 100, 1000)], 'How many agents the world starts with. They share the tokens.'],
    ['ring_links', 'Links at the start', n(2, 4, 6, 10, 20), 'The founders stand on a ring, and each is linked to so many of its nearest, half of them on each side.'],
    ['ring_moved', 'Shortcuts at the start', [['0', 'none'], ['5', '5 of 100 links'], ['20', '20 of 100 links'], ['50', 'half of the links'], ['100', 'all links']], 'So many links of the ring lead to a founder drawn by chance instead.'],
    ['rival', 'Every second founder has another mind', [['none', 'no'], ...MINDS.map((m, i) => [String(i), m[0]])], 'Two kinds of minds start side by side. Which one spreads?'],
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

/** Settings that go together. Who chooses the first gets the others too, for without them there is no such world. */
const FULL = { allocation: 'full' }, ALONE = { pool: 'off', tag_rate: '0', locks: 'off' }, ONE = { two_parents: 'no', mate_pays: 'off' };
const WHOLE = { round: 'births_first', contested: 'shares', births: 'shares', links: 'lapse', deaths: 'estate' };
const WITH = {
  'winner=larger': { revolt_tokens: 'both' }, 'winner=lottery': { revolt_tokens: 'both' }, 'revolt_tokens=separate': { winner: 'coalition' },
  'wealth_guard=heads': { winner: 'coalition', ...FULL }, 'wealth_guard=limit': FULL, 'wealth_guard=level': FULL, 'pool=genotype': { tag_rate: '0', islands: 'off', ...FULL }, 'pool=family': { tag_rate: '0.05', islands: 'off', ...FULL },
  'pool=off': { tag_rate: '0' }, 'tag_rate=0': { pool: 'off' }, 'locks=on': { islands: 'off', ...FULL }, 'exchange_messages=off': { message_prepass: 'off' }, 'message_prepass=on': { exchange_messages: 'on' },
  'link_search=off': { link_steering: 'random', link_consent: 'mutual' }, 'two_parents=no': { mate_pays: 'off' }, 'max_age=0': { buy_life: 'off' },
  'allow_gifting=off': { sense_gifts: 'off' }, 'sense_gifts=on': { allow_gifting: 'on' }, 'link_upkeep=off': { upkeep_to: 'end' }, 'upkeep_to=estate': { link_upkeep: 'paid_or_used' },
  'brain_kind=binary': { hidden_activation: 'sigmoid', inherited_step: 'off', mutation_numbers: '0' }, 'inherited_step=on': { mutation_numbers: '0' }, 'islands=on': { mutate_on_replication: 'off', ...ALONE, ...ONE, ...FULL },
  'mutate_on_replication=on': { islands: 'off' }, 'islands_births=joined': { islands_mutation: 'island' }, 'islands_mutation=births': { islands_births: 'mutant' }, 'islands_mutation=split': {},
  'link_cost=held': WHOLE, 'round=births_only': { ...WHOLE, round: 'births_only', contested: 'nothing', prune_after: 'births', islands: 'off', source: 'off', sink: 'off', network: 'free' },
  'network=fixed': { prune_after: 'never', link_cut: 'off', link_search: 'off', link_steering: 'random', link_consent: 'mutual', link_upkeep: 'off', upkeep_to: 'end', link_cost: 'nothing', islands: 'off', max_age: '0', buy_life: 'off', allow_gifting: 'off', sense_gifts: 'off', ...ONE, source: 'off', sink: 'off', tokens_created_per_phase: '0' },
};
for (const v of ['weakest_first', 'strongest_first']) WITH[`allocation=${v}`] = { wealth_guard: 'off', islands: 'off', ...ALONE };
for (const [k, v] of [['link_steering', 'looking'], ['link_consent', 'forced']]) WITH[`${k}=${v}`] = { link_search: 'walk' };
for (const [name, , values] of GROUPS.find(g => g[0] === 'Islands')[1].slice(1)) for (const [v] of values.slice(1)) WITH[`${name}=${v}`] = { ...WITH['islands=on'], ...WITH[`${name}=${v}`], islands: 'on' };

/** How to read the number of a world. */
export const numbered = () => tip('The number of a world', () => [...meaning('The number of a world', 'Every world has one number, and it says everything: the same number gives the same world on every computer. You need not learn it. The menus below write it for you, and the question mark beside each menu says where its value stands.', null),
  el('p', {}, el('b', {}, 'A capital letter'), ' asks a question, and the digit behind it is the answer. C3 means: what is contested? Answer number 3, places by equal stakes. '),
  el('p', {}, el('b', {}, 'Small letters'), ' behind a capital say more about it. C3i1.5 means: and a stake at home counts one and a half times. What has its usual value is left out.'),
  el('p', {}, 'The letters are ', ...QUESTIONS.map(q => `${q[0]} ${q[2].replace('?', '').replace(/^./, c => c.toLowerCase())}, `), 'M what a mind knows, R what comes first and how the world starts, I islands, T the tokens and S the seed, which is the luck of this world. All settings are written this way.')]);

/** The same world with one setting changed. What must change with it is wished for too, and the engine leaves out what has no meaning any more. */
export function changed(address, is, name, value) {
  const at = k => is[k]?.[0], wish = { [name]: value, ...WITH[`${name}=${value}`] };
  if (name === 'tag_rate' && value !== '0') Object.assign(wish, { pool: 'family', islands: 'off', ...FULL });
  if (name === 'mutation_numbers' && value !== '0') Object.assign(wish, { inherited_step: 'off' }, at('brain_kind') === 'binary' && { brain_kind: 'float16' });
  if ((name === 'inherited_step' && value === 'on' || name === 'hidden_activation' && value === 'tanh') && at('brain_kind') === 'binary') wish.brain_kind = 'float16';
  if (name === 'buy_life' && value === 'on' && at('max_age') === '0') wish.max_age = '100';
  if (name === 'source' && value === 'node' && at('tokens_created_per_phase') === '0') wish.tokens_created_per_phase = '100';
  const will = k => wish[k] ?? at(k);
  // Only births: then nothing is contested, and each part of a step is set by itself.
  if (at('round') === 'births_only' && !wish.round && Object.entries(WITH['round=births_only']).some(([k, v]) => k in WHOLE && will(k) !== v && k !== 'round')) wish.round = 'births_first';
  if (will('winner') !== 'coalition' && will('wealth_guard') === 'heads') wish.wealth_guard = 'off';
  if (will('islands') === 'on' && will('islands_births') === 'joined') Object.assign(wish, ONE, will('islands_mutation') === 'births' && { islands_mutation: 'island' });
  // Small minds answer fewer questions than a brain.
  if (will('minds') !== 'brain' && will('births') === 'shares') Object.assign(wish, { allow_handover: 'off', allow_gifting: 'off', sense_gifts: 'off', link_search: 'off', link_steering: 'random', link_consent: 'mutual', link_upkeep: 'off', upkeep_to: 'end', link_cut: 'off' });
  if (will('minds') !== 'brain' && will('contested') === 'shares') Object.assign(wish, FULL, ALONE);
  // Only what is another value now.
  return `${address};${Object.entries(wish).filter(([k, v]) => k === name || is[k] && at(k) !== v).map(([k, v]) => `${k}=${v}`).join(',')}`;
}

/** One setting changed by chance, from those that matter and do not make a world larger or slower. */
export function chance(address, is) {
  const slow = ['total_tokens', 'founders', 'allocation', 'hidden_layers', 'message_amount', 'extinction_threshold', 'tokens_created_per_phase', 'sink', 'random_decisions', 'network', 'trial', 'strangers_meet', 'crumbs', 'rival'];
  const names = [...SETTINGS.keys()].filter(k => !slow.includes(k) && is[k]?.[1] && !(k === 'minds' && is.round[0] === 'births_first'));
  const name = names[Math.floor(Math.random() * names.length)], other = SETTINGS.get(name)[2].filter(v => v[0] !== is[name][0]);
  return [changed(address, is, name, other[Math.floor(Math.random() * other.length)][0]), name];
}

/** The menus: a world to begin with, then all settings in groups that can be opened. Only those that matter in this world are shown. */
export function menus(change, { size = true } = {}) {
  let now = null, address = '';
  const start = el('select', { onchange: () => start.value && change(size ? `${start.value};total_tokens=${now.is.total_tokens[0]},seed=${now.is.seed[0]}` : start.value) }, el('option', { value: '' }, 'choose a world'), STARTS.map(([k, t]) => el('option', { value: k }, t)));
  const groups = GROUPS.filter(g => size || g[0] !== 'Size').map(([title, list]) => {
    const many = el('span', { class: 'note' }), always = title === 'Size' || title === LAW;
    const rows = list.map(([name, label, values, about]) => {
      const s = el('select', { onchange: () => change(changed(address, now.is, name, s.value)) }, values.map(([v, t]) => el('option', { value: v }, t)));
      const does = values.some(v => v[2]) && values.map(([v, t, d]) => [v, '', `${t[0].toUpperCase()}${t.slice(1)}. ${d ?? ''}`]);
      const r = row(label, s, tip(label, () => [...meaning(label, about, does || null, s.value), el('p', {}, 'In the number: ', now.is[name][3])]));
      return { name, r, set: () => {
        const [v, matters, unusual] = now.is[name];
        if (![...s.options].some(o => o.value === v)) s.append(el('option', { value: v }, v));
        s.value = v;
        r.classList.toggle('changed', unusual);
        r.hidden = !matters;
      } };
    });
    const inside = rows.map(r => r.r);
    const all = always ? el('div', { class: 'always' }, title !== 'Size' && el('h3', {}, title), ...inside) : el('details', {}, el('summary', {}, title, many), ...inside);
    return { all, set: () => {
      for (const r of rows) r.set();
      const k = rows.filter(r => now.is[r.name][2]).length;
      many.textContent = k ? ` ${k} set` : '';
      all.hidden = rows.every(r => r.r.hidden);
    } };
  });
  return { all: [size && row('Begin with', start, tip('Worlds to begin with', () => meaning('Worlds to begin with', 'A few worlds that are unlike each other. Take one and change it with the menus below. Every world can be reached from every other one.'))), ...groups.map(g => g.all)].filter(Boolean),
    get is() { return now?.is; },
    fill: (a, told) => {
      address = a; now = told;
      start.value = '';
      for (const g of groups) g.set();
    } };
}
