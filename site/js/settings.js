// All settings of all worlds in simple words, as the menus of the pages World and Learn. The engine plays them under the same names
// (engine/src/names.rs). Which values a world has and how they stand in its number, the engine says itself. What a setting needs to
// mean something stands here, in LOCKS, and tests/settings.mjs compares that with the engine.
import { QUESTIONS, MINDS, GAMES } from './law.js';

/** Worlds to begin with. From each one every other world can be reached. */
export const STARTS = [
  ['C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1', 'Small minds on a cut network'], ['B2', 'Small brains, every gap is closed'], ['B1', 'Large brains that send messages'], ['gol-1', 'Large brains that always change'],
  ['C1F1P0-B1H3-X2-L0K1-M2-T4096-S2', 'Rock, paper, scissors on links'], ['C4e8v1F2P3-B1H3-X0-L5K0-M3-T4096-S2', 'Food in rivers'], ['C4w7y6F3P2-B0H4-X3-L0K0-M3-T4096-S1', 'Two trades that feed each other'], ['C0P3-B0H3-X0-L1K0-M2-T4096-S1', 'No contest at all'],
];

// ---------------------------------------------------------------- when a setting means something

/** A condition: a setting and the values it may have, or with a ! the values it may not have. Or a test, with words for what to do. */
export const holds = (c, is) => { if (c.test) return c.test(is); const no = c[0][0] === '!', at = is[no ? c[0].slice(1) : c[0]][0]; return c.slice(1).includes(at) !== no; };
/** What must be so: a few words for the menu, and conditions that must all hold. A list inside holds if one of its conditions does. */
const only = (say, ...all) => ({ say, all });
export const met = (rule, is) => rule.all.every(c => Array.isArray(c[0]) ? c.some(x => holds(x, is)) : holds(c, is));
export const unmet = (rules, is) => (rules || []).find(r => !met(r, is));

const at = (is, k) => is[k][0];
/** Whether contest, births, links and deaths are all played in the large way. Where only births are played there is no contest to ask about. */
const allLarge = is => (at(is, 'contested') === 'shares' || at(is, 'round') === 'births_only') && at(is, 'births') === 'shares' && at(is, 'links') === 'lapse' && at(is, 'deaths') === 'estate';
const FREE = only('the network never changes here', ['network', 'free']);
const STAKES = only('only where places are contested', ['contested', 'places', 'shares']);
const ANY = only('only with stakes of any size', ['contested', 'shares']);
const FOOD = only('only where food runs downhill', ['contested', 'food']);
const BRAIN = only('only for brains with real numbers', ['minds', 'brain']);
const ONE_MIND = only('only if all have the same kind of mind', ['rival', 'none']);
const ASKED = only('brains are ignored here', ['random_decisions', 'off']);
const GIVEN = only('only with births of any number of tokens', ['births', 'shares']);
const ESTATE = only('only if deaths are “custom”', ['deaths', 'estate']);
const LAPSE = only('only if links are cut “custom”', ['links', 'lapse']);
const TALK = only('only with messages', ['exchange_messages', 'on']);
const CHANGES = only('brains never change here', [['!mutation_probability', '0'], ['islands', 'on'], ['!living_minds', '0']]);
const WHOLE_RULE = only('needs five other rules, see the ?', ['contested', 'shares'], ['births', 'shares'], ['links', 'lapse'], ['deaths', 'estate'], ['round', 'births_first']);
const ISLANDS = only('only with islands', ['islands', 'on']);
const PIECES = only('only with trial 9', ['trial', '9']);
const CUT = only('unused links are never cut here', [['!prune_after', 'never'], ['allow_gifting', 'on']]);
/** How agents look for strangers, and whether a step costs a token, is one setting of the engine but two questions. Each way has two values: paid, and free. */
const WALKS = [['explore', 'explore_free'], ['walk', 'roam'], ['jump', 'reach']];
const SEARCH = only('only if agents look for strangers', ['link_search', ...WALKS.flat()]);
const UNPAID = is => WALKS.some(w => w[1] === at(is, 'link_search')), PAID = is => !UNPAID(is), goes = k => is => WALKS[k].includes(at(is, 'link_search'));

/** What each setting needs, in the order in which it is asked for. A setting that is not named here always means something. */
export const LOCKS = {
  contested: [FREE], births: [FREE], deaths: [FREE], links: [FREE], round: [FREE],
  game_of_moves: [only('only with a small game on links', ['contested', 'moves'])],
  winner: [only('only where something is staked', ['contested', 'links', 'places', 'shares'])],
  revolt_tokens: [ANY, only('only with coalitions', ['winner', 'coalition'])],
  wealth_guard: [STAKES, only('only with coalitions', [['winner', 'coalition'], ['contested', 'shares']])],
  lost: [only('nothing is lost here', ['!contested', 'nothing']), only('the winner always gets everything here', ['!contested', 'shares']), only('all comes up at the springs', [['springs', '0'], ['!contested', 'food']])],
  incumbency: [STAKES], keep_home: [STAKES],
  allocation: [ANY, BRAIN, ONE_MIND], pool: [ANY, BRAIN, ONE_MIND], tag_rate: [ANY, BRAIN, ONE_MIND, only('only if families stake together', ['pool', 'family'])], locks: [ANY, BRAIN, ONE_MIND],
  wear: [FOOD], springs: [FOOD], veins: [FOOD], trades: [FOOD],
  child_links: [FREE, only('only with births of another kind', ['!births', 'shares'])], allow_handover: [FREE, GIVEN], birth_links: [FREE, GIVEN],
  two_parents: [FREE, only('for brains only with births of any size', [['births', 'shares'], ['!minds', 'brain']])], mate_pays: [FREE, GIVEN, only('only with two parents', ['!two_parents', 'no'])],
  least_child: [FREE], parent_keeps: [FREE, GIVEN], child_floor: [FREE, GIVEN],
  die_by_chance: [only('set by the oldest age', ['!deaths', 'estate'])], max_age: [FREE, ESTATE], buy_life: [FREE, ESTATE, only('only if there is an oldest age', ['!max_age', '0'])],
  mend_on_death: [FREE, ESTATE], cull: [FREE, ESTATE], redistribution: [FREE, ESTATE],
  link_cost: [FREE, only('here only room can bound them', ['!contested', 'food']), only('links are free here, cutting bounds them', { test: is => !(allLarge(is) && at(is, 'round') === 'contest_first'), how: 'let births come first' })],
  prune_after: [FREE, LAPSE], inactive_window: [FREE, LAPSE, CUT, only('all links must be paid for here', ['!link_upkeep', 'paid_only'])], prune_needs: [FREE, LAPSE, CUT],
  valence: [FREE, GIVEN], link_cut: [FREE, LAPSE, GIVEN, BRAIN], link_upkeep: [FREE, LAPSE, GIVEN, BRAIN], upkeep_to: [FREE, LAPSE, GIVEN, BRAIN, only('only if links must be paid for', ['!link_upkeep', 'off'])],
  link_search: [FREE, LAPSE, GIVEN, BRAIN], link_steering: [FREE, LAPSE, GIVEN, BRAIN, SEARCH], link_consent: [FREE, LAPSE, GIVEN, BRAIN, SEARCH],
  allow_gifting: [FREE, GIVEN, BRAIN], sense_gifts: [FREE, GIVEN, BRAIN, only('only with gifts', ['allow_gifting', 'on'])],
  tokens_created_per_phase: [FREE, ESTATE], source: [FREE, ESTATE, only('only if births come first', ['round', 'births_first']), only('only with new tokens', ['!tokens_created_per_phase', '0'])],
  sink: [FREE, only('only if births come first', ['round', 'births_first'])],
  extinction_threshold: [only('only if births come first', ['round', 'births_first', 'births_only'])], ring_moved: [only('only with 4 links or more, or births first', [['!ring_links', '2'], ['round', 'births_first', 'births_only']])],
  network: [WHOLE_RULE, only('islands need a network that changes', ['islands', 'off'])],
  random_decisions: [BRAIN], hidden_layers: [BRAIN, ASKED], brain_kind: [BRAIN, ASKED], brain_bits: [BRAIN, ASKED, only('only for brains of −1, 0 and 1', ['brain_kind', 'binary'])],
  hidden_activation: [BRAIN, ASKED, only('not for brains of −1, 0 and 1', ['!brain_kind', 'binary'])],
  exchange_messages: [BRAIN, ASKED], message_prepass: [BRAIN, ASKED, TALK], message_amount: [BRAIN, ASKED, TALK], self_message: [BRAIN, ASKED, TALK],
  random_input_amount: [BRAIN, ASKED], sense_time: [BRAIN, ASKED], sense_last_game: [BRAIN, ASKED],
  mistakes: [only('only for small minds', ['!minds', 'brain'])], mutation_probability: [BRAIN],
  mutate_on_replication: [only('only with stakes or births of any size', [['contested', 'shares'], ['births', 'shares']]), only('only births change brains here', ['!round', 'births_only']), only('islands have a rule of their own', ['islands', 'off'])],
  mutation_sparsity: [BRAIN, CHANGES], mutation_numbers: [BRAIN, CHANGES], inherited_step: [BRAIN, CHANGES], mutation_noise_std: [BRAIN, CHANGES, only('−1, 0 and 1 change by whole steps', ['!brain_kind', 'binary'])],
  catch_minds: [only('only where links are contested', ['contested', 'moves', 'links'])],
  islands: [WHOLE_RULE, BRAIN, only('the network never changes here', ['network', 'free'])],
  ...Object.fromEntries(['births', 'stakes', 'tokens', 'keeps', 'split', 'mutation'].map(k => [`islands_${k}`, [ISLANDS]])),
  trial: [only('only with the first four rules of death', ['!deaths', 'estate'])], strangers_meet: [PIECES], crumbs: [PIECES],
};

