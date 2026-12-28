---
id: N
title: The first experiments again
status: open
choice: author
recommendation: follow
closest: G-E04, G-E05, G-E07, G-E08, G-E46, G-E79, G-E82, G-E85
---
## Summary
- **Asked:** Do findings of the first Graph of Life come out again?
- **Found:** Yes, if we play its own algorithm. All eight we asked about came back: memory does not win, agents grow in step with tokens, brains that change make worlds alike, a raffle is safer than the highest bidder, larger worlds live longer, and only the rule that drops broken-off pieces keeps a world from falling to dust. In our own law, which is only like it, just one of six had come back clearly.
- **Open:** Whether changing brains make worlds alike everywhere. In drawn worlds it was missed by a hair (U14).
- **Stands:** Answered for the first project's own rules. Mixed worlds: tree U.

*Covers all up to N8. Updated on 28 December 2026.*

## Question
Do the most interesting findings of the first Graph of Life come out again in this engine?

## Why
**The author asked for it.** It is also a test of both projects. This engine was written from new, with whole numbers and tiny minds. A finding that comes out again belongs to the rules. One that does not belonged to the old program: to its larger brains, or to details nobody wrote down.

The law is C3D2F1P2-B1H3-X2-L2K2, the original. The mind is the large net (5) where nothing else is said, since worlds last longest with it (F3). One mistake in 16 copies.

**Corrected on 26 December 2026:** law C3D2F1P2-B1H3-X2-L2K2 is only like the first Graph of Life. Its algorithm itself is here since S11, with every setting. So these six experiments compare two different rules, and must be played again in the true copy. The list of what has no match here is out of date as well.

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

**N2. Do minds matter?** 16,384 tokens, 4,096 steps, seeds 1 to 12: minds that change, and minds that never do (`Mu63`).
*Found then:* worlds whose brains never change differ 2.6 times as much in size, and much more in births.
*Prediction:* the same again. Among the worlds that live, the number of agents spreads at least twice as much with minds that never change (spread: standard deviation over mean).

**N3. Bidder or raffle?** The original with D 0 (the larger stake wins), D 1 (a raffle) and D 2 (coalitions, as it is), 4,096 and 16,384 tokens, seeds 1 to 12, 4,096 steps.
*Found then:* 4 of 6 worlds of the highest bidder died, and none of 12 with a raffle.
*Prediction:* the same again: at least 12 of 24 with the highest bidder die, and at most 3 of 24 with a raffle.

**N4. Without the cull.** Pieces that break off live on (`Xt9`), 16,384 and 65,536 tokens, seeds 91 to 96, 4,096 steps.
*Found then:* the worlds broke into lone agents without links, and the largest piece had under 1% of them.
*Prediction:* the same again: the largest piece has under 1% of all agents in at least 10 of 12 worlds, and more than half of the agents are alone.

**N5. Does memory win?** Half of the founders only compare wealth (mind 1), the other half also remember (mind 2). 4,096 tokens, 48 seeds, 1,024 steps, as in F2.
*Found then:* rules that remember held 0.25 of the agents where half were dealt.
*Prediction:* not the same. Memory neither wins nor loses: over all worlds that live it holds 0.4 to 0.6. F2 found no gain from remembering, but no loss either.

**N6. Do larger worlds live longer?** Mind 3, whose worlds nearly all die, 1,024 to 65,536 tokens, seeds 91 to 102, up to 4,096 steps.
*Found then:* more agents meant a longer life (rank correlation 0.93, where 1 is perfect order).
*Prediction:* the same again, weaker: the rank correlation of tokens and steps lived is at least 0.6.

## What came out
Played on 23 December 2026, numbers from `lab/first.py`. "Died" means fewer than 8 agents are left.

**N1. Not the same.** Middle values of six worlds of each size, after 600 steps:

| tokens | agents | fewest and most agents | agents for each token | links for each agent | inequality | agents in loops |
|---|---|---|---|---|---|---|
| 4,096 | 832 | 108 to 1,932 | 0.20 | 1.52 | 0.36 | 56% |
| 16,384 | 5,776 | 2,585 to 8,340 | 0.35 | 1.26 | 0.30 | 41% |
| 65,536 | 16,290 | 5,260 to 32,808 | 0.25 | 1.67 | 0.37 | 63% |
| 262,144 | 53,078 | 238 to 132,272 | 0.20 | 1.00 | 0.62 | 0% |

Agents grow with exponent 0.86 and links with 0.95. We had said 0.95 to 1.06 for agents, so that failed. But worlds of one size differ so much that the true exponent may lie anywhere from 0.37 to 1.21. Links may grow faster than agents, as we had said, but this is not shown either. The inequality failed too: it lies outside 0.45 to 0.55 at every size. Only one part held: at least 0.2 agents for each token.

*Not foreseen:* five of the six largest worlds are trees, or all but trees, with one link for each agent. In the first project more than half of the agents sat in loops, with 10,000 tokens and with 100,000. The sixth world shrank to 238 agents with 44 links each. So the first project's steady growth seems to belong to its program, not to the rules alone.

