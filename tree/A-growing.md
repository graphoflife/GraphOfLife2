---
id: A
title: Growing structure
status: open
choice: none
recommendation: follow
closest: S-E000, Z-R1
---
## Summary
- **Asked:** Which laws build networks that get more structured the larger the world is?
- **Found:** Of 400 laws ten looked good at first. Longer runs, new seeds and another start left two, C1F1P1-B0H3-X2-L0K1 and C2D1F2P3-B0H3-X2-L0K0. The larger search of tree E found more, and two of those, C3D2F2P1-B0H3-X2-L0K0 and C3D2F2P1-B0H3-X2-L1K0, clearly go on at 262,144 tokens. Growth needs three rules together. One of them, that only the largest piece lives on, needs a view of the whole network.
- **Open:** A local rule that does the same. Those tried here failed, or grew only patches along the ring they began on.
- **Stands:** Rests. The local rule: tree I. Searched our own laws only: tree U asks again.

*Covers all up to A16. Updated on 27 December 2026.*

## Question
For which laws does the structure of the network go on growing with the size of the world?

## Why
This is the goal itself. Earlier screens asked whether evolution goes on. None asked how a network's structure grows with size.

## A1. A first screen
400 laws, spread so that every pair of digits shows its options about equally often. Each is played at 4,096 and 16,384 tokens for 1,024 steps, with one seed, minds that remember and listen, and rock-paper-scissors where moves are contested.

**A law passes** if its world lives with at least 500 agents at both sizes, its clumping of links is at least twice that of its random twin at 16,384 tokens, and this ratio is at least 1.4 times as large as at 4,096 tokens.

**Prediction, written on 21 December 2026 before the first run:** fewer than one law in ten passes. Most that pass let only the largest piece survive (X is 2) or let links step on (L is 1 or 3), because only these carry news of a place far beyond it.

One seed decides nothing. Laws that pass are played again with new seeds, and the next size is predicted first.

**Result, 21 December 2026:** 20 of 400 laws pass (5%), fewer than one in ten as foreseen. The reason given was wrong: 11 of the 20 let only the largest piece survive or let links step on, and about 13 would by chance.

**Read afterwards, not foreseen:** 17 of the 20 are nearly trees, with one link per agent. The three with loops, C3D2F1P3-B0H3-X2-L2K1, C2D1F2P3-B0H3-X2-L0K0 and C1F1P1-B0H3-X2-L0K1, contest different things, but share three digits: a child is born with enough for two (B 0), it gets as many links as it has room for (H 3), and only the largest piece lives on (X 2).

## A2. Is it luck?
The 20 laws are played again with seeds 2, 3 and 4 at 4,096, 16,384 and 65,536 tokens, for 1,024 steps.

**A law keeps growing** if the median over the three seeds of clumping, world over twin, is at least 2 at 65,536 tokens, and rises at both steps up in size.

**Prediction, written on 21 December 2026 before these runs:** fewer than half of the 20 laws keep growing, since they were picked for one lucky-looking seed. Two or three of the three laws with loops do.

**Result, 21 December 2026:** 10 of the 20 laws keep growing, exactly half, so "fewer than half" failed by one law. All three laws with loops do, as foreseen. Clumping, world over twin, median of three seeds:

| law | 4,096 | 16,384 | 65,536 | links per agent |
|---|---|---|---|---|
| C1F1P1-B0H3-X2-L0K1 | 3.4 | 9.8 | 26.0 | 3.3 |
| C2D1F2P3-B0H3-X2-L0K0 | 5.2 | 21.0 | 24.3 | 2.3 |
| C3D2F1P3-B0H3-X2-L2K1 | 2.1 | 7.8 | 15.4 | 3.1 |

The other seven are nearly trees and reach 2.1 to 13.6. In C2D1F2P3-B0H3-X2-L0K0 the last step is small, so it may be levelling off.

**Read alongside, not foreseen:** clumping can also grow because one dense core rules the whole world, which is not order at every scale. A count of separate centres tells the two apart. In C2D1F2P3-B0H3-X2-L0K0 the centres multiply with the world (seen through 64 steps: 16 and 5, then 19 and 15, then 106 and 133, for two seeds at 4,096, 16,384 and 65,536 tokens), and its largest hub holds 0.1% of the agents. So its growth is not one core. For C3D2F1P3-B0H3-X2-L2K1 the count is too noisy to say.

## A3. Which digit makes it grow?
Each of the three laws with loops is played with B, H or X changed alone, at 4,096, 16,384 and 65,536 tokens with seeds 2, 3 and 4.

**Prediction, written on 21 December 2026 before these runs:** growth needs loops, so H matters most. With H 0 or 1 (a child linked to its parent only, or to links handed over) none of the three laws keeps growing. With X changed at least two of three still do, because the largest piece is lost only at the edges. With B changed at least two of three stop.

**Result, 21 December 2026: all three digits are needed.** Of the 21 changed laws one keeps growing (C3D2F1P3-B2H3-X2-L2K1, a child after a win, weakly: 1.2, 1.5, 2.9).

- **H, as foreseen:** with fewer links for a child, clumping at 65,536 tokens falls from 15 to 26 down to 0.01 to 1.1.
- **B, as foreseen:** at least one of the two changes stops every law, and both stop two of them.
- **X, against the prediction:** without "only the largest piece lives on", none of the three grows. They become near-trees and reach 0.1 to 1.5.

**What it means:** X 2 is the one rule here that is not local. So far, clear growth with loops needs it. That is a problem for the goal, and the next question: is there a local rule that does the same?

**Beware:** under X 2 a dead agent's links simply vanish, and links are cut without care for the whole. This test cannot tell whether the choice of the largest piece matters or only the free cutting.