// ---------------------------------------------------------------- the menus

const n = (...v) => v.map(x => [String(x), Number(x).toLocaleString('en-US')]);
/** A menu for one setting: name, title, answers (value, a few words, what it does, and what it needs), and what is meant. */
const one = (name, label, options, about) => ({ id: name, label, about, names: [name], options: options.map(([v, text, does, need]) => ({ key: v, text, does, need, gives: { [name]: v } })) });
/** One menu for settings that go only together or not at all beside each other. Each answer says what it gives them; `when` says in which worlds it belongs in the list. */
const joint = (id, label, names, options, about) => ({ id, label, about, names, options: options.map(([key, text, does, gives, more]) => ({ key, text, does, gives, ...more })) });
const YES = (yes, no) => [['off', 'no', no], ['on', 'yes', yes]];
/** A question of the law; what is alike stands side by side, whatever its place in the number. */
const question = (letter, need = {}) => {
  const [, name, label, answers, about] = QUESTIONS.find(q => q[0] === letter), last = answers.find(a => a[0] === 'shares'), k = answers.findIndex(a => a[0] === 'places' || a[0] === 'choice');
  const list = last ? [...answers.slice(0, k + 1), last, ...answers.slice(k + 1).filter(a => a !== last)] : answers;
  return one(name, label, list.map(([v, text, does]) => [v, text, does, need[v]]), about);
};
const text = (letter, word, k = 1) => QUESTIONS.find(q => q[0] === letter)[3].find(a => a[0] === word)[k];
const small = is => is.births[0] !== 'shares', large = is => !small(is), brain = is => is.minds[0] === 'brain', estate = is => is.deaths[0] === 'estate';
const CUTS = ['cut', 'step_on_and_cut', 'buy_and_cut', 'buy_step_on_and_cut'], BUYS = ['buy', 'buy_and_step_on', 'buy_and_cut', 'buy_step_on_and_cut'];
const FIGHT = only('needs a contest', ['!contested', 'nothing', 'food']), TWO = only('needs births first', ['round', 'births_first']);
const HEARS = only('needs a mind that is asked about links', [['!contested', 'food'], ['births', 'shares'], ['child_links', 'chosen'], ['links', ...BUYS]]);
const NOT_ALL = { test: is => !allLarge(is), how: 'choose another kind of contest, births, links or deaths than “of any size” or “custom”' };
const CUTTING = only('something must cut unused links', { test: is => allLarge(is) || CUTS.includes(at(is, 'links')) || at(is, 'links') === 'lapse' && at(is, 'prune_after') !== 'never', how: 'let unused links be cut' });
/** Founders have a token for each link, unless births come first, and there must be enough others to be linked with. */
const founders = is => { const f = at(is, 'founders'), all = +at(is, 'total_tokens'); return f.startsWith('1:') ? Math.max(3, Math.floor(all / +f.slice(2))) : +f; };
const ENOUGH = v => only('needs founders with more tokens', { test: is => v < founders(is) && (at(is, 'round') !== 'contest_first' || v <= at(is, 'total_tokens') / founders(is)), how: 'let there be fewer agents at the start, so that each has a token for every link, but more agents than links' });
const NO_RULES = only('not for rules that can grow', ['!minds', '7'], ['!rival', '7']);
const LEAVES = only('a child of an island has one parent', [['islands', 'off'], ['!islands_births', 'joined']]);
const parts = [['0.01', 'about 1 of 100'], ['0.1', 'about 10 of 100'], ['0.3', 'about 30 of 100']];
const REAL = only('not for −1, 0 and 1', ['!brain_kind', 'binary']);

