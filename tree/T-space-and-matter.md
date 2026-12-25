---
id: T
title: Space first, then matter
status: open
choice: author
recommendation: follow
closest: G-S01, G-S04, G-S11, G-E14, G1, L1
---
## Summary
- **Asked:** Can simple rules make a large, stable network of three dimensions, and later lasting packets that join?
- **Found:** Three dimensions can come out of chance. Agents that divide like cells grew 112 of 1,000 small random tangles into a core of three dimensions that holds when 30 of 100 links are cut. The four cleanest kept this with 16,000 agents. Hints: a gentle way of dying nearly keeps such a space, and cooling tokens form lasting packets in it.
- **Open:** Can a large tangle become a space? Has any of our laws such a core? How could packets form many equal things, not one heap?
- **Stands:** Followed. T7 is judged. T2 to T6 and T8 are being played.

*Covers all up to T8. Updated on 25 December 2026.*

## Question
Is there a simple rule from which a large network grows that is a space, without a centre, and does not fall apart when links are cut? Can lasting packets form in it, and join to larger ones?

## Why
**The author asked for it.** Our universe is the one place we know where new things went on appearing. But for a very long time it did not look like that. 50,000 years after its beginning it was a hot, nearly even fog. There was space, and there were small packets that last: protons, and the cores of helium. There were no atoms yet, and no stars. Who had judged it by its variety would have turned it off.

Our searches do just that. They ask after some thousand steps for structure and for many kinds of lives. So this branch asks for something plainer and earlier: **first a space that holds, then things that last in it, then things made of things.**

## What is known
- The worlds of the first Graph of Life were nearly a space: distances said 2.4 to 3.3 dimensions. But a random walker saw only 1.8 to 1.9 (`G-S01`), and large parts broke off again and again. They were closer to a bush than to a space.
- Its second set of rules held together, but folded into a small world without room (`G-S04`).
- Nothing like a particle was found there (`G-S11`), and no dense group outlived its members here (G1, G2).
- Our growing laws look like a tree from afar (L1).
- Physicists ask how space could come out of a network. Some let a random network cool down until squares form in it. Others glue triangles or tetrahedra together. In most of these models the number of dimensions is put in by hand, or the result folds or branches. We found no simple rule in the abstracts we read that is known to give three dimensions safely. We did not read the papers in full.

## How a space is measured
`lab/space.py` reads four things. None is told which answer we want.

| | what | in d dimensions |
|---|---|---|
| room | how the number of agents grows with the distance | distance to the power d |
| walk | how often a random walker is back home after t steps | t to the power -d/2 |
| waist | the fewest links one must cut to split off a quarter of the world or more | agents to the power (d-1)/d |
| torn | the share still in one piece when 30 of 100 links are cut by chance | |

**A space of three dimensions:** room and walk both lie between 2.5 and 3.5. **It holds** if torn is at least 0.9.

Checked on networks whose answer is known (`lab/space.py known`): grids of 1, 2, 3 and 4 dimensions, points scattered in three, a random network. The best test is a tree grown by chance. By room it has 3.8 dimensions. But the walker sees 1.6, its waist is 14 links, and 7 of 100 agents are left in one piece. So both numbers are needed.

## The rule
An agent divides like a cell in a tissue:

1. It chooses one neighbour, and from there takes in more neighbours, one by one, until its neighbours are in two equal sides. In between stands the border.
2. The mother keeps one side, the child gets the other. **Who stands at the border keeps both.** Mother and child are linked.
3. It divides where the border is linked as loosely as possible inside. If several borders are equally good, chance decides.
4. The turn goes to whoever has more links than its neighbours. So nobody becomes a hub.

An agent only needs to know who its neighbours are, and which of them know each other. Nothing in the rule names a number of dimensions, or a place.

**How it begins:** some pairs. Everybody is linked with all others but its own partner. Two pairs are a square, three an octahedron, four its sister in three dimensions.

## T1. Which way of sharing makes a space?
**Tried by hand on 25 December 2026, without a prediction. So this is a hint and no finding.** Read again with `lab/tissue.py look`.

