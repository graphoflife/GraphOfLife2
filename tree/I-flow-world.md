---
id: I
title: Flow world
status: open
choice: follow
recommendation: follow
closest: S-E057, S-E062
---
## Summary
- **Asked:** Can structure grow where nobody fights, and food only runs downhill from agent to agent?
- **Found:** Yes. 8 of 40 laws grow, and 7 of them still do in worlds played four times longer. Fights are not needed. Two laws, C4F3P0-B0H2-X3-L4K0 and C4F3P0-B0H2-X3-L6K0, grow with rules that agents can follow by themselves.
- **Open:** A local rule that builds many centres. Those two make one crowd in the middle, and fail when food wears off twice as fast.
- **Stands:** Followed. I10, small pieces that break off die, is built but not played. Searched our own laws only: tree U asks again.

*Covers all up to I10. Updated on 27 December 2026.*

## Question
Does a world without fights, where food runs downhill through the network, build structure that grows with the size of the world?

## Why
In every law so far tokens move because somebody wins them, or because neighbours share them. In the flow world of an older project nobody takes anything. Food runs through the network, and an agent lives on what comes by. So the shape of the network decides who is fed, and who is fed changes the shape. If such laws grow too, fights are not what makes structure grow.

**What speaks against it:** the older world grew hubs but not complexity. Only 2 of 100 links were in triangles, food was eaten where it fell, and one simple plan won (S-E057). New ways of living did not last longer there than by chance (S-E062). But it had few loops by its rules: a child was linked to its parent, and at most took over links. And nobody asked what happens when the world gets larger.

## The new rule
**C 4: nobody fights, food runs downhill.** What lies on the ground is food. In each step, before children are born:
1. **Eat, or dam.** Everybody eats one token of the food at its own place. Or it dams its place: then it eats nothing, and no food runs away from there in this step. The mind decides this by how many tokens it has for its links. It uses the three answers that say in a Blotto game how to treat the own place. The answer 2 means dam.
2. **Food runs.** Each place with food and without a dam passes one token to the neighbour with the least food, if that has less. All look before the first token moves. The link counts as used.
3. **Tokens wear off.** Each token that an agent holds falls off with a chance of 1 in 32 and is food from then on. **F 2:** at its own place. **F 3:** at the neighbours’ places, one token each, beginning with the one that has the least food. These links count as used too.

Then children are born, links move and the dead are buried as in all other laws, with two changes. Who has no token left dies even if food lies at its place, and its richest neighbour gets that food. And under L 2, 3, 6 and 7 an unused link is not cut at once, but with a chance of 1 in 32 in each step.

**Questions without a meaning here:** D (nobody wins), F 0 and 1 (both become 2), B 2 (nobody wins, so it becomes 0), and K. Nothing is staked, so nothing can be locked. Links that cost nothing are not allowed, because unused links go too slowly to keep their number down. Signals count only where minds choose links, since they decide nothing else about a neighbour. That leaves 2,048 new laws. All old addresses mean what they meant.

**What differs from the first plan for this rule:** food at the own place is F 2 and not F 0, because 2 already meant "to the ground". A dam costs a meal, as in the older world. If it were free, always damming would be best, and no food would run.

**What differs from the older world (`flow.py`):**
- Bodies there had a list of rules as their genome. With it they chose to eat, dam, divide, walk, and make or cut links. Here a mind only chooses between eating and damming. The digits B, H, X and L say the rest.
- There bodies acted one after the other, and food ran place by place, in an order by chance. Here all do it at the same moment.
- There a body’s genome could change while it wore off. Here a mind changes only when it is copied.
- There a body could have as many links as tokens and food together. Here only its tokens count.
- There a neighbour picked by chance took over the food and the links of the dead. Here the richest gets the food, and X says what happens to the links.
- There each fallen token went to the neighbour with the least food at that moment. Here the order is settled once for all tokens an agent loses in a step.
- There a new link was free. Here a bought link costs a token (L 4 to 7).
- The chance was 0.03 there. Here it is 1 in 32, which is 0.031.

The nearest laws to it are C4F3P0-B1H1-X1-L6K0 (losses feed the neighbours, F2 in S-E057) and C4F2P0-B1H1-X1-L6K0 (losses stay at the own place, F1).

**A second fixed rate:** the charter allows only one, the chance of a mistake in a copy. How fast tokens wear off is another one. It was taken over and not tuned. A law that grows here must be played at two other rates before it counts as a finding. The engine cannot do that yet.

## I1. Which laws with C 4 grow?
**Played:** forty laws in four groups, drawn with `lab/flow.py draw`.
- **The corner, 17 laws.** A child is born with enough for two (B 0) and is linked to many of its parent’s neighbours (H 3 or 4), only the largest piece lives on (X 2), and neighbours pass on tokens (P 1 or 3). The seven laws that grew in E2 and E3 had B 0, H 3 and X 2, and 5 of the 7 had P 1. (Six and 4 after the correction in E3: one was a law already known.) C4F2P1-B0H3-X2-L1K0, C4F2P1-B0H3-X2-L2K0, C4F2P1-B0H3-X2-L6K0, C4F2P1-B0H4-X2-L4K0, C4F2P1-B0H4-X2-L5K0, C4F2P3-B0H3-X2-L4K0, C4F2P3-B0H4-X2-L0K0, C4F2P3-B0H4-X2-L3K0, C4F3P1-B0H3-X2-L3K0, C4F3P1-B0H3-X2-L7K0, C4F3P1-B0H4-X2-L2K0, C4F3P1-B0H4-X2-L3K0, C4F3P3-B0H3-X2-L5K0, C4F3P3-B0H3-X2-L7K0, C4F3P3-B0H4-X2-L0K0, C4F3P3-B0H4-X2-L1K0, C4F3P3-B0H4-X2-L6K0.
- **Evenly over all others, 17 laws.** C4F2P0-B0H3-X1-L0K0, C4F2P0-B1H1-X3-L7K0, C4F2P1-B1H0-X0-L1K0, C4F2P2-B0H4-X2-L2K0, C4F2P2-B1H4-X1-L3K0, C4F2P3-B0H0-X3-L6K0, C4F2P3-B0H4-X0-L1K0, C4F2P3-B1H4-X2-L4K0, C4F3P0-B0H2-X2-L0K0, C4F3P0-B1H1-X0-L3K0, C4F3P1-B0H0-X3-L4K0, C4F3P1-B1H1-X2-L6K0, C4F3P1-B1H3-X1-L2K0, C4F3P2-B0H3-X0-L5K0, C4F3P2-B1H2-X1-L7K0, C4F3P3-B0H2-X3-L5K0, C4F3P3-B1H3-X2-L7K0.
- **Four laws of the corner that rose with seed 99** while the rule was built: C4F2P1-B0H3-X2-L0K0, C4F3P1-B0H3-X2-L0K0, C4F3P1-B0H3-X2-L4K0, C4F3P1-B0H4-X2-L0K0.
- **The two laws nearest to the older world:** C4F2P0-B1H1-X1-L6K0 and C4F3P0-B1H1-X1-L6K0.