Two of the largest worlds had been cut off by the lab's time limit, because the computer was busy. The limit now counts processor time, and both were played again.

**N2. Refuted.** 11 of 12 worlds lived in each group. Where minds change, the number of agents spreads by 0.95 of its mean. Where they never change, by 0.46. So here the worlds whose minds never change are *more* alike, the opposite of what the first project saw. The reason is easy to see: of the 11 living worlds with changing minds, four had shrunk to 10 to 150 agents. With minds that never change, none had fewer than 900. With 11 worlds each this is a hint, not a rule.

**N3. The number failed, the direction is the same, and it is not shown.** With both sizes together, 8 of 24 worlds of the highest bidder died (we had said at least 12), 2 of 24 with a raffle (as we had said, at most 3) and 7 of 24 with coalitions. F3 asked for at least 9 worlds between two such groups before it called them different. Here there are 6.

**N4. Held, in all 12 worlds.** Without the cull the original falls to dust. The largest piece holds 0.05% of the agents or less, and 90% of the agents have no link at all.

**N5. Not shown.** Memory holds 0.58 of the agents, give or take 0.30. That lies inside our prediction, but it says little: 36 of the 48 worlds died. In each of the 12 living ones a single kind has taken nearly everything, 7 times the one that remembers and 5 times the one that does not.

**N6. Just missed, but the direction is clear.** The rank correlation is 0.55, and we had said at least 0.6. Alive after 4,096 steps: 0 of 12 worlds with 1,024 tokens, 0 of 12 with 4,096, 3 of 12 with 16,384 and 9 of 12 with 65,536. Larger worlds do live longer.

## Checked again
**On 25 December 2026, in branch S.** N2 called itself the opposite of what the first project saw. That does not stand. From the start of the first project, a ring with shortcuts, worlds with changing minds spread by 0.63 and worlds with minds that never change by 0.53, which is about the same (S4). With its own program the first project's finding does come out again, once worlds are old enough (S10).

## N7. The same findings in the first project's own algorithm
**Why.** N1 to N6 and P2 used laws that are only *like* the first project's. Since S11 its own algorithm is here, link for link the same. So now these questions can be asked properly.

**Closest earlier experiments:** N1 to N6 and P2 here, and the first project's own G-E08, G-E07, G-E79, G-E82, G-E46, G-E14 and G-E15. What is different: its real rules, its own recipes, new seeds (from 401), and in most parts more worlds than it had. Part b was played once more with the old program in S10, with 12 worlds of each kind.

**Known before:** the algorithm is the same, so the old findings should come out again. What can fail is a finding that rested on too few worlds. While timing the recipes I saw one world of part d, one of part e and a small one without the cull, for 100 steps each.

**Predictions, written on 26 December 2026 before these worlds were played** (`lab/again.py`, 394 worlds):

1. **N7a, shape and size.** B1, 3,200 to 204,800 tokens, six worlds each, 600 steps. *Then:* exponents 1.00 and 1.04, 0.14 agents per token, 53 to 57% in loops. *Prediction:* agents grow with an exponent from 0.93 to 1.07, links with a larger one, 0.11 to 0.17 agents per token at every size, and more than half in loops from 51,200 tokens on.
2. **N7b, minds.** B1, 10,000 tokens, 24 worlds each, 3,000 steps. *Then:* sizes spread 0.45 without change and 0.17 with it; worlds that decide by chance died within 3 steps. *Prediction:* the spread is at least twice as large without change, and every world by chance dies within 10 steps.
3. **N7c, raffle or bidder.** The simplest world with two kinds of brain, 10,000 tokens, 12 worlds each, 3,000 steps. *Then:* 4 of 6 died with the highest bidder, none with a raffle. *Prediction:* at least 12 of 24 die with the highest bidder and at most 2 of 24 with a raffle.
4. **N7d, without the cull.** B1 with 10,000 tokens (6 worlds) and the three rule sets of G-E82 with 30,000 (4 worlds each), 1,000 steps. *Then:* the largest piece had under 1% of the agents. *Prediction:* under 1% in at least 16 of 18 worlds, and more than half of the agents alone in each.
5. **N7e, long lives.** The rules of G-E46, 2,500 to 40,000 tokens, 8 worlds each, 3,000 steps. *Then:* rank correlation 0.93, over 14 deaths in several kinds of world. *Prediction:* at least 0.5 for tokens and steps lived.
6. **N7f, a network that cannot break.** B2, 5,000 tokens, 16 worlds each, 1,000 steps. A world passes if from step 200 on nobody is cut off, 80% are in loops, nobody is linked to more than 5% of all, and there are 1.5 to 6 links per agent. Its dimension is only shown, since ours is measured in another way. *Then:* 9 of 10 passed, and without any one rule 9 or 10 of 10 failed. *Prediction:* at least 14 of 16 pass with all rules. Without mending, and without the limit on links, at least 14 of 16 fail.
7. **N7g, the poor.** B2, 10,000 tokens, 16 worlds each, 1,000 steps: agents with a single token. *Then:* 52%, with the last token kept 77%, with half kept 37%, without old age 84%, with children of any size 97%, and with nothing kept all worlds died within 47 steps. *Prediction:* each within 6 points of then, and with nothing kept all 16 die before step 100.