- **The neighbours are shared out and nobody keeps both** (the digit H 1 of our laws): only chains, one dimension.
- **The border keeps both:** from three pairs a space of two dimensions, every time. From four pairs the world collapses into a ball where everybody knows everybody.
- **The border is kept short:** two of three worlds look like three dimensions at 500 agents. But links across the border pile up, and between 400 and 1,700 agents all three fall into a ball.
- **The border is linked loosely, and the shortest is taken:** no world collapses any more. But two of three grow into a long thin tube.
- **The border is linked loosely, and chance decides:** no ball and no tube. From four pairs all six worlds with 2,000 agents are spaces of three dimensions: room 2.6 to 3.1, walk 2.9 to 3.2. All stay whole when 30 of 100 links are cut. The agent with most links has 19.
- **From five pairs** we get tubes, not four dimensions. From five agents who all know each other the walker sees 1.8 and 2.5.

**What this does not show.** The number of dimensions is not made by the rule. It is handed down from the first agents. And nobody dies here: it is a space that is built once and then stands.

## T2. Does the space hold when it gets larger?
**Played:** the last rule of T1, from three and from four pairs, 4,000 and 16,000 agents, new seeds 11 to 16, 24 worlds. **Closest earlier experiment:** T1, 2,000 agents and seeds 1 to 6. Read with `lab/tissue.py`.

**Predictions, written on 25 December 2026 before these worlds were grown:**

1. From four pairs at least 5 of 6 worlds with 16,000 agents are spaces of three dimensions, and hold.
2. From three pairs all 6 worlds with 16,000 agents have room and walk between 1.5 and 2.5, and hold.
3. No world falls into a ball. Nobody has more than 30 links.
4. The waist grows like that of a space. From 4,000 to 16,000 agents it becomes 1.6 to 2.4 times as wide from three pairs, and 2.0 to 3.2 times from four, in the middle of six worlds. A space would give 2.0 and 2.5, a tube 1.

**What would refute the idea:** from four pairs fewer than half of the large worlds are spaces. Then we have only seen young worlds again, as in the third line of T1.

## T3. A space that lives
**The rule for dying:** in each turn one agent, picked by chance, dies. One of its neighbours, the heir, is linked with all its neighbours. Then another agent divides, so the number of agents stays. **The heir is the neighbour with whom the fewest strangers are brought together.** To see that, an agent must know its neighbours and their neighbours.

**Tried by hand on 25 December 2026,** 400 agents, one seed, three ages. In one age as many agents die as there are. From three pairs the surface kept its shape of 2 exactly, though 24 of the first 400 agents were left. If the heir is picked by chance, the network tangles. If nobody inherits, it falls apart. For three dimensions 400 agents are too few to say anything.

**Played:** 2,000 agents, ten ages, seeds 31 to 36, from three and four pairs. And with an heir by chance, seeds 31 to 33, from four pairs. 15 worlds. **Closest earlier experiments:** T1, where nobody dies; J1 and J2, where our worlds had to repair their network; G1, where groups did not outlive their members. Read with `lab/tissue.py living`.

**Predictions, written on 25 December 2026 before these worlds were played:**

10. From three pairs all 6 worlds are still spaces of two dimensions after ten ages, hold, and have the shape 2.
11. From four pairs at least 4 of 6 worlds are still spaces of three dimensions after ten ages, and hold.
12. With an heir by chance none of 3 is.

**A warning, tried by hand on 25 December 2026** after predictions 10 to 12 were written: one world of each kind with 500 agents, where an heir is chosen as in the test. The share of agents in a clean surface or a clean space (see T6) after one to four ages: two dimensions 1.00, 1.00, 1.00, 1.00. Three dimensions 0.96, 0.78, 0.62, 0.51. Three tangles that had begun with 0.66, 0.13 and 0.10 ended at 0.09, 0.02 and 0.00. So this way of dying keeps a surface, but slowly spoils a space, and it does not clean a tangle.

**A gentler way, tried by hand on the same day.** Nobody dies where it would leave a trace: where the heir would bring strangers together. Then another one is asked. And the turn to die walks to neighbours with fewer links, as the turn to divide walks to those with more. One world of each kind with 300 agents, share in a clean space after no, one, two, three and four ages (`lab/tissue.py dying`):

| start | as in the test | gentle |
|---|---|---|
| 4 pairs | 1.00, 0.96, 0.80, 0.66, 0.53 | 1.00, 1.00, 1.00, 0.96, 0.96 |
| one tangle | 0.68, 0.52, 0.34, 0.22, 0.10 | 0.68, 0.72, 0.70, 0.64, 0.55 |

The space now nearly keeps its shape. The tangle keeps much of its clean part, but does not become clean. This is a hint from one seed.