/** Groups: a title, the column it stands in on the page World, the main questions that are always in sight, and the details that can be opened. */
export const GROUPS = [
  { title: 'The world and its steps', column: 0, main: [
    one('total_tokens', 'Tokens', n(1000, 2000, 4096, 5000, 10000, 16384, 20000, 40000, 65536, 100000), 'All tokens there are. Every living agent holds at least one, so there can never be more agents than tokens. Large worlds play more slowly.'),
    one('round', 'Phases of a step', [['contest_first', 'one: contest, then births', 'The contest, then the births, then links move. Only then are the dead cleared away. So children are born into a network in which those who just lost everything still stand.'], ['births_first', 'two: births first, then contest', 'First the births, and the dead are cleared away. Then the contest, links move, and the dead are cleared away again. So parents never meet the dead of the last contest. Some rules exist only with two phases, such as islands and links that hold a token.'], ['births_only', 'only births, without a contest', 'The contest is left out. Nothing is contested, and births are of any size, and links and deaths are “custom”.']], 'Births and contest take turns either way, so which of them begins matters only at the very start. What stays different is what happens between them: whether the dead are cleared away once in a step, or after each phase.'),
  ], more: [
    one('founders', 'Agents at the start', [['1:4', 'one for every 4 tokens'], ['1:100', 'one for every 100 tokens'], ...n(3, 32, 100, 1000)], 'The world starts with so many agents, the founders. They share the tokens evenly, and each has a mind drawn by chance.'),
    one('ring_links', 'Links of each at the start', n(2, 4, 6, 10, 20).map(([v, t]) => [v, t, '', v === '2' ? undefined : ENOUGH(+v)]), 'The founders stand on a ring. Each is linked to so many of those nearest to it, half of them on each side.'),
    one('ring_moved', 'Shortcuts at the start', [['0', 'none', 'A plain ring.'], ['5', '5 of 100 links'], ['20', '20 of 100 links'], ['50', 'half of the links'], ['100', 'all links', 'A network made by chance alone.']], 'So many links of the ring lead to a founder drawn by chance instead. A few are enough to make all ways short.'),
    one('network', 'The network', [['free', 'changes', 'Agents are born and die, and links come and go.'], ['fixed', 'never changes', 'Nobody is born or dies and no link moves. Only the contest is left: tokens and minds move over the network of the start. A place without tokens stays, empty, until somebody takes it.']], 'With the second, all menus about births, deaths and links are locked.'),
    one('extinction_threshold', 'The world is over with', [['0', 'nobody left'], ['5', '5 agents or fewer'], ['20', '20 agents or fewer'], ['50', '50 agents or fewer']], 'Then the world stops.'),
  ] },
  { title: 'The contest', column: 1, main: [
    question('C', { shares: NO_RULES }), question('D', { coalition: only('only on places', ['!contested', 'links']) }),
    question('F', { back: only('not here', ['!contested', 'moves', 'food']), winner: only('nobody wins here', ['!contested', 'food']) }),
  ], more: [
    one('game_of_moves', 'Which small game?', Array.from({ length: 51 }, (_, i) => [String(i), GAMES[i] ? `${i}  ${GAMES[i]}` : String(i)]), 'There are 51 different games of who beats whom: 2 with two moves (0 and 1), 7 with three (2 to 8) and 42 with four (9 to 50). The page Learn shows the table of the one you chose.'),
    one('incumbency', 'A token at home counts', [['1', 'once', 'Home and away are equal.'], ['1.5', 'one and a half times', '10 tokens at home hold against 14 from outside, but not against 16.'], ['2', 'twice', '10 tokens at home hold against 19 from outside.'], ['4', 'four times', '10 tokens at home hold against 39 from outside.']], 'How much a stake on the own place weighs when the winner is found. The tokens themselves do not become more.'),
    one('keep_home', 'Tokens that must stay home', [['0', 'none', 'An agent can stake all it has on others, and die of it.'], ['0.1', 'a tenth'], ['0.3', 'three tenths'], ['0.5', 'half']], 'This part of the tokens, rounded up, always defends the own place. The mind decides only about the rest.'),
    one('revolt_tokens', 'A token for a coalition counts', [['both', 'as a stake too', 'It works twice: for its owner’s own claim and for the coalition. So joining costs nothing.'], ['separate', 'for the coalition only', 'Who joins gives up its own claim for that token.']], 'Whether a token can work for its owner and for the coalition at the same time.'),
    one('wealth_guard', 'A limit for the rich', [['off', 'none', 'Who has more than all its neighbours together can take their places.'], ['heads', 'a coalition counts heads', 'In a coalition everybody counts one, whatever it stakes, and so does the largest stake. So two who join take a place from anybody.', only('needs coalitions', ['winner', 'coalition'])],
      ['limit', 'no stake above what the other has', 'Nobody can stake more on a place than the agent there holds. What is too much stays at home.', only('needs stakes of any size', ['contested', 'shares'])], ['level', 'rich give to poor neighbours', 'After the contest one token passes over each link, from the richer to the poorer, if they differ by two or more.', only('needs stakes of any size', ['contested', 'shares'])]], 'Three ways to keep the rich from winning everything. Only one can be played at a time.'),
    one('allocation', 'How tokens are staked', [['full', 'all at once', 'Everybody looks once and stakes everything, before anybody sees what the others did.'], ['weakest_first', 'one by one, all who have some', 'In each round everybody who has a token left puts one down and looks at the board again. So the poor are done first, and the rich place their last tokens alone.'], ['strongest_first', 'one by one, the richest first', 'In each round only those with the most tokens left put one down. So the rich begin alone, and in the end all place their last token together.']], 'One by one is much slower: a contest has as many rounds as the richest agent has tokens.'),
    joint('relatives', 'Do relatives stake together?', ['pool', 'tag_rate'], [
      ['off', 'no, everybody alone', 'Each stake counts for who made it.', { pool: 'off', tag_rate: '0' }],
      ['genotype', 'yes, those with the same brain', 'Their stakes on a place are added up. A brain that changed is no relative any more.', { pool: 'genotype', tag_rate: '0' }],
      ...[['0.05', '5 of 100'], ['0.2', '20 of 100'], ['1', 'every']].map(([v, t]) => [`family ${v}`, `yes, families: ${t} changed brain${v === '1' ? '' : 's'} begin${v === '1' ? 's' : ''} a new one`, `A family is all who descend from one brain. ${v === '1' ? 'Every changed brain begins' : `Of 100 changed brains ${t.split(' ')[0]} begin`} a new family, the others stay in that of their parent.`, { pool: 'family', tag_rate: v }]),
    ], 'If relatives stake together, the side with the most tokens takes the place. It goes to its owner if that is its own side, and else to the largest staker of the side. Brains see who is on their side.'),
    one('locks', 'Locks and keys', YES('An agent can stake only on places whose lock its key opens. Every key opens half of all possible locks. When a brain changes, its lock or its key changes too. So a lock that is common becomes a target, and a rare one is a shelter.', 'Everybody can stake on every neighbour.'), 'Every brain carries a lock and a key.'),
  ] },
  { title: 'Food, springs and trades', column: 1, main: [], more: [
    one('wear', 'Tokens wear off', [['3', '1 in 8 each step'], ['5', '1 in 32 each step'], ['6', '1 in 64 each step'], ['7', '1 in 128 each step'], ['8', '1 in 256 each step']], 'In each step every token that somebody holds falls to the ground with this chance and is food again. So nobody can only sit on what it has. Unused links go just as rarely.'),
    one('springs', 'Springs', [['0', 'none', 'What wears off becomes food where it falls.'], ['1', 'one'], ['8', '8'], ['64', '64']], 'All that wears off, anywhere, comes up again at a few places, as rain feeds springs. If the agent at a spring dies, its richest neighbour gets the spring.'),
    one('veins', 'Links grow with use, like veins', YES('A link carries as much food in a step as it is wide, over every link that leads down. One that is full grows wider by one. One that is not grows narrower now and then. The picture shows wide links thicker. Slime moulds find short ways like this.', 'From each place one token of food runs to the lowest neighbour in a step.'), 'How much food a link can carry.'),
    one('trades', 'Two trades', [['0', 'no, one food for all'], ['4', 'yes, 1 child in 16 changes'], ['6', 'yes, 1 child in 64 changes'], ['8', 'yes, 1 child in 256 changes'], ['63', 'yes, for ever', 'A child always has the trade of its parent.']], 'With yes every agent has one of two trades, and there are two kinds of food. What wears off one trade is food for the other trade only. So neither can live alone. A child has the trade of its parent, and now and then the other one. The colour Trades shows who has which.'),
  ] },
  { title: 'Births', column: 2, main: [
    question('B', { win: FIGHT }),
    joint('links_of_child', 'Which links does it get?', ['child_links', 'allow_handover'], [
      ...['parent', 'handed_over', 'one_more', 'many', 'chosen'].map(w => [w, text('H', w), text('H', w, 2), { child_links: w }, { when: small }]),
      ['copy', 'those the parent copies', 'The parent’s mind is asked about itself and about each of its neighbours: shall the child be linked here too? A yes copies the link. The parent keeps all its own.', { allow_handover: 'off' }, { when: large }],
      ['give', 'those the parent copies or gives away', 'The same, and the parent’s brain is asked a second question for each neighbour: shall I give this link away? Then the child has it and the parent does not any more. If it says yes to both, the link is given away.', { allow_handover: 'on' }, { when: large, need: only('needs a brain with real numbers', ['minds', 'brain']) }],
    ], 'This says whom a child meets. Without more links than one, no loops can form. The answers depend on when a child is born.'),
  ], more: [
    one('birth_links', 'Links the child gets by chance', [['0', 'none, the parent alone chooses', 'Its mind also says whether the child is linked to the parent itself. A child without any link is a piece of its own.'], ['1', 'its parent and 1 neighbour of it'], ['2', 'its parent and 2 neighbours of it'], ['3', 'its parent and 3 neighbours of it'], ['5', 'its parent and 5 neighbours of it']], 'Nobody chooses these. The child is linked to its parent for certain, and to so many of the parent’s neighbours, drawn by chance. After that come the links the parent copies or gives away.'),
    joint('second_parent', 'Two parents', ['two_parents', 'mate_pays'], [
      ['no', 'no, one', 'The child gets a copy of its parent’s mind.', { two_parents: 'no', mate_pays: 'off' }],
      ['any', 'yes, any neighbour', 'The second parent is a neighbour of the first, drawn by chance. It pays nothing.', { two_parents: 'any', mate_pays: 'off' }, { need: LEAVES }],
      ['any pays', 'yes, any neighbour, and it pays too', 'It gives the child as many tokens as the first parent did, as far as it can.', { two_parents: 'any', mate_pays: 'on' }, { when: large, need: LEAVES }],
      ['richest', 'yes, the richest neighbour', 'It pays nothing.', { two_parents: 'richest' }, { when: small }],
      ['parents', 'yes, a neighbour with a living child', 'Drawn by chance among the neighbours that are parents already. If there is none, the child has one parent. It pays nothing.', { two_parents: 'parents', mate_pays: 'off' }, { when: large, need: LEAVES }],
      ['parents pays', 'yes, a neighbour with a living child, and it pays too', 'The same, and it gives the child as many tokens as the first parent did, as far as it can.', { two_parents: 'parents', mate_pays: 'on' }, { when: large, need: LEAVES }],
    ], 'With two parents the mind of a child is mixed from both, each part from one of them by an even chance.'),
    one('least_child', 'The smallest child', [['1', '1 token'], ['5', '5 tokens'], ['10', '10 tokens'], ['20', '20 tokens']], 'No child is born with fewer tokens. Where a parent can give any number, a parent that would give less has no child. With the other births the child gets so many instead, and who has no more than that has no child.'),
    one('parent_keeps', 'A parent keeps a token', YES('A parent always keeps at least one token.', 'A parent can give away all it has, and dies of it.'), 'Whether a birth can kill the parent.'),
    one('child_floor', 'A child must also have', [['fixed', 'nothing more', 'Only the smallest child counts.'], ['neighbours', 'as much as the middle neighbour', 'If the child would get less than the middle one of the parent’s neighbours has, it is not born. So no child starts poorer than most agents around it.']], 'A second lower bound for what a child is born with.'),
  ] },
  { title: 'Deaths', column: 3, main: [question('X')], more: [
    joint('old_age', 'Dying although one has tokens', ['die_by_chance', 'max_age'], [
      ...[['0', 'never', 'Only those die who have no token left.'], ['5', 'by chance, 1 in 32 in a step'], ['7', 'by chance, 1 in 128 in a step'], ['9', 'by chance, 1 in 512 in a step']].map(([v, t, d]) => [`chance ${v}`, t, d, { die_by_chance: v }, { when: is => !estate(is) }]),
      ...[['0', 'never', 'Only those die who have no token left.'], ['20', 'at the age of 20 steps'], ['50', 'at the age of 50 steps'], ['100', 'at the age of 100 steps'], ['300', 'at the age of 300 steps']].map(([v, t, d]) => [`age ${v}`, t, d, { max_age: v }, { when: estate }]),
    ], 'Whether the rich must die too. By chance: everybody dies with this chance in each step, and its neighbours share its tokens evenly. At an age: everybody dies when it is so old, and the menu “What the dead had goes to” says who gets its tokens. If deaths are “custom”, it is an age, and else a chance.'),
    one('buy_life', 'The old can pay to live on', YES('Who has reached the oldest age pays one token in each step and lives on. With its last token it dies.', 'Everybody dies at the oldest age.'), 'The token goes the same way as those of the dead.'),
    one('mend_on_death', 'Neighbours of the dead join hands', YES('Those neighbours of the dead that are not linked with each other any more are linked in a ring round the gap. So no death can break the network.', 'The links of the dead vanish, and the network can break there.'), 'What happens at the gap.'),
    one('cull', 'Pieces that break off', [['largest', 'die, the largest lives on', 'All agents outside the largest piece die, however rich they are. This looks at the whole network at once. No agent could know it from where it stands.'], ['off', 'live on', 'Each piece lives on by itself.']], 'What happens if the network falls apart.'),
    one('redistribution', 'What the dead had goes to', [['uniform', 'anybody, by chance', 'Every living agent has the same chance at every token.'], ['by_tokens', 'the rich, by what they have', 'Who has twice as much has twice the chance at every token.'], ['poorest', 'the poorest', 'The poorest are filled up to one level, as high as it reaches.'], ['newborns', 'the newborn', 'All children born in this step share it. Without any it goes to anybody.'], ['parents', 'the new parents', 'All who had a child in this step share it. Without any it goes to anybody.'], ['children', 'their children', 'The living children of the dead one share it. Without any it goes to anybody.'], ['local', 'their neighbours', 'It runs over the links to the nearest agents that live.']], 'Tokens of the dead are never lost.'),
  ] },
  { title: 'Links', column: 4, main: [question('L'), question('K', {
    room: only('links are free in this mix of rules', NOT_ALL), locked: only('needs stakes, and another mix of rules', ['contested', 'links', 'places', 'shares'], NOT_ALL), nothing: CUTTING, held: NO_RULES,
  })], more: [
    one('valence', 'The most links of an agent', [['0', 'no limit', 'A few agents can become very large hubs.'], ...n(4, 6, 8, 16, 32)], 'Who has so many links gets no more by choice and has no child. Links that come by chance at a birth or close a gap are made all the same.'),
    joint('prune_needs', 'An unused link is cut only if', ['prune_needs', 'prune_after'], [
      ['never', 'never: unused ones stay', 'Then a link ends only if an agent at one of its ends dies, or if somebody cuts it or gives it away. This goes well with links that cost a token: then the price limits how many there are.', { prune_after: 'never' }],
      ['0', 'it is unused, nothing more', 'The network can break there.', { prune_needs: '0' }],
      ['1', 'its ends also share a neighbour', 'So a cut never breaks the network.', { prune_needs: '1' }],
      ['2', 'its ends also share 2 neighbours', 'So nobody is left hanging on one link by a cut either.', { prune_needs: '2' }],
      ['3', 'its ends also share 3 neighbours', '', { prune_needs: '3' }],
    ], 'A link is unused if no token went over it. The more its two ends must share, the more links stay.'),
    { ...one('prune_after', 'Unused links are cut', [['contest', 'after the contest', 'Used means: a token was staked over it.', only('there is no contest', ['!round', 'births_only'])], ['births', 'after the births', 'Used means: a gift went over it, or it is new.', only('needs births first', ['!round', 'contest_first'])], ['both', 'after both', 'After each of the two phases.', TWO]], 'If a step has only one phase, they are cut at its end.'), needs: only('unused links are never cut here', ['!prune_after', 'never']) },
    one('inactive_window', 'Unused means', [['phase', 'in this phase', 'One phase without a token is enough.'], ['iteration', 'in the last two phases', 'A link has two phases to be used.']], 'How long a link may wait for a token. If births come first a step has two phases, else one.'),
    joint('upkeep', 'Links must be paid for', ['link_upkeep', 'upkeep_to'], [
      ['off', 'no', 'Only use keeps a link.', { link_upkeep: 'off', upkeep_to: 'end' }],
      ['unused end', 'if not used; the neighbour gets it', 'A link stays if it was used or paid for. The token goes to the agent at its other end.', { link_upkeep: 'paid_or_used', upkeep_to: 'end' }],
      ['unused estate', 'if not used; it goes to all', 'A link stays if it was used or paid for. The token goes the same way as those of the dead.', { link_upkeep: 'paid_or_used', upkeep_to: 'estate' }],
      ['always end', 'always; the neighbour gets it', 'Only a link that was paid for stays, used or not. The token goes to the agent at its other end.', { link_upkeep: 'paid_only', upkeep_to: 'end' }],
      ['always estate', 'always; it goes to all', 'Only a link that was paid for stays, used or not. The token goes the same way as those of the dead.', { link_upkeep: 'paid_only', upkeep_to: 'estate' }],
    ], 'Each brain says for which of its links it pays one token in a step. One end is enough. Links nobody paid for go when unused links are cut, so this does little if they never are.'),
    one('link_cut', 'Brains can cut links', [['off', 'no'], ['either', 'if one end wants it', 'One of the two is enough.'], ['both', 'if both ends want it', 'Both must say so in the same step.']], 'Each brain is asked about each of its links in every step. This comes on top of the links that are cut because nobody used them.'),
    joint('link_search', 'Agents look for strangers', ['link_search'], [
      ['off', 'no', 'New links come only with births and at the gaps of the dead.', { link_search: 'off' }],
      ...[['by a walk that looks around', 'The brain says whether to go. Then the walk goes from neighbour to neighbour, at most as many steps as the agent has tokens. After each step it looks at who is there. The first stranger that it likes, and that agrees, is linked to it, and the walk is over.'],
        ['by a scout, one link a turn', 'An agent has a scout that goes one link further in a turn. When the brain likes who is there, a link is proposed and the scout comes home.'],
        ['by a walk that looks at its end', 'The brain says beforehand how much of what the agent has left the walk is worth. It goes so many links far, all in one step, and only then looks at who is there.']]
        .flatMap(([t, d], k) => WALKS[k].map((v, free) => [v, t, d, { link_search: v }, { when: free ? UNPAID : PAID }])),
    ], 'A walk goes from neighbour to neighbour, and two agents can be linked that were strangers. Whether a step costs a token says the next menu.'),
    { ...joint('walk_costs', 'A step of the walk', ['link_search'], ['Nobody pays anything. The walk may take as many steps as the agent has tokens. So the rich reach further.',
      'Nobody pays anything. The scout can get as many links far as its agent has tokens. If it has found nobody by then, it begins anew at home. So the rich reach further.',
      'Nobody pays anything. The walk gets as far as it would if it had to be paid. So the rich reach further.'].flatMap((d, k) => [
      [`${WALKS[k][0]} pays`, 'must be paid with a token', 'The agent the walk comes to gets it, and the searcher loses it. The tokens also limit how far it can go, for the last one is never paid.', { link_search: WALKS[k][0] }, { when: goes(k) }],
      [`${WALKS[k][1]} free`, 'is free; tokens limit how far', d, { link_search: WALKS[k][1] }, { when: goes(k) }]]),
    'Either way an agent can go only as many steps as it has tokens for. The question is whether it loses them.'), needs: SEARCH },
    one('link_steering', 'The walk is led by', [['random', 'chance', 'Each step goes to any neighbour of where the walk stands.'], ['looking', 'the brain', 'The brain looks at all neighbours of where the walk stands, and goes to the one it would like best.']], 'Which way the walk goes.'),
    one('link_consent', 'The new link needs', [['mutual', 'a yes from both', 'The stranger’s brain is asked too.'], ['forced', 'a yes from the searcher', 'The stranger is not asked.']], 'Who must agree.'),
  ] },
  { title: 'Tokens and signals between neighbours', column: 4, main: [question('P', { signals: HEARS, both: HEARS })], more: [
    joint('gifts', 'Gifts', ['allow_gifting', 'sense_gifts'], [
      ['no', 'no', 'Tokens go to others only by the other rules.', { allow_gifting: 'off', sense_gifts: 'off' }],
      ['yes', 'yes', 'In each step a brain says which part of its tokens it gives away, and to which neighbours. A gift also keeps a link in use.', { allow_gifting: 'on', sense_gifts: 'off' }],
      ['seen', 'yes, and brains see what they got', 'Besides, a brain sees what it gave each neighbour last time, and what that gave it. So it can give back.', { allow_gifting: 'on', sense_gifts: 'on' }],
    ], 'Whether brains can give tokens to neighbours.'),
    joint('new_tokens', 'New tokens come into the world', ['tokens_created_per_phase', 'source'], [
      ['0', 'no', 'The number of tokens never grows.', { tokens_created_per_phase: '0', source: 'off' }],
      ...['10', '100', '1000'].map(v => [`${v} all`, `${Number(v).toLocaleString('en-US')} a phase, spread like those of the dead`, 'The menu “What the dead had goes to” says who gets them.', { tokens_created_per_phase: v, source: 'off' }]),
      ...['10', '100', '1000'].map(v => [`${v} one`, `${Number(v).toLocaleString('en-US')} a phase, at one agent`, 'All come up at one place, a spring. When the agent there dies, its richest neighbour gets the spring.', { tokens_created_per_phase: v, source: 'node' }, { need: TWO }]),
    ], 'If births come first a step has two phases, else one.'),
    one('sink', 'Everybody pays to live', [['off', 'no'], ['agents', 'one token a step', 'After each contest everybody loses one token, and it leaves the world. Who has none left dies. The world needs new tokens, or it runs dry.']], 'Whether tokens leave the world.'),
  ] },
  { title: 'Minds', column: 5, main: [
    one('minds', 'What does a mind know?', [...MINDS.map(([m, does], i) => [String(i), m, does, i === 3 ? only('needs signals', ['passes', 'signals', 'both']) : i === 7 ? only('needs a contest, but not of any size', ['!contested', 'nothing', 'food', 'shares']) : undefined]), ['brain', 'brain with real numbers', 'A neural net that looks at every neighbour in turn and answers all questions with numbers, so it can divide its tokens in any shares. Its size and what it sees are set below.']], 'A mind is a list of answers, one for each situation it can tell apart. Nobody trains it. It is copied, now and then with a mistake, and what survives, survives.'),
  ], more: [
    one('hidden_layers', 'Size of a brain', [['16', 'one layer of 16 units'], ['32', 'one layer of 32'], ['16-16', 'two layers of 16'], ['50-45', 'two layers, of 50 and 45'], ['50-45-40-35-30', 'five layers, of 50 to 30']], 'What a brain sees goes through these layers before it answers. Large brains take much more time.'),
    one('brain_kind', 'Numbers in a brain', [['float', 'exact, 64 bits', 'About 16 digits.'], ['float16', 'coarse, 16 bits', 'About three digits. It takes a quarter of the memory.'], ['binary', 'only −1, 0 and 1', 'Its units answer only with yes or no, and it sees each amount as steps on a scale.']], 'How exact the numbers of a brain are stored.'),
    one('brain_bits', 'Steps on a scale', n(8, 16, 32), 'A brain of −1, 0 and 1 sees each amount as so many answers of yes or no: is it more than this step?'),
    one('hidden_activation', 'How a unit answers', [['sigmoid', 'from 0 to 1', 'In brains with many layers little of what they see comes through.'], ['tanh', 'from −1 to 1', 'Far more comes through many layers.']], 'The curve that turns what reaches a unit into its answer.'),
    one('random_decisions', 'Brains are ignored', YES('All answers come from chance instead. Brains are still copied and still change, but nobody asks them. A test: what looks the same with this rule was not done by the brains.', 'Brains decide.'), 'A test of what brains are good for.'),
    one('rival', 'Every second founder has another mind', [['none', 'no', 'All founders have the same kind of mind.'], ...MINDS.map((m, i) => [String(i), m[0], '', only('is their own kind or needs more', ['!minds', String(i)], ...i === 3 ? [['passes', 'signals', 'both']] : i === 7 ? [['!contested', 'nothing', 'food', 'shares']] : [])])], 'Two kinds of minds start side by side, and children have the kind of their parent. Which one spreads?'),
  ] },
  { title: 'What a brain sees and says', column: 5, main: [], more: [
    joint('messages', 'Messages', ['exchange_messages', 'message_prepass'], [
      ['no', 'no', 'Brains read only zeros.', { exchange_messages: 'off', message_prepass: 'off' }],
      ['late', 'yes, read in the next phase', 'A brain writes while it decides. The others read it one phase later.', { exchange_messages: 'on', message_prepass: 'off' }],
      ['first', 'yes, written before all decide', 'Each phase begins with a look in which everybody only writes. So all read news. It takes twice the time.', { exchange_messages: 'on', message_prepass: 'on' }],
    ], 'Brains write numbers to each neighbour and to themselves. A brain reads four messages for each neighbour: what it wrote to itself and to that neighbour, and what that one wrote to it and to itself.'),
    one('message_amount', 'Numbers in a message', n(1, 2, 4, 5, 8, 16, 30), 'More numbers can say more, and take more time.'),
    one('self_message', 'A message to oneself holds', [['own', 'what it wrote to itself', 'A memory for the next phase.'], ['largest', 'the largest it wrote to anybody', 'Number by number. So news about one neighbour reaches all the others.']], 'All neighbours can read this message too.'),
    one('random_input_amount', 'Random numbers it sees', n(0, 1, 2, 5, 10), 'They are drawn anew for each neighbour and each look. They let one brain do different things in the same situation.'),
    one('sense_time', 'Sees the time', YES('It sees whether this is the phase of births or of the contest, and its own age.', 'It cannot tell the two phases apart but by its messages.'), 'What a brain knows of time.'),
    one('sense_last_game', 'Sees the last contest', YES('It sees what it had before it, what it and each neighbour staked on each other, and who took whose place.', 'It sees only how things are now.'), 'What a brain knows of the past.'),
  ] },
  { title: 'How minds change', column: 5, main: [
    joint('change', 'How often does a copy change?', ['mistakes', 'mutation_probability'], [
      ...[['63', 'never'], ['2', '1 time in 4'], ['3', '1 time in 8'], ['4', '1 time in 16'], ['5', '1 time in 32'], ['6', '1 time in 64'], ['8', '1 time in 256']].map(([v, t]) => [`small ${v}`, t, '', { mistakes: v }, { when: is => !brain(is) }]),
      ...[['0', 'never'], ['0.05', '5 times in 100'], ['0.2', '20 times in 100'], ['0.5', 'half of the times'], ['1', 'always']].map(([v, t]) => [`brain ${v}`, t, '', { mutation_probability: v }, { when: brain }]),
    ], 'A small mind changes in one answer. A brain changes in some of its numbers. This is the only source of anything new.'),
  ], more: [
    one('mutate_on_replication', 'When does a mind change?', [['on', 'only when it is copied', 'Into a child, or into a place its owner won. Genes work like this.'], ['off', 'at births and after every contest', 'When a child is born, and after each contest every living mind too, wherever it is. Copies into places that were won do not change by themselves.']], 'With the second far more changes happen, and what works wears away faster.'),
    joint('how_many', 'How many numbers of a brain change?', ['mutation_sparsity', 'mutation_numbers', 'inherited_step'], [
      ['share 0', 'none', 'The brain counts as a new one, but nothing in it is different. A test.', { mutation_sparsity: '0', mutation_numbers: '0', inherited_step: 'off' }],
      ...parts.map(([v, t]) => [`share ${v}`, `${t}`, 'Each number changes with this chance. Now and then as many are drawn anew.', { mutation_sparsity: v, mutation_numbers: '0', inherited_step: 'off' }]),
      ...['1', '10', '30', '100'].map(v => [`count ${v}`, `exactly ${v}`, 'So many numbers, drawn by chance. None is drawn anew.', { mutation_numbers: v, inherited_step: 'off' }, { need: REAL }]),
      ...parts.map(([v, t]) => [`own ${v}`, `as many as it inherited; at first ${t.replace('about ', '')}`, 'Each brain carries how many of its numbers change. With every change this doubles or halves, each as likely. So it can evolve.', { mutation_sparsity: v, mutation_numbers: '0', inherited_step: 'on' }, { need: REAL }]),
    ], 'If a brain changes, so many of its numbers do.'),
    one('mutation_noise_std', 'How much does a number change?', [['0', 'not at all'], ['0.05', 'very little, 0.05'], ['0.1', 'little, 0.1'], ['0.2', 'some, 0.2'], ['0.4', 'much, 0.4']], 'The usual size of a change, where 1 is the usual size of a number in a new brain.'),
    one('living_minds', 'Living minds change too', [['0', 'no'], ['6', '1 in 64 in a step'], ['8', '1 in 256 in a step'], ['10', '1 in 1,024 in a step']], 'The mind of a living agent changes with this chance in each step, without being copied.'),
    one('catch_minds', 'Losers catch the winner’s mind', [['0', 'no'], ['1', '1 time in 2'], ['3', '1 time in 8'], ['6', '1 time in 64']], 'Who loses takes over the mind of the one it lost most to, with this chance. So a mind can spread and nobody has to die.'),
  ] },
  { title: 'Islands', column: 0, main: [], more: [
    one('islands', 'Islands', YES('An agent can live on several linked places at once, with one brain for all. Its places do not fight each other.', 'Every place has a mind of its own.'), 'Whether several places can be one agent.'),
    one('islands_births', 'A child', [['joined', 'joins the island', 'It is one more place of its parent’s island.'], ['mutant', 'leaves it if its brain changed', 'Then it begins an island of its own.'], ['always', 'always leaves it', 'Every child begins an island of its own.']], 'Where a child belongs.'),
    one('islands_stakes', 'Stakes of one island on a place', [['summed', 'add up', 'So a large island wins by many small stakes.'], ['alone', 'count alone', 'The largest single stake wins the place for its island.']], 'How the places of one island attack together.'),
    one('islands_tokens', 'Tokens belong to', [['node', 'the place', 'Each place stakes only what it holds itself.'], ['island', 'the whole island', 'The island stakes all its tokens as one pile. It can use them all at one border.']], 'Whose tokens a place can stake.'),
    one('islands_keeps', 'If an island is cut in two, it stays', [['nodes', 'the part with more places'], ['tokens', 'the part with more tokens']], 'The other part becomes an island of its own.'),
    one('islands_split', 'The brain of the other part', [['changed', 'always changes'], ['chance', 'changes now and then', 'As often as other brains do.']], 'It gets a copy of the brain of the island it was cut from.'),
    one('islands_mutation', 'When else brains change', [['island', 'after a contest, the whole island', 'And at births.'], ['node', 'after a contest, one place, which leaves', 'And at births.'], ['births', 'only at births'], ['split', 'only when an island is cut']], 'All places of an island always have the same brain.'),
  ] },
  { title: 'Trials of single rules', column: 0, main: [], more: [
    one('trial', 'Another rule on trial', [['0', 'none', 'The rules above, as they are.'],
      ...[['1', 'a piece that breaks off is tied on again', 'It is linked again at the place where it broke off.', 'largest_piece'], ['2', 'its tokens stay where it broke off', 'The piece dies, but its tokens go to those it broke off from, not to anybody.', 'largest_piece'], ['3', 'a link that may not go makes its ends one', 'If a cut would break the network, the poorer end goes into the richer.', 'one_heir'], ['4', 'who hangs on one link is taken in', 'By the neighbour it hangs on.', 'one_heir'],
        ['5', 'who stands in no triangle is taken in', 'If it is poorer than all its neighbours. The richest of them takes it in.', 'one_heir'], ['6', 'the same, and its neighbours join hands', 'It dies, and its neighbours share its tokens.', 'join_hands']].map(([v, t, d, x]) => [v, t, d, only(`needs “${text('X', x)}”`, ['deaths', x])]),
      ['8', 'chance picks with whom, the mind how many', 'Where a mind chooses links it only says how many. Whom they lead to, chance decides.', only('needs links that a mind chooses', [['child_links', 'chosen'], ['links', ...BUYS]])],
      ['9', 'pieces that break off live on', 'Each by itself.', only(`needs “${text('X', 'largest_piece')}”`, ['deaths', 'largest_piece'])], ['10', 'the same, and who is alone meets a stranger', 'Who has no link left is linked to anybody, by chance.', only(`needs “${text('X', 'largest_piece')}”`, ['deaths', 'largest_piece'])],
      ['11', 'the two trades are names only', 'All food feeds everybody.', only('needs two trades', ['contested', 'food'], ['!trades', '0'])], ['12', 'nobody has looks', 'A rule that asks how somebody looks never fits.', only('needs rules that can grow', [['minds', '7'], ['rival', '7']])]], 'Rules that were tried in single experiments. Only one can be played at a time. The branches A, C, H, I and Q on the page Research tree say what came of them.'),
    one('strangers_meet', 'Everybody meets anybody', [['0', 'no'], ...[16, 64, 256, 1024].map(v => [String(v), `with a chance of ${v} in 65,536`])], 'In each step every agent meets one other out of all with this chance, and the two are linked. So pieces can grow together again.'),
    one('crumbs', 'Small pieces die', [['0', 'no'], ...[2, 8, 32].map(v => [String(v), `with ${v} agents or fewer`])], 'A piece that breaks off dies if it is that small.'),
  ] },
];
export const ROWS = GROUPS.flatMap(g => [...g.main, ...g.more]);

