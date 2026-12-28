---
id: O
title: Beautiful and simple
status: open
choice: author
recommendation: follow
closest: M1
---
## Summary
- **Asked:** Which worlds does the author find beautiful, and can simple rules make them?
- **Found:** A hint from 82 choices: the author liked worlds that are nearly trees with a few loops. Later the author asked for more loops and no centre. A search through 1,568 laws found five that pass our tests for that in new worlds. All five have springs and veins.
- **Open:** Whether the author likes those five. The second round of choices was not played.
- **Stands:** Set aside by the author. Searched our own laws only: tree U asks again.

*Covers all up to O3. Updated on 27 December 2026.*

## Question
Which laws make worlds that look alive and beautiful, with rules as simple as possible?

## Why
**The author asked for it.** A very simple law whose world is a little less beautiful is worth as much as a beautiful one with more rules. No number in this project says what is beautiful, so the author decides, two worlds at a time.

## The tournament
The page **Compare** plays two worlds side by side. Beside the pictures stand the numbers that matter for the choice: kinds of lives, kinds of mind, births, inequality, and how long the program is that plays the same rules (the one on the page Learn). One can say that one is better or slightly better, call them equally good, or like neither. Both can skip 1,000 steps at once, and the colours can show wealth, age, mind, links, loops or neighbourhoods, always the same in both.

- **Who takes part:** laws from the atlas with rules that agents can follow, whose worlds have at least 100 agents and nobody who is linked with everybody. Agents must live for a while and then make room for others: at most 8 births a step for 100 agents, at least 1 in 5 steps, and half of the agents older than 8 steps but younger than 0.6 of the world. Faster worlds flicker, slower ones stand still. For each kind of contest up to ten, chosen to be as unlike each other as possible. Three guests are there for comparison: the original law, the healthy law of branch M, and the same with two trades.
- **All begin alike:** 4,096 tokens, 32 founders.
- **Points as in chess:** a win against a strong world counts for more. "Slightly better" lies halfway between a win and a draw. With "neither" both lose points. Each world is shown a few times first. Then those with about the same points meet.

`lab/beauty.py` reads the choices. It says who leads, and what the preferred worlds have more of.

## O1. What do the liked worlds have in common?
**First round, 23 December 2026:** 82 choices between 41 worlds. A world's liking is the average over its meetings: 1 for better, 0.75 for slightly better, 0.5 for equally good, 0.25 and 0 for the other side, and 0 for both when neither was liked (`lab/taste.py`).

**The liked worlds lie in the middle: they are nearly trees, but with a few loops.**

| kind of world | worlds | liking, on average | at 0.5 or more |
|---|---|---|---|
| a few loops: at most 1.15 links for each agent, and 10 to 65% of the agents in loops or between them | 12 | 0.52 | 8 |
| a pure tree: fewer than 10% there | 15 | 0.16 | 0 |
| more loops than that | 14 | 0.19 | 1 |

The numbers beside the pictures say little: the preferred world had more kinds of lives in 27 of 44 choices, and the shorter program in 20 of 44. Half of the choices foresee the other half with a rank correlation of 0.46, so the taste is steady but not sharp.

**This was found by looking.** The lines between the three kinds were drawn after seeing the choices. So it needs a test with worlds nobody has seen.

## O2. Does it hold for new worlds?
**The second round:** up to 14 new worlds with a few loops, up to 5 pure trees and 5 with more loops, and the 8 liked best in the first round. All new laws come from the atlas and were not in the first round. All live and are busy, as before. The page does not say which world is of which kind, but the author has read the pattern, so the test is not blind.

**Closest earlier experiment:** O1. The same page and the same measure, with other worlds.

**Prediction, written on 23 December 2026 before these worlds were shown:** after at least 45 new choices, the new worlds with a few loops have an average liking at least 0.2 higher than the new pure trees, and at least 0.2 higher than the new worlds with more loops.

## O3. Organic, and without a centre
**Asked for by the author:** worlds that look less like trees, more organic and more decentralized. No number says "organic". So this is a translation into numbers, made by looking at pictures of a few worlds. Whether it is a good one, only the author can say.

