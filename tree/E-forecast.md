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