## A4. Does it depend on the mutation rate?
The three laws with loops at a change in one copy of 4 and of 64 (so far one in 16), at the same three sizes and seeds 2, 3 and 4.

**Prediction, written on 21 December 2026 before these runs:** the network's shape hardly depends on the rate. Each of the three laws keeps growing at both rates, by the rule of A2, with at most one exception among the six.

**Result, 21 December 2026: held.** Five of the six keep growing. The exception is C3D2F1P3-B0H3-X2-L2K1 at one change in 64 copies.

| law | rate | 4,096 | 16,384 | 65,536 |
|---|---|---|---|---|
| C1F1P1-B0H3-X2-L0K1 | 1 in 4 | 2.6 | 12.5 | 19.4 |
| C1F1P1-B0H3-X2-L0K1 | 1 in 64 | 6.1 | 7.1 | 22.6 |
| C2D1F2P3-B0H3-X2-L0K0 | 1 in 4 | 4.9 | 12.7 | 19.3 |
| C2D1F2P3-B0H3-X2-L0K0 | 1 in 64 | 5.5 | 9.9 | 22.8 |
| C3D2F1P3-B0H3-X2-L2K1 | 1 in 4 | 3.0 | 5.0 | 7.9 |
| C3D2F1P3-B0H3-X2-L2K1 | 1 in 64 | 1.7 | 8.9 | 4.4 |

## A5. Why does "only the largest piece lives on" matter?
That rule does three things at once. Links may be cut freely. The smaller pieces are dropped. And the tokens of the dropped fall on agents anywhere in the world. Here the three are told apart, on the three laws with loops.

**Closest earlier experiment:** G-E82 took the dropping away and kept the free cutting. The network fell apart into lone agents. So here the network is kept whole in another way.

**Two trials,** written behind the law. They look at the whole network, so they serve to find the reason and are no answer themselves.

- `Xt1`, **sewn back:** links are cut as freely as before, but a piece that breaks off is tied on again by a link and nobody is dropped.
- `Xt2`, **tokens fall in place:** the smaller pieces are dropped as before, but their tokens go to the agents they broke off from.

Each is played at 4,096 and 16,384 tokens with seeds 2, 3 and 4, beside the law as it is. **It goes on** if the median clumping, world over twin, is at least 2 at 16,384 tokens and higher than at 4,096. The size 65,536 is played only if these leave a doubt.

**Read before, from the atlas:** under X 0 and X 1 a link may be cut only where its two ends share a neighbour. So careful cutting takes away the loops and keeps every dead end. These worlds hold 2.6 tokens per agent, against 8 to 11 where the largest piece lives on.

**Prediction, written on 22 December 2026 before these runs:** dropping is what matters.

1. Sewn back, none of the three laws goes on, and all three have fewer than 1.5 links per agent at 16,384 tokens.
2. With tokens that fall in place, at least two of the three go on.
3. More than half of the dropped pieces are single agents, in each of the three laws. If so, a rule that sees only its neighbours could do most of the dropping.

**Result, 22 December 2026: dropping matters, free cutting does not.** The doubt was real, so 65,536 tokens were played too. Clumping, world over twin, median of three seeds:

| law | trial | 4,096 | 16,384 | 65,536 | links per agent | died |
|---|---|---|---|---|---|---|
| C1F1P1-B0H3-X2-L0K1 | as it is | 3.3 | 9.8 | 26.0 | 3.3 | 0 of 9 |
| | Xt1, sewn back | 1.8 | 2.9 | 3.0 | 1.1 | 0 of 9 |
| | Xt2, tokens fall in place | 9.5 | 21.3 | 51.8 | 3.5 | 0 of 9 |
| C2D1F2P3-B0H3-X2-L0K0 | as it is | 5.2 | 21.0 | 24.3 | 2.3 | 0 of 9 |
| | Xt1, sewn back | 0.2 | 0.2 | 0.2 | 1.0 | 0 of 9 |
| | Xt2, tokens fall in place | 6.8 | 4.8 | 22.9 | 2.3 | 0 of 9 |
| C3D2F1P3-B0H3-X2-L2K1 | as it is | 2.1 | 7.7 | 15.4 | 3.1 | 0 of 9 |
| | Xt1, sewn back | 0.0 | 0.0 | 0.0 | 1.0 | 0 of 9 |
| | Xt2, tokens fall in place | 2.7 | 6.2 | 0.0 | 0.0 | 5 of 9 |

1. **Sewn back: held but for one law.** All three become near-trees, as foreseen. By the letter of the rule C1F1P1-B0H3-X2-L0K1 goes on (1.8, then 2.9), and then stops at 3.0, where the law as it is reaches 26.
2. **Tokens fall in place: held.** Two of three go on at 16,384 tokens. But at 65,536 all three worlds of C3D2F1P3-B0H3-X2-L2K1 died. It drops 11 to 17% of all tokens in every step, and needs them spread again over the world. The other two do well without that.
3. **Single agents: refuted.** They are 10 to 45% of the dropped pieces and hold at most 3% of the dropped tokens. About half of the tokens or more are in pieces of more than 100 agents (`lab/pieces.py`).

**What it means:** the rule works because whatever hangs on by a thread is lost, and what is joined by loops stays. Any rule that only keeps the network whole will fail.

## A6. Two local rules in its place
Both keep the network whole and look only at neighbours. Neither has a constant to tune. When an agent dies, one heir takes its links, as under X 1.

- **X 3, joining:** when a link has to go and its two ends share a neighbour, it is cut. If they share none, the poorer end goes into the richer, with its tokens and links. So dead ends shrink together and loops stay. Which link goes is chance.
- **X 4, one link does not hold:** who has only one link is taken in by that neighbour. So hanging branches vanish from their tips, one agent a step. Links are cut as carefully as under X 1.

