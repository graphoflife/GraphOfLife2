---
id: N
title: The first experiments again
status: open
choice: author
recommendation: follow
closest: G-E04, G-E05, G-E07, G-E08, G-E46, G-E79, G-E82, G-E85
---
## Question
Do the most interesting findings of the first Graph of Life come out again in this engine?

## Why
**The author asked for it.** It is also a test of both projects. This engine was written from new, with whole numbers and tiny minds. A finding that comes out again belongs to the rules. One that does not belonged to the old program: to its larger brains, or to details nobody wrote down.

The law is 321213222, the original. The mind is the large net (5) where nothing else is said, since worlds last longest with it (F3). One mistake in 16 copies.

## What can be played again, and what not
| first project | here |
|---|---|
| E04, E05, E08: the shape of a world, and how it follows its size | N1 |
| E07: do the brains matter? | N2 |
| E79: the highest bidder, or a raffle? | N3 |
| E82: what if pieces that break off live on? | N4 |
| E85: does memory win? | N5 |
| E46: do larger worlds live longer? | N6 |

**No match in the new rules:** contests between brains of different ages (E12, E16, E48), hand-written raiders and hoarders (E29 to E35, E64 to E66), coalitions counted by heads (E66 to E77), stakes pooled by family (E46, E78), brains mixed at birth (E17 to E22), and the size of a mutation, which made the "worlds of equals" (E50 to E63). Here a mistake changes one answer or one weight, and only how often can be set.

## The six experiments
**Predictions, written on 23 December 2026 before these worlds were played.** From F1 and F3 it was known how many worlds of the original law die with mind 5 (7 of 18 with 4,096 tokens, 1 of 18 with 16,384), but not their shape.

**N1. Shape and size.** 4,096 to 262,144 tokens, seeds 91 to 96, 600 steps, as long as the first project's worlds of E08.
*Found then:* agents grow with exponent 1.00 and links with 1.04, about 0.14 agents per token, inequality (Gini) 0.50, 53 to 57% of the agents in loops.
*Prediction:* the exponents again lie between 0.95 and 1.06 for agents and are larger for links. The inequality lies between 0.45 and 0.55. But there are more agents for each token than then, at least 0.2.

**N2. Do minds matter?** 16,384 tokens, 4,096 steps, seeds 1 to 12: minds that change, and minds that never do (`u63`).
*Found then:* worlds whose brains never change differ 2.6 times as much in size, and much more in births.
*Prediction:* the same again. Among the worlds that live, the number of agents spreads at least twice as much with minds that never change (spread: standard deviation over mean).

**N3. Bidder or raffle?** The original with D 0 (the larger stake wins), D 1 (a raffle) and D 2 (coalitions, as it is), 4,096 and 16,384 tokens, seeds 1 to 12, 4,096 steps.
*Found then:* 4 of 6 worlds of the highest bidder died, and none of 12 with a raffle.
*Prediction:* the same again: at least 12 of 24 with the highest bidder die, and at most 3 of 24 with a raffle.

**N4. Without the cull.** Pieces that break off live on (`-d9`), 16,384 and 65,536 tokens, seeds 91 to 96, 4,096 steps.
*Found then:* the worlds broke into lone agents without links, and the largest piece had under 1% of them.
*Prediction:* the same again: the largest piece has under 1% of all agents in at least 10 of 12 worlds, and more than half of the agents are alone.

**N5. Does memory win?** Half of the founders only compare wealth (mind 1), the other half also remember (mind 2). 4,096 tokens, 48 seeds, 1,024 steps, as in F2.
*Found then:* rules that remember held 0.25 of the agents where half were dealt.
*Prediction:* not the same. Memory neither wins nor loses: over all worlds that live it holds 0.4 to 0.6. F2 found no gain from remembering, but no loss either.

**N6. Do larger worlds live longer?** Mind 3, whose worlds nearly all die, 1,024 to 65,536 tokens, seeds 91 to 102, up to 4,096 steps.
*Found then:* more agents meant a longer life (rank correlation 0.93, where 1 is perfect order).
*Prediction:* the same again, weaker: the rank correlation of tokens and steps lived is at least 0.6.