Each is played for 4,096 steps from the ring and from 32 founders (`Rf32`), with one mistake in 16 copies. Minds remember, or listen where the law has signals. Seeds 1 to 3 at 4,096 and 16,384 tokens come first: 480 worlds. Laws that do not rise from both starts in this first step are not played larger. The others get 65,536 tokens. Laws that grow get seeds 4 to 6 at all three sizes, and then the median of all six decides.

**A law grows** if from both starts the median clumping over the twin rises from 4,096 to 16,384 to 65,536 tokens and ends at 2 or more.

**The corner is better than the rest** if more of its 17 laws grow than of the 17 others by more than luck gives in 1 of 20 cases (Fisher’s exact test, one-sided). With none of the others growing, 5 of 17 are enough. The four laws seen before are counted on their own.

**Closest earlier experiments:** S-E057, one world size, and no twin to compare with. E3, the same test in laws with fights.

**What had been seen before the prediction:** 20 laws with seed 99, from the ring, at 4,096 and 16,384 tokens for 4,096 steps. Four of them also from 32 founders:

| law | ring, 4,096 | ring, 16,384 | small, 4,096 | small, 16,384 |
|---|---|---|---|---|
| C4F2P1-B0H3-X2-L0K0 | 3.2 | 16.2 | 3.1 | 18.9 |
| C4F3P1-B0H3-X2-L0K0 | 9.6 | 12.2 | 4.2 | 14.4 |
| C4F3P1-B0H3-X2-L4K0 | 4.4 | 22.5 | 3.5 | 14.4 |
| C4F3P1-B0H4-X2-L0K0 | 11.6 | 25.7 | 6.3 | 28.5 |

The two laws nearest to the older world stayed between 0.1 and 0.2. In the corner, a law with links that step on fell from 1.4 to 0.2 (C4F3P1-B0H3-X2-L1K0). Two laws were timed at 65,536 tokens, and only the seconds were read. In 15 of the 16 worlds of the table half of the agents were older than 300 steps, so little happens in them late. The laws drawn for the first two groups were not looked at.

**Prediction, written on 22 December 2026 before the first of these runs:**
1. At least 5 of the 17 laws of the corner grow, and at most 1 of the 17 others. With 5 against 1 the rule above is not met yet, since luck does that in 9 of 100 cases.
2. At least 2 of the 4 laws seen before grow.
3. Neither of the two laws nearest to the older world grows. Both have fewer than 1.1 links per agent.
4. Where links step on (L 1, 3, 5 and 7), at most 2 of the 9 laws of the corner grow.
5. In at least half of the laws that grow, half of the agents are older than 300 steps in the largest worlds.

**It is worth going on** if a law grows from both starts with six seeds. Then it needs other rates of wearing off, a look at its picture, and a test whether its structure is still being made or only left over from the first steps.

Queued with `lab/design.py flow`, called again after each stage. Read with `lab/flow.py`.

**Result, 22 December 2026.** 756 worlds, none died. **Eight of the forty laws grow.** Clumping over the twin, the middle of six seeds:

| law | from the ring | from 32 founders | half of the agents are older than | births per 1,000 agents and step | drawn again |
|---|---|---|---|---|---|
| C4F2P1-B0H3-X2-L0K0 | 5.5, 16.9, 35.5 | 6.1, 13.8, 50.0 | 1,966 | 0.4 | 100 |
| C4F3P1-B0H3-X2-L0K0 | 5.9, 17.5, 32.5 | 5.2, 15.7, 62.3 | 2,418 | 0.3 | 100 |
| C4F3P1-B0H3-X2-L4K0 | 4.2, 12.0, 24.6 | 4.5, 10.2, 32.1 | 432 | 1.8 | 100 |
| C4F3P1-B0H4-X2-L0K0 | 4.5, 21.4, 30.4 | 6.4, 21.5, 45.0 | 1,452 | 0.7 | 65 |
| C4F2P1-B0H4-X2-L4K0 | 6.4, 9.3, 17.8 | 3.1, 11.9, 28.8 | 1,237 | 0.9 | 95 |
| C4F2P3-B0H3-X2-L4K0 | 4.3, 9.5, 21.6 | 3.7, 8.2, 15.2 | 432 | 1.8 | 96 |
| C4F2P3-B1H4-X2-L4K0 | 7.8, 12.1, 17.5 | 6.9, 9.3, 18.7 | 192 | 7.4 | 81 |
| **C4F2P1-B0H3-X2-L2K0** | 2.7, 3.5, 6.3 | 2.4, 3.1, 8.2 | **8** | **72.8** | 93 |

The last column: the seeds were drawn again by chance from those that were played. In so many of 100 cases the law still grows.

1. **Half wrong.** At least 5 of the 17 laws of the corner were to grow, and 3 do. At most 1 of the 17 others was to grow, and 1 does. So **it is not shown** that the corner is better: luck does this in 30 of 100 cases.
2. **Right.** All 4 laws seen before grow, with new seeds.
3. **Right.** Neither of the two laws nearest to the older world grows, and both have 1.02 links per agent. That fits what the older project found.
4. **Right.** Where links step on, none of the 9 laws grows.
5. **Right.** In 6 of the 8 laws that grow half of the agents are older than 300 steps.

**What this means:** fights are not needed. Structure that grows with the size of the world comes just as well where nobody takes anything from anybody.

**One law stands out.** In C4F2P1-B0H3-X2-L2K0 half of the agents are younger than 8 steps, and in each step 73 of 1,000 agents have a child. In the liveliest growing law before it, C1F1P1-B0H3-X2-L0K1, half are older than about 100 steps, and most others are nearly at rest. This one clumps less than the others, but agents never stop being replaced. It differs from C4F2P1-B0H3-X2-L0K0 only in that unused links are cut.

**No artefact of the start:** all eight grow from both starts. The distance between agents about doubles while the world gets 16 times larger. A stretched ring would grow 16 times longer. Pictures of three of them show branching networks.

**Still open:** whether the structure is made again when it is lost (J2), whether it grows at two other rates of wearing off, and larger worlds. Until the rates are tried, this does not count as a finding.