A third idea was not built: never cut the link to the parent, and cut the others freely. It keeps the network whole and drops nobody, which is what Xt1 tried.

**Closest earlier experiments:** A3 (X 0 and X 1 in the same laws) and A5.

The three laws with loops are played with X 3 and X 4 at 4,096 and 16,384 tokens, seeds 2, 3 and 4. A law **goes on** as in A5: median clumping, world over twin, at least 2 at 16,384 tokens and higher than at 4,096. Growth counts as the same kind only if the largest hub joins less than a tenth of the agents. The next size is predicted after this look.

**Prediction, written on 22 December 2026 before these runs:**

1. X 3 goes on in at least two of the three laws, with at least 1.5 links per agent.
2. X 4 goes on in at most one. Hanging branches are only part of what the largest piece drops, and careful cutting still takes the loops away.
3. In C3D2F1P3-B0H3-X2-L2K1 X 3 fails through one giant hub or death, since most of its links are unused in every step and so its agents join in masses.

**Result, 22 December 2026: neither rule is good enough.** Clumping, world over twin, median of three seeds:

| law | rule | 4,096 | 16,384 | links per agent | largest hub |
|---|---|---|---|---|---|
| C1F1P1-B0H3-X2-L0K1 | X 3, joining | 0.8 | 0.5 | 1.7 | 46% |
| | X 4, one link | 3.7 | 6.5 | 1.5 | 1.5% |
| C2D1F2P3-B0H3-X2-L0K0 | X 3, joining | 1.0 | 0.8 | 1.2 | 30% |
| | X 4, one link | 2.3 | 2.2 | 1.1 | 0.1% |
| C3D2F1P3-B0H3-X2-L2K1 | X 3, joining | 1.8 | 2.4 | 6.9 | 13% |
| | X 4, one link | 1.5 | 1.4 | 1.1 | 0.1% |

1. **X 3: refuted.** It goes on in one law by its numbers, and in none once the hub is counted. Who takes in others has more links than room, so it must take in still more: everything runs together into one hub.
2. **X 4: held.** It goes on in one of three. The others are left as rings and long chains, with about one link per agent, because an agent in a chain has two links and is safe.
3. **The giant hub: held** in C3D2F1P3-B0H3-X2-L2K1, but it came in all three laws, which was not foreseen.

**The numbers of the rules:** only a rule that works gets a digit. So these two are now trials, `Xt3` and `Xt4` behind a law with X 1. Their worlds are the same, only their names changed.

## A7. Whoever stands in no triangle goes
A chain is as empty as a dead end. What tells both from a place with loops, for an agent that sees only its neighbours, is that no two of its neighbours are linked: it stands in no triangle. Two rules, again without a constant:

- `Xt5`: who stands in no triangle, and is poorer than all its neighbours, is taken in by the richest. The rest is as under X 1.
- `Xt6`: the same agent dies, but its neighbours join hands and share its tokens. The rest is as under X 0. Nobody gains more than one link, so no hub can feed on it.

"Poorer than all its neighbours" keeps the rule from emptying a whole region in one step.

**Closest earlier experiment:** A6.

Played as in A6: 4,096 and 16,384 tokens, seeds 2, 3 and 4, the same two conditions (goes on, and the largest hub below a tenth).

**Prediction, written on 22 December 2026 before these runs:**

1. Xt6 goes on in at least two of the three laws, and has at least 1.5 links per agent in all three.
2. Xt5 goes on in fewer laws than Xt6, or in as many, and its largest hub is larger in at least two laws.
3. One link does not hold (Xt4) in C1F1P1-B0H3-X2-L0K1: at 65,536 tokens its clumping is above 6.5, so it goes on growing.

**Result, 22 December 2026: one local rule keeps growing in one law, and it is the simplest.**

| law | rule | 4,096 | 16,384 | 65,536 | links per agent | largest hub |
|---|---|---|---|---|---|---|
| C1F1P1-B0H3-X2-L0K1 | Xt4, one link does not hold | 3.7 | 6.5 | 13.1 | 1.4 | 0.7% |
| | Xt5, taken in | 2.8 | 2.9 | | 2.2 | 8% |
| | Xt6, shared out | 2.2 | 1.1 | | 1.8 | 4% |
| C2D1F2P3-B0H3-X2-L0K0 | Xt5, taken in | 1.0 | 0.8 | | 1.6 | 11% |
| | Xt6, shared out | 0.9 | 0.8 | | 1.7 | 17% |
| C3D2F1P3-B0H3-X2-L2K1 | Xt5, taken in | 2.0 | 3.6 | | 3.5 | 8% |
| | Xt6, shared out | 2.4 | 4.1 | | 2.7 | 1.8% |

1. **Xt6: refuted.** It goes on in one law, not in two. The other half held: loops are back in all three laws, at least 1.7 links per agent.
2. **Xt5 against Xt6: refuted.** Xt5 goes on in two laws, more than Xt6. Its hub is larger in two of three laws, as foreseen.
3. **Xt4 at the next size: held.** 13.1 is well above 6.5. This is the first local rule here that keeps growing with loops, by the rule of A2.

**What it means:** loops alone are not enough. Where a rule hands links on, hubs grow. Xt4 hands on nothing: nobody has more links after it than before.

## A8. No passages
- `Xt7`: one link does not hold, as in Xt4. And who has just two links, to two that are not linked to each other, and is poorer than both, goes as well. The two are linked instead and halve its tokens. So tips and chains both vanish, and nobody ever gains a link. The rest is as under X 1.

**Closest earlier experiment:** A7.

