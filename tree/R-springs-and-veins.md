---
id: R
title: Springs and veins
status: open
choice: author
recommendation: follow
closest: G-E82, S-E057, I1, O1
---
## Summary
- **Asked:** What happens if food comes up at a few springs only, and links grow wider with use, like veins?
- **Found:** Still worlds wake up. 12 of 24 laws are busy instead of 4, none stops being busy, and 23 have more kinds of lives. Four laws stay awake for 16,384 steps. In worlds drawn by chance springs alone starve many (U6). Springs with veins do not, and bring more births and more kinds of lives, but larger hubs (U13).
- **Open:** Variety still does not grow with the land, and the networks are no more tangled than before.
- **Stands:** Rests. A good base for other branches. Holds over all settings (U13).

*Covers all up to R3. Updated on 28 December 2026.*

## Question
What does a world build when its food comes up at a few springs, and links grow wider the more runs through them?

## Why
**Springs are an old question.** The first Graph of Life fed a world at one place and asked if it arranges itself around it (G-E82). Two of three worlds died, and no order formed.

**Veins are new. No earlier project had them.** A slime mould finds short paths between its food in this way: a vein that carries much grows wider, one that carries little grows thin. Leaves, rivers and blood vessels do something alike. The author looks for worlds that look alive, with few rules, and these are two short ones.

## The two rules
They belong to the flow world, where tokens wear off, are food on the ground, and run downhill.
- **Springs, `Ce8`:** all that wears off, anywhere, comes up again at 8 places, as rain feeds springs. When the agent on a spring dies, its heir gets the spring. This rule is not local: what wears off has to get to the springs. But no agent needs to know about it.
- **Veins, `Cv1`:** a link carries as many tokens in a step as it is wide, at most half of the difference between its ends. A place feeds all its lower neighbours, the lowest first. A link that was full grows wider by one. One that was not grows narrower by one, with the chance with which tokens wear off (1 in 32). Without veins a place passes on one token a step.

## R1. What do they do, alone and together?
Four laws in which unused links are cut: C4F2P0-B0H3-X0-L2K0, C4F2P0-B1H3-X0-L3K0, C4F2P2-B0H4-X3-L2K0, C4F2P0-B0H2-X3-L4K0. Six cases: as it is, veins alone, 8 springs alone, and veins with 1, 8 and 64 springs. 16,384 tokens, 32 founders, 4,096 steps, seeds 1 to 6. Differences are judged as in P1.

**Prediction, written on 24 December 2026 before these worlds were played.** Single worlds with 4,096 tokens had been seen, so this is not blind: with 8 springs and veins all four laws lived. One world with springs but no veins shrank to 55 agents, with nine tenths of all tokens lying on the ground.
- *8 springs alone* leave fewer than half of the agents in at least 3 of 4 laws, because the food piles up at the springs.
- *Veins with 8 springs* bring back at least twice as many agents as springs alone, in at least 3 of 4 laws.
- *Rich near the spring:* the third of the agents nearest to a spring holds at least 1.3 times as many tokens for each agent as the farthest third, in all 4 laws with 8 springs and veins.
- *A river:* there the widest tenth of the links holds at least a quarter of all width, in at least 3 of 4 laws.
- *Kinds of lives:* more than in the world as it is, in at least 3 of 4 laws.

**Result, 24 December 2026** (`lab/missing.py springs`, 144 worlds, middle values of six):

| law | | agents | births for 1,000 agents in a step | kinds of lives | tokens on the ground | widest tenth of the links holds |
|---|---|---|---|---|---|---|
| C4F2P0-B0H3-X0-L2K0 | as it is | 3,876 | 0 | 12.8 | 3% | |
| | 8 springs | 76 | 8 | 16.1 | 98% | |
| | 8 springs and veins | 4,368 | 8 | 25.5 | 15% | 43% of all width |
| C4F2P0-B1H3-X0-L3K0 | as it is | 6,328 | 2 | 15.5 | 3% | |
| | 8 springs | 158 | 16 | 10.9 | 98% | |
| | 8 springs and veins | 7,648 | 18 | 15.8 | 10% | 30% |
| C4F2P2-B0H4-X3-L2K0 | as it is | 2,007 | 12 | 26.9 | 4% | |
| | 8 springs | 61 | 71 | 19.3 | 98% | |
| | 8 springs and veins | 2,242 | 39 | 30.9 | 16% | 38% |
| C4F2P0-B0H2-X3-L4K0 | as it is | 1,476 | 1 | 12.2 | 4% | |
| | 8 springs | 27 | 9 | 12.7 | 99% | |
| | 8 springs and veins | 2,083 | 14 | 34.6 | 14% | 36% |

- *8 springs alone leave fewer than half of the agents:* held in all 4 laws. Nearly all food lies at the springs, because a place without veins passes on one token a step.
- *Veins bring back at least twice as many:* held in all 4. They bring back 37 to 77 times as many.
- *Rich near the spring, at least 1.3 times in all 4 laws:* wrong in one. It is 2.7, 2.0, 1.2 and 2.4 times.
- *A river:* held in all 4.
- *More kinds of lives in at least 3 of 4 laws:* wrong, they differ in 2 of 4. In these two there are two and three times as many.