## I2. Do they grow at other rates too?
The charter says that a finding is repeated at three values of every rate. Here there are two: how often a copy changes, and how fast tokens wear off. The second is now part of the number: `Cw4` is 1 in 16, `Cw6` is 1 in 64, and without it 1 in 32. Unused links wither at the same rate, as before.

**Played:** the eight laws that grow. One rate is changed at a time, to twice as much or half as much: tokens wear off with 1 in 16 or 1 in 64, or 1 copy in 8 or in 32 changes. 4,096, 16,384 and 65,536 tokens, both starts, seeds 1 to 6: 1,152 worlds. A law grows by the same rule as in I1.

**The finding stands** if at each of the four other rates at least 5 of the 8 laws grow. Not all 8 can be asked for: with the seeds of I1 drawn again, one of them grew in only 65 of 100 cases.

**Closest earlier experiments:** I1, and A4, which changed the rate of change in laws with fights.

## I3. Four times larger
**Played:** the same eight laws at the usual rates with 262,144 tokens, both starts, seeds 1 to 6: 96 worlds. **A law goes on** by the rule of A16: from both starts the median is at least 1.2 times that at 65,536 tokens. **Closest earlier experiment:** A16, where 3 of 6 laws with fights went on.

**Prediction for both, written on 22 December 2026 before these runs.** No world with another wear rate was looked at, only the tests of the engine were run.
1. The finding stands: at each of the four rates at least 5 of the 8 laws grow.
2. C4F2P1-B0H3-X2-L2K0 grows at all four.
3. The rate of change matters less than the wear rate: more laws grow at the two other rates of change together than at the two other wear rates.
4. At least 5 of the 8 laws go on at 262,144 tokens, and C4F2P1-B0H3-X2-L2K0 is one of them.

Queued with `lab/design.py flow-rates`, read with `lab/flow.py rates`.

**Result of I2, 22 December 2026.** 1,152 worlds, none died. **By the rule set before, the finding stands.** The middle of six seeds at 65,536 tokens, from the ring and from 32 founders; a cross means that the law does not grow there:

| law | as before | wears off twice as fast | half as fast | copies change twice as often | half as often |
|---|---|---|---|---|---|
| C4F2P1-B0H3-X2-L2K0 | 6.3, 8.2 | 4.2, 4.7 | 9.3, 9.2 | 7.5, 5.5 | 5.3, 7.0 |
| C4F2P3-B1H4-X2-L4K0 | 17.5, 18.7 | 12.5, 15.9 | 20.2, 14.1 ✕ | 15.3, 15.1 | 20.8, 15.2 |
| C4F2P3-B0H3-X2-L4K0 | 21.6, 15.2 | 20.2, 14.8 | 16.2, 16.4 | 24.4, 12.5 | 21.0, 13.6 |
| C4F3P1-B0H3-X2-L4K0 | 24.6, 32.1 | 34.9, 22.6 | 30.2, 21.0 | 29.8, 22.4 | 31.0, 21.9 |
| C4F2P1-B0H4-X2-L4K0 | 17.8, 28.8 | 16.6, 18.6 | 24.1, 27.9 | 22.4, 26.7 | 17.3, 17.8 |
| C4F3P1-B0H4-X2-L0K0 | 30.4, 45.0 | 6.9, 23.2 ✕ | 45.2, 39.9 | 28.9, 23.6 | 19.5, 36.0 |
| C4F2P1-B0H3-X2-L0K0 | 35.5, 50.0 | 29.2, 29.6 | 58.3, 45.9 | 25.9, 39.7 | 27.5, 50.2 |
| C4F3P1-B0H3-X2-L0K0 | 32.5, 62.3 | 36.6, 26.9 | 46.7, 49.4 | 37.5, 58.5 | 31.4, 64.2 |
| **grow** | 8 of 8 | 7 of 8 | 7 of 8 | 8 of 8 | 8 of 8 |

**Corrected on 22 December 2026:** the ruler for clumping ended too early in nearly all worlds of 262,144 tokens (tree K). So “does not go on” is not shown. It is measured again in K1.

**Result of I3.** 96 worlds, none died. **Only 1 of 8 laws goes on at 262,144 tokens.**

| law | ring: 65,536 and 262,144 | times | 32 founders | times | goes on |
|---|---|---|---|---|---|
| C4F3P1-B0H3-X2-L4K0 | 24.6, 41.2 | 1.68 | 32.1, 43.4 | 1.35 | yes |
| C4F2P3-B0H3-X2-L4K0 | 21.6, 25.6 | 1.19 | 15.2, 18.3 | 1.21 | no, by a hair |
| C4F3P1-B0H3-X2-L0K0 | 32.5, 36.4 | 1.12 | 62.3, 100.9 | 1.62 | no |
| C4F2P1-B0H4-X2-L4K0 | 17.8, 32.3 | 1.82 | 28.8, 27.8 | 0.96 | no |
| C4F3P1-B0H4-X2-L0K0 | 30.4, 37.3 | 1.23 | 45.0, 36.8 | 0.82 | no |
| C4F2P1-B0H3-X2-L0K0 | 35.5, 29.2 | 0.82 | 50.0, 125.9 | 2.52 | no |
| C4F2P1-B0H3-X2-L2K0 | 6.3, 7.0 | 1.11 | 8.2, 5.4 | 0.66 | no |
| C4F2P3-B1H4-X2-L4K0 | 17.5, 10.1 | 0.57 | 18.7, 10.0 | 0.54 | no |

1. **Right.** At each of the four rates at least 5 of the 8 laws grow: 7, 7, 8 and 8.
2. **Right.** C4F2P1-B0H3-X2-L2K0 grows at all four.
3. **Right.** At the two other rates of change 16 of 16 cases grow, at the two other wear rates 14 of 16.
4. **Wrong.** At least 5 laws were to go on at 262,144 tokens, C4F2P1-B0H3-X2-L2K0 among them. One does, and it is another one.

**A doubt that came up while reading.** After 4,096 steps some of the largest worlds are not finished. C4F2P1-B0H3-X2-L0K0 with 262,144 tokens from 32 founders has 4,700 agents after 1,024 steps, 7,700 after 2,048 and 16,800 after 4,096, while the same law from the ring has 35,000. In one world that was played on, it had 32,000 after 8,192 steps, and the clumping had halved meanwhile. At 65,536 tokens the same law from 32 founders still grew from 3,100 to 5,700 agents in the last 2,048 steps. So a larger world is also a younger one, and part of “more with size” could be “not finished yet”.

C4F2P1-B0H3-X2-L2K0 and C4F2P3-B1H4-X2-L4K0 are finished early, at every size. In them this cannot be the reason. But they are also the ones that stop at 262,144 tokens.

**So this is not called a finding yet**, although it passes the rule of I2.

