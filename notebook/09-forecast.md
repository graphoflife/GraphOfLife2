# What the rules tell us before a world is played

The goal of this project has two halves: find simple laws whose network gets more complex the larger the world is, and say so from the rules alone. This was the first try at the second half. **We can say which laws make loops. We tried twice to say which laws grow, and failed twice. Then we asked for a number instead of yes or no, and that worked.** The search also found four new laws that grow.

## What works: loops

A loop is a way through the network that comes back to where it started. Without loops a network is a tree.

Some of it follows from the rules without any world being played. Only two rules can add a loop: a child is linked to neighbours of its parent, or agents buy links. We looked at 99 laws without such a rule that had been set aside. None had more than one loop, the ring every world starts from.

Whether loops stay is harder. We gave the computer six numbers worked out from the rules, such as how many loops a birth adds. It learned from one half of 400 laws and was tested on the other half. Given a law with loops and one without, it ranks the right one first in 92 of 100 cases. Still, the plain digits of the law did as well as our worked-out numbers.

## What does not work: growth, yes or no

A law grows if clumping, compared with a random twin, rises from 4,096 to 16,384 to 65,536 tokens, both from a large ring and from 32 agents.

| forecast | named laws that grow | other laws that grow |
|---|---|---|
| three rules together: enough for two, linked to all neighbours of the parent, only the largest piece lives on | 2 of 20 | 1 of 20 |
| the same, and links stay where they are | 1 of 18 | 3 of 20 |

All 78 laws were new. The forecasts were published before the first run. Each came from a pattern in earlier worlds that looked clear, and neither held up in new ones.

## What works again: how much a law clumps

Yes or no throws much away. So the next forecast was a number: how much more a network clumps than its random twin, counted in doublings. A short formula says it from three things: whether links stay, whether tokens pass to poorer neighbours, and whether agents fight for places.

It was tested on 80 laws nobody had played, in 320 worlds. **Given two of them, it says which one clumps more in 74 of 100 cases.** It accounts for 0.44 of the differences between laws. Because chance moves every world, no forecast could get above 0.89.

It also says something about size. The eight laws with the highest forecast gained 0.57 doublings when the world got four times larger. The eight with the lowest lost 0.05.

Two limits. It was tested only on laws with the three rules of the first forecast in the table above. And our reasons did not help: a plain fit on the answers is just as good. So we can say how much, but we do not know why.

## Four new laws that grow

| world | clumping at 65,536 tokens, from the ring and from 32 agents |
|---|---|
| `C3D2F2P1-B0H3-X2-L0K0-M2-R0f32-T4096-S1` | 35.8 and 34.9 |
| `C3D2F2P1-B0H3-X2-L1K0-M2-R0f32-T4096-S1` | 41.4 and 32.1 |
| `C2D1F1P1-B0H3-X2-L1K1-M2-R0f32-T4096-S1` | 28.1 and 32.6 |
| `C2D1F3P2-B0H3-X2-L0K0-M3-R0f32-T4096-S1` | 11.0 and 11.3 |

Before, only two laws had passed this test, C1F1P1-B0H3-X2-L0K1 and C2D1F2P3-B0H3-X2-L0K0. In none of the four does one agent hold the world together.

## What we foresaw and what we did not

- That loops can be forecast: foreseen, and right.
- That at least 5 of 20 named laws grow: wrong, twice.
- That links must stay where they are: wrong. Two of the four new laws move links.
- That the formula ranks 68 to 80 of 100 pairs right: foreseen, and right.
- That the formula has smaller errors than the plain answers: wrong.

## How sure is this?

- **Corrected on the day it was written.** This page first counted five new laws. The fifth, C1F1P1-B0H3-X2-L0K0, plays exactly the same worlds as the known C1F1P1-B0H3-X2-L0K1: where agents play a game on their links, it makes no difference whether a token is locked in a link or only has to be there. One more law had been counted twice in the same way.
- Each of the four has six seeds from each start. At 262,144 tokens, C3D2F2P1-B0H3-X2-L0K0 and C3D2F2P1-B0H3-X2-L1K0 clearly go on. C2D1F3P2-B0H3-X2-L0K0 does too, but not firmly. For C2D1F1P1-B0H3-X2-L1K1 it was not shown.
- All worlds had minds that remember, or that also listen, and one rate of change. Other minds were not tried.
- The four came out of 78 tries, so one of them may be luck. The first two of the table have held up at a larger size, the others need more seeds.
