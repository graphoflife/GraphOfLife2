---
id: E
title: Forecast from the rules
status: open
choice: none
recommendation: follow
closest: G-S06
---
## Question
Can we say from the rules alone, without playing, whether a law keeps growing?

## Why
It is the second half of the goal in the charter, and nothing has been done for it yet. 2 of the 400 laws of the first screen kept growing in every test so far. What do these two have that the others lack?

## How it is tested
Always saying "nothing grows" is right for 99 of 100 laws and useless. So a forecast must find laws that do something, and it is counted how many it finds.

The 400 laws of the first screen (A1) are split in two halves by a sum over their digits. Everything is built on one half. The other half is opened once. That screen cannot test a forecast of growth itself: 18 of the 20 laws that passed it did not hold up later. So there are two steps: first **loops**, which the screen can test, then **growth**, which only new laws can test.

## E1. Which laws make loops?
**What the rules say without any fitting:** count links less agents. A move keeps the number of links. A cut only takes links. A dead agent leaves behind fewer links than it had. A child linked to its parent only, or with links handed over, adds one link and one agent. So only two rules can ever add a loop: a child linked to a neighbour of its parent (H 2, 3, 4), and a bought link (L 4 to 7). With all others a world never has more loops than the ring it starts from: one.

**What has to be fitted:** whether the loops stay. Six numbers are worked out from the digits: how many loops a birth adds, whether links vanish with the dead, whether links step on, whether unused links go, whether tokens pass by themselves, and whether anything is contested. A smooth function of their weighted sum gives the chance that a law makes loops. **A law makes loops** if its world of the screen (16,384 tokens, 1,024 steps) has more than 0.1 loops per agent and at least 500 agents.

It is compared with three others: "no law makes loops", "every law that can", and the same fit on the bare digits without any thinking. **Order** is how often a law with loops is ranked above one without: 1 is perfect, 0.5 is chance. On the half to learn from, each law left out once, the numbers reach 0.91 and the bare digits 0.92.

**Closest earlier experiments:** A1, whose worlds are read again, and G-S06. No new worlds are played.

**Prediction, written on 22 December 2026 before the other half was opened.** The laws of the other half that passed A1 were known, their loops too for three of them.
1. No law that cannot add loops has more than one.
2. The worked-out numbers reach an order of at least 0.85, and are right for more laws than "no law makes loops".
3. They are not better than the bare digits by more than 0.05.

**Result, 22 December 2026: all three held.** Read with `lab/forecast.py test`: 199 laws, 18 make loops.

| forecast | right | loops found | order |
|---|---|---|---|
| no law makes loops | 181 | 0 of 18 | 0.50 |
| every law that can | 117 | 18 of 18 | 0.77 |
| worked-out numbers | 183 | 10 of 18 | 0.92 |
| bare digits | 184 | 11 of 18 | 0.92 |

1. The 99 laws that cannot add loops have at most one loop. This needs no fitting: it follows from the rules.
2. The numbers rank the laws well (0.92). But cut into yes and no they are right for only 2 laws more than "no law makes loops".
3. Thinking did not beat the bare digits.

Loops stay mainly where a birth adds many and where links vanish with the dead.

## E2. Which laws grow?
All worlds played so far may be used now. Nine laws with H 3, B 0 and X 2 and the old rules for links were played. At the sizes and seeds of their first look six of them clump more at 16,384 tokens than at 4,096, by a factor of 1.4 or more. 101103201 and 212303200, the only laws that keep growing in every test, are among them.

**The forecast:** a network grows if three rules come together. A child is born when there is enough for two (B 0). It is linked to all neighbours of its parent it has room for (H 3), so a place is copied with its surroundings. And links vanish with the dead, only the largest piece lives on (X 2). A second guess: it helps if the winner gets the loser's tokens (F 1), as in five of the six.

**The test:** forty laws nobody has played, drawn by `lab/forecast.py draw` so that all digits show evenly. Something is contested in all of them, and none buys links.
- 20 with all three rules: 10 with F 1, 10 with another F.
- 20 that can make loops too, but have exactly one of the three rules different. This is harder than 20 laws drawn from all, most of which are near-trees.

Each is played for 4,096 steps from the ring and from 32 founders. **A law grows** if from both starts the median clumping over the twin rises from 4,096 to 16,384 to 65,536 tokens and ends at 2 or more. Seeds 1 to 3 come first. Laws that do not rise in the first step cannot pass and are not played larger. Laws that grow get seeds 4 to 6, and then the median of all six decides.

**The forecast works** if the named laws grow more often than the others by more than luck gives in 1 of 20 cases (Fisher's exact test, one-sided). With none of the others growing, 5 of 20 are enough.

**Closest earlier experiments:** A3, where each of the three rules was changed in three laws that were known to grow. Here the laws are new, and the forecast comes first.

**Prediction, written on 22 December 2026 before the first of these runs:**
1. At least 5 of the 20 named laws grow, and at most 1 of the 20 others.
2. More of the 10 with F 1 grow than of the 10 with another F.
3. Not even half of the named laws grow. So the three rules are needed more than they are enough.
