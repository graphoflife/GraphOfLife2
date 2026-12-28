---
id: L
title: Seen from afar
status: open
choice: none
recommendation: stop
closest: K1, B1
---
## Summary
- **Asked:** Does a network look the same if one zooms out, group by group?
- **Found:** In five laws of 14 yes, over three or four levels, and 13 of 14 are unlike chance. From near these worlds are a tangle, from afar almost a tree: loops are small, and far regions hang together by few links. Of 78 networks drawn by chance 36 are trees or nearly so after one merging. Of the 41 others 15 look the same, and none of their twins (U7).
- **Open:** Slow changes over many levels. Our worlds are too small to see them.
- **Stands:** Finished. Asked again over all settings in U7.

*Covers all up to L1. Updated on 28 December 2026.*

## Question
Does a network look the same after neighbours are merged into one agent, again and again?

## Why
**The author asked for a branch nobody had explored.** This question stands in `KNOWN.md` as asked before and never answered. It belongs to the one about critical points: at a critical point a picture looks the same from near and from afar. In K1 we looked at what is spread over a network. Here we look at the network itself.

If a law builds the same kind of network at every level, that says more than growth alone. Then we know what the next larger world will look like.

## A mistake this question brought to light
The page Structure has merged neighbours since the first day, and each world in the atlas was read that way too. Nobody had checked it. **It fails on a plain grid.** Seen from afar a grid is a grid. With our merging it turned into stars, from 2.6 links for each agent down to 1.3. Agents whose neighbours were all taken stayed alone, so a star stayed a star for ever. No result was built on these numbers. The engine and the page now use the new merging below. Worlds read before 23 December 2026 keep the older level numbers in the atlas.

**The new merging:** agents are asked in the order of chance. Who is still free takes in its free neighbours. Who is alone after that joins the group of a neighbour. Checked on networks with 16,384 agents, links for each agent, level by level (`lab/merge.py known`):

| network | links for each agent | drift |
|---|---|---|
| a grid | 2.00, 2.78, 2.94, 2.99 | 0.02 |
| a tree grown by chance | 1.00, 1.00, 1.00, 1.00 | 0.00 |
| a grid with a few far links | 2.02, 2.88, 3.57, 6.06 | 0.24 |
| links by chance | 2.04, 5.01, 19.58, 16.50 | 0.31 |
| hubs by chance | 2.00, 4.88, 16.49, 18.23 | 0.39 |

**Drift** is the power by which the links of an agent grow while agents are merged. At 0 the network looks the same at every level. The first network is left out, because it has details that no later one has. In a small network links by chance soon run out of agents to go to, so their drift is read too low, not too high.

## L1. The laws that grow
**Read:** the 14 laws of K1 with 65,536 tokens, both starts, seeds 13 to 15: 84 worlds that were played before and are played again to get their links. Beside each stands its random twin, in its largest piece.

- **Looks the same:** the middle drift is between -0.1 and 0.1 from both starts.
- **Not like chance:** it is at least 0.1 below that of the twin, from both starts.

**Closest earlier experiments:** K1, the same worlds. B1, which cut networks into halves and failed.

**Seen before the prediction:** all of K1 and K4, but no merged world.

**Prediction, written on 23 December 2026 before these worlds were merged:**
1. At most 2 of the 14 laws look the same. Two agents are only some five steps apart in these worlds, so after few levels everybody is near everybody.
2. At least 10 of the 14 are not like chance.
3. The four laws without a scale in K1 (C4F3P1-B0H3-X2-L4K0, C4F2P1-B0H4-X2-L4K0, C4F2P1-B0H3-X2-L0K0, C4F3P1-B0H3-X2-L0K0) drift less than the other ten: the middle of the four is below the middle of the ten.

**Result, 23 December 2026. Shown: 13 of the 14 laws are not like chance, and 5 look the same at every level.** Read with `lab/merge.py`, the numbers are in `notebook/data/merge.jsonl`. Four worlds of the 84 were too small to be merged twice and are left out.

1. *At most 2 look the same: wrong.* Five do, from both starts: C4F2P3-B1H4-X2-L4K0, C4F2P1-B0H4-X2-L4K0, C4F3P1-B0H4-X2-L0K0, C1F1P1-B0H3-X2-L0K1 and C2D1F1P1-B0H3-X2-L1K1.
2. *At least 10 are not like chance: right.* 13 are. Only C2D1F3P2-B0H3-X2-L0K0 fails, from 32 founders.
3. *The four laws without a scale drift less: too small to matter.* Their middle is 0.100, that of the others 0.108. So having no scale in K1 does not go with looking the same here.

**The world and its twin go opposite ways.** At the last level, with some hundred groups left, an agent of a random twin has 11 to 31 links, because everybody is near everybody. In 13 of the 14 worlds it has 1.1 to 2.3, not far from a tree, which has 1. So the loops of these worlds are small and local. Seen from afar, the dense places hang together by few links, like beads on branching strings. This fits K4, where one broken link takes off whole regions.

**What this does not say:** only three to four levels fit into worlds of this size. A slow change over many levels would not be seen.