## I4. The same laws when their worlds are finished
**Played:** the eight laws for 16,384 steps, four times longer, with 4,096, 16,384, 65,536 and 262,144 tokens, both starts, seeds 1 to 6: 384 worlds. Usual rates. **Closest earlier experiments:** I1 and I3, 4,096 steps; and A14, where 1,024 steps had been too few.

**Growth with size stands** if at least 5 of the 8 laws still grow from 4,096 to 16,384 to 65,536 tokens, by the rule of I1. **A law goes on** if the median at 262,144 tokens is at least 1.2 times that at 65,536 from both starts. A law counts as **finished** at a size if its worlds have between 0.9 and 1.1 times as many agents at the end as after 8,192 steps.

**Seen before the prediction:** all worlds of I1 to I3 after 1,024, 2,048 and 4,096 steps, and one world each of four laws with 262,144 tokens, up to 4,096 or 8,192 steps.

**Prediction, written on 22 December 2026 before these runs:**
1. Growth with size stands: at least 5 of the 8 laws grow up to 65,536 tokens.
2. All eight are finished at 65,536 tokens from both starts.
3. At most 2 of the 8 go on at 262,144 tokens.
4. C4F2P1-B0H3-X2-L2K0 does not go on. Its clumping stays between 4 and 10 there.

Queued with `lab/design.py flow-settled`, read with `lab/flow.py settled`.

**Result up to 65,536 tokens, 22 December 2026.** 288 worlds, none died. **Growth with size stands: 7 of 8 laws still grow.** Clumping over the twin after 16,384 steps, the middle of six seeds:

| law | start | 4,096 | 16,384 | 65,536 | the same after 4,096 steps | agents, end against step 8,192 | grows | drawn again |
|---|---|---|---|---|---|---|---|---|
| C4F2P1-B0H3-X2-L2K0 | ring | 3.0 | 4.1 | 5.6 | 6.3 | 1.06 | yes | 89 |
| | small | 2.6 | 4.3 | 6.0 | 8.2 | 0.96 | | |
| C4F2P3-B1H4-X2-L4K0 | ring | 6.9 | 14.2 | 22.3 | 17.5 | 0.99 | yes | 83 |
| | small | 8.2 | 13.0 | 20.6 | 18.7 | 0.94 | | |
| C4F2P3-B0H3-X2-L4K0 | ring | 3.8 | 8.7 | 15.2 | 21.6 | 1.06 | yes | 78 |
| | small | 4.1 | 7.2 | 13.2 | 15.2 | 0.86 | | |
| C4F3P1-B0H3-X2-L4K0 | ring | 4.9 | 12.6 | 27.9 | 24.6 | 1.06 | yes | 100 |
| | small | 4.4 | 12.7 | 35.0 | 32.1 | 1.01 | | |
| C4F2P1-B0H4-X2-L4K0 | ring | 5.5 | 8.7 | 18.6 | 17.8 | 0.99 | yes | 93 |
| | small | 3.4 | 9.7 | 28.2 | 28.8 | 0.97 | | |
| C4F3P1-B0H4-X2-L0K0 | ring | 3.7 | 18.7 | 9.0 | 30.4 | 0.98 | **no** | 18 |
| | small | 9.2 | 16.3 | 30.7 | 45.0 | 1.04 | | |
| C4F2P1-B0H3-X2-L0K0 | ring | 5.6 | 9.4 | 26.9 | 35.5 | 1.00 | yes | 93 |
| | small | 3.0 | 12.5 | 24.3 | 50.0 | 1.06 | | |
| C4F3P1-B0H3-X2-L0K0 | ring | 5.7 | 13.9 | 26.6 | 32.5 | 1.08 | yes | 99 |
| | small | 5.8 | 13.8 | 28.0 | 62.3 | 0.98 | | |

1. **Right.** 7 of 8 laws grow, and 5 were needed.
2. **Wrong, by one case.** C4F2P3-B0H3-X2-L4K0 from 32 founders has 0.86 times as many agents at the end as after 8,192 steps, and at least 0.9 was said. All others are finished at 65,536 tokens.

**The doubt was fair, but it does not overturn the finding.** In C4F2P1-B0H3-X2-L0K0 and C4F3P1-B0H3-X2-L0K0 from 32 founders the clumping after 4,096 steps had been twice as high as it is in the end. Now both starts come out nearly alike, as they should when a world has forgotten its start.

**So up to 65,536 tokens this counts as a finding:** laws without any fight whose structure grows with the size of the world, at three values of both rates, in finished worlds, and made again when it is lost (J2). For “without limit” the worlds with 262,144 tokens decide (points 3 and 4). They are being played.

**Corrected on 22 December 2026:** the ruler for clumping ended too early in nearly all worlds of 262,144 tokens (tree K). So “most laws level off” is not shown. It is measured again in K1.

**Result at 262,144 tokens, 22 December 2026.** 96 worlds, none died. **Most laws level off, two go on.** The middle of six seeds after 16,384 steps:

| law | ring: 65,536 and 262,144 | times | 32 founders | times | goes on | drawn again |
|---|---|---|---|---|---|---|
| C4F2P3-B0H3-X2-L4K0 | 15.2, 20.1 | 1.32 | 13.2, 23.3 | 1.77 | **yes** | 70 |
| C4F2P1-B0H4-X2-L4K0 | 18.6, 30.4 | 1.63 | 28.2, 47.4 | 1.68 | **yes** | 59 |
| C4F2P1-B0H3-X2-L0K0 | 26.9, 30.1 | 1.12 | 24.3, 32.8 | 1.35 | no | 39 |
| C4F3P1-B0H4-X2-L0K0 | 9.0, 38.1 | 4.23 | 30.7, 28.1 | 0.92 | no | 31 |
| C4F3P1-B0H3-X2-L0K0 | 26.6, 30.0 | 1.13 | 28.0, 29.0 | 1.04 | no | 10 |
| C4F2P1-B0H3-X2-L2K0 | 5.6, 8.3 | 1.48 | 6.0, 5.2 | 0.87 | no | 8 |
| C4F3P1-B0H3-X2-L4K0 | 27.9, 29.4 | 1.05 | 35.0, 32.1 | 0.92 | no | 1 |
| C4F2P3-B1H4-X2-L4K0 | 22.3, 14.5 | 0.65 | 20.6, 16.0 | 0.78 | no | 0 |

3. **Right.** At most 2 of the 8 laws were to go on, and 2 do.
4. **Right.** C4F2P1-B0H3-X2-L2K0 does not go on. Its medians are 8.3 and 5.2, between 4 and 10.