**What is not in here:** N5, whether memory wins. The first project asked it with 200 rules written by hand in place of brains. Our copy could not play these when this was written. They have their own part below (N8). Also left out are worlds of 409,600 tokens: one alone needs about 5 GB.

**Results, 27 December 2026** (`lab/again.py`, all 394 worlds, middle values). In its own algorithm **every one of the seven findings comes back in its main point.** Three predictions missed in one detail.

| | what | then | now |
|---|---|---|---|
| a | agents grow with tokens, exponent | 1.00 | 1.01 |
| | links grow, exponent | 1.04 | 1.08 |
| b | spread of world sizes: minds that never change, minds that do | 0.45, 0.17 | 0.45, 0.11 |
| c | worlds that died: highest bidder, raffle | 4 of 6, 0 of 12 | 19 of 24, 0 of 24 |
| d | largest piece without the cull | under 1% | 0.07% or less |
| e | rank correlation of tokens and life | 0.93 | 0.87 |
| f | worlds that pass with all rules of B2 | 9 of 10 | 16 of 16 |
| g | agents with a single token in B2 | 52% | 53% |

1. **N7a. Failed in one part.** The exponents hold, and 59 to 62% of the agents are in loops from 12,800 tokens on. But small worlds are fuller than I said: 0.19 agents per token at 3,200 tokens, and only 3 of those 6 worlds lived. From 12,800 tokens on it is 0.13 to 0.14. *(Shown from there on.)*
2. **N7b. Held.** Sizes spread 4 times as much where minds never change. All 24 worlds that decide by chance were dead after 2 steps. *(Shown.)*
3. **N7c. Held.** 19 of 24 worlds died with the highest bidder, none of 24 with a raffle. *(Shown.)*
4. **N7d. Held.** Under 1% in 18 of 18 worlds, and nearly everybody is alone. *(Shown.)*
5. **N7e. Held.** None of 16 worlds with 5,000 tokens or fewer lived 3,000 steps, but 7 of 8 with 40,000 did. *(Shown.)*
6. **N7f. Failed in one part.** All 16 worlds pass with all the rules, and none of 16 without mending. But without a limit on links 10 of 16 still pass. So the limit is useful there, not needed. Links that end when unused, no links at birth, and links handed over break 16, 16 and 14 of 16. *(Shown.)*
7. **N7g. Failed in one part.** 53% with all the rules, 77% with only the last token kept, 81% without old age, 97% with children of any size. With nothing kept all 16 were dead by step 49. But with half of the tokens kept at home it is 46%, not 37%. *(Shown.)*

**What this means for N1 to N4 and N6.** There one finding came out differently and two were weak. That was not the engine and not luck: our law C3D2F1P2-B1H3-X2-L2K2 is another world, though it looks alike. Above all, evolution makes worlds alike in the first project's algorithm, and not in ours.

## N8. Does memory win? With the first project's own 200 rules
**Why.** N5 asked this with our own minds, and 36 of 48 worlds died. The first project had asked it with 200 simple rules written by hand: a hundred that see only the present, and a hundred that remember the last game. These rules are in our engine since today, link for link the same as there (S11).

**Closest earlier experiments:** N5 and the first project's G-E85. The same twelve sets of rules of the world, drawn by its own program, with 30,000 tokens. What is different: each world grows for 500 steps and not 3,000 before every agent gets one of the 200 rules, and there are three deals for each world, not two. Then 500 steps are played (`lab/memory.py`).

*Found then:* rules that remember held 0.25 of the agents where half were dealt, and won in 2 of 12 worlds.

**Prediction, written on 26 December 2026 before these worlds were played.** In a test of 20 steps I saw how many agents were left, but not which rules they had:

1. **N8a.** Rules that remember end with 0.15 to 0.35 of the agents over all deals. A world without agents counts as 0.
2. **N8b.** They hold more than half in at most 3 of the 12 worlds.

**Result, 27 December 2026.** All 36 deals are played, and no world died out.

1. **N8a. Held.** Rules that remember hold 0.23 of the agents over all deals, where half were dealt. Then it was 0.25.
2. **N8b. Held.** They hold more than half in 2 of 12 worlds. Then it was also 2 of 12.

| | then | now |
|---|---|---|
| share of the agents that remember | 0.25 | 0.23 |
| worlds where they hold more than half | 2 of 12 | 2 of 12 |
| deals | 24 | 36 |

**Read afterwards, not foreseen:**
- 11 of the 36 deals end with fewer than 50 agents. There, luck decides much. Without them memory holds 0.32, and more than half in 2 of 9 worlds. So the finding does not come from these alone, but nine worlds are few.
- Two choices do well. Agents that spread their stake over all neighbours were 0.10 and end with 0.54, or 0.35 without the 11 small deals. Agents that have a child once they own more than the middle of their neighbours were 0.25 and end with 0.56, or 0.66.

**What it cannot tell:** these rules remember only the last game, and people wrote them. Brains that learn to use a longer memory were not tested.
