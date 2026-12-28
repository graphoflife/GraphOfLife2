---
id: E
title: Forecast from the rules
status: open
choice: none
recommendation: stop
closest: G-S06
---
## Summary
- **Asked:** Can we tell from the rules alone what a law will do?
- **Found:** In part. Which laws can never make loops follows from the rules without playing. In one corner of the laws a formula with three numbers ranks two new laws the right way round in 3 of 4 cases by how much they clump. Over all settings, a forecast told right for 71% of 400 new worlds whether they live. Another seed of the same world tells 90% (U12).
- **Open:** Which single law grows could not be told, in two tries. Why some laws clump more is open. How rules act together.
- **Stands:** Asked again over all settings in U12, with a better answer.

*Covers all up to E4. Updated on 28 December 2026.*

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
All worlds played so far may be used now. Nine laws with H 3, B 0 and X 2 and the old rules for links were played. At the sizes and seeds of their first look six of them clump more at 16,384 tokens than at 4,096, by a factor of 1.4 or more. C1F1P1-B0H3-X2-L0K1 and C2D1F2P3-B0H3-X2-L0K0, the only laws that keep growing in every test, are among them.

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
| C2D1F3P2-B0H3-X2-L0K0 (named) | ring | 2.1 | 5.7 | 11.0 | 5.1 | 7% |
| | small | 1.5 | 7.4 | 11.3 | 4.8 | 6% |
| C3D2F1P2-B0H3-X2-L1K1 (named) | ring | 0.3 | 0.9 | 2.1 | 5.6 | 1% |
| | small | 1.5 | 3.4 | 4.9 | 27.1 | 11% |
| C1F1P0-B0H3-X3-L3K2 (X 3) | ring | 1.0 | 2.3 | 4.0 | 12.6 | 83% |
| | small | 1.2 | 1.9 | 3.9 | 4.7 | 82% |

Medians of six seeds after 4,096 steps. In C1F1P0-B0H3-X3-L3K2 one agent is linked to four fifths of the world. That is a star, not order at many scales. **C2D1F3P2-B0H3-X2-L0K0 is the clear find:** it is the third law that keeps growing from both starts after 4,096 steps.

**Why the forecast looked better than it was:** it was read off worlds with one start, one seed and 1,024 steps. Only three of those nine laws had been played by the harder rule used here, and two of them had held.

## E3. Do links have to stay where they are?
**Read afterwards in E2:** the three laws that last, C1F1P1-B0H3-X2-L0K1, C2D1F2P3-B0H3-X2-L0K0 and C2D1F3P2-B0H3-X2-L0K0, share two more digits. Links never move and are never cut for being idle (L 0), and something passes between neighbours beside the contest (P 1 to 3). Of the 14 laws of E2 with the three rules and L 1 to 3 one grew. That was seen after the run, so it needs new laws.

**The test:** the same as in E2, with forty new laws. All have H 3, B 0, X 2 and P 1 to 3. In 20 links stay (L 0). In 20 they move, or idle ones are cut (L 1 to 3). Starts, sizes, steps, seeds and the rule for growing are those of E2. **Closest earlier experiment:** E2.

**The forecast works** by the same measure: more laws with L 0 grow than luck gives in 1 of 20 cases.

**Prediction, written on 22 December 2026 after E2 and before these runs:**
1. At least 5 of the 20 laws whose links stay grow, and at most 1 of the 20 others.
2. In every law with L 0 that grows, the largest hub has fewer than a tenth of all agents at 65,536 tokens (median over both starts).
3. Fewer than half of the laws with L 0 grow.

**Corrected on 22 December 2026, later the same day.** Where nothing is staked (C 0 and 1), K 0 and K 1 are the same rule: a locked token only matters for stakes. So C1F1P1-B0H3-X2-L0K0 is the known law C1F1P1-B0H3-X2-L0K1, and C1F1P2-B0H3-X2-L0K0 was already played in E2 as C1F1P2-B0H3-X2-L0K1. The first group had 18 new laws, of which 1 grows, not 20 with 2. The numbers below are left as they were first written, and what they become is said at the end.

**Result, 22 December 2026: this forecast does not work either.** Read with `lab/forecast.py stay`, 720 worlds. 2 of the 20 laws whose links stay grow, and 3 of the 20 others.

1. **Wrong.** 2 instead of 5, and 3 instead of at most 1. With three seeds it was 4 and 3. Two of the four did not hold with six.
2. **Held.** In C1F1P1-B0H3-X2-L0K0 and C3D2F2P1-B0H3-X2-L0K0 the largest hub has 0.3% of the agents.
3. Held, but it says little now.

**What the search found by the way:** seven of the sixty laws with the three rules grow in E2 and E3 together. Five of them clearly: they reach 11 or more from both starts, the largest hub never has more than 7% of the agents, and no world died. Medians of six seeds after 4,096 steps:

