# Of ten laws that seemed to grow, two are left

Ten laws had passed our test for growing structure. We tested them harder: from a small start, with new seeds, and for four times as long. **Two of the ten still keep growing. For the other eight, what looked like growth came from the start of the world, or it stops when the world gets older.**

## What went wrong before

Every world starts as one large ring of agents. Seven of the ten laws build hardly any loops. In five of them the network still had exactly one loop after 1,024 steps: the ring it started from, with branches on it. A larger world has a longer ring, and that looked like more structure. From the small start none of the seven holds up in all our tests. A picture shows it at once: open the first world below and let it run.

| world | what it is |
|---|---|
| `C1F3P3-B1H0-X1-L1K0-M3-T4096-S2` | from the large ring: still a ring with branches |
| `C1F3P3-B1H0-X1-L1K0-M3-R0f32-T4096-S2` | the same law from 32 agents: a branched tree |
| `C2D1F2P3-B0H3-X2-L0K0-M3-R0f32-T4096-S2` | a law that holds: groups of many sizes, joined by loops |

## The three laws with loops

Clumping in the world, divided by clumping in its random twin, after 4,096 steps. Medians of three worlds, and of six for C3D2F1P3-B0H3-X2-L2K1:

| law | start | 4,096 tokens | 16,384 | 65,536 | keeps growing |
|---|---|---|---|---|---|
| C1F1P1-B0H3-X2-L0K1 | ring | 7.6 | 9.9 | 27.4 | yes |
| | 32 agents | 4.4 | 8.7 | 13.4 | yes |
| C2D1F2P3-B0H3-X2-L0K0 | ring | 4.2 | 18.4 | 29.2 | yes |
| | 32 agents | 4.7 | 8.9 | 40.3 | yes |
| C3D2F1P3-B0H3-X2-L2K1 | ring | 3.1 | 7.0 | 6.9 | no |
| | 32 agents | 2.9 | 6.2 | 10.4 | yes |

C3D2F1P3-B0H3-X2-L2K1 is the one closest to the original Graph of Life. After 1,024 steps it still passed. Played longer, it levels off from the ring, first with three seeds and then again with six new ones.

C2D1F2P3-B0H3-X2-L0K0 looks best. In the worlds we drew it has no single centre, but many groups of all sizes. Agents stake tokens on their links there, and a lottery decides who wins.

## What we foresaw and what we did not

- That most of the seven laws would fail: foreseen, and right.
- That C2D1F2P3-B0H3-X2-L0K0 would fail: wrong. Three seeds had misled us, and six new ones made it the clearest case.
- That all three laws with loops would last: wrong. One does not.
- Two other laws nearly die out when played longer. From the ring, C2D1F0P3-B2H1-X0-L2K0 goes from 26,000 agents to 3,600. So 1,024 steps were too few to judge by.

## How sure is this?

- The two laws hold from two starts, at two ages, and up to 65,536 tokens. After 4,096 steps that rests on three seeds each, and single worlds differ widely.
- Three sizes cannot tell growth without limit from growth that stops later.
- Both laws need the rule that only the largest piece lives on. That rule is not local, and we have no local one that does the same.