// ---------------------------------------------------------------- what a world says to a menu

const listed = (row, is) => row.options.filter(o => !o.when || o.when(is));
/** The answer a world gives to a menu, if it is one of those in the list. */
export const chosen = (row, is) => listed(row, is).find(o => Object.entries(o.gives).every(([k, v]) => is[k][0] === v)) || (row.id === 'how_many' && +is.mutation_numbers[0] ? row.options.find(o => o.key === `count ${is.mutation_numbers[0]}`) : undefined);
/** The settings of a menu that this world asks for. */
const asked = (row, is) => { const names = new Set(listed(row, is).flatMap(o => Object.keys(o.gives))); return row.names.filter(k => names.has(k)); };
/** Why a menu means nothing in this world, if so: a few words, and what would have to be chosen. */
export function locked(row, is) {
  if (row.needs && !met(row.needs, is)) return { say: row.needs.say, how: how(row.needs, is) };
  const names = asked(row, is), why = names.map(k => unmet(LOCKS[k], is));
  return why.some(w => !w) ? null : { say: why[0].say, how: how(why[0], is) };
}
/** Why an answer does not go with this world, if so. */
export const barred = (option, is) => option.need && !met(option.need, is) ? { say: option.need.say, how: how(option.need, is) } : null;
/** The answers of a menu here, and what stands there if the world has another value. */
export function answers(row, is) {
  const now = chosen(row, is);
  return { now: now?.key ?? '', other: now ? '' : asked(row, is).map(k => is[k][0]).join(', '), list: listed(row, is).map(o => ({ ...o, barred: o === now ? null : barred(o, is) })) };
}
/** In words: what must be chosen where, so that a rule means something. */
function how(rule, is) {
  const say = c => {
    if (c.test) return c.how;
    const no = c[0][0] === '!', name = no ? c[0].slice(1) : c[0], row = ROWS.find(r => r.names.includes(name));
    const words = [...new Set(c.slice(1).map(v => `“${(row.options.find(o => o.gives[name] === v) || { text: v }).text}”`))].join(' or ');
    return `choose ${no ? 'something other than ' : ''}${words} under “${row.label.replace('?', '')}”`;
  };
  const open = rule.all.map(c => Array.isArray(c[0]) ? c.some(x => holds(x, is)) ? '' : c.map(say).join(', or ') : holds(c, is) ? '' : say(c)).filter(Boolean);
  return `First ${open.join(', and ')}.`;
}