**What this means:** up to 65,536 tokens larger worlds have more structure in seven laws. After that most of them stay near 30 times the random twin or less. So for most of them it is growth up to a size, not without limit. In C4F2P3-B0H3-X2-L4K0 and C4F2P1-B0H4-X2-L4K0 it goes on, but not firmly: with the seeds drawn again they pass in 70 and 59 of 100 cases.

## I5. The flow world with local rules only
**Picked by the author.** In all laws of the flow world that grow, only the largest piece of the network lives on (X 2). No agent could follow that rule, because nobody sees the whole network. All other rules look only at neighbours. So: does the flow world still grow when X 2 is replaced by a rule that agents can follow?

In worlds with fights six such rules were tried, and none did the job (A6 to A15). “No passages” seemed to, but its growth hung on the large ring at the start (A12). The flow world makes its structure anew all the time (J2). So it may forget its start, and it may need less help.

**The six local rules,** all built before, none with a constant to tune:

| rule | digit | what happens |
|---|---|---|
| neighbours join hands | X 0 | who dies leaves its neighbours linked to each other |
| one heir | X 1 | one neighbour takes over the links of the dead |
| no passages | X 3 | one heir. And who has one link, or only passes between two strangers and is poorer than both, goes too |
| one link does not hold | X 1, `Xt4` | one heir. And who has one link is taken in by that neighbour |
| no triangle: taken in | X 1, `Xt5` | one heir. And who stands in no triangle and is poorer than all around it is taken in by the richest |
| no triangle: shared out | X 0, `Xt6` | the same agent dies, and its neighbours join hands and share its tokens |

**Played, first look:** the seven laws that grow in finished worlds (I4), each with all six rules, 4,096 and 16,384 tokens, both starts, seeds 1 to 3, 4,096 steps: 504 worlds. A case **rises** if from both starts the median clumping goes up and is at least 2 at 16,384 tokens.

**Played, verdict:** only the cases that rise. New seeds 7 to 12, three sizes up to 65,536 tokens, both starts, 16,384 steps. With 42 cases in the first look some rise by luck, so only these new worlds count. **A case grows** by the rule of I1, and if its largest hub holds less than a tenth of all agents. **A local rule does the job** if at least 2 of the 7 laws grow with it.

**Closest earlier experiments:** A12, the same question in worlds with fights, and I4. Of the forty laws of I1, fourteen had X 0, 1 or 3, and none of them grew. But none of them had the other digits of the laws that grow.

**Prediction, written on 22 December 2026 before these runs:**
1. With “neighbours join hands” and with “one heir” no law rises. They stay near-trees, with fewer than 1.3 links per agent in at least 5 of 7 laws.
2. “No passages” rises in at least 3 of the 7 laws, more than any other rule or as many.
3. A local rule does the job, and it is “no passages”.
4. In the verdict both starts come out alike: in at least two thirds of the cases played, the larger of the two medians at 65,536 tokens is less than twice the smaller.

Queued with `lab/design.py flow-local`, called again after the first look. Read with `lab/local.py`.

**Result, 22 December 2026.** 612 worlds, none died. **No local rule does the job.** In the first look 3 of 42 cases rise. With new seeds and finished time none of the three grows. The middle of six seeds:

| rule | law | from the ring | from 32 founders | largest hub | grows |
|---|---|---|---|---|---|
| neighbours join hands | C4F2P1-B0H4-X2-L4K0 | 1.2, 2.1, 1.7 | 1.6, 1.8, 6.3 | 0.04 | no |
| one heir | C4F2P1-B0H4-X2-L4K0 | 1.1, 1.6, 1.7 | 1.0, 1.9, 4.1 | 0.05 | no |
| no passages | C4F2P3-B1H4-X2-L4K0 | 4.4, 4.1, 1.7 | 3.4, 3.9, 1.4 | 0.04 | no |

With X 2 the same two laws reach 18.6 and 28.2, and 22.3 and 20.6 (I4).

1. **Wrong.** “Neighbours join hands” and “one heir” were not to rise in any law. Each does in one, C4F2P1-B0H4-X2-L4K0. And only 2 of 7 laws are near-trees with fewer than 1.3 links per agent under each of them, not 5.
2. **Wrong.** “No passages” rises in 1 of 7 laws, not in 3.
3. **Wrong.** No local rule does the job.
4. **Wrong.** The two starts come out alike in 1 of 3 cases. The flow world does not forget its start under these rules.

**What happens instead: hunger beside full plates.** Many of these worlds shrink to a tenth and fill up again much later. In `C4F2P1-B0H4-X0-L4K0-M2-R0f32-T16384-S8` there are 2,623 agents after 256 steps, 290 after 8,192, and 6,086 after 32,768. When it is emptiest, 97 of 100 tokens lie on the ground, and between steps 2,048 and 8,192 not one child is born. With X 2 the same world keeps about 2,500 agents and 3 to 7 of 100 tokens on the ground after 1,024 steps and later.

**A likely reason,** read afterwards and not tested: an agent eats one token a step and loses 1 in 32 of what it holds, so it can hardly hold more than about 32. A child is only born to a parent with twice as many tokens as it has places, one for each link and one for itself. When the dead hand on their links, the living get more links than they can ever pay a child for. So the food stays where it is. X 2 hands on nothing, and it spreads the tokens of the pieces it drops over the whole world.

**Where this leaves the local rule:** all six rules keep the network in one piece at any price. None lets a piece break off and live on by itself. That would be local too, and it has not been tried here.

## I6. Which laws are busy and grow as well?
**Picked by the author.** Of the eight laws that grow only one, C4F2P1-B0H3-X2-L2K0, is busy: its agents are replaced all the time, and half of them are younger than about ten steps. In the other seven most agents live for hundreds or thousands of steps. And C4F2P1-B0H3-X2-L2K0 clumps least of all eight. Is there a law that is busy and has rich structure? Or does one shut out the other?

**Closest earlier experiments:** I1, which drew 40 of the 2,048 laws, and I4. Here all 2,048 are played.

**Busy** means: from both starts at least 1 birth for every 100 agents in a step, and half of the agents are younger than a tenth of the steps played.

**Played in three stages:**
1. All 2,048 laws, seed 1, both starts, 4,096 and 16,384 tokens, 4,096 steps. A law is good if it is busy, and its clumping rises from both starts and is at least 2 at 16,384 tokens.
2. The good ones again with seeds 2 and 3. They must be good by the middle of three seeds.
3. The 12 best of these, by the clumping from their worse start, with new seeds 7 to 12, up to 65,536 tokens, 16,384 steps. Only these worlds count. A law grows by the rule of I1 with a largest hub below a tenth, and it must still be busy.

Whoever is best of 2,048 is partly lucky. That is why the third stage uses seeds that nobody has seen.