Played as before at 4,096 and 16,384 tokens, seeds 2, 3 and 4. Beside it the next size, 65,536, for the three cases of A7 that went on: Xt5 in C1F1P1-B0H3-X2-L0K1 and in C3D2F1P3-B0H3-X2-L2K1, Xt6 in C3D2F1P3-B0H3-X2-L2K1.

**Prediction, written on 22 December 2026 before these runs:**

1. Xt7 goes on in at least two of the three laws, and its largest hub stays below a tenth in all three.
2. In C1F1P1-B0H3-X2-L0K1 it clumps more than Xt4 at 16,384 tokens (above 6.5).
3. Of the three cases at the next size, at least two are above their value at 16,384 tokens.

**Result, 22 December 2026: Xt7 goes on in all three laws, without a hub.**

| law | rule | 4,096 | 16,384 | 65,536 | links per agent | largest hub |
|---|---|---|---|---|---|---|
| C1F1P1-B0H3-X2-L0K1 | Xt7, no passages | 2.8 | 11.4 | | 1.9 | 2.6% |
| | Xt5, taken in | 2.8 | 2.9 | 1.6 | 2.1 | 5% |
| C2D1F2P3-B0H3-X2-L0K0 | Xt7, no passages | 2.5 | 2.9 | | 1.6 | 0.4% |
| C3D2F1P3-B0H3-X2-L2K1 | Xt7, no passages | 2.8 | 5.1 | | 1.7 | 0.2% |
| | Xt5, taken in | 2.0 | 3.6 | 4.0 | 3.2 | 11% |
| | Xt6, shared out | 2.4 | 4.1 | 1.8 | 2.4 | 1.0% |

1. **Xt7 goes on in at least two: held,** in all three, and no hub comes near a tenth.
2. **More than Xt4 in C1F1P1-B0H3-X2-L0K1: held,** 11.4 against 6.5.
3. **The next size for Xt5 and Xt6: refuted.** Only one of the three rises, and it has the largest hub.

**Beware:** five rules were tried on the same three seeds, and the best was kept. Some of its lead may be luck.

## A9. Is Xt7 luck?
Xt7 in the three laws at 4,096, 16,384 and 65,536 tokens, all with six new seeds, 5 to 10. A law **keeps growing** by the rule of A2: the median over the seeds rises at both steps and is at least 2 at 65,536 tokens.

**Closest earlier experiments:** A2 (the same laws with X 2) and A8.

**Prediction, written on 22 December 2026 before these runs:**

1. At least two of the three laws keep growing. If one fails, it is C2D1F2P3-B0H3-X2-L0K0.
2. The largest hub joins less than a tenth of the agents in every law at 65,536 tokens (median).
3. It is order at many places and not one core: the number of separate centres, seen through 64 steps, is larger at 65,536 tokens than at 16,384 in at least two laws.
4. Xt7 stays below what X 2 reached at 65,536 tokens (26.0, 24.3 and 15.4) in all three laws.

If the first two hold, Xt7 gets the digit X 3.

**Read this with A12: the growth below hangs on the large ring at the start.**

**Result, 22 December 2026: not luck. All three laws keep growing under a local rule.** Median of six new seeds:

| law | rule | 4,096 | 16,384 | 65,536 | links per agent | largest hub | centres, by size |
|---|---|---|---|---|---|---|---|
| C1F1P1-B0H3-X2-L0K1 | Xt7 | 2.6 | 6.4 | 25.5 | 1.8 | 1.1% | 18, 86, 339 |
| C2D1F2P3-B0H3-X2-L0K0 | Xt7 | 2.5 | 3.2 | 3.4 | 1.6 | 0.1% | 10, 52, 178 |
| C3D2F1P3-B0H3-X2-L2K1 | Xt7 | 3.2 | 4.6 | 7.7 | 1.7 | below 0.1% | 23, 97, 366 |

All four predictions held. None of the 54 worlds died. The separate centres multiply about as fast as the tokens, so this is not one core.

**How strong it is:** in C1F1P1-B0H3-X2-L0K1 the local rule does as well as "only the largest piece" (25.5 against 26.0, so the fourth prediction held only just). In C3D2F1P3-B0H3-X2-L2K1 it reaches half. In C2D1F2P3-B0H3-X2-L0K0 it rises so little that it may be levelling off.

**The trial that worked is now the answer X 3.** So `C1F1P1-B0H3-X3-L0K1-M2-T4096-S2` is one of its worlds.

## A10. X 3 at other mutation rates
The charter asks for three rates. The three laws with X 3, at a change in one copy of 4 and of 64 (so far one in 16), at the three sizes and seeds 2, 3 and 4.

**Closest earlier experiments:** A4 (the same with X 2) and A9.

**Prediction, written on 22 December 2026 before these runs:** at least four of the six cases keep growing by the rule of A2, and C1F1P1-B0H3-X3-L0K1 and C3D2F1P3-B0H3-X3-L2K1 do at both rates. Any exception is C2D1F2P3-B0H3-X3-L0K0, whose growth is weak.

**Result, 22 December 2026: half right.** Four of the six keep growing, as foreseen. But C3D2F1P3-B0H3-X3-L2K1 fails at one change in 4 copies, which was ruled out. C1F1P1-B0H3-X3-L0K1 is the only law that grows at all three rates.

| law | rate | 4,096 | 16,384 | 65,536 | keeps growing |
|---|---|---|---|---|---|
| C1F1P1-B0H3-X3-L0K1 | 1 in 4 | 2.6 | 3.7 | 13.2 | yes |
| | 1 in 64 | 1.7 | 4.0 | 23.2 | yes |
| C2D1F2P3-B0H3-X3-L0K0 | 1 in 4 | 1.8 | 2.9 | 3.6 | yes |
| | 1 in 64 | 2.8 | 3.8 | 3.4 | no |
| C3D2F1P3-B0H3-X3-L2K1 | 1 in 4 | 2.7 | 4.8 | 3.5 | no |
| | 1 in 64 | 3.5 | 6.8 | 10.6 | yes |