## T4. Matter
**The rule.** Tokens of three colours wander from agent to agent. None is ever made or lost.

- Two tokens of one colour never share a place. Different colours at one place hold together. So a place with all three is full, and nothing else fits in. We call that a **packet**.
- Two packets on linked places hold together too, but four times weaker.
- A token wanders alone, or all at one place move together. The colder the world, the more seldom a bond breaks.
- The world cools in eight steps of heat, from 1 to 0.1.
- The space below lives: in each round 1 of 100 agents dies and another divides, as in T3. What stood on the dead goes to the heir, or to the nearest place with room.

**What is built in and what is not.** Three colours that fill a place are built in, like the three quarks of a proton, and so is a strong and a weak bond. Not built in: at which heat packets form, whether they join in a second step of its own, how large the lumps get, and whether all this survives when the space below is replaced.

**Tried by hand on 25 December 2026,** one world of each kind (`lab/matter.py look`). First with too many tokens: there the packets touched each other by chance, and even the world without a weak bond seemed to have large lumps. With 45 tokens of each colour among 1,500 agents the control has none.

**Played:** 1,500 agents, 45 tokens of each colour, seeds 41 to 46, 18 worlds of three kinds: agents die and there is a weak bond; agents die and there is none; nobody dies. At each heat 150 rounds. "Last" means the last 75 of them. **Closest earlier experiments:** G1 and G2, where no group outlived its members, and `G-S11`, where nothing like a particle was found. Read with `lab/matter.py`.

**Predictions, written on 25 December 2026 before these worlds were played,** always for the middle of six worlds:

13. **Packets outlive their agents.** At heat 0.14, where agents die, at least 95 of 100 packets last, while fewer than 55 of 100 agents do.
14. **Two steps.** At heat 0.27 more than 60 of 100 tokens are in packets, but the largest lump has at most a third of the packets. At 0.14 it has at least half.
15. **It is the weak bond.** Without it the largest lump at 0.14 has at most a quarter of the packets.
16. **No middle size yet.** With the weak bond at most 3 lumps are left at 0.1. So packets do not form many equal larger things, as atoms are. They run together into one heap.

## T5. How does the first network shape the one that emerges?
**The author's question.** The rule stays the same, only the first agents differ. **Played:** 13 first networks, 2,000 agents, seeds 21 to 23, 39 worlds. **Closest earlier experiments:** T1, five starts by hand; S2, the same question for our laws. Read with `lab/tissue.py starts`.

| kind of start | first networks |
|---|---|
| **clean:** the neighbours of each agent form a closed ring or a closed skin | a square (1 dimension), octahedron, icosahedron, a doughnut of 36 agents (2), four pairs, 125 agents in a space closed at its ends (3) |
| **threads:** no two neighbours of an agent know each other | a tree by chance, a grid of 4 by 4 by 4 |
| **tangled:** neither | 4 and 5 agents who all know each other, the start of the first Graph of Life with 32 agents, 32 agents with 96 links by chance |
| **mixed** | an octahedron and four pairs, joined by one link |

For surfaces there is one more reading, the **shape**: agents less links plus triangles. It is 2 for a skin around a ball and 0 for a doughnut, however large they are.

**Predictions, written on 25 December 2026 before these worlds were grown:**

5. Clean starts hand down their dimension: at least 16 of 18 worlds have room and walk within 0.5 of it.
6. The doughnut keeps its hole: its shape is 0 in all three worlds. That of octahedron and icosahedron is 2 in all six.
7. Threads stay threads: fewer than 1.2 links for each agent in all six worlds, though the grid began with three dimensions.
8. Tangled starts become no clean space: at most 3 of 12 worlds are spaces of two or three dimensions that hold.
9. The mixed start stays mixed: between 3.2 and 6.8 links for each agent in all three worlds.

**What it would mean:** if 5 to 7 hold, the rule is a copying machine for shapes. It makes a small thing large and keeps what it is. Then a space of three dimensions needs a first clean piece of it. The next question would be whether such a piece can come together by itself out of a tangle.

## T6. Has any of our laws a core of three dimensions?
**The author's question.** Is any law left out of the search? Yes: so far all of them were. The rule of T1 to T5 is none of our laws. And of the 115,648 different laws only 3,698 had ever been played. The author also said that a core is enough, and leaves are allowed. So leaves, branches and threads are taken off first: whoever has fewer than 3 links goes, again and again.

