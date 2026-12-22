---
id: A
title: Growing structure
status: open
choice: none
recommendation: follow
closest: S-E000, Z-R1
---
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

**Read afterwards, not foreseen:** 17 of the 20 are nearly trees, with one link per agent. The three with loops, 321303221, 212303200 and 101103201, contest different things, but share three digits: a child is born with enough for two (B 0), it gets as many links as it has room for (H 3), and only the largest piece lives on (X 2).

## A2. Is it luck?
The 20 laws are played again with seeds 2, 3 and 4 at 4,096, 16,384 and 65,536 tokens, for 1,024 steps.

**A law keeps growing** if the median over the three seeds of clumping, world over twin, is at least 2 at 65,536 tokens, and rises at both steps up in size.

**Prediction, written on 21 December 2026 before these runs:** fewer than half of the 20 laws keep growing, since they were picked for one lucky-looking seed. Two or three of the three laws with loops do.

**Result, 21 December 2026:** 10 of the 20 laws keep growing, exactly half, so "fewer than half" failed by one law. All three laws with loops do, as foreseen. Clumping, world over twin, median of three seeds:

| law | 4,096 | 16,384 | 65,536 | links per agent |
|---|---|---|---|---|
| 101103201 | 3.4 | 9.8 | 26.0 | 3.3 |
| 212303200 | 5.2 | 21.0 | 24.3 | 2.3 |
| 321303221 | 2.1 | 7.8 | 15.4 | 3.1 |

The other seven are nearly trees and reach 2.1 to 13.6. In 212303200 the last step is small, so it may be levelling off.

**Read alongside, not foreseen:** clumping can also grow because one dense core rules the whole world, which is not order at every scale. A count of separate centres tells the two apart. In 212303200 the centres multiply with the world (seen through 64 steps: 16 and 5, then 19 and 15, then 106 and 133, for two seeds at 4,096, 16,384 and 65,536 tokens), and its largest hub holds 0.1% of the agents. So its growth is not one core. For 321303221 the count is too noisy to say.

## A3. Which digit makes it grow?
Each of the three laws with loops is played with B, H or X changed alone, at 4,096, 16,384 and 65,536 tokens with seeds 2, 3 and 4.

**Prediction, written on 21 December 2026 before these runs:** growth needs loops, so H matters most. With H 0 or 1 (a child linked to its parent only, or to links handed over) none of the three laws keeps growing. With X changed at least two of three still do, because the largest piece is lost only at the edges. With B changed at least two of three stop.

**Result, 21 December 2026: all three digits are needed.** Of the 21 changed laws one keeps growing (321323221, a child after a win, weakly: 1.2, 1.5, 2.9).

- **H, as foreseen:** with fewer links for a child, clumping at 65,536 tokens falls from 15 to 26 down to 0.01 to 1.1.
- **B, as foreseen:** at least one of the two changes stops every law, and both stop two of them.
- **X, against the prediction:** without "only the largest piece lives on", none of the three grows. They become near-trees and reach 0.1 to 1.5.

**What it means:** X 2 is the one rule here that is not local. So far, clear growth with loops needs it. That is a problem for the goal, and the next question: is there a local rule that does the same?

**Beware:** under X 2 a dead agent's links simply vanish, and links are cut without care for the whole. This test cannot tell whether the choice of the largest piece matters or only the free cutting.

## A4. Does it depend on the mutation rate?
The three laws with loops at a change in one copy of 4 and of 64 (so far one in 16), at the same three sizes and seeds 2, 3 and 4.

**Prediction, written on 21 December 2026 before these runs:** the network's shape hardly depends on the rate. Each of the three laws keeps growing at both rates, by the rule of A2, with at most one exception among the six.

**Result, 21 December 2026: held.** Five of the six keep growing. The exception is 321303221 at one change in 64 copies.

| law | rate | 4,096 | 16,384 | 65,536 |
|---|---|---|---|---|
| 101103201 | 1 in 4 | 2.6 | 12.5 | 19.4 |
| 101103201 | 1 in 64 | 6.1 | 7.1 | 22.6 |
| 212303200 | 1 in 4 | 4.9 | 12.7 | 19.3 |
| 212303200 | 1 in 64 | 5.5 | 9.9 | 22.8 |
| 321303221 | 1 in 4 | 3.0 | 5.0 | 7.9 |
| 321303221 | 1 in 64 | 1.7 | 8.9 | 4.4 |

## A5. Why does "only the largest piece lives on" matter?
That rule does three things at once. Links may be cut freely. The smaller pieces are dropped. And the tokens of the dropped fall on agents anywhere in the world. Here the three are told apart, on the three laws with loops.

**Closest earlier experiment:** G-E82 took the dropping away and kept the free cutting. The network fell apart into lone agents. So here the network is kept whole in another way.

**Two trials,** written behind the address. They look at the whole network, so they serve to find the reason and are no answer themselves.

- `d1`, **sewn back:** links are cut as freely as before, but a piece that breaks off is tied on again by a link and nobody is dropped.
- `d2`, **tokens fall in place:** the smaller pieces are dropped as before, but their tokens go to the agents they broke off from.

Each is played at 4,096 and 16,384 tokens with seeds 2, 3 and 4, beside the law as it is. **It goes on** if the median clumping, world over twin, is at least 2 at 16,384 tokens and higher than at 4,096. The size 65,536 is played only if these leave a doubt.

**Read before, from the atlas:** under X 0 and X 1 a link may be cut only where its two ends share a neighbour. So careful cutting takes away the loops and keeps every dead end. These worlds hold 2.6 tokens per agent, against 8 to 11 where the largest piece lives on.

**Prediction, written on 22 December 2026 before these runs:** dropping is what matters.

1. Sewn back, none of the three laws goes on, and all three have fewer than 1.5 links per agent at 16,384 tokens.
2. With tokens that fall in place, at least two of the three go on.
3. More than half of the dropped pieces are single agents, in each of the three laws. If so, a rule that sees only its neighbours could do most of the dropping.

## Next
Find a local rule that does what "only the largest piece lives on" does.