## A11. One size more
The doubt that is left: do C2D1F2P3-B0H3-X3-L0K0 and C3D2F1P3-B0H3-X3-L2K1 level off? The three laws with X 3 at 262,144 tokens, one change in 16 copies, seeds 5, 6 and 7. They are compared with the medians of six seeds at 65,536 tokens (A9).

**Closest earlier experiment:** A9.

**Prediction, written on 22 December 2026 before these runs:**

1. C1F1P1-B0H3-X3-L0K1 goes on: its median is above 25.5.
2. C3D2F1P3-B0H3-X3-L2K1 goes on, but slowly: above 7.7 and below 15.
3. C2D1F2P3-B0H3-X3-L0K0 has levelled off: its median is below 5.

**Read this with A12.**

**Corrected on 22 December 2026:** the ruler for clumping ended too early in nearly all worlds of 262,144 tokens (tree K). So “two have levelled off” is not shown. It is measured again in K1.

**Result, 22 December 2026: one law goes on, two have levelled off.** Medians, the first three sizes from A9:

| law | 4,096 | 16,384 | 65,536 | 262,144 | largest hub | centres at 262,144 |
|---|---|---|---|---|---|---|
| C1F1P1-B0H3-X3-L0K1 | 2.6 | 6.4 | 25.5 | 31.1 | 0.3% | 1,287 |
| C3D2F1P3-B0H3-X3-L2K1 | 3.2 | 4.6 | 7.7 | 7.2 | below 0.1% | 1,478 |
| C2D1F2P3-B0H3-X3-L0K0 | 2.5 | 3.2 | 3.4 | 3.6 | 0.1% | 727 |

1. **C1F1P1-B0H3-X3-L0K1: held.** But the last step is small, 1.2 times for four times the tokens. It may be slowing down as well.
2. **C3D2F1P3-B0H3-X3-L2K1: refuted.** It does not rise any more.
3. **C2D1F2P3-B0H3-X3-L0K0: held.**

Every world here is 1,024 steps old. A larger world may need longer to finish what it builds, and this was not tested.

## A12. Is it the rule, or the ring at the start?
**A mistake found by looking at a world.** Every world starts as one large ring, one agent for every four tokens. Under X 3 it stays one. The typical distance between two agents at 65,536 tokens (median of six seeds) is 46 in C1F1P1-B0H3-X3-L0K1, 245 in C2D1F2P3-B0H3-X3-L0K0 and 641 in C3D2F1P3-B0H3-X3-L2K1, and from there to 262,144 tokens it grows about as fast as the world. Under X 2 it is 20, 31 and 8, and hardly grows. So the many separate centres in A9 are patches along a ring that know nothing of each other. **They were read as a good sign, and they are not.**

X 2 also does a fourth thing, which A5 missed. In the first steps it breaks the ring and keeps one piece: in the worlds looked at, at most 3,100 of 16,384 agents are left after four steps, and in one law 36 after the first. The world then grows again from there. So its effect may come from this small beginning, and not from dropping pieces ever after.

**The test:** the three laws with X 1, X 2 and X 3, started from three founders who share all tokens (`Rf3` behind the address), at 4,096, 16,384 and 65,536 tokens with seeds 2, 3 and 4.

**Closest earlier experiments:** A3, A5 and A9, all from the large ring.

**First try void:** the lab calls a world with fewer than 8 agents dead, so all 81 worlds were stopped at step 1. They say nothing and were removed. The test is repeated with 32 founders (`Rf32`), about as many as X 2 can leave. The predictions stay as they were.

**Prediction, written on 22 December 2026 before these runs:**

1. X 2 keeps growing in at least two of the three laws. It makes its own small beginning, so the start changes little.
2. X 1 keeps growing in none and has fewer than 1.5 links per agent at 65,536 tokens in all three. So dropping matters all along, not only at the start.
3. X 3 keeps growing in at least two of the three laws, and the typical distance at 65,536 tokens is below 40 in all three.

**Result, 22 December 2026: X 3 does not do the job. Its growth hangs on the start.** Median of three seeds, all from 32 founders:

| law | X | 4,096 | 16,384 | 65,536 | links per agent | distance at 65,536 | keeps growing |
|---|---|---|---|---|---|---|---|
| 101103x01 | 1 | 0.8 | 1.6 | 0.9 | 1.0 | 29 | no |
| | 2 | 5.3 | 8.1 | 25.4 | 2.3 | 42 | yes |
| | 3 | 2.4 | 1.6 | 0.9 | 1.7 | 8 | no |
| 212303x00 | 1 | 1.3 | 1.4 | 0.5 | 1.1 | 32 | no |
| | 2 | 7.6 | 19.9 | 8.8 | 2.1 | 33 | no |
| | 3 | 2.5 | 3.8 | 7.4 | 2.0 | 8 | yes |
| 321303x21 | 1 | 5.5 | 5.1 | 1.9 | 1.6 | 8 | no |
| | 2 | 2.3 | 7.8 | 16.1 | 3.3 | 7 | yes |
| | 3 | 3.4 | 1.2 | 3.1 | 2.1 | 7 | no |

