// The digits of a law in words. The engine settles which laws have a meaning.
// Each: letter, question, options, what is meant, and what each option does.
export const DIGITS = [
  ['C', 'What is contested?', ['nothing', 'links, by a small game', 'links, by stakes (Blotto)', 'places, by stakes (Blotto)', 'nothing: food runs downhill'],
    'What agents fight about in every step. Blotto means: everybody splits its tokens over several fields at once, without seeing what the others do, and on each field the stakes are compared.',
    ['No fight at all.', 'On every link the two neighbours play one round of a small game, such as rock, paper, scissors. The loser pays one token.', 'Everybody puts tokens on its links. On each link the two stakes are compared.', 'Everybody puts its tokens on its own place and on the places of neighbours. Who wins a place moves a copy of its mind in. The original Graph of Life works like this.', 'Nobody fights. In every step each token that an agent holds falls off with a chance of 1 in 32 and is food from then on. Food runs to the neighbour with the least food. Everybody eats one token of the food at its place in each step, or dams the place, so that no food runs away.']],
  ['D', 'Who wins?', ['the larger stake', 'a lottery', 'the larger, unless a coalition outbids it'],
    'How stakes are compared. It has no meaning where links are contested by a small game, or where nobody fights.',
    ['More tokens win, always.', 'Twice the stake, twice the chance. The small one can win too.', 'Neighbours can join against a place. If together they put down more than the largest stake, the strongest of them wins. Only for places.']],
  ['F', 'Where do lost tokens go?', ['back', 'to the winner', 'to the ground', 'to the neighbours'],
    'What happens to the tokens a loser put down, or to those that wear off where food runs downhill. None is ever lost to the world: their number never changes.',
    ['The stake goes back. On links the loser still pays the winner one token.', 'The winner gets it. On a place, all stakes stay there, for its new mind.', 'It falls down at that place. Whoever lives there picks up one token in each step.', 'It is spread over the neighbours. Where food runs downhill, those with the least food come first.']],
  ['P', 'What else passes along links?', ['nothing', 'tokens', 'signals', 'both'],
    'What neighbours exchange apart from the contest.',
    ['Nothing.', 'Everybody with two tokens or more gives one to its poorest neighbour, if that makes the two more equal.', 'Everybody shows a signal, 0, 1 or 2, before the others decide. It means only what evolution makes of it. Minds that listen can use it.', 'Tokens and signals.']],
  ['B', 'When is a child born?', ['with enough for two', 'by choice', 'after a win'],
    'A child always gets its tokens from its parent, and a copy of the parent’s mind that may hold a mistake.',
    ['As soon as an agent could put two tokens on each link and on its own place. The child gets half.', 'The mind decides: none, a child with one token, or one with half of all tokens.', 'Who gained tokens in this step gives half of the gain to a child.']],
  ['H', 'Which links does it get?', ['its parent', 'half of its parent’s', 'one neighbour’s too', 'as many as it has room for', 'those the parent chooses'],
    'The child is always linked to its parent. This says who else it meets. Without more links than one, no loops can form.',
    ['Only the parent.', 'Each of the parent’s other links is handed over with a chance of one half. The parent loses them.', 'The parent and one of the parent’s neighbours. That makes a triangle.', 'The parent and as many of the parent’s neighbours as the child has tokens for.', 'The parent’s mind says yes or no to each of its neighbours. The child is linked to those with a yes, as far as it has tokens for them. The original Graph of Life let the parent choose too.']],
  ['X', 'What if an agent dies?', ['neighbours join hands', 'one heir takes its links', 'only the largest piece lives on', 'one heir; who is only a passage goes too'],
    'An agent without tokens dies. This says how its gap is closed, and who else must go.',
    ['Its neighbours are linked to each other, one to the next, so the network stays whole.', 'Its richest neighbour takes over its links.', 'Its links vanish. If the network falls apart, all but the largest piece die and their tokens fall on the others by chance. This is the original rule, and the only one here that is not local.', 'As with one heir. Besides, who hangs on one link is taken in by that neighbour, and who only passes between two strangers goes if it is poorer than both.']],
  ['L', 'How do links move?', ['never', 'the loser steps on', 'unused ones are cut', 'the loser steps on, unused ones are cut', 'agents buy new ones', 'the loser steps on, agents buy', 'unused ones are cut, agents buy', 'all three'],
    'How the network changes apart from births and deaths.',
    ['Links stay.', 'Who lost lets go of the neighbour it lost most to, and links to a neighbour of that neighbour.', 'A link that no token passed in this step is cut. Where food runs downhill, only with a chance of 1 in 32.', 'Losers step on, and unused links are cut.', 'In each step everybody meets one neighbour of a neighbour, by chance. If its mind says yes, it pays that agent one token and the two are linked. No old link is lost.', 'Losers step on, and agents buy links.', 'Unused links are cut, and agents buy links.', 'Losers step on, unused links are cut, and agents buy links.']],
  ['K', 'What does a link cost?', ['room for a token', 'a locked token', 'nothing'],
    'Links must cost something, or everybody would be linked to everybody.',
    ['An agent can have no more links than tokens. The tokens stay free to use.', 'The same, and one token for each link is locked and cannot be staked.', 'Links are free. This is allowed only where unused links are cut, because then every link needs a token to pass it in each step.']],
];
export const MINDS = ['one fixed move', 'compares wealth', 'remembers', 'listens', 'small neural net', 'large neural net', 'large net that sees more', 'rules that can grow'];
export const MORE = {
  m: ['What a mind knows', 'A mind is a list of answers, one for each situation it can tell apart. Nobody trains it. It is copied, now and then with a mistake, and what survives, survives.',
    ['Does the same to everybody.', 'Sees if a neighbour is poorer, as rich or richer.', 'Also knows what that neighbour did to it last time.', 'Also hears the signal that neighbour shows. Without signals in the law this is the same as remembering.', 'Knows the same as a listener, but its answers come from a small neural net with 8 hidden units. A mistake changes one weight, so several answers can change together.', 'Knows the same as the small net, but has 32 hidden units instead of 8. It can do nothing the small one could not. What differs is how one mistake changes its answers.', 'The large net again, but it also sees how many tokens and how many links both sides have, in steps of 2, 4, 8 and 16, and what it did itself last time. So it can treat a hub unlike a newcomer. For its other questions it knows no more than the others.', 'A list of rules, and the list can grow. A rule says: if that neighbour is so rich, did this to me last time, and looks like that, then do this. How somebody looks is its own rules, written as zeros and ones. An agent can use only as many rules as it has tokens. Only for worlds with a contest.']],
  g: ['The game on each link', 'Used only if links are contested by a small game (C is 1). There are 51 different games of who beats whom: 2 with two moves, 7 with three and 42 with four. Number 8 is rock, paper, scissors. The page Learn shows the table of the one you chose.'],
  u: ['Mistakes in copies', 'How often a copied mind differs from the one it was copied from. This is the only source of anything new, and the only rate in most worlds. Where food runs downhill there is a second one: how fast tokens wear off. It is 1 in 32, or 1 in 64 if the address ends with -w6.'],
  y: ['Two trades', 'Only where food runs downhill. Every agent has one of two trades, and there are two kinds of food. What wears off one trade is food for the other trade only. So each needs what only the other one leaves, and neither can live alone. A child has the trade of its parent, and now and then the other one. The colour Trades shows who has which. In an address this is the part -y6.'],
  a: ['Old age', 'Every agent dies with this chance in each step, however rich it is. Its neighbours share its tokens. Without this rule only those die who have no token left. In an address this is the part -a7.'],
  b: ['Two parents', 'The mind of a child is mixed from two: each answer comes from its parent, or from one of the parent’s neighbours. In an address this is the part -b1 or -b2.'],
  c: ['The smallest child', 'A child is born with at least so many tokens. Who has no more than that has no child. In an address this is the part -c10.'],
  h: ['Home counts more', 'Only where places are contested. Three tenths of the stakes always stay at home, and a token at home counts one and a half times. In an address this is the part -h1.'],
  i: ['Infection', 'Only where links are contested. Who loses takes over the mind of the one it lost most to, with this chance. So a mind can spread and nobody has to die. In an address this is the part -i3.'],
  l: ['Living minds change', 'The mind of a living agent changes in one point with this chance in each step. Without this rule only copies change. In an address this is the part -l8.'],
  n: ['Heads count', 'Only where places are contested and coalitions may form. In a coalition everybody counts one, whatever they stake, and so does the largest stake. So two who join take a place from anybody, however rich. In an address this is the part -n1.'],
  e: ['Springs', 'Only where food runs downhill. All that wears off, anywhere, comes up again at a few places, as rain feeds springs. In an address this is the part -e8.'],
  v: ['Veins', 'Only where food runs downhill. A link carries as many tokens as it is wide. One that is full grows wider, one that is not grows narrower. The picture shows wide links thicker. Slime moulds find short ways like this. In an address this is the part -v1.'],
  q: ['Links at the start', 'Every founder starts linked to so many of its nearest on a ring, half of them on each side. The usual ring has two. The first Graph of Life had four, and 100 tokens for each founder. In an address this is the part -q4.'],
  p: ['Shortcuts at the start', 'So many of 100 links of the ring at the start lead to a founder drawn by chance instead. The first Graph of Life had 20. It has no meaning on the usual ring, which would fall apart. In an address this is the part -p20.'],
  t: ['Tokens', 'How many tokens there are. This number never changes. More tokens make a larger world: some two to ten for each agent.'],
};
export const GAMES = { 0: 'the simplest', 8: 'rock, paper, scissors' };