**What was not foreseen: still worlds wake up.** In C4F2P0-B0H3-X0-L2K0 and C4F2P0-B0H2-X3-L4K0 nearly nobody is born after 4,096 steps. All agents sit where they are and eat what falls beside them. With springs and veins, be it one spring, 8 or 64, births go on in 34 of these 36 worlds, and there are not fewer agents. Two worlds of C4F2P0-B0H2-X3-L4K0 came to rest all the same. Each rule by itself does not: veins alone change nothing, springs alone starve the world. *(Shown for these four laws.)*

**Not more structure than before:** against a network dealt out by chance they clump about as much as without the two rules. They look like plants because thick stems carry thin twigs, and not because they are more tangled.

## R2. Do springs and veins wake up any law?
Four laws are few, and all four cut unused links. Here are 24 others, drawn by `lab/missing.py draw` from all laws of the flow world whose rules agents can follow (X is not 2) and that drop what wears off at its own place. Each as it is, and with 8 springs and veins: 4,096 tokens, 32 founders, 2,048 steps, seeds 1 to 3. 144 worlds. A law is busy if two of its three worlds are, as on the page Compare: agents live for a while and then make room for others, and nobody is linked with more than 15% of all.

**Closest earlier experiments:** R1, and I6, where about one in seven laws of this kind was busy (counted a little differently).

**Prediction, written on 24 December 2026 before these worlds were played.** One of the 24, C4F2P0-B1H3-X0-L1K0, had been seen as it is in P1.
1. As it is at most 8 of 24 laws are busy. With springs and veins at least 14 are.
2. Of the laws in which nearly nobody is born as it is (fewer than 2 in a step for 1,000 agents), at least two thirds are busy with springs and veins.
3. At most 3 laws that live as they are die with springs and veins.
4. More kinds of lives in at least 16 of 24 laws.
5. Busy and of the liked kind (nearly trees with a few loops): at least twice as many laws as before.

**Result, 24 December 2026** (`lab/missing.py wake`, 144 worlds):

| of 24 laws | as it is | with 8 springs and veins |
|---|---|---|
| live | 24 | 24 |
| busy | 4 | 12 |
| busy and of the liked kind | 2 | 3 |

1. **Half wrong.** As it is 4 laws are busy, as predicted at most 8. With springs and veins 12 are, and I had said at least 14.
2. **Wrong.** In 13 laws nearly nobody is born as it is. 7 of them wake up, 9 were asked for.
3. **Held.** No law dies.
4. **Held, clearly.** More kinds of lives in 23 of 24 laws.
5. **Wrong.** Of the liked kind and busy are 3 laws instead of 2. Many of the laws that wake up are pure trees, without any loop.

**What we learn.** Eight laws become busy and none stops being busy. If the two rules did nothing, that would happen by luck in 1 of 256 cases. Of the twelve that are not busy, five flicker with or without the two rules, because far too many are born. The others stay at rest. *(Shown: springs and veins make more laws lively. They do not wake up every law.)*

## R3. Do they stay awake?
The four laws that nearly stood still and had the most kinds of lives after waking up: C4F2P0-B0H2-X3-L4K0, C4F2P0-B0H2-X0-L5K0, C4F2P0-B0H3-X0-L2K0 and C4F2P2-B0H4-X0-L0K0. All with veins and one spring for every 2,048 tokens: 16,384 tokens for 4,096 steps, four times longer, and four times larger (with 32 springs). New seeds 7 to 12, 72 worlds.

**Closest earlier experiment:** M3. There variety lasted in 11 of 12 laws, and grew with the size of the world in none.

**Prediction, written on 24 December 2026 before these worlds were played.**
1. After 16,384 steps at least 5 of 6 worlds are still busy, in at least 3 of 4 laws.
2. They keep at least 90% of their kinds of lives, in at least 3 of 4 laws.
3. The land that is four times larger holds a quarter more kinds of lives in at most 1 of 4 laws. More springs of the same sort are more of the same places.

**Result, 24 December 2026** (`lab/missing.py last`, 72 worlds): all three predictions held. **They stay awake.** Middle values of six:

| law | kinds of lives | four times longer | four times larger | worlds that are busy, in the three cases |
|---|---|---|---|---|
| C4F2P0-B0H2-X3-L4K0 | 32.6 | 30.3 | 10.0 | 5, 6, 3 |
| C4F2P0-B0H2-X0-L5K0 | 32.2 | 31.3 | 33.3 | 6, 6, 3 |
| C4F2P0-B0H3-X0-L2K0 | 24.6 | 24.9 | 27.0 | 6, 6, 6 |
| C4F2P2-B0H4-X0-L0K0 | 22.3 | 22.6 | 23.3 | 6, 6, 6 |

1. **Held.** After 16,384 steps all 24 worlds are busy.
2. **Held.** All four laws keep more than 90% of their kinds of lives.
3. **Held.** In no law does the larger land hold a quarter more kinds. As in M3, variety lasts but does not grow.

**Not foreseen:** in the two laws with many links, half of the large worlds come to rest. C4F2P0-B0H2-X3-L4K0 loses two thirds of its variety there. The two laws with few links do the same at every size and age that we tried. So for a world that is meant to live for long, C4F2P0-B0H3-X0-L2K0 and C4F2P2-B0H4-X0-L0K0 are the safe choice. *(Shown for these two laws, up to 65,536 tokens and 16,384 steps.)*