1. **X 2: held.** It keeps growing in two of three laws, with nearly the same numbers as from the large ring. So its effect does not come from its small beginning.
2. **X 1: held but for one number.** None grows. But C3D2F1P3-B0H3-X1-L2K1 has 1.6 links per agent, not fewer than 1.5.
3. **X 3: refuted.** The long ring is gone, as foreseen. But only one law keeps growing, and it is C2D1F2P3-B0H3-X3-L0K0, which had levelled off from the large ring. The best case of A9 and A11, C1F1P1-B0H3-X3-L0K1, falls to chance: 0.9 instead of 25.5.

**What this does to A9 to A11:** their numbers are right, but they do not show what they seemed to show. Under X 3 no law of the three grows from both starts. What grew in C1F1P1-B0H3-X3-L0K1 were patches along the ring it started from.

**Answer to the question of A3, so far: no.** What X 2 does is to go on dropping what hangs by a thread, and that was shown from both starts (A5, A12). X 3 is the best local rule found. It brings the loops back in all three laws, but not the growth. One difference is known: about half or more of the tokens X 2 drops are in pieces of more than 100 agents, and X 3 only ever drops one agent at a time.

**For later experiments:** growth counts only if it holds from both starts. The seven near-trees of A2 were never played from a small one.

## A13. The ten laws from a small start
A12 left a rule behind: growth counts only if it holds from both starts. Of the ten laws of A2, three were played from 32 founders in A12. The seven near-trees never were.

**What makes them suspect:** all seven have 1.00 to 1.02 links per agent at 65,536 tokens. A network in one piece with exactly as many links as agents has one single loop. The world starts as one large loop. And from 4,096 to 65,536 tokens, 16 times more, the typical distance grows 12 times in C1F3P3-B1H0-X1-L1K0, 13 times in C3D2F3P2-B2H0-X1-L2K0 and 10 times in C3D2F2P2-B0H2-X1-L3K2.

**The test, in two parts:**

- The seven near-trees from 32 founders (`Rf32`), at 4,096, 16,384 and 65,536 tokens with seeds 2, 3 and 4, for 1,024 steps. These are the seeds they had from the ring.
- The three laws with loops from 32 founders with six new seeds, 5 to 10. In A12 the three seeds of C2D1F2P3-B0H3-X2-L0K0 gave 8.8, 5.6 and 66.3, too far apart to decide.

**Closest earlier experiments:** A2 (the same laws from the large ring) and A12 (the three laws with loops, three seeds). **A law keeps growing** by the rule of A2, with the median over its seeds.

**Prediction, written on 22 December 2026 before these runs:**

1. At most one of the seven near-trees keeps growing.
2. In at least five of the seven the typical distance at 65,536 tokens is less than half of what it is from the ring.
3. In at least six of the seven the number of agents at 65,536 tokens is within a fifth of that from the ring. If not, the world was not done growing, and the test says little about that law.
4. C1F1P1-B0H3-X2-L0K1 and C3D2F1P3-B0H3-X2-L2K1 keep growing with six new seeds. C2D1F2P3-B0H3-X2-L0K0 does not.

**What comes after:** a near-tree that keeps growing gets six new seeds as well. If none does, only the laws with loops go on.

**Result, 22 December 2026: the three laws with loops hold. Of the seven near-trees, one is left.** Clumping, world over twin, median over the seeds:

| law | start | 4,096 | 16,384 | 65,536 | agents at 65,536 | distance at 65,536 | keeps growing |
|---|---|---|---|---|---|---|---|
| C1F3P3-B1H0-X1-L1K0 | ring | 0.4 | 4.3 | 10.4 | 36,588 | 518 | yes |
| | small | 1.4 | 5.7 | 5.3 | 33,808 | 77 | no |
| C2D1F0P3-B2H1-X0-L2K0 | ring | 0.2 | 2.6 | 11.5 | 26,418 | 345 | yes |
| | small | 0.8 | 0.3 | 0.9 | 37,729 | 114 | no |
| C2D1F0P3-B2H1-X1-L0K0 | ring | 0.5 | 1.5 | 13.6 | 25,151 | 288 | yes |
| | small | 0.1 | 3.2 | 9.7 | 35,773 | 93 | yes |
| C3D1F2P2-B2H0-X1-L3K0 | ring | 0.9 | 2.8 | 3.9 | 17,519 | 146 | yes |
| | small | 0.6 | 0.7 | 0.3 | 7,415 | 32 | no |
| C3D2F3P2-B2H0-X1-L2K0 | ring | 0.6 | 3.4 | 3.8 | 30,666 | 349 | yes |
| | small | 0.6 | 1.0 | 1.1 | 31,487 | 89 | no |
| C3D2F2P2-B0H2-X1-L3K2 | ring | 0.8 | 1.5 | 2.5 | 20,936 | 292 | yes |
| | small | 1.1 | 6.7 | 2.5 | 12,341 | 77 | no |
| C1F1P0-B2H2-X1-L3K1 | ring | 0.9 | 1.7 | 2.1 | 32,302 | 70 | yes |
| | small | 3.3 | 2.7 | 4.6 | 33,400 | 24 | no |
| C1F1P1-B0H3-X2-L0K1 | small, seeds 5 to 10 | 4.6 | 8.5 | 25.3 | | 32 | yes |
| C2D1F2P3-B0H3-X2-L0K0 | small, seeds 5 to 10 | 5.4 | 18.0 | 55.4 | | 27 | yes |
| C3D2F1P3-B0H3-X2-L2K1 | small, seeds 5 to 10 | 3.1 | 4.3 | 14.2 | | 11 | yes |