// ---------------------------------------------------------------- to change a world

/** Settings that go together. Who chooses the first gets the others too, for without them there is no such world. */
const FULL = { allocation: 'full' }, ALONE = { pool: 'off', tag_rate: '0', locks: 'off' }, SINGLE = { two_parents: 'no', mate_pays: 'off' };
const WHOLE = { round: 'births_first', contested: 'shares', births: 'shares', links: 'lapse', deaths: 'estate' };
const WITH = {
  'winner=larger': { revolt_tokens: 'both' }, 'winner=lottery': { revolt_tokens: 'both' },
  'wealth_guard=heads': FULL, 'wealth_guard=limit': FULL, 'wealth_guard=level': FULL, 'pool=genotype': { islands: 'off', ...FULL }, 'pool=family': { islands: 'off', ...FULL }, 'locks=on': { islands: 'off', ...FULL },
  'link_search=off': { link_steering: 'random', link_consent: 'mutual' }, 'max_age=0': { buy_life: 'off' },
  'brain_kind=binary': { hidden_activation: 'sigmoid', inherited_step: 'off', mutation_numbers: '0' }, 'islands=on': { mutate_on_replication: 'off', ...ALONE, ...SINGLE, ...FULL },
  'islands_births=joined': { islands_mutation: 'island' }, 'islands_mutation=births': { islands_births: 'mutant' },
  'prune_after=never': { prune_needs: '0' }, 'link_cost=held': WHOLE, 'round=births_only': { ...WHOLE, round: 'births_only', contested: 'nothing', prune_after: 'births', islands: 'off', source: 'off', sink: 'off', network: 'free' },
  'network=fixed': { prune_after: 'never', link_cut: 'off', link_search: 'off', link_steering: 'random', link_consent: 'mutual', link_upkeep: 'off', upkeep_to: 'end', link_cost: 'nothing', islands: 'off', max_age: '0', buy_life: 'off', allow_gifting: 'off', sense_gifts: 'off', ...SINGLE, source: 'off', sink: 'off', tokens_created_per_phase: '0' },
};
for (const v of ['weakest_first', 'strongest_first']) WITH[`allocation=${v}`] = { wealth_guard: 'off', islands: 'off', ...ALONE };

