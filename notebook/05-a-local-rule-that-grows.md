# A local rule can replace "only the largest piece lives on", in one law of three

**Being checked again, 22 December 2026.** Under the new rule the worlds stay one long ring, the shape they start from. So this page claims too much until the worlds have been played from another start.

Three laws with loops grew in structure only with the help of a rule that no agent could follow: only the largest piece of the network lives on. **We found a rule that looks no further than an agent's neighbours and brings the loops back in all three laws.** In one of them structure grows as strongly as before. In the other two it grows for a while and then stops.

## Why the old rule worked

It does three things at once, so we took it apart.

- **Cut links freely, but tie every broken piece on again:** almost all loops are gone, and there is little or no growth. So free cutting is not the reason.
- **Drop the pieces, but leave their tokens where they broke off:** two of the three laws still grow. The third died in its largest worlds.

So what matters is the **dropping**. What hangs by a thread is lost, and what is held by loops stays.

## The new rule

An agent goes when it holds nothing together:

- it has only one link, or
- it has just two, to two agents that are not linked to each other, and is poorer than both. Those two are then linked instead.

Its tokens go to the neighbours it had. The network never breaks, this never gives anybody more links, and there is no number to tune. In an address it is the digit X 3.

Four other local rules did worse. Two are worth knowing. If two agents become one whenever a link has to go, everything runs together into a giant hub. If only the tips are dropped, long empty chains are left in two of the three laws.

## What it does

Clumping in the world, divided by clumping in its random twin. Medians of six new seeds, and of three at the largest size.

| world | 4,096 tokens | 16,384 | 65,536 | 262,144 | with the old rule, 65,536 |
|---|---|---|---|---|---|
| `101103301-g8-m3-u4-t4096-s5` | 2.6 | 6.4 | 25.5 | 31.1 | 26.0 |
| `321303321-g0-m3-u4-t4096-s5` | 3.2 | 4.6 | 7.7 | 7.2 | 15.4 |
| `212303300-g0-m3-u4-t4096-s5` | 2.5 | 3.2 | 3.4 | 3.6 | 24.3 |

The largest hub joins about 1% of the agents or fewer, and separate centres multiply about as fast as the tokens. So this is not one dense core.

## How sure is this?

- The rule was the best of five tried on the same seeds. So it was played again with six new seeds, with the prediction written first. It held.
- The first law also grows at two other mutation rates, up to 65,536 tokens. The other two each fail at one rate.
- We foresaw that the second law would go on at 262,144 tokens. It did not.
- The last step of the first law is small. It may be slowing down too.
- The rule does not fit everywhere. In the original Graph of Life it takes the poor away too soon, and all nine worlds died.