1. **Held.** One of the seven keeps growing, C2D1F0P3-B2H1-X1-L0K0.
2. **Held, in all seven.**
3. **Refuted.** Only C1F3P3-B1H0-X1-L1K0, C3D2F3P2-B2H0-X1-L2K0 and C1F1P0-B2H2-X1-L3K1 have about as many agents as from the ring. So these three do not hold: with as many agents, the growth is gone or no longer steady. For the other four the test says little yet.
4. **Refuted in the good direction.** C2D1F2P3-B0H3-X2-L0K0 keeps growing too, and most clearly of all. The levelling off in A2 and A12 was the chance of three seeds.

**Read alongside:** from the ring, five of the seven hold exactly one loop at all three sizes. It is the ring they started from.

## A14. Does it last?
Four near-trees had not settled after 1,024 steps. A first look at them, with seed 2 at 16,384 tokens for 4,096 steps, came **before this was written**: from the ring, C2D1F0P3-B2H1-X0-L2K0 and C2D1F0P3-B2H1-X1-L0K0 shrink from more than 8,000 agents to 16 or fewer, and the other two come closer to their number from the small start. If these had not settled, the three laws with loops may not have either.

**The test:** the four near-trees and the three laws with loops for 4,096 steps, from the ring and from 32 founders, at 4,096, 16,384 and 65,536 tokens with seeds 2, 3 and 4. And C2D1F0P3-B2H1-X1-L0K0 from 32 founders with the six new seeds 5 to 10 for 1,024 steps, as promised in A13.

**Closest earlier experiments:** A2 and A13, the same worlds for 1,024 steps.

**Prediction, written on 22 December 2026 after that look and before these runs:**

1. None of the four near-trees keeps growing from both starts.
2. C2D1F0P3-B2H1-X1-L0K0 does not keep growing with six new seeds.
3. For C3D1F2P2-B2H0-X1-L3K0 and C3D2F2P2-B0H2-X1-L3K2 the numbers of agents from the two starts are within a fifth of each other at 65,536 tokens.
4. All three laws with loops keep growing from both starts, and have as many agents after 4,096 steps as after 1,024, to within a fifth.

**Result, 22 December 2026: two laws last from both starts, C1F1P1-B0H3-X2-L0K1 and C2D1F2P3-B0H3-X2-L0K0.** After 4,096 steps, median of three seeds:

| law | start | 4,096 | 16,384 | 65,536 | agents at 65,536 | after 1,024 steps | keeps growing |
|---|---|---|---|---|---|---|---|
| C2D1F0P3-B2H1-X0-L2K0 | ring | 0.6 | 0.3 | 0.5 | 3,586 | 26,418 | no |
| | small | 0.1 | 0.1 | 0.2 | 37,827 | 37,729 | no |
| C2D1F0P3-B2H1-X1-L0K0 | ring | 0.1 | 0.2 | 0.6 | 6,611 | 25,151 | no |
| | small | 0.0 | 1.0 | 2.6 | 37,205 | 35,773 | yes |
| C3D1F2P2-B2H0-X1-L3K0 | ring | 0.5 | 1.1 | 1.6 | 31,327 | 17,519 | no |
| | small | 0.2 | 0.6 | 0.8 | 28,556 | 7,415 | no |
| C3D2F2P2-B0H2-X1-L3K2 | ring | 0.7 | 1.8 | 2.2 | 21,514 | 20,936 | yes |
| | small | 1.1 | 6.2 | 3.3 | 21,344 | 12,341 | no |
| C1F1P1-B0H3-X2-L0K1 | ring | 7.6 | 9.9 | 27.4 | 7,062 | 7,110 | yes |
| | small | 4.4 | 8.7 | 13.4 | 9,278 | 9,146 | yes |
| C2D1F2P3-B0H3-X2-L0K0 | ring | 4.2 | 18.4 | 29.2 | 9,268 | 8,790 | yes |
| | small | 4.7 | 8.9 | 40.3 | 7,919 | 9,539 | yes |
| C3D2F1P3-B0H3-X2-L2K1 | ring | 1.9 | 6.1 | 5.4 | 6,009 | 4,759 | no |
| | small | 3.9 | 4.5 | 8.3 | 5,224 | 4,796 | yes |

1. **Held.** No near-tree keeps growing from both starts.
2. **Refuted.** With six new seeds and 1,024 steps C2D1F0P3-B2H1-X1-L0K0 gives 0.1, 2.3 and 6.1 from the small start. But from the ring it shrinks to a quarter of its agents, and its growth is gone.
3. **Held.** 31,327 and 28,556 agents, and 21,514 and 21,344. Their number of agents no longer depends on the start, but only after more than 1,024 steps.
4. **Refuted for one law of three.** C3D2F1P3-B0H3-X2-L2K1 does not keep growing from the ring and has 26% more agents than after 1,024 steps. The other two held, also in their number of agents.

**For later experiments:** a law is judged after 4,096 steps, and from both starts.

## A15. Does C3D2F1P3-B0H3-X2-L2K1 last?
In A14 this law gave 1.9, 6.1 and 5.4 from the ring after 4,096 steps, median of three seeds, and 3.9, 4.5 and 8.3 from the small start. By the rule it no longer keeps growing from the ring. But three seeds were too few twice before (A13, point 4).

**The test:** the law with six new seeds, 5 to 10, from both starts, for 4,096 steps at the three sizes. Only the new seeds decide. **Closest earlier experiment:** A14.

**Prediction, written on 22 December 2026 before these runs:** it keeps growing from both starts, and the median at 65,536 tokens is lower than the 14 to 16 it had after 1,024 steps.

**Result, 22 December 2026: no.** From the ring it gives 3.1, 7.0 and 6.9, so it levels off, as it did with the first three seeds. From the small start it gives 2.9, 6.2 and 10.4 and keeps growing. So the prediction failed for the ring. That both numbers are lower than after 1,024 steps held. This law no longer counts as one that keeps growing.

