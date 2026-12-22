---
id: E
title: Forecast from the rules
status: open
choice: none
recommendation: stop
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

**Result, 22 December 2026: the forecast does not work.** Read with `lab/forecast.py grow`, 624 worlds. 2 of the 20 named laws grow, and 1 of the 20 others. Luck alone gives that half the time.

1. **Wrong.** 2 of 20 named laws grow, not 5. The others stay at 1, as foreseen.
2. **Wrong.** 1 of 10 with F 1 and 1 of 10 without.
3. Held, but it says little now.

| law | start | 4,096 | 16,384 | 65,536 | links per agent | largest hub |
|---|---|---|---|---|---|---|
| 213203200 (named) | ring | 2.1 | 5.7 | 11.0 | 5.1 | 7% |
| | small | 1.5 | 7.4 | 11.3 | 4.8 | 6% |
| 321203211 (named) | ring | 0.3 | 0.9 | 2.1 | 5.6 | 1% |
| | small | 1.5 | 3.4 | 4.9 | 27.1 | 11% |
| 101003332 (X 3) | ring | 1.0 | 2.3 | 4.0 | 12.6 | 83% |
| | small | 1.2 | 1.9 | 3.9 | 4.7 | 82% |

Medians of six seeds after 4,096 steps. In 101003332 one agent is linked to four fifths of the world. That is a star, not order at many scales. **213203200 is the clear find:** it is the third law that keeps growing from both starts after 4,096 steps.

**Why the forecast looked better than it was:** it was read off worlds with one start, one seed and 1,024 steps. Only three of those nine laws had been played by the harder rule used here, and two of them had held.

## E3. Do links have to stay where they are?
**Read afterwards in E2:** the three laws that last, 101103201, 212303200 and 213203200, share two more digits. Links never move and are never cut for being idle (L 0), and something passes between neighbours beside the contest (P 1 to 3). Of the 14 laws of E2 with the three rules and L 1 to 3 one grew. That was seen after the run, so it needs new laws.

**The test:** the same as in E2, with forty new laws. All have H 3, B 0, X 2 and P 1 to 3. In 20 links stay (L 0). In 20 they move, or idle ones are cut (L 1 to 3). Starts, sizes, steps, seeds and the rule for growing are those of E2. **Closest earlier experiment:** E2.

**The forecast works** by the same measure: more laws with L 0 grow than luck gives in 1 of 20 cases.

**Prediction, written on 22 December 2026 after E2 and before these runs:**
1. At least 5 of the 20 laws whose links stay grow, and at most 1 of the 20 others.
2. In every law with L 0 that grows, the largest hub has fewer than a tenth of all agents at 65,536 tokens (median over both starts).
3. Fewer than half of the laws with L 0 grow.

**Corrected on 22 December 2026, later the same day.** Where nothing is staked (C 0 and 1), K 0 and K 1 are the same rule: a locked token only matters for stakes. So 101103200 is the known law 101103201, and 101203200 was already played in E2 as 101203201. The first group had 18 new laws, of which 1 grows, not 20 with 2. The numbers below are left as they were first written, and what they become is said at the end.

**Result, 22 December 2026: this forecast does not work either.** Read with `lab/forecast.py stay`, 720 worlds. 2 of the 20 laws whose links stay grow, and 3 of the 20 others.

1. **Wrong.** 2 instead of 5, and 3 instead of at most 1. With three seeds it was 4 and 3. Two of the four did not hold with six.
2. **Held.** In 101103200 and 322103200 the largest hub has 0.3% of the agents.
3. Held, but it says little now.

**What the search found by the way:** seven of the sixty laws with the three rules grow in E2 and E3 together. Five of them clearly: they reach 11 or more from both starts, the largest hub never has more than 7% of the agents, and no world died. Medians of six seeds after 4,096 steps:

| law | start | 4,096 | 16,384 | 65,536 | links per agent |
|---|---|---|---|---|---|
| 101103200 | ring | 4.8 | 10.9 | 29.3 | 3.1 |
| | small | 4.9 | 8.1 | 18.9 | 2.6 |
| 211103211 | ring | 3.3 | 5.1 | 28.1 | 2.6 |
| | small | 3.9 | 12.2 | 32.6 | 2.5 |
| 213203200 | ring | 2.1 | 5.7 | 11.0 | 5.1 |
| | small | 1.5 | 7.4 | 11.3 | 4.8 |
| 322103200 | ring | 5.8 | 13.7 | 35.8 | 4.0 |
| | small | 3.0 | 15.6 | 34.9 | 3.7 |
| 322103210 | ring | 7.2 | 12.3 | 41.4 | 4.9 |
| | small | 5.4 | 15.2 | 32.1 | 3.7 |

101103200 differs from 101103201, which was known, only in what a link costs. The other two of the seven are weak: 200103231 reaches 3.0 and 2.6, and 321203211 reaches 2.1 and 4.9, with a few dense agents in the middle.

**Looked at:** 101103200, 211103211, 213203200 and 322103200 were drawn from the small start. None shows a ring. The first two are many small groups on long branches, the other two have several dense groups joined to each other.

**Read afterwards, not foreseen:**
- Where links stay, there is more clumping: 7.4 against 1.9 at 16,384 tokens for the middle law, and 327 of 400 pairs of laws lie that way. So L 0 seems to say how much clumping there is, not whether it goes on rising.
- 5 of the 17 laws in which only tokens pass (P 1) grow, 2 of the 38 with signals (P 2 and 3), and none of the 5 with neither.

Both would need new laws again. Two such patterns have now failed on new laws, so they should not be believed yet.

**After the correction:** 1 of 18 laws whose links stay grows, and 3 of 20 others. Of the 58 new laws with the three rules in E2 and E3 six grow, four of them clearly: 211103211, 213203200, 322103200 and 322103210. Of the laws in which only tokens pass, 4 of 16 grow. The answer stays the same: the forecast does not work.

## Where this leaves the question
**Loops can be forecast from the rules, growth cannot yet.** The three rules narrow the search: about 1 law in 10 among them grows. But nothing we tried says which one.

A limit of the test: "rises at both steps" throws out a law that goes 7.2, 11.8, 11.0 from one start and 7.1, 10.9, 20.1 from the other (320103201). A forecast of how much clumping there is at 65,536 tokens would use more of what the worlds say than yes and no.