**Prediction, written on 22 December 2026 before these runs:**
1. Between a quarter and a half of all laws are busy. Of the 17 laws drawn evenly in I1, seven were.
2. At least 3 laws besides C4F2P1-B0H3-X2-L2K0 are busy and grow in the third stage.
3. None of them reaches a clumping of 10 from both starts at 65,536 tokens. Being busy costs structure.
4. All laws that are busy and grow have X 2.

Queued with `lab/design.py flow-busy`, called again after each stage. Read with `lab/busy.py`.

**First stage, 22 December 2026.** All 2,048 laws are played with one seed. 557 are busy, 166 rise from both starts, and 20 do both. If the two had nothing to do with each other, 45 would do both. So busy laws rise less often. With X 2 two of three laws are busy, with the local rules only about one in seven.

1. **Right.** Between a quarter and a half were to be busy, and 27% are.

**Second and third stage, 22 December 2026.** With three seeds 12 of the 20 were still good. These 12 were played with six new seeds, 432 worlds. Three of the 12 grow. The middle of six worlds, at 4,096, 16,384 and 65,536 tokens:

| law | from the ring | from 32 founders | births for 1,000 agents in a step | half are younger than | largest hub | busy |
|---|---|---|---|---|---|---|
| **C4F3P0-B0H2-X3-L4K0** | 3.2, 7.1, 10.4 | 3.5, 7.1, 10.1 | 13 | 190 | 0.005 | **yes** |
| **C4F3P1-B0H3-X2-L2K0** | 2.0, 3.3, 4.8 | 2.8, 4.1, 5.3 | 67 | 10 | 0.002 | **yes** |
| C4F3P0-B0H2-X2-L4K0 | 3.5, 21.4, 38.8 | 3.3, 22.7, 56.1 | 10 | 100 | 0.010 | just not |

The long ruler of tree K says the same for all 12 laws. C4F3P0-B0H2-X2-L4K0 misses “busy” by a hair: from 32 founders 9.8 births for 1,000 agents, where 10 were asked for. The rule was written before the runs, so it does not count.

1. **Right,** see above.
2. **Wrong.** At least 3 laws were to be busy and grow. Two are.
3. **Wrong,** if only just. C4F3P0-B0H2-X3-L4K0 reaches 10.4 and 10.1.
4. **Wrong.** All were to have X 2. C4F3P0-B0H2-X3-L4K0 has X 3, a rule that agents can follow. In all its worlds nobody was ever dropped.

**So one law of the flow world grows, is busy, and needs no view of the whole network.** But look at what grows in it.

**One centre or many?** This was asked after the result, so it is a hint and no test. The page World shows C4F3P0-B0H2-X3-L4K0 as one crowded centre with thin arms. `lab/knots.py` counts such centres: it takes away the agents with few links, more and more of them, and looks into how many parts the rest splits. The number of centres after 4,096 steps, seeds 7 to 9, at 4,096, 16,384 and 65,536 tokens:

| law | X | from the ring, middle of three | from 32 founders | each seed at 65,536 tokens |
|---|---|---|---|---|
| C4F3P0-B0H2-X3-L4K0 | 3 | 1, 1, 1 | 1, 1, 1 | 1, 1, 1 and 1, 1, 1 |
| C4F3P0-B0H2-X2-L4K0 | 2 | 1, 2, 3 | 1, 2, 8 | 3, 2, 3 and 8, 8, 2 |
| C4F3P1-B0H3-X2-L2K0 | 2 | 3, 9, 36 | 6, 18, 48 | 33, 36, 43 and 48, 48, 51 |
| C4F2P3-B0H3-X2-L4K0 (from I4) | 2 | 3, 12, 22 | 1, 9, 16 | 30, 17, 22 and 16, 22, 7 |

Dealt out again by chance, each of these networks has one centre. In the local law the same centre only gets larger: 82, 417 and 1,750 agents from the ring. So a larger world is no richer in places. In C4F3P1-B0H3-X2-L2K0 and C4F2P3-B0H3-X2-L4K0 a larger world has more centres. The clumping cannot tell the two apart. And C4F3P0-B0H2-X2-L4K0, whose clumping is among the highest of all, has only a few. The count has a limit too: two centres joined by many links are counted as one.

**What the search can miss:** C4F2P1-B0H3-X2-L2K0 is busy and grew in I4, but it did not pass the first stage, because one seed is little. So there can be more such laws than these two.

## I7. Pieces that break off live on
**Picked by the author.** All rules of I5 keep the network in one piece at any price. Here it may fall apart, and every piece lives on by itself. No agent has to know which piece is the largest. Two trials stand in the place of X 2:

- `Xt9`, **pieces live on:** links are cut as freely as under X 2, and the links of the dead vanish. But nobody is dropped.
- `Xt10`, **who is alone meets a stranger:** besides, an agent without any link is linked to one other agent out of all, by chance. It has to know only that it is alone. But the stranger can be anywhere, so news can jump. This is not local in the strict sense.

**Closest earlier experiment:** G-E82 in a world with fights. It took the dropping away, and the network fell apart into lone agents.

**What is measured:** a network in pieces is read by its largest piece alone. A law **holds** if in every world the largest piece has at least half of all agents.

**Played:** the seven laws of I5, both trials, both starts, 4,096 and 16,384 tokens, seeds 1 to 3, 4,096 steps: 168 worlds.

**Seen before the prediction:** while the rule was built, C4F2P1-B0H3-X2-L2K0 and C4F3P1-B0H3-X2-L4K0 were played with seed 99 for 1,024 steps. All four worlds fell into thousands of pieces, and the largest had less than 1 in 100 agents. So the first point below is no brave one.

**Prediction, written on 22 December 2026 before these runs:**
1. No law holds under either trial.
2. In all seven laws the largest piece has fewer than 200 agents at 16,384 tokens, so its size does not follow the size of the world.
3. Under “pieces live on” more than half of all agents are alone in at least 4 of 7 laws. A link that is lost never comes back, because agents can only find new neighbours among the neighbours of their neighbours.

Queued with `lab/design.py flow-apart`. Read with `lab/apart.py`.

**Result, 22 December 2026.** 168 worlds. **No law holds, under either trial.** With 16,384 tokens, both starts together, the middle of six worlds:

