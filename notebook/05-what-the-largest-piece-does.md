# What "only the largest piece lives on" does, and a local rule that falls short

Three laws with loops grow in structure only with the help of a rule that no agent could follow: only the largest piece of the network lives on. **We now know why that rule works: it keeps dropping whatever hangs by a thread. We have not found a local rule that does the same.** The best one brings the loops back, but not the growth.

## Why the old rule works

It does several things at once, so we took them apart.

- **Cut links freely, but tie every broken piece on again:** almost all loops are gone, and there is little or no growth. So free cutting is not the reason.
- **Drop the pieces, but leave their tokens where they broke off:** two of the three laws still grow. The third died in its largest worlds.
- **Start small:** the rule breaks the large ring that every world starts from, and the world grows again from a small piece. But started small by hand, two of the three laws still need the rule to grow. So the start is not the reason either.

## The best local rule so far

An agent goes when it holds nothing together:

- it has only one link, or
- it has just two, to two agents that are not linked to each other, and is poorer than both. Those two are then linked instead.

Its tokens go to the neighbours it had. The network never breaks, and there is no number to tune. In an address it is the digit X 3. Four other local rules did worse.

## How we nearly fooled ourselves

With this rule and six new seeds, one law went from 2.6 to 25.5 times the clumping of chance, as strong as with the old rule. The predictions held. Then we looked at a picture of the world: it was still one long ring, the shape it had started from.

So the worlds were played again from 32 agents instead of a large ring. Clumping in the world, divided by clumping in its random twin, at 65,536 tokens:

| world | old rule, large ring | old rule, small start | new rule, large ring | new rule, small start |
|---|---|---|---|---|
| `101103301-g8-m3-u4-t4096-s5` | 26.0 | 25.4 | 25.5 | 0.9 |
| `321303321-g0-m3-u4-t4096-s5` | 15.4 | 16.1 | 7.7 | 3.1 |
| `212303300-g0-m3-u4-t4096-s5` | 24.3 | 8.8 | 3.4 | 7.4 |

In the first two laws the old rule gives the same from both starts. The new one does not. What had grown were patches along the old ring.

## How sure is this?

- Medians of three seeds, and of six for the new rule from the large ring. Single worlds differ widely.
- The third law was unclear here, with three seeds. With six new seeds it does keep growing from the small start with the old rule (55.4 at 65,536 tokens). The second does not when it is played longer from the ring.
- From now on growth counts only if it holds from both starts. The seven other laws that seemed to grow have now been tested that way, and none holds. See the next page.
- The new rule does not fit everywhere. In the original Graph of Life it takes the poor away too soon, and all nine worlds died.
