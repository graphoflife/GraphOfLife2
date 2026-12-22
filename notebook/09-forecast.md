# Loops can be forecast, growth not yet

The goal of this project has two halves: find simple laws whose network gets more complex the larger the world is, and say so from the rules alone. This was the first try at the second half. **We can say which laws make loops. We tried twice to say which laws grow, and failed twice.** But the search found four new laws that do.

## What works: loops

A loop is a way through the network that comes back to where it started. Without loops a network is a tree.

Some of it follows from the rules without any world being played. Only two rules can add a loop: a child is linked to neighbours of its parent, or agents buy links. We looked at 99 laws without such a rule that had been set aside. None had more than one loop, the ring every world starts from.

Whether loops stay is harder. We gave the computer six numbers worked out from the rules, such as how many loops a birth adds. It learned from one half of 400 laws and was tested on the other half. Given a law with loops and one without, it ranks the right one first in 92 of 100 cases. Still, the plain digits of the law did as well as our worked-out numbers.

## What does not work: growth

A law grows if clumping, compared with a random twin, rises from 4,096 to 16,384 to 65,536 tokens, both from a large ring and from 32 agents.

| forecast | named laws that grow | other laws that grow |
|---|---|---|
| three rules together: enough for two, linked to all neighbours of the parent, only the largest piece lives on | 2 of 20 | 1 of 20 |
| the same, and links stay where they are | 1 of 18 | 3 of 20 |

All 78 laws were new. The forecasts were published before the first run. Each came from a pattern in earlier worlds that looked clear, and neither held up in new ones.

## Four new laws that grow

| world | clumping at 65,536 tokens, from the ring and from 32 agents |
|---|---|
| `322103200-g0-m2-u4-t4096-s1-f32` | 35.8 and 34.9 |
| `322103210-g0-m2-u4-t4096-s1-f32` | 41.4 and 32.1 |
| `211103211-g0-m2-u4-t4096-s1-f32` | 28.1 and 32.6 |
| `213203200-g0-m2-u4-t4096-s1-f32` | 11.0 and 11.3 |

Before, only two laws had passed this test, 101103201 and 212303200. In none of the four does one agent hold the world together.

## What we foresaw and what we did not

- That loops can be forecast: foreseen, and right.
- That at least 5 of 20 named laws grow: wrong, twice.
- That links must stay where they are: wrong. Two of the four new laws move links.

## How sure is this?

- **Corrected on the day it was written.** This page first counted five new laws. The fifth, 101103200, plays exactly the same worlds as the known 101103201: where agents play a game on their links, it makes no difference whether a token is locked in a link or only has to be there. One more law had been counted twice in the same way.

- Each of the four has six seeds from each start. None has been played above 65,536 tokens. An earlier law levelled off one size later.
- All worlds had minds that remember, or that also listen, and one rate of change. Other minds were not tried.
- The four came out of 78 tries, so one of them may be luck. They need new seeds or a larger size before we build on them.