| law | `Xt9`: agents, pieces | largest piece | alone | `Xt10`: agents, pieces | largest piece |
|---|---|---|---|---|---|
| C4F2P1-B0H3-X2-L2K0 | 12,791 in 12,791 | 1 | 100% | 6,068 in 2,192 | 9 |
| C4F2P3-B1H4-X2-L4K0 | 6,644 in 4,590 | 5 | 39% | 8,569 in 4,056 | 5 |
| C4F2P3-B0H3-X2-L4K0 | 3,602 in 2,104 | 10 | 25% | 5,795 in 1,997 | 12 |
| C4F3P1-B0H3-X2-L4K0 | 4,988 in 2,938 | 8 | 32% | 6,416 in 2,364 | 10 |
| C4F2P1-B0H4-X2-L4K0 | 4,534 in 2,566 | 6 | 28% | 6,092 in 2,142 | 14 |
| C4F2P1-B0H3-X2-L0K0 | 3,336 in 2,040 | 16 | 24% | 6,281 in 2,292 | 11 |
| C4F3P1-B0H3-X2-L0K0 | 4,230 in 2,513 | 65 | 25% | 6,616 in 2,498 | 9 |

1. **Right.** No law holds.
2. **Right.** The largest piece has at most 65 agents.
3. **Wrong.** More than half of all agents are alone in only 1 of 7 laws, not in 4.

**What this means:** falling apart goes one way. Pieces break again and again, and nothing joins them. A stranger for those who are all alone is too little: two agents that found each other are not alone any more, and their pair never meets another. So a local rule needs something that brings pieces together as fast as they break. Between the two there must be a point where one large piece just forms. That is a critical point (tree K).

## I8. Laws that agents can follow, out of all
In I5 the laws that grow got a local rule in place of X 2, and nothing else was changed. None grew. But other laws may suit a local rule better. The first stage of I6 plays all 2,048 laws, and 1,536 of them have X 0, 1 or 3, which only look at neighbours. So the laws need not be built, only read.

**Closest earlier experiment:** I5. There six local rules met seven laws. Here every local law of the flow world is asked.

**Seen before the prediction:** 1,997 of the 2,048 laws with one seed. Of the local ones 89 rise from both starts, 51 of them with X 3. Many of the best are close relatives: C4F3P1-B1H2-X3-L6K0, C4F3P1-B1H4-X3-L6K0, C4F3P1-B1H3-X3-L6K0, C4F3P1-B1H4-X3-L4K0 and C4F3P1-B1H1-X3-L4K0. They have X 3, F 3 and B 1. In them children are born all the time, and only 5 to 9 of 100 tokens lie on the ground. So they do not starve beside their food as the worlds of I5 did. Their clumping is 5 to 9 at 16,384 tokens, where the best laws with X 2 reach 25.

**Played,** in the same stages as I6:
1. Done by I6: all laws with seed 1.
2. All local laws that rise from both starts again with seeds 2 and 3. They must rise by the middle of three seeds, and reach at least 2.
3. The 12 best by the clumping from their worse start, with new seeds 7 to 12, up to 65,536 tokens, 16,384 steps. Only these worlds count.

**A law grows** if, from both starts, the median clumping over the twin rises with both steps of the size and is at least 2 at 65,536 tokens, with a largest hub below a tenth. Here the new ruler of tree K counts. **A local rule does the job,** as in I5, if at least 2 laws grow.

**Prediction, written on 22 December 2026 before these runs:**
1. At least 2 of the 12 laws grow. So a local rule does the job after all.
2. All laws that grow have X 3 and F 3.
3. In all of them at least 1 child is born for every 100 agents in a step.
4. None reaches a clumping of 20 from both starts at 65,536 tokens. Local rules give less structure than X 2.

**Added on 22 December 2026,** after I6 was read and before the third stage of I8 was: C4F3P0-B0H2-X3-L4K0, a local law, grows, but has one crowded centre at every size. So the centres are counted here too, with `lab/knots.py` as in I6, in every law that grows.

5. In at least half of the laws that grow, the number of centres does not rise from 4,096 to 65,536 tokens. Then a local rule gives a larger crowd, but not more places.

Queued with `lab/design.py flow-followed`. Read with `lab/busy.py local`.

**Result, 22 December 2026.** 81 of the 93 local laws that rose with one seed still rose with three. The best 12 were played with six new seeds, 432 worlds. **Four of them grow by the rule above.** The middle of six worlds, at 4,096, 16,384 and 65,536 tokens:

| law | X | from the ring | from 32 founders | births for 1,000 agents in a step | half are younger than | centres |
|---|---|---|---|---|---|---|
| C4F2P3-B0H0-X0-L4K0 | 0 | 0.8, 1.5, 6.9 | 1.0, 1.3, 4.9 | 0.0 | 15,618 | 1, 1, 2 and 1, 1, 1 |
| C4F2P3-B0H1-X0-L4K0 | 0 | 0.8, 1.4, 6.1 | 1.6, 2.5, 42.3 | 0.0 | 15,769 | 1, 1, 1 and 1, 1, 1 |
| C4F2P3-B0H1-X1-L4K0 | 1 | 0.9, 2.0, 7.0 | 1.3, 1.5, 15.8 | 0.0 | 15,804 | 1, 1, 1 and 1, 1, 1 |
| **C4F3P0-B0H2-X3-L6K0** | 3 | 3.1, 5.0, 7.2 | 3.1, 4.7, 8.9 | 3.9 | 4,678 | 1, 1, 1 and 1, 1, 1 |

1. **Right.** At least 2 laws were to grow, and 4 do.
2. **Wrong.** All were to have X 3 and F 3. One does.
3. **Wrong.** All were to have at least 10 births for 1,000 agents. None does.
4. **Right.** None reaches 20 from both starts.
5. **Right.** From both starts the number of centres does not rise in C4F3P0-B0H2-X3-L6K0, C4F2P3-B0H1-X0-L4K0 and C4F2P3-B0H1-X1-L4K0. In C4F2P3-B0H0-X0-L4K0 it goes from 1 to 2 from the ring, and stays 1 from 32 founders.

**Three of the four are at rest.** In C4F2P3-B0H0-X0-L4K0, C4F2P3-B0H1-X0-L4K0 and C4F2P3-B0H1-X1-L4K0 hardly anyone is born or dies after the beginning. Half of the agents are nearly as old as the world. From the ring they have barely more than one link per agent, and two agents are up to 175 steps apart: the ring they began with is still there. From 32 founders half or more of the food lies on the ground in the largest worlds. So the rule that was set before calls this growth, but nothing is built by agents that come and go.

**The lead is gone.** The close relatives C4F3P1-B1H2-X3-L6K0, C4F3P1-B1H4-X3-L6K0, C4F3P3-B1H2-X3-L6K0, C4F3P3-B1H3-X3-L6K0, C4F3P3-B1H4-X3-L4K0 and C4F3P3-B1H4-X3-L6K0 looked best with one seed. None grows. At 65,536 tokens from 32 founders five of the six have a clumping below 4. From the ring C4F3P1-B1H2-X3-L6K0 and C4F3P1-B1H4-X3-L6K0 reach 17, so one start alone would have fooled us again.

