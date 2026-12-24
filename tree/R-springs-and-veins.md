---
id: R
title: Springs and veins
status: open
choice: author
recommendation: follow
closest: G-E82, S-E057, I1, O1
---
## Question
What does a world build when its food comes up at a few springs, and links grow wider the more runs through them?

## Why
**Springs are an old question.** The first Graph of Life fed a world at one place and asked if it arranges itself around it (G-E82). Two of three worlds died, and no order formed.

**Veins are new. No earlier project had them.** A slime mould finds short paths between its food in this way: a vein that carries much grows wider, one that carries little grows thin. Leaves, rivers and blood vessels do something alike. The author looks for worlds that look alive, with few rules, and these are two short ones.

## The two rules
They belong to the flow world, where tokens wear off, are food on the ground, and run downhill.
- **Springs, `-e8`:** all that wears off, anywhere, comes up again at 8 places, as rain feeds springs. When the agent on a spring dies, its heir gets the spring. This rule is not local: what wears off has to get to the springs. But no agent needs to know about it.
- **Veins, `-v1`:** a link carries as many tokens in a step as it is wide, at most half of the difference between its ends. A place feeds all its lower neighbours, the lowest first. A link that was full grows wider by one. One that was not grows narrower by one, with the chance with which tokens wear off (1 in 32). Without veins a place passes on one token a step.

## R1. What do they do, alone and together?
Four laws in which unused links are cut: 402003020, 402013030, 402204320, 402002340. Six cases: as it is, veins alone, 8 springs alone, and veins with 1, 8 and 64 springs. 16,384 tokens, 32 founders, 4,096 steps, seeds 1 to 6. Differences are judged as in P1.

**Prediction, written on 24 December 2026 before these worlds were played.** Single worlds with 4,096 tokens had been seen, so this is not blind: with 8 springs and veins all four laws lived. One world with springs but no veins shrank to 55 agents, with nine tenths of all tokens lying on the ground.
- *8 springs alone* leave fewer than half of the agents in at least 3 of 4 laws, because the food piles up at the springs.
- *Veins with 8 springs* bring back at least twice as many agents as springs alone, in at least 3 of 4 laws.
- *Rich near the spring:* the third of the agents nearest to a spring holds at least 1.3 times as many tokens for each agent as the farthest third, in all 4 laws with 8 springs and veins.
- *A river:* there the widest tenth of the links holds at least a quarter of all width, in at least 3 of 4 laws.
- *Kinds of lives:* more than in the world as it is, in at least 3 of 4 laws.