/** The same world with one answer changed: `gives` are the settings it stands for. What must change with it is wished for too, and the engine leaves out what has no meaning any more. */
export function changed(address, is, gives) {
  const at = k => is[k]?.[0], wish = Object.assign({}, gives, ...Object.entries(gives).map(([k, v]) => k === 'link_cost' && allLarge(is) ? {} : WITH[`${k}=${v}`]), gives), will = k => wish[k] ?? at(k);
  // Only births: then nothing is contested, and each part of a step is set by itself.
  if (at('round') === 'births_only' && !wish.round && Object.entries(WITH['round=births_only']).some(([k, v]) => k in WHOLE && will(k) !== v && k !== 'round')) wish.round = 'births_first';
  // Who says on what a cut depends wants links to be cut.
  if ('prune_needs' in gives && at('prune_after') === 'never') wish.prune_after = will('round') === 'births_only' ? 'births' : 'contest';
  if (will('winner') !== 'coalition' && will('wealth_guard') === 'heads') wish.wealth_guard = 'off';
  if (will('islands') === 'on' && will('islands_births') === 'joined') Object.assign(wish, SINGLE, will('islands_mutation') === 'births' && { islands_mutation: 'island' });
  // Small minds answer fewer questions than a brain.
  if (will('minds') !== 'brain' && will('births') === 'shares') Object.assign(wish, { allow_handover: 'off', allow_gifting: 'off', sense_gifts: 'off', link_search: 'off', link_steering: 'random', link_consent: 'mutual', link_upkeep: 'off', upkeep_to: 'end', link_cut: 'off' });
  // Whether to look for strangers is asked when children are born by shares.
  if (will('births') !== 'shares') Object.assign(wish, { link_search: 'off', link_steering: 'random', link_consent: 'mutual' });
  if (will('minds') !== 'brain' && will('contested') === 'shares') Object.assign(wish, FULL, ALONE);
  // Only what is another value now. What was chosen stands first.
  return `${address};${Object.entries(wish).filter(([k, v]) => k in gives || is[k] && at(k) !== v).map(([k, v]) => `${k}=${v}`).join(',')}`;
}