**What this means:** together with C4F3P0-B0H2-X3-L4K0 from I6 there are two local laws in which agents come and go and the clumping grows. They are neighbours: only the last way of moving links differs (L 4 or 6). When the seeds are drawn again by chance, C4F3P0-B0H2-X3-L4K0 still grows in 100 of 100 cases and C4F3P0-B0H2-X3-L6K0 in 95. But both have one crowded centre at every size. **So a local rule can make a crowd that grows. That it makes more and more places, as “only the largest piece lives on” does, is not shown.** C4F3P0-B0H2-X3-L4K0 was not among the 12 here: by clumping it was 18th of 81. So there can be more like it.

## I9. Do the two local laws stand every test?
**Picked by the author.** In I6 and I8 two laws with rules that agents can follow grow while agents come and go: C4F3P0-B0H2-X3-L4K0 and C4F3P0-B0H2-X3-L6K0. The laws with X 2 had to stand more tests than that: other rates (I2), a larger world (I3, I4), and their structure destroyed (J2). Here the two local laws take the same tests, by the same rules.

**Played:**
1. **Other rates.** Tokens wear off twice as fast or half as fast, or copies change twice as often or half as often. 4,096, 16,384 and 65,536 tokens, both starts, new seeds 13 to 18, 16,384 steps: 288 worlds. A law grows by the rule of I8: the median clumping over the twin rises with both steps of the size from both starts, and is at least 2 at the largest, with a largest hub below a tenth.
2. **Four times larger.** 65,536 and 262,144 tokens at the usual rates, both starts, the same new seeds: 48 worlds. A law goes on if from both starts the median at 262,144 tokens is at least 1.2 times that at 65,536. The new ruler counts.
3. **Dealt out again,** as in J2: 16,384 tokens, seeds 7 to 12, both starts, 4,096 steps before and after, 48 worlds. The structure is made again if at least half of it comes back from both starts, counted in doublings.
4. **Centres** in the largest worlds, with `lab/knots.py`, both starts, seeds 13 to 15.

**A law stands every test** if it grows at all four other rates, goes on, and makes its structure again.

**Closest earlier experiments:** I2, I4 and J2, the same tests for laws with X 2.

**Seen before the prediction:** all worlds of I6 and I8 with these two laws, seeds 1 to 3 and 7 to 12, at the usual rates and up to 65,536 tokens. None at another rate, none larger, none dealt out again.

**Prediction, written on 22 December 2026 before these runs:**
1. C4F3P0-B0H2-X3-L4K0 grows at all four other rates.
2. C4F3P0-B0H2-X3-L6K0 grows at two or three of them, not at all four.
3. C4F3P0-B0H2-X3-L4K0 goes on. Its clumping at 262,144 tokens is between 12 and 15 from both starts. So far each step of the size added a bit more than 3.
4. C4F3P0-B0H2-X3-L6K0 does not go on.
5. In both laws the structure is made again. In C4F3P0-B0H2-X3-L4K0 at least half of it is back after 256 steps.
6. In C4F3P0-B0H2-X3-L4K0 there is still one crowded centre in at least 5 of the 6 worlds with 262,144 tokens.

So C4F3P0-B0H2-X3-L4K0 stands every test, and C4F3P0-B0H2-X3-L6K0 does not.

Queued with `lab/design.py flow-crowd`. Read with `lab/crowd.py`, `lab/crowd.py centres` and `lab/deal.py read crowd`.

**Result, 23 December 2026.** 384 worlds, none died. **No local law stands every test.**

Clumping over the twin at 4,096, 16,384 and 65,536 tokens, the middle of six seeds:

| rate | C4F3P0-B0H2-X3-L4K0: ring | 32 founders | C4F3P0-B0H2-X3-L6K0: ring | 32 founders |
|---|---|---|---|---|
| tokens wear off twice as fast | 2.0, 1.6, 2.8 | 2.4, 1.8, 2.6 | 2.7, 5.9, 3.2 | 2.8, 6.4, 2.8 |
| half as fast | 2.9, 5.1, 11.9 | 3.0, 5.3, 11.5 | 2.7, 5.9, 12.2 | 2.5, 5.7, 12.8 |
| copies change twice as often | 3.5, 8.9, 11.5 | 3.6, 7.8, 12.3 | 2.9, 5.2, 5.8 | 2.8, 5.5, 8.2 |
| half as often | 3.5, 6.9, 9.6 | 3.6, 7.2, 10.3 | 3.3, 5.2, 8.1 | 3.3, 5.2, 10.6 |

And four times larger, 65,536 and 262,144 tokens:

| law | ring | 32 founders |
|---|---|---|
| C4F3P0-B0H2-X3-L4K0 | 10.3, 23.7 | 10.2, 10.7 |
| C4F3P0-B0H2-X3-L6K0 | 6.8, 2.4 | 9.0, 3.0 |

1. **Wrong.** C4F3P0-B0H2-X3-L4K0 grows at three of the four other rates. When tokens wear off twice as fast, almost nothing is built.
2. **Right.** C4F3P0-B0H2-X3-L6K0 grows at three too, and fails at the same one.
3. **Wrong.** C4F3P0-B0H2-X3-L4K0 does not go on. From the ring its clumping more than doubles. From 32 founders it stays, and the six worlds differ widely, from 3 to 27.
4. **Right.** C4F3P0-B0H2-X3-L6K0 does not go on. At 262,144 tokens it comes to rest: hardly anyone is born, and its structure is gone but for a trace.
5. **Right.** Both make their structure again after it was dealt out, 88 to 111 of 100 of it. In C4F3P0-B0H2-X3-L4K0 more than half is back after 256 steps.
6. **Right.** All worlds with 262,144 tokens still have one crowded centre, in both laws.

**What this means:** a rule that agents can follow can build structure and repair it. But it makes one crowd in the middle, and that crowd does not go on growing in both kinds of start. The laws where only the largest piece lives on make many centres, and four of them go on (K1). So the question for a local rule stays open.

## I10. Small pieces that break off die
**Picked by the author, built, and set aside for branch L. Not played, so there is no result and no prediction yet.** `Xk8` behind `Xt9`: a piece that breaks off dies if it has at most 8 agents. Its tokens go to those it broke off from. Its members can see all of such a piece, so nobody needs to know the whole network. Larger pieces live on by themselves. If the number is larger than the world, the rule plays the same world as the trial `Xt2` of A5, to the last token. That is tested.

**A doubt to start from:** in K1 pieces of every size broke off, large ones too. With this rule alone those would never come back. So it should be tried with pieces that meet (`-j`, K2) as well.