| law | start | 4,096 | 16,384 | 65,536 | links per agent |
|---|---|---|---|---|---|
| C1F1P1-B0H3-X2-L0K0 | ring | 4.8 | 10.9 | 29.3 | 3.1 |
| | small | 4.9 | 8.1 | 18.9 | 2.6 |
| C2D1F1P1-B0H3-X2-L1K1 | ring | 3.3 | 5.1 | 28.1 | 2.6 |
| | small | 3.9 | 12.2 | 32.6 | 2.5 |
| C2D1F3P2-B0H3-X2-L0K0 | ring | 2.1 | 5.7 | 11.0 | 5.1 |
| | small | 1.5 | 7.4 | 11.3 | 4.8 |
| C3D2F2P1-B0H3-X2-L0K0 | ring | 5.8 | 13.7 | 35.8 | 4.0 |
| | small | 3.0 | 15.6 | 34.9 | 3.7 |
| C3D2F2P1-B0H3-X2-L1K0 | ring | 7.2 | 12.3 | 41.4 | 4.9 |
| | small | 5.4 | 15.2 | 32.1 | 3.7 |

C1F1P1-B0H3-X2-L0K0 differs from C1F1P1-B0H3-X2-L0K1, which was known, only in what a link costs. The other two of the seven are weak: C2D0F0P1-B0H3-X2-L3K1 reaches 3.0 and 2.6, and C3D2F1P2-B0H3-X2-L1K1 reaches 2.1 and 4.9, with a few dense agents in the middle.

**Looked at:** C1F1P1-B0H3-X2-L0K0, C2D1F1P1-B0H3-X2-L1K1, C2D1F3P2-B0H3-X2-L0K0 and C3D2F2P1-B0H3-X2-L0K0 were drawn from the small start. None shows a ring. The first two are many small groups on long branches, the other two have several dense groups joined to each other.

**Read afterwards, not foreseen:**
- Where links stay, there is more clumping: 7.4 against 1.9 at 16,384 tokens for the middle law, and 327 of 400 pairs of laws lie that way. So L 0 seems to say how much clumping there is, not whether it goes on rising.
- 5 of the 17 laws in which only tokens pass (P 1) grow, 2 of the 38 with signals (P 2 and 3), and none of the 5 with neither.

Both would need new laws again. Two such patterns have now failed on new laws, so they should not be believed yet.

**After the correction:** 1 of 18 laws whose links stay grows, and 3 of 20 others. Of the 58 new laws with the three rules in E2 and E3 six grow, four of them clearly: C2D1F1P1-B0H3-X2-L1K1, C2D1F3P2-B0H3-X2-L0K0, C3D2F2P1-B0H3-X2-L0K0 and C3D2F2P1-B0H3-X2-L1K0. Of the laws in which only tokens pass, 4 of 16 grow. The answer stays the same: the forecast does not work.

## E4. How much does a law clump?
E2 and E3 asked for yes or no. Now the forecast is a number.

**The number of a world** is log2(1 + clumping over the twin) after 4,096 steps at 16,384 tokens. A dead world has 0. A world like its random twin has 1. A world that clumps 3 times as much has 2, 7 times as much 3. If one agent is linked to more than a quarter of all, or if there are fewer than 0.1 loops per agent, the world is a star or nearly a tree, and it counts as 1 at most. **The number of a law** is the mean over its seeds, then over the two starts.

**Which laws it is about:** only those with B 0, H 3 and X 2, where something is contested and no links are bought. 61 such laws were played for 4,096 steps from both starts (E2, E3 and three from A14). Outside this corner nearly all we have is short worlds from the ring with one seed. There the forecast ranks 165 laws hardly better than chance (0.55). So nothing is claimed there.

**The forecast:** 0.7 + 0.9 × kept + 1.3 × evened + 0.5 × taken over. The four weights were fitted on the 61 laws and rounded.
- **Kept** starts at 1 and is halved for each way a link can go although both its ends live and have room: links step on (L 1, 3), idle ones are cut (L 2, 3), or links cost nothing, so that only use holds them (K 2).
- **Evened** is the same number if tokens pass by themselves (P 1, 3), else 0. A token goes to the poorest neighbour. That keeps it alive, and with it its links. It needs a link that is still there.
- **Taken over** is 1 if places are contested (C 3), else 0. There the loser gets another mind and lives on. Elsewhere a way of playing spreads only by births and deaths.

The reasons were written after looking at the 61 laws. So only new laws can test them.

**On the old laws**, each left out once (`lab/amount.py learn`). Order is now how often two laws come out the right way round. Explained is the share of the spread between laws that the forecast accounts for.

| forecast | order | explained |
|---|---|---|
| the same number for every law | 0.50 | 0.00 |
| bare digits | 0.74 | 0.47 |
| worked-out numbers | 0.74 | 0.56 |

