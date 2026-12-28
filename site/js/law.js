// The questions about a world in words, with every answer it can have. engine/src/names.rs says where they stand in its number.
// Each: letter, setting, question, answers (word in the engine, on the page, what it does), and what is meant.
export const QUESTIONS = [
  ['C', 'contested', 'What is contested?', [
    ['nothing', 'nothing', 'Nobody fights. Tokens change hands only by births, deaths and gifts.'],
    ['moves', 'links, by a small game', 'On every link the two neighbours play one round of a small game, such as rock, paper, scissors. The mind picks one move for each neighbour. The loser pays one token. If nobody beats the other, nothing happens.'],
    ['links', 'links, by stakes', 'Everybody divides its tokens over its links and its own place. The mind marks each with nothing, a little or a lot, and the tokens go in equal parts to those with the highest mark. On each link the two stakes are compared. With equal stakes nobody wins.'],
    ['places', 'places, by equal stakes', 'Everybody puts all its tokens on places: its own and those of its neighbours. The mind can only mark each place with nothing, a little or a lot. The tokens go in equal parts to the places with the highest mark. So 100 tokens on two places are always 50 and 50. Who wins a place moves a copy of its mind in.'],
    ['food', 'nothing: food runs downhill', 'Nobody fights. Each token that an agent holds falls off with a small chance in every step, and is food from then on. Everybody eats one token of the food at its place in each step. Or it dams the place: then it eats nothing, and no food runs away. From a place without a dam one token of food runs to the neighbour with the least food, if that has less.'],
    ['shares', 'places, by stakes of any size', 'The same as with equal stakes, but the mind can give each place its own share. So 100 tokens can be 70, 25 and 5. Or it says: all on the place I like best. Who wins a place always gets everything that was staked there, and moves a copy of its mind in. Who has nothing on its place in the end dies.'],
  ], 'What agents fight about in every step. By stakes means: everybody splits its tokens over several fields at once, without seeing what the others do, and on each field the stakes are compared. This is known as the Blotto game.'],
  ['D', 'winner', 'Who wins?', [
    ['larger', 'the larger stake', 'More tokens win, always. On a place, chance decides between equal stakes.'],
    ['lottery', 'a lottery', 'One stake is drawn. Twice the stake, twice the chance. So the small one can win too.'],
    ['coalition', 'the larger, unless a coalition outbids it', 'Whoever stakes on a place can join against the largest stake there. If those who join put down more together than the largest stake, one of them wins. With equal stakes that is the strongest of them. With stakes of any size they are counted from the smallest on, and the one whose stake makes the sum large enough wins.'],
  ], 'How the stakes on one field are compared.'],
  ['F', 'lost', 'Where do lost tokens go?', [
    ['back', 'back', 'On places every loser takes its stake back. On links too, but the loser still pays the winner one token.'],
    ['winner', 'to the winner', 'The winner gets what the losers staked. On a place all stakes stay there, for its new mind.'],
    ['ground', 'to the ground', 'They fall down at the place of the fight. On links that is the place of the loser. Whoever lives there picks up one token in each step. Where food runs downhill, tokens that wear off become food at the place of who held them.'],
    ['neighbours', 'to the neighbours', 'They are dealt out evenly to the neighbours of that place. Where food runs downhill, tokens that wear off become food at the neighbours, one each, and those with the least food come first.'],
  ], 'What happens to the tokens a loser put down, or to those that wear off where food runs downhill. None is ever lost to the world.'],
  ['P', 'passes', 'What else passes along links?', [
    ['nothing', 'nothing', 'Only what the other rules move.'],
    ['tokens', 'tokens', 'After the contest everybody gives one token to its poorest neighbour, if that has at least two tokens less. No mind is asked.'],
    ['signals', 'signals', 'Everybody shows a signal, 0, 1 or 2, before the others decide. All neighbours see the same one. It means only what evolution makes of it. Small minds from “listens” on can use it. Brains with real numbers cannot, they have messages.'],
    ['both', 'both', 'Tokens and signals.'],
  ], 'What neighbours exchange apart from the contest.'],
  ['B', 'births', 'When is a child born?', [
    ['enough', 'with enough for two', 'As soon as an agent has twice as many tokens as links, and two more: enough to put two on each link and on its own place. The child gets half. No mind is asked.'],
    ['choice', 'by choice, with one token or half', 'The mind decides in each step: no child, a child with one token, or a child with half of all tokens. It sees only how many tokens it has for each link.'],
    ['win', 'after a win', 'Who has more tokens than at the start of the step gives half of the gain to a child. No mind is asked.'],
    ['shares', 'by choice, with any number of tokens', 'The mind says which part of its tokens a child would get. If that is less than the smallest child may have, there is no child. It also says to whom the child is linked.'],
  ], 'A child always gets its tokens from its parent, and a copy of the parent’s mind that may hold a mistake.'],
  ['H', 'child_links', 'Which links does it get?', [
    ['parent', 'its parent', 'Only the parent.'],
    ['handed_over', 'half of its parent’s', 'The parent, and each of the parent’s other links is given away to the child with a chance of one half. The parent loses these.'],
    ['one_more', 'one neighbour’s too', 'The parent, and one of the parent’s neighbours, drawn by chance among those with room. That makes a triangle. The parent keeps its links.'],
    ['many', 'as many as it has room for', 'The parent, and as many of the parent’s neighbours as the child has tokens for, drawn by chance. The parent keeps its links.'],
    ['chosen', 'those the parent chooses', 'The parent, and those of its neighbours to whom the parent’s mind says yes, as far as the child has tokens for them. The parent keeps its links.'],
  ], 'This says whom a child meets. Without more links than one, no loops can form.'],
  ['X', 'deaths', 'What if an agent dies?', [
    ['join_hands', 'neighbours join hands', 'Its neighbours are linked to each other in a row, one to the next. So the network stays whole.'],
    ['one_heir', 'one heir takes its links', 'Its richest neighbour is linked to all the others. So the network stays whole.'],
    ['largest_piece', 'only the largest piece lives on', 'Its links vanish. If the network falls apart, all but the largest piece die, and their tokens fall on the others by chance. This looks at the whole network at once, so it is not local.'],
    ['no_passage', 'one heir; who is only a passage goes too', 'As with one heir. Besides, who hangs on one link is taken in by that neighbour. And who has two links to two strangers, and is poorer than both, dies: the two are linked and share its tokens.'],
    ['estate', 'custom: you choose in the menus below', 'The other answers are ready-made. With this one you put a death together yourself. It opens these menus under “Details”: whether agents die of old age, whether the neighbours of the dead join hands, what happens to pieces that break off, and who gets the tokens of the dead.'],
  ], 'An agent without tokens dies. This says how its gap is closed, and who else must go.'],
  ['L', 'links', 'How do links move?', [
    ['stay', 'never', 'Links come and go only with births and deaths.'],
    ['step_on', 'the loser steps on', 'Who lost lets go of the neighbour it lost most to, and links to one of that neighbour’s neighbours, drawn by chance. Where nobody fights, everybody moves one link in each step.'],
    ['cut', 'unused ones are cut, if safe', 'A link that no token passed in this step is cut, but only if its two ends still share a neighbour. So nothing breaks off, and in a network with few triangles most unused links stay. There is one exception: with “only the largest piece lives on” under “What if an agent dies?” all unused links are cut. The detail “Pieces that break off” does not count for this. To cut all unused links in any world choose “unused ones are cut, set by itself”. Where food runs downhill, an unused link goes only as rarely as a token wears off.'],
    ['step_on_and_cut', 'the loser steps on, unused ones are cut, if safe', 'First the losers step on, then unused links are cut, by the same rule as “unused ones are cut, if safe”.'],
    ['buy', 'agents buy new ones', 'In each step everybody meets one neighbour of a neighbour, by chance. If its mind says yes, it pays that agent one token and the two are linked. No old link is lost.'],
    ['buy_and_step_on', 'the loser steps on, agents buy', 'First the losers step on, then agents buy links.'],
    ['buy_and_cut', 'unused ones are cut, if safe, agents buy', 'First agents buy links, then unused ones are cut, by the same rule as “unused ones are cut, if safe”.'],
    ['buy_step_on_and_cut', 'all three', 'First the losers step on, then agents buy links, then unused ones are cut, by the same rule as “unused ones are cut, if safe”.'],
    ['lapse', 'unused ones are cut, custom', 'All unused links are cut, whether the network breaks there or not, unless the menus below say otherwise. When a link counts as unused, which ones may be cut, whether links cost upkeep and whether agents look for new ones: you choose that yourself in the menus under “Details”.'],
  ], 'How the network changes apart from births and deaths.'],
  ['K', 'link_cost', 'What does a link cost?', [
    ['room', 'room for a token', 'An agent can have no more links than tokens. If it has too many, some are cut, or a neighbour with room takes them. The tokens stay free to use.'],
    ['locked', 'a locked token at each end', 'The same. Besides, one token for each link is locked: its owner has it, but cannot stake it.'],
    ['nothing', 'nothing', 'Links are free. Then something else must bound them, such as the cutting of unused links.'],
    ['held', 'a token that the link holds', 'Who makes a link pays one token. The link keeps it, and it comes free when the link ends. So there can never be more links than tokens.'],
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