/** Rules named by a letter, in the order of engine/src/law.rs. */
export const LETTERS = [...'abcehilnvqp'];

export function parse(address) {
  const [law, ...rest] = address.trim().split('-');
  const p = Object.fromEntries(rest.map(x => [x[0], x.slice(1)]));
  return { law, g: +(p.g ?? 8), m: +(p.m ?? 2), u: +(p.u ?? 4), t: +(p.t ?? 4096), s: +(p.s ?? 1), d: +(p.d ?? 0), f: +(p.f ?? 0), r: p.r, w: +(p.w ?? 5), j: +(p.j ?? 0), k: +(p.k ?? 0), y: +(p.y ?? 0), ...Object.fromEntries(LETTERS.map(x => [x, +(p[x] ?? 0)])) };
}
export const text = a => `${a.law}-g${a.g}-m${a.m}-u${a.u}-t${a.t}-s${a.s}${a.d ? `-d${a.d}` : ''}${a.f ? `-f${a.f}` : ''}${a.r ? `-r${a.r}` : ''}${(a.w ?? 5) !== 5 ? `-w${a.w}` : ''}${a.j ? `-j${a.j}` : ''}${a.k ? `-k${a.k}` : ''}${a.y ? `-y${a.y}` : ''}${LETTERS.map(x => a[x] ? `-${x}${a[x]}` : '').join('')}`;
export const BASELINE = '321213222-g0-m3-u4-t4096-s1';