/** One menu changed by chance, from those that mean something and do not make a world larger or slower. */
export function chance(address, is) {
  const slow = ['total_tokens', 'founders', 'allocation', 'hidden_layers', 'messages', 'message_amount', 'extinction_threshold', 'new_tokens', 'sink', 'random_decisions', 'network', 'trial', 'strangers_meet', 'crumbs', 'rival'];
  const free = ROWS.filter(r => !slow.includes(r.id) && !locked(r, is) && !(r.id === 'minds' && is.round[0] === 'births_first')).map(row => [row, answers(row, is)]).map(([row, a]) => [row, a.list.filter(o => o.key !== a.now && !o.barred)]).filter(x => x[1].length);
  const [row, list] = free[Math.floor(Math.random() * free.length)], option = list[Math.floor(Math.random() * list.length)];
  return [changed(address, is, option.gives), { row, option }];
}

/** After a change: what of it stayed out, and which other menus have another answer now, in words. */
export function beside(before, is, { row, option }) {
  const out = Object.entries(option.gives).some(([k, v]) => is[k][0] !== v), now = chosen(row, is);
  if (out) return `“${row.label}”: “${option.text}” does not go with the other rules here. It stays “${now?.text ?? asked(row, is).map(k => is[k][0]).join(', ')}”.`;
  const others = before ? ROWS.filter(r => r !== row && !locked(r, before) && !locked(r, is)).map(r => [r, chosen(r, before), chosen(r, is)]).filter(([, a, b]) => b && a?.text !== b.text) : [];
  return others.length ? `Changed with it: ${others.map(([r, , b]) => `“${r.label.replace('?', '')}” is now “${b.text}”`).join(', ')}.` : '';
}