**Played:** every law that was ever played, without any filter, and 3,000 laws drawn by chance from those never played. Each once, with 16,384 tokens for 1,024 steps. Then the 40 that come nearest to three dimensions, with 262,144 tokens for 4,096 steps. **Closest earlier experiments:** L1, which measured dimension by distances only and with the leaves on. Read with `lab/cores.py`.

**A new reading:** the share of agents that stand **in a clean space**. Their neighbours form one closed skin, like a ball. It is 1 for a grown space and 0 for a network by chance. It can prove a space, but not refute one: a grid of cubes has none.

**Predictions, written on 25 December 2026 before these worlds were played:**

17. Among the 40 large worlds at most 2 have a core of three dimensions that holds.
18. In none of them more than 1 of 10 agents stands in a clean space.
19. Among the 3,000 new laws at most 10 have a core of three dimensions at the small size.

**What it cannot say:** a rare law among the 109,000 that stay unplayed could still have one. And one seed for each law may miss some.

## T7. Can a piece of three dimensions come out of a tangle by itself?
**The rule** is that of T2 and stays the same. **The start is chance:** 6 to 12 agents, and each two are linked with one chance between a half and 0.95. Nobody picks them. **Played:** 1,000 tangles, grown to 2,000 agents. Then the four cleanest ones with three dimensions, grown to 16,000. **Closest earlier experiment:** T5, where the four tangled starts are fixed. Read with `lab/tissue.py lottery`.

**Tried by hand:** 14 other tangles. Two had cores of three dimensions, and in one of them 78 of 100 agents stood in a clean space.

**Predictions, written on 25 December 2026 before these worlds were grown:**

20. At least 5 of 100 tangles grow into a core of three dimensions that holds.
21. At least 1 of 100 grows into one where half of the agents stand in a clean space.
22. Of the four large worlds at least three are still of three dimensions and hold.

**What it would mean:** if 20 and 21 hold, nobody has to put the three dimensions in. A few agents linked by chance are enough, if there are many tries. That is less than a large tangle that turns into a space as a whole.

## Results of T7
Played on 25 December 2026, read with `lab/tissue.py lottery` and `first`. Of 1,000 tangles 7 ended as a ball, 6 as threads and 987 as a woven network.

| dimensions of the core, and it holds | tangles | of them with half of the agents in a clean surface or space |
|---|---|---|
| 1 | 52 | |
| 2 | 138 | 84 |
| **3** | **112** | **59** |
| 4 | 0 | |

The other woven ones fit no whole number of dimensions, or room and walk disagree.

20. **T7. Held.** 11 of 100 tangles grow into a core of three dimensions that holds.
21. **T7. Held.** 6 of 100 grow into one where at least half of the agents stand in a clean space.
22. **T7. Held.** All four large worlds have three dimensions and hold: room 3.12 to 3.15, walk 2.91 to 3.12, nobody with more than 20 links.

**So nobody has to put the three dimensions in.** The rule of dividing is ours, but it does not name a dimension, and the starts are chance. About one try in nine is enough.

*Read afterwards, not foreseen:*

- **Neither too loose nor too tight.** Where at least 9 of 10 pairs are linked at the start, none of 144 tangles becomes a space of three dimensions. Between 6 and 8 of 10 it is 73 of 412. The looser ones lean to two dimensions.
- **The large worlds are cleaner.** With 2,000 agents 0.86 to 0.89 of the four stood in a clean space, with 16,000 agents 0.93 or 0.94. Perhaps faults stay few while the clean part grows. But these four were chosen as the best.

**What it does not show:** a large tangle that turns into a space. Here a few agents are drawn by chance, and the lucky ones are copied into a large world.

## T8. Does a space become cleaner when it grows?
**Played:** the first twelve tangles of T7 with three dimensions that are neither clean nor spoiled: 0.3 to 0.7 of their agents stood in a clean space with 2,000 agents. They are grown to 16,000. **Closest earlier experiment:** T7, where the four cleanest were grown. New is that the best are left out. Read with `lab/tissue.py cleaner`.

**Predictions, written on 25 December 2026 before these worlds were grown:**

23. The share in a clean space is higher with 16,000 agents than with 2,000 in at least 10 of 12 worlds.
24. The middle of this share rises by at least 0.1.
25. At least 9 of 12 are still of three dimensions and hold.
