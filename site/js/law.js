// The questions about a world in words, with every answer it can have. engine/src/names.rs says where they stand in its number.
// Each: letter, setting, question, answers (word in the engine, on the page, what it does), and what is meant.
export const QUESTIONS = [
  ['C', 'contested', 'What is contested?', [
    ['nothing', 'nothing', 'Nobody fights.'],
    ['moves', 'links, by a small game', 'On every link the two neighbours play one round of a small game, such as rock, paper, scissors. The loser pays one token.'],
    ['links', 'links, by stakes', 'Everybody puts tokens on its links. On each link the two stakes are compared.'],
    ['places', 'places, by equal stakes', 'Everybody puts all its tokens on places: its own and those of its neighbours. The mind can only mark each place with nothing, a little or a lot. The tokens go in equal parts to the places with the highest mark. So 100 tokens on two places are always 50 and 50. Who gets the lost ones is a question of its own.'],
    ['food', 'nothing: food runs downhill', 'Nobody fights. In every step each token that an agent holds falls off with a small chance and is food from then on. Food runs to the neighbour with the least food. Everybody eats one token of the food at its place in each step, or dams the place, so that no food runs away.'],
    ['shares', 'places, by stakes of any size', 'The same, but the mind can give each place its own share. So 100 tokens can be 70, 25 and 5, or all on one place. Who wins a place always gets everything that was staked there. And a mind can give only a part of a stake to a coalition.'],
  ], 'What agents fight about in every step. By stakes means: everybody splits its tokens over several fields at once, without seeing what the others do, and on each field the stakes are compared. This is known as the Blotto game. Who wins a place moves a copy of its mind in. There are two contests over places. They differ in how finely a mind can divide its tokens.'],
  ['D', 'winner', 'Who wins?', [
    ['larger', 'the larger stake', 'More tokens win, always.'],
    ['lottery', 'a lottery', 'Twice the stake, twice the chance. The small one can win too.'],
    ['coalition', 'the larger, unless a coalition outbids it', 'Neighbours can join against a place. If together they put down more than the largest stake, one of them wins. With equal stakes that is the strongest of them. With stakes of any size it is the one whose stake makes the sum large enough, counted from the smallest.'],
  ], 'How stakes are compared. Coalitions are only for places.'],
  ['F', 'lost', 'Where do lost tokens go?', [
    ['back', 'back', 'The stake goes back. On links the loser still pays the winner one token.'],
    ['winner', 'to the winner', 'The winner gets it. On a place, all stakes stay there, for its new mind.'],
    ['ground', 'to the ground', 'It falls down at that place. Whoever lives there picks up one token in each step.'],
    ['neighbours', 'to the neighbours', 'It is spread over the neighbours. Where food runs downhill, those with the least food come first.'],
  ], 'What happens to the tokens a loser put down, or to those that wear off where food runs downhill. None is ever lost to the world.'],
  ['P', 'passes', 'What else passes along links?', [
    ['nothing', 'nothing', 'Nothing.'],
    ['tokens', 'tokens', 'Everybody with two tokens or more gives one to its poorest neighbour, if that makes the two more equal.'],
    ['signals', 'signals', 'Everybody shows a signal, 0, 1 or 2, before the others decide. It means only what evolution makes of it. Minds that listen can use it.'],
    ['both', 'both', 'Tokens and signals.'],
  ], 'What neighbours exchange apart from the contest.'],
  ['B', 'births', 'When is a child born?', [
    ['enough', 'with enough for two', 'As soon as an agent could put two tokens on each link and on its own place. The child gets half.'],
    ['choice', 'by choice, with one token or half', 'The mind decides: none, a child with one token, or one with half of all tokens.'],
    ['win', 'after a win', 'Who gained tokens in this step gives half of the gain to a child.'],
    ['shares', 'by choice, with any number of tokens', 'The mind says how large a part of its tokens a child would get, and for each of its neighbours whether the child is linked to it too. Whether it can also give links away, and which links come by chance, stands under Births. Who gives nothing has no child.'],
  ], 'A child always gets its tokens from its parent, and a copy of the parent’s mind that may hold a mistake.'],
  ['H', 'child_links', 'Which links does it get?', [
    ['parent', 'its parent', 'Only the parent.'],
    ['handed_over', 'half of its parent’s', 'Each of the parent’s other links is handed over with a chance of one half. The parent loses them.'],
    ['one_more', 'one neighbour’s too', 'The parent and one of the parent’s neighbours. That makes a triangle.'],
    ['many', 'as many as it has room for', 'The parent and as many of the parent’s neighbours as the child has tokens for.'],
    ['chosen', 'those the parent chooses', 'The parent’s mind says yes or no to each of its neighbours. The child is linked to those with a yes, as far as it has tokens for them. The parent keeps its own links.'],
  ], 'The child is always linked to its parent. This says who else it meets. Without more links than one, no loops can form.'],
  ['X', 'deaths', 'What if an agent dies?', [
    ['join_hands', 'neighbours join hands', 'Its neighbours are linked to each other, one to the next, so the network stays whole.'],
    ['one_heir', 'one heir takes its links', 'Its richest neighbour takes over its links.'],
    ['largest_piece', 'only the largest piece lives on', 'Its links vanish. If the network falls apart, all but the largest piece die and their tokens fall on the others by chance. This looks at the whole network at once, so it is not local.'],
    ['no_passage', 'one heir; who is only a passage goes too', 'As with one heir. Besides, who hangs on one link is taken in by that neighbour, and who only passes between two strangers goes if it is poorer than both.'],
    ['estate', 'each point is set by itself', 'How old an agent can get, whether its neighbours join hands, what becomes of pieces that break off and who gets the tokens: each has a menu of its own under Death and tokens.'],
  ], 'An agent without tokens dies. This says how its gap is closed, and who else must go.'],
  ['L', 'links', 'How do links move?', [
    ['stay', 'never', 'Links stay.'],
    ['step_on', 'the loser steps on', 'Who lost lets go of the neighbour it lost most to, and links to a neighbour of that neighbour.'],
    ['cut', 'unused ones are cut', 'A link that no token passed in this step is cut. Where food runs downhill, only with a chance of 1 in 32.'],
    ['step_on_and_cut', 'the loser steps on, unused ones are cut', 'Both together.'],
    ['buy', 'agents buy new ones', 'In each step everybody meets one neighbour of a neighbour, by chance. If its mind says yes, it pays that agent one token and the two are linked. No old link is lost.'],
    ['buy_and_step_on', 'the loser steps on, agents buy', 'Both together.'],
    ['buy_and_cut', 'unused ones are cut, agents buy', 'Both together.'],
    ['buy_step_on_and_cut', 'all three', 'Losers step on, unused links are cut, and agents buy links.'],
    ['lapse', 'unused ones are cut, set by itself', 'When a link counts as unused, which ones may be cut, whether links cost upkeep and whether agents look for new ones: each has a menu of its own under Links.'],
  ], 'How the network changes apart from births and deaths.'],
  ['K', 'link_cost', 'What does a link cost?', [
    ['room', 'room for a token', 'An agent can have no more links than tokens. The tokens stay free to use.'],
    ['locked', 'a locked token at each end', 'The same, and one token for each link is locked and cannot be staked.'],
    ['nothing', 'nothing', 'Links are free. Then something else must bound them, such as the cutting of unused links.'],
    ['held', 'a token that the link holds', 'Who makes a link pays one token. It comes free when the link ends. So there can never be more links than tokens. Only where births come first, tokens are given and staked in any size, and links and deaths are set by themselves.'],
  ], 'Links must cost something, or something must cut them. Else everybody would be linked to everybody.'],
];
export const MINDS = [
  ['one fixed move', 'Does the same to everybody.'],
  ['compares wealth', 'Sees if a neighbour is poorer, as rich or richer.'],
  ['remembers', 'Also knows what that neighbour did to it last time.'],
  ['listens', 'Also hears the signal that neighbour shows. Without signals this is the same as remembering.'],
  ['small neural net', 'Knows the same as a listener, but its answers come from a small neural net with 8 hidden units. A mistake changes one weight, so several answers can change together.'],
  ['large neural net', 'Knows the same as the small net, but has 32 hidden units instead of 8. It can do nothing the small one could not. What differs is how one mistake changes its answers.'],
  ['large net that sees more', 'The large net again, but it also sees how many tokens and how many links both sides have, in steps of 2, 4, 8 and 16, and what it did itself last time. So it can treat a hub unlike a newcomer.'],
  ['rules that can grow', 'A list of rules, and the list can grow. A rule says: if that neighbour is so rich, did this to me last time, and looks like that, then do this. How somebody looks is its own rules, written as zeros and ones. An agent can use only as many rules as it has tokens. Only for worlds with a contest.'],
];
export const GAMES = { 0: 'the simplest', 8: 'rock, paper, scissors' };
/** The world the pages begin with. */
export const BASELINE = 'C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1';

/** The answer to a question as it stands in a number: `answer('C3D2F1…', 'D')` is 2. */
export const answer = (number, letter) => +(new RegExp(`${letter}(\\d+)`).exec(number)?.[1] ?? 0);

/** What the page Learn needs of a world, out of all settings the engine has told. */
export function plain(address, is) {
  const at = k => +/\d+/.exec(is[k][3])[0], v = k => +is[k][0];
  return { number: address, law: QUESTIONS.map(q => at(q[1])), g: v('game_of_moves'), m: at('minds'), u: v('mistakes'), t: v('total_tokens'), s: v('seed'), d: v('trial'),
    w: v('wear'), y: v('trades'), a: v('die_by_chance'), b: at('two_parents'), c: v('least_child') > 1 ? v('least_child') : 0, e: v('springs'), i: v('catch_minds'), l: v('living_minds'), n: +(is.wealth_guard[0] === 'heads'),
    v: at('veins'), q: v('ring_links') > 2 ? v('ring_links') : 0, p: v('ring_moved'), keep: v('keep_home'), weigh: v('incumbency') };
}