**Looked at:** the three laws with loops were drawn at 16,384 tokens, seed 2, after 1,024 steps. None shows a ring any more. C1F1P1-B0H3-X2-L0K1 has a few dense cores with rays, C3D2F1P3-B0H3-X2-L2K1 from the small start one large core, and C2D1F2P3-B0H3-X2-L0K0 many groups of all sizes without a centre.

## A16. Seven laws, four times larger
**Corrected before any of these worlds was read:** C1F1P1-B0H3-X2-L0K0 plays the same worlds as C1F1P1-B0H3-X2-L0K1 (see E3). So there are six laws and 72 worlds. The prediction stays as it was written, at least four go on.

Branch E found five more laws that keep growing (E2, E3). So there are seven: C1F1P1-B0H3-X2-L0K1, C2D1F2P3-B0H3-X2-L0K0, C1F1P1-B0H3-X2-L0K0, C2D1F1P1-B0H3-X2-L1K1, C2D1F3P2-B0H3-X2-L0K0, C3D2F2P1-B0H3-X2-L0K0 and C3D2F2P1-B0H3-X2-L1K0. None was played above 65,536 tokens for 4,096 steps.

**The test:** each at 262,144 tokens, from the ring and from 32 founders, seeds 1 to 6, for 4,096 steps, 84 worlds. **A law goes on** if from both starts the median clumping, world over twin, is at least 1.2 times its median at 65,536 tokens (three seeds for the first two laws, six for the others). **Closest earlier experiment:** A11, where two of three laws levelled off at this size, under X 3 and after 1,024 steps.

**Seen before this was written:** in C2D1F3P2-B0H3-X2-L0K0 every world has come to a stop before step 4,096, and in C3D2F2P1-B0H3-X2-L0K0 and C3D2F2P1-B0H3-X2-L1K0 about half have. Their networks are built early and then stay as they are. The distance between agents hardly grows in C2D1F3P2-B0H3-X2-L0K0 (5 at every size).

**Prediction, written on 22 December 2026 before these runs:**
1. At least four of the seven laws go on.
2. C2D1F3P2-B0H3-X2-L0K0 does not. If its agents stay five steps apart, no place is far enough from another to differ from it.
3. C3D2F2P1-B0H3-X2-L0K0 and C3D2F2P1-B0H3-X2-L1K0 both go on.

**Corrected on 22 December 2026:** the ruler for clumping ended too early in nearly all worlds of 262,144 tokens (tree K). So a “no” in the last column of this table may be the fault of the ruler. It is measured again in K1.

**Result, 22 December 2026.** Three of six laws go on, two of them clearly. Clumping over the twin, the middle of the seeds:

| law | start | 16,384 | 65,536 | 262,144 | times | goes on |
|---|---|---|---|---|---|---|
| C3D2F2P1-B0H3-X2-L0K0 | ring | 13.7 | 35.8 | 89.4 | 2.50 | yes |
| | small | 15.6 | 34.9 | 65.6 | 1.88 | |
| C3D2F2P1-B0H3-X2-L1K0 | ring | 12.3 | 41.4 | 99.9 | 2.41 | yes |
| | small | 15.2 | 32.1 | 84.8 | 2.64 | |
| C2D1F3P2-B0H3-X2-L0K0 | ring | 5.7 | 11.0 | 40.3 | 3.66 | yes, but not firmly |
| | small | 7.4 | 11.3 | 45.4 | 4.02 | |
| C1F1P1-B0H3-X2-L0K1 | ring | 13.8 | 27.4 | 28.7 | 1.05 | no |
| | small | 8.7 | 13.4 | 20.9 | 1.56 | |
| C2D1F2P3-B0H3-X2-L0K0 | ring | 16.6 | 29.2 | 26.3 | 0.90 | no |
| | small | 8.9 | 40.3 | 84.8 | 2.10 | |
| C2D1F1P1-B0H3-X2-L1K1 | ring | 5.1 | 28.1 | 19.3 | 0.69 | no |
| | small | 12.2 | 32.6 | 37.5 | 1.15 | |

1. **Wrong.** At least four were to go on, and three do.
2. **Wrong.** C2D1F3P2-B0H3-X2-L0K0 goes on, though its agents stay five or six steps apart.
3. **Right.** C3D2F2P1-B0H3-X2-L0K0 and C3D2F2P1-B0H3-X2-L1K0 both go on.

**How firm is this?** Worlds of one law differ a lot. In C2D1F2P3-B0H3-X2-L0K0 six seeds gave 13 to 160. So the seeds were drawn again by chance from those that were played. C3D2F2P1-B0H3-X2-L1K0 then goes on in 99 of 100 cases and C3D2F2P1-B0H3-X2-L0K0 in 93. C2D1F3P2-B0H3-X2-L0K0 does so in only 64, and the other three in 23 to 29. For those three it is **not shown** that they go on. It is not shown either that they have stopped: six seeds are too few for that.

**The two clear ones** differ from each other only in L, so they are nearly one law. In both, agents stake tokens on places, a coalition can outbid the largest stake, and what is lost falls to the ground. None of the other four has any of these three. All six have B 0, H 3 and X 2: a child is born with enough for two and gets as many links as it has room for, and only the largest piece lives on. In the two clear ones the largest hub is linked to 1 or 2 in 1,000 agents, so the network is no star. In C2D1F3P2-B0H3-X2-L0K0 one agent is linked to about 1 in 20 of all others.

**A note:** in C1F1P1-B0H3-X2-L0K1 there are no signals. So a mind that listens hears nothing, and mind 3 is mind 2 there.

**Still open:** whether this structure is made as long as the world lives, or only while it fills up (tree J). Read with `lab/growth.py onward`.