**Five tests, fixed before the search** (`lab/organic.py`). A world passes if all hold:
1. *Alive and always in motion:* busy, as on the page Compare.
2. *Wide loops:* at least 30% of the agents are in loops or between them, with 1.03 to 1.5 links for each agent, and few triangles (clustering at most 0.1).
3. *No hub:* nobody has more than 16 links, and the numbers of links are not spread out widely.
4. *Nobody holds it together:* if the most important agent goes, at most 30% are cut off.
5. *Long ways:* from one agent to another it takes at least 1.3 times as many steps as in the same network dealt out by chance. Without this a net looks like a tangled ball. With it there are places that are far from each other.

**Played:** 4,096 tokens, 32 founders, only laws that agents can follow (X is not 2).
- *First stage, one world of 2,048 steps for each law:* 800 laws with contests, drawn by chance (200 with moves on links, 200 with stakes on links, 400 with stakes on places), and all 768 laws of the flow world that drop food at the own place, with 8 springs and veins (`Ce8 Cv1`).
- *Second stage:* each law that passes, with five new seeds (2 to 6) and twice as many steps. **A law counts if at least 3 of the 5 new worlds pass.** The first world does not count, because whoever is picked out of many is partly lucky.

**Closest earlier experiments:** O1, I6 (all laws of the flow world, but without springs, and looking for growth) and R2.

**Seen before the prediction:** 28 of the 1,568 laws, one of them passes: C4F2P3-B1H3-X0-L5K0 with springs and veins. The tests were made with its picture in mind.

**Prediction, written on 24 December 2026 before these worlds were played.**
1. Between 20 and 80 laws pass the first stage.
2. Springs and veins have a larger share of laws that pass than contests have.
3. At least half of the laws that pass the first stage count after the second.
4. C4F2P3-B1H3-X0-L5K0 with springs and veins is one of them.

**Result, 24 December 2026** (`lab/organic.py`, 1,568 worlds and then 135):

| first stage | laws | pass |
|---|---|---|
| contests: moves on links | 200 | 1 |
| contests: stakes on links | 200 | 0 |
| contests: stakes on places | 400 | 0 |
| springs and veins | 768 | 26 |

1. **Held.** 27 laws pass the first stage.
2. **Held, clearly.** 26 of 768 laws with springs and veins pass, and 1 of 800 with contests.
3. **Wrong.** Only 5 of the 27 count after the second stage, not half.
4. **Wrong.** C4F2P3-B1H3-X0-L5K0 passes in 2 of 5 new worlds.

**The five laws, all with `Ce8 Cv1`,** middle values of five worlds:

| law | worlds that pass | links for each agent | in loops | ways, against chance | kinds of lives |
|---|---|---|---|---|---|
| C4F2P3-B0H4-X1-L3K0 | 4 of 5 | 1.38 | 78% | 1.9 | 24.6 |
| C4F2P3-B1H3-X0-L7K0 | 4 of 5 | 1.06 | 38% | 1.4 | 15.3 |
| C4F2P3-B1H0-X0-L5K0 | 3 of 5 | 1.07 | 34% | 2.2 | 13.1 |
| C4F2P1-B0H4-X0-L1K0 | 3 of 5 | 1.43 | 84% | 2.0 | 22.4 |
| C4F2P3-B0H4-X1-L1K0 | 3 of 5 | 1.46 | 88% | 1.4 | 20.6 |

**Why so few pass twice** (`lab/organic.py watch`, looked at afterwards, not predicted). The tests look at one moment, and these worlds do not keep still. Read every 256 steps from step 1,024 on, each of the five laws passes at 31 to 42 of 65 moments. Many worlds swing: one world of C4F2P3-B0H4-X1-L1K0 falls to 57 agents and comes back to 1,389. The two laws of R3 with hubs like stars, C4F2P0-B0H3-X0-L2K0 and C4F2P2-B0H4-X0-L0K0, never pass, and their size changes by a tenth at most. So here steady worlds have hubs, and worlds without hubs rise and fall. That is seven laws, and no test of a cause. *(A hint.)*

**What the tests miss:** in some of these worlds most agents sit in one dense crowd with a few arms (C4F2P1-B0H4-X0-L1K0, C4F2P3-B0H4-X1-L3K0). Nobody is a hub there, and still it is a centre. None of the five tests sees that. Whether these worlds look organic is for the author to say.

## Next
If it holds, the lab can look for such worlds by itself among the laws nobody has played. If it does not, the second round says what the first one missed.