Other seeds move a law's number by about 0.3, while the laws spread by 1.0. So a perfect forecast could explain about 0.91. The numbers rank the laws no better than the bare digits. They look better when they are fitted before E3 and tried on E3 (explained 0.57 against 0.20), or the other way round (0.43 against 0.23). But the three numbers were chosen with all these laws in view, so this flatters them.

**The test:** eighty laws of the corner nobody has played, drawn from 805 so that all digits show evenly. Both forecasts for each law stand in `lab/amount.py` (`said` prints them). They are not fitted again.
- All eighty are played with 16,384 tokens, from the ring and from 32 founders, with seeds 1 and 2: 320 worlds.
- The eight laws with the highest and the eight with the lowest forecast are also played with 65,536 tokens, seeds 1 to 3: 96 worlds.

**The forecast works** if on the eighty laws its order is at least 0.65 and it explains at least 0.25. In 4,000 trials by luck alone no forecast passed (`lab/amount.py luck`). One that misses as widely as ours does on the old laws passes nearly always. If its misses are half as wide again, it passes in 3 of 4 cases.

**Thinking helps** if the worked-out numbers have the smaller error than the bare digits in at least 95 of 100 redraws of the eighty laws. If they are as good as they look, the test shows this in about 8 of 10 cases. If not shown, it stays open.

**Closest earlier experiments:** E3, from which two of the three numbers come. Here the target is a number, the forecast is one for each law, and all eighty laws are new.

**Prediction, written on 22 December 2026 before the first of these runs:**
1. The forecast works. Its order is between 0.68 and 0.80, and it explains between 0.3 and 0.6.
2. Its error is smaller than that of the bare digits. Whether this reaches 95 of 100 is open.
3. From 16,384 to 65,536 tokens the number of the eight laws with the highest forecast rises by 0.4 or more in the mean, that of the eight lowest by 0.3 or less. A chance split of the sixteen laws gives such a difference in at most 1 of 20 cases. Nothing was fitted to this step in size. But the old laws that were played that large show it: 0.7 in nine laws with a high forecast, 0.0 in five with a low one. Those had been picked because they rose before, these are not.

**Found while preparing it:** without stakes (C 0 and 1) a locked token changes nothing, so K 1 and K 0 are the same worlds, agent by agent. So C1F1P1-B0H3-X2-L0K0, listed in E3 as a new law that grows, is C1F1P1-B0H3-X2-L0K1, which was known. And C1F1P2-B0H3-X2-L0K0 of E3 is C1F1P2-B0H3-X2-L0K1 of E2. Of the laws in E3 whose links stay 18 were new, not 20, and 1 of them grew, not 2. The search found four new laws that grow clearly, not five. In E4 each such pair counts as one law.

**Result, 22 December 2026.** The forecast works.

| forecast, eighty new laws | order | explained |
|---|---|---|
| the same number for every law | 0.50 | −0.09 |
| worked-out numbers | 0.74 | 0.44 |
| bare digits | 0.75 | 0.46 |

1. **Right.** Order 0.74 and explained 0.44, both inside the ranges said before. Other seeds move a law’s number by 0.35, so no forecast could explain more than about 0.89. It says about half of what could be said.
2. **Wrong.** The worked-out numbers do not beat the bare digits. Their error is smaller in 35 of 100 redraws of the laws, and 95 were needed. That thinking helps is **not shown**. It looked better on the old laws, but the numbers had been chosen with those in view.
3. **Right.** From 16,384 to 65,536 tokens the eight laws with the highest forecast gain 0.57 in the mean, the eight lowest lose 0.05. A chance split does this in 16 of 1,000 cases. Of the eight highest, seven gain.

**Where it misses:** it says too much for C1F3P1-B0H3-X2-L1K0 (said 1.8, came out at 0.35) and for C1F3P1-B0H3-X2-L0K0 and C3D1F3P3-B0H3-X2-L0K1. It says too little for C2D0F3P3-B0H3-X2-L1K1, C2D1F2P1-B0H3-X2-L1K1 and C2D1F2P1-B0H3-X2-L3K0, which clump more than twice as much as said.

Read with `lab/amount.py read`.

## Where this leaves the question
**Said from the rules alone: which laws make loops, and about how much a law clumps.** The second holds only in the corner of the laws where a child is born with enough for two (B 0), gets as many links as it has room for (H 3), and only the largest piece lives on (X 2). There a formula with three numbers ranks two new laws the right way round in 3 of 4 cases.

**Whether one law passes the yes-or-no test of growth we could not say** (E2, E3). As a group, laws with a high forecast do gain more when the world gets larger. So the number was the better question.

**Why** some laws clump more is still open. The reasons behind the formula do no better than a fit on the digits.

The formula also does not say whether the structure is still being made or only left over from the time the world filled up. That is tree J.
