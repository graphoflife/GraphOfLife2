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
- **Found:** A space yes, a large one not for long. Agents that divide fairly and die with care keep up a space, but it becomes a thread (T19, T21). If deaths also spread links evenly, 11 of 12 small worlds last (T22). Large ones slowly pinch into lumps and never open again: none of 6 with 131,072 tokens, all 9 with a million or more (T23). The start gives the dimensions. Outside our engine tokens formed packets.
- **Open:** What stops the pinching?
- **Stands:** T24 asks whether acting all at once does. T20 seeks other ways to a space.

*Covers all up to T24. Updated on 2 January 2027.*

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

Checked on networks whose answer is known (`lab/space.py known`): grids of 1, 2, 3 and 4 dimensions, points scattered in three, a random network. The best test is a tree grown by chance. By room it has 3.8 dimensions. But the walker sees 1.6, its waist is 14 links, and 7 of 100 agents are left in one piece. So both numbers are needed. *(Added on 1 January 2027: a thin network made by chance, with two or three links for each agent and about 5,000 agents, can show near three dimensions by both numbers. It falls apart when links are cut, so that test is needed too. See O5.)*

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

## Results of T2 to T6 and T8
All played on 25 December 2026. The two sizes, the 39 starts and the living worlds are read with `lab/tissue.py`, `starts` and `living`, the matter with `lab/matter.py`, our laws with `lab/cores.py`, and the twelve middling tangles with `cleaner`.

### Does the space hold when it gets larger? (T2)
1. **T2. Held.** From four pairs 5 of 6 worlds with 16,000 agents are spaces of three dimensions, and hold. The sixth is a long tube.
2. **T2. Held.** From three pairs all 6 have two dimensions, and hold.
3. **T2. Held.** No ball, and nobody has more than 20 links.
4. **T2. Half right.** From four pairs the waist becomes 2.53 times as wide, as in a space. From three pairs it is 2.74, more than the 2.4 we allowed. A surface would give 2.0. Our search for the waist finds a narrow place, not always the narrowest.

### How does the first network shape the one that emerges? (T5)
5. **T5. Held.** All 18 clean starts hand down their dimension.
6. **T5. Held.** The doughnut keeps its hole in 3 of 3 worlds, and the two skins keep their shape in 6 of 6.
7. **T5. Held.** Threads stay threads: at most 1.06 links for each agent. The grid of cubes began with three dimensions and lost them.
8. **T5. Wrong.** 4 of 12 tangled starts became spaces that hold, not 3. All four have two dimensions. Three of them began as the first Graph of Life did: **its ring grows into a surface**, with narrow necks of 4 to 8 links.
9. **T5. Wrong.** In one mixed world there are 6.99 links for each agent. There the part with three dimensions has nearly pushed out the surface.

**So the rule is a copying machine for shapes,** as we thought. The start decides, and size only makes it large.

### A space that lives (T3)
10. **T3. Held.** After ten ages all 6 surfaces are still surfaces, hold, and have the shape 2. By then none of the first 2,000 agents is left.
11. **T3. Wrong.** No world of three dimensions lasts ten ages. After two ages all 6 are fine, after five none is. Links pile up, from 7 to 11 or 12 for each agent, and the space crumples into a small world.
12. **T3. Held.** With an heir by chance none of 3 lasts. They crumple faster.

**A surface can outlive all of its agents. A space of three dimensions cannot, with this way of dying.**

### Matter (T4)
13. **T4. Held.** At heat 0.14 99 of 100 packets last, and 47 of 100 agents.
14. **T4. Held.** At 0.27 77 of 100 tokens are in packets, and the largest lump has 18 of 100 packets. At 0.14 it has 98.
15. **T4. Held.** Without the weak bond the largest lump has 11 of 100.
16. **T4. Held.** At 0.1 one lump is left.

**Packets outlive the agents below them, and join in a second step of their own.** But this rests on a weak base. The agents died as in T3, and the cooling takes twelve ages. So in the cold steps the space below was no longer one of three dimensions. Where nobody dies, the largest lump at 0.14 has 62 of 100 packets, not 98. T11 asks again.

### Has any of our laws a core of three dimensions? (T6)
| | laws | core of 300 agents or more | of three dimensions, and holds |
|---|---|---|---|
| played before | 3,698 | 1,065 | 21 |
| drawn from those never played | 3,000 | 492 | 10 |
| the 40 nearest, 16 times larger | 40 | 38 | **1** |

17. **T6. Held.** 1 of 40 large worlds has such a core: `C2D0F3P2-B0H3-X2-L0K0-M2-T262144-S7`.
18. **T6. Held.** In none of the 40 more than 3 of 100 agents stand in a clean space.
19. **T6. Held.** 10 of the 3,000 new laws have such a core at the small size. That is just what we allowed.

**Three dimensions in our laws are mostly a passing size.** 31 laws showed them with 16,384 tokens, and 30 of these lost them with 262,144. The one that is left has a hub with 392 links. So it is no space that is alike everywhere. T9 plays it again.

### Does a space become cleaner when it grows? (T8)
23. **T8. Held.** The share in a clean space rose in 12 of 12 worlds.
24. **T8. Held.** Its middle rose from 0.52 to 0.69.
25. **T8. Wrong.** Only 6 of 12 are still of three dimensions. In the other six room still says three, but the walker sees 1.90 to 2.48.

So clean near by does not mean a good space from afar. A world can be cleaner in every small part and still hang together badly.

## T9. Is the one law with such a core an accident?
**Played:** law C2D0F3P2-B0H3-X2-L0K0 with 262,144 tokens for 4,096 steps, seeds 8 to 13. **Closest earlier experiment:** T6, seed 7. Read with `lab/cores.py again`.

**Predictions, written on 25 December 2026 before these worlds were played:**

26. At most 3 of 6 have a core of three dimensions that holds.
27. In all six somebody has more than 100 links.

## T10. Does a gentle way of dying keep three dimensions?
**The rule** is the gentler way described under T3: nobody dies where the heir would bring strangers together, and the turn to die walks to neighbours with fewer links. **Played:** 2,000 agents, ten ages. Six worlds from four pairs, seeds 51 to 56. And the six cleanest tangles of T7 after the first four. **Closest earlier experiments:** T3, where three dimensions crumple, and the hand trial with 300 agents. Read with `lab/tissue.py softly`.

**Tried by hand:** one world from four pairs. After one age 94 of 100 agents stood in a clean space.

**Predictions, written on 25 December 2026 before these worlds were played:**

28. From four pairs at least 5 of 6 worlds are still spaces of three dimensions after ten ages, and hold.
29. In the middle of these six at least half of the agents still stand in a clean space.
30. The tangles do not heal: at most 1 of 6 has a larger share in a clean space after ten ages than at the start.

**What would refute the idea:** fewer than half of the six are spaces after ten ages. Then dying must be thought of anew.

## T11. Does matter form in a space that stays a space?
**Played:** T4 with agents that die gently, seeds 41 to 46. And the first kind of T4 once more, step for step the same, now with the space below read at each heat. **Closest earlier experiment:** T4. Read with `lab/matter.py gentle`.

**Predictions, written on 25 December 2026 before these worlds were played,** for the middle of six worlds:

31. With gentle dying the space below still has three dimensions at heat 0.14, by room and by walk. In the old way it has not.
32. At least 95 of 100 packets last at 0.14, while fewer than 60 of 100 agents do.
33. The heap is smaller than in T4: at 0.14 the largest lump has between 40 and 85 of 100 packets.

## Results of T9 to T11
Played on 25 December 2026.

26. **T9. Held.** None of 6 worlds of law C2D0F3P2-B0H3-X2-L0K0 has a core of three dimensions. Seed 7 was an accident.
27. **T9. Held.** In all six somebody has 147 links or more.

**So none of our 6,698 laws was shown to have a lasting core of three dimensions.**

28. **T10. Wrong.** After ten ages none of 6 worlds from four pairs is a space of three dimensions. Five were still good after five ages, where the old way of dying had already spoiled all. The sixth was a tube from the start.
29. **T10. Held.** In the middle 54 of 100 agents still stand in a clean space.
30. **T10. Held.** No tangle heals. Their clean share falls from 0.80 to 0.02.

By our own line this refutes the gentle way: it only makes the crumpling slower.

31. **T11. Wrong.** At heat 0.14 the space below has room 3.52 and walk 3.89 with gentle dying. That is better than 4.73 and no reading at all, but no longer three dimensions.
32. **T11. Half right.** 97 of 100 packets last, as foreseen. But 61 of 100 agents do, not fewer than 60.
33. **T11. Held.** The largest lump has 81 of 100 packets, less than the 98 of T4.

It looked as if a better space made a smaller heap: 98 in the crumpled world, 81 in the gentler one, 62 where nobody dies. T13 did not confirm that.

## T12. Does a space live on if agents also divide with care?
**Why the gentle way fails.** Dying without a trace leaves no fault behind. But dividing can. If two agents on the border know each other although they do not stand side by side, mother and child pull the space together there. So both have to be careful.

**The careful rule.** Dying is as in T10. An agent divides only if it finds a **fair border**: everybody on it knows equally many of the others, but not all know each other, and each side hangs together. Of all fair borders it takes the one with the most equal sides. If there is none, somebody else is asked. The rule names no number of dimensions: from three pairs the border is two strangers, from four pairs a closed ring. An agent only has to know who its neighbours are, and which of them know each other.

**Tried by hand on 25 December 2026,** one world of each kind. The first try had a mistake and fell into threads. Then, with 500 agents from four pairs, 1.00 of the agents stood in a clean space after each of seven ages. A tangle began with 0.98 and had 1.00 after ten. With 2,000 agents the walker's number rose slowly, from 3.29 to 3.39 in one age.

**Played:** ten ages. From four pairs 2,000 agents with seeds 61 to 66, and 8,000 agents with seeds 61 to 63. The same six tangles as in T10, and from three pairs seeds 61 to 63, with 2,000 agents. **Closest earlier experiment:** T10, the same without careful dividing. Read with `lab/tissue.py careful`.

**Predictions, written on 25 December 2026 before these worlds were played:**

34. From four pairs at least 95 of 100 agents stand in a clean space after ten ages, in all 9 worlds.
35. All 3 worlds with 8,000 agents are still spaces of three dimensions after ten ages, and hold.
36. With 2,000 agents at least 3 of 6 are. The walker's number creeps up, and small worlds stand near the line of 3.5.
37. In at least 4 of 6 tangles at least 95 of 100 agents stand in a clean space after ten ages. In T10 it was 2 of 100.
38. From three pairs all 3 worlds are still clean surfaces.

**What would refute the idea:** the clean share falls below a half, or most of the large worlds are no longer of three dimensions.

## T13. Matter in a space that lives carefully
**Played:** T4 with careful dying and dividing, seeds 41 to 46. **Closest earlier experiment:** T11. Read with `lab/matter.py careful`.

**Predictions, written on 25 December 2026 before these worlds were played,** for the middle of six worlds:

39. At every heat at least 95 of 100 agents stand in a clean space.
40. At 0.14 at least 95 of 100 packets last, and fewer than 70 of 100 agents.
41. At 0.14 the largest lump has between 40 and 75 of 100 packets, near the 62 of a space where nobody dies.

## Results of T12 and T13
Played on 25 December 2026.

34. **T12. Held.** After ten ages at least 97 of 100 agents stand in a clean space, in all 9 worlds.
35. **T12. Wrong.** None of 3 worlds with 8,000 agents is still a space of three dimensions. Room has grown from 3.25 to 3.66.
36. **T12. Wrong.** None of 6 with 2,000 agents is. Here the walker's number has grown from 3.30 to 3.70.
37. **T12. Held.** 4 of 6 tangles have at least 96 of 100 agents in a clean space. The other two could not grow at all, because nobody had a fair border.
38. **T12. Held.** All 3 surfaces are clean, every single agent.

By our own line the idea is refuted as it stood: the large worlds are no longer of three dimensions. But the reason is a new one. **Near by everything is in order, and the whole still folds up.**

**Why a surface lasts and a space does not.** On a closed surface the number of links is fixed: three for each agent, less a handful, however it is folded. No rule has to see to that. In three dimensions it is free. A flat space filled with equal tetrahedra would have 6.70 links for each agent. Ours begin with 7.2 and have 8.0 after ten ages. Each link more brings far regions a little closer.

39. **T13. Held.** At every heat at least 97 of 100 agents stand in a clean space.
40. **T13. Held.** At 0.14 all packets last in the middle world, and 53 of 100 agents.
41. **T13. Wrong.** The largest lump has 90 of 100 packets, not 40 to 75. So a cleaner space does not make a smaller heap. Perhaps it is the dying itself that moves the packets about and brings them together.

## T14. Does a space live on if new links must be paid?
**The rule.** Dying and dividing are as in T12. But nothing comes from nothing. **A link that vanishes leaves a token** with the heir. Free tokens wander from agent to agent, one step in each turn. **A new link costs a token,** from the mother or one of her neighbours. Who cannot pay for its border looks for a shorter one, and if nobody can pay, nobody is born in this turn. So links and free tokens together always stay as many as at the start.

**What is still held from outside:** the greatest number of agents. A birth follows a death only as long as there are fewer agents than at the start.

**Tried by hand on 26 December 2026.** With 1,000 agents the links fell from 7.12 to 6.88 for each agent in two ages and stayed there for two more. Room, walk and waist stood still, and every agent stood in a clean space. With 2,000 agents it was the same for two ages.

**Played:** from four pairs 8,000 agents for ten ages, seeds 71 to 73, and 2,000 agents for twenty ages, seeds 71 to 76. The four tangles of T12 that could grow, and from three pairs seeds 71 to 73, with 2,000 agents for twenty ages. **Closest earlier experiment:** T12, the same without paying. Read with `lab/tissue.py paid`.

**Predictions, written on 26 December 2026 before these worlds were played:**

42. From four pairs all 9 worlds end with 6.6 to 7.2 links for each agent.
43. All 3 worlds with 8,000 agents are spaces of three dimensions after ten ages, and hold.
44. At least 5 of 6 with 2,000 agents are after twenty ages, and hold.
45. In all 9 at least 99 of 100 agents stand in a clean space at the end.
46. All 4 tangles are spaces of three dimensions after twenty ages, and hold.
47. From three pairs all 3 worlds are still clean surfaces, with at least 95 of 100 agents of the start.

**What would refute the idea:** most of the large worlds are no longer of three dimensions after ten ages.

## Results of T14
Played on 26 December 2026.

42. **T14. Held.** All 9 worlds end with 6.9 to 7.0 links for each agent. That they cannot rise above the 7.2 of the start is built into the rule.
43. **T14. Held.** All 3 worlds with 8,000 agents are spaces of three dimensions after ten ages. Room is 3.25, it was 3.22 at the start. In T12 it had grown to 3.66.
44. **T14. Held.** All 6 worlds with 2,000 agents are after twenty ages, though none of the first agents is left.
45. **T14. Wrong.** In 6 of 9 every agent stands in a clean space, in the other three 95, 93 and 77 of 100.
46. **T14. Held.** All 4 tangles are spaces of three dimensions after twenty ages.
47. **T14. Held.** All 3 surfaces are clean, with 1,975 to 1,983 of 2,000 agents.

**So a network of three dimensions can live on.** It is made anew again and again, out of nothing but its own links, and keeps its shape. It can come from a random tangle.

**What it does not say.** The greatest number of agents is still held from outside. It is played outside our engine. And the largest worlds were followed for only ten ages.

**Where the disorder comes from.** Looked at afterwards, with `lab/tissue.py spread`: the six worlds with 2,000 agents once more, for six ages. In three of them there was no disorder, and none after twenty ages either. In each of the others it began with one single division, out of some 14,000. The border of that agent was not one ring but two, and one of the two did not touch the other side at all. From then on there is one spot of disorder. It never went away, and in the end it spread. It is like a crystal with one fault.

## T15. Does disorder stay away if every border touches both sides?
**The rule.** As in T14, and one thing more: **who stands on the border must know somebody on each side.** Who has no such border does not divide.

**Tried by hand on 26 December 2026.** Two worlds with 500 agents stayed clean, every agent, for 30 and 35 ages.

**Played:** the 16 worlds of T14 once more, with the same seeds. 8,000 agents for twenty ages, 2,000 agents for forty, and the surfaces for twenty. **Closest earlier experiment:** T14, without the stricter border. Read with `lab/tissue.py strict`.

**Predictions, written on 26 December 2026 before these worlds were played:**

48. From four pairs every single agent stands in a clean space, in all 9 worlds and at each reading.
49. All 3 worlds with 8,000 agents are spaces of three dimensions after twenty ages, and hold.
50. All 6 with 2,000 agents are after forty ages, and hold.
51. All 4 tangles are after forty ages, and hold. In at least 3 of them the clean share is not lower than at age 0.
52. With 8,000 agents the middle room changes by at most 0.1 between age 5 and age 20.
53. All 3 surfaces are clean after twenty ages, with at least 95 of 100 agents.

**What would refute the idea:** disorder appears in a world from four pairs, or most of the large worlds are no longer of three dimensions.

## T16. Matter in a space that lasts
**Played:** T13 with paid links and the stricter border, seeds 41 to 46. **Closest earlier experiment:** T13, where the space below slowly folded up. Read with `lab/matter.py strict`.

**Why.** In T13 nearly all packets ran into one heap. Was it because the space folded up, or do they do it in a good space too? No rule against heaps is added here. This is the ground to compare such a rule with.

**Predictions, written on 26 December 2026 before these worlds were played,** for the middle of six worlds:

54. At every heat every agent stands in a clean space, and the middle room at the last heat differs by at most 0.15 from that at the first.
55. At 0.14 at least 95 of 100 packets last, and fewer than 70 of 100 agents.
56. At 0.14 the largest lump has at least 75 of 100 packets. So a good space alone does not help against the heap.

## Results of T15 and T16
Played on 26 December 2026.

48. **T15. Held.** In all 9 worlds from four pairs every single agent stands in a clean space, at each reading.
49. **T15. Held.** All 3 worlds with 8,000 agents are spaces of three dimensions after twenty ages.
50. **T15. Held.** All 6 with 2,000 agents are after forty ages.
51. **T15. Held.** All 4 tangles are after forty ages. In all of them the clean share is not lower than at age 0. But the few faults they began with do not heal: 6 to 8 agents of 2,000 stay outside.
52. **T15. Held.** With 8,000 agents room goes from 3.27 at age 5 to 3.22 at age 20.
53. **T15. Held.** All 3 surfaces are clean after twenty ages, with 1,975 to 1,983 of 2,000 agents.

**The first aim of this branch is reached, with two limits.** There is a rule that grows a network of three dimensions, and keeps it while everybody in it is replaced again and again. The same rule keeps surfaces. But the greatest number of agents is held from outside, and one agent acts at a time.

That a clean space stays clean here is no luck. Dying without a trace and dividing along one closed ring are two steps that cannot tear or pinch a space. What had to be tried was whether the whole keeps its shape, and it does.

54. **T16. Held.** Every agent stands in a clean space at every heat. Room goes from 3.10 to 3.09.
55. **T16. Held.** At 0.14 97 of 100 packets last, and 56 of 100 agents.
56. **T16. Wrong.** The largest lump has 66 of 100 packets, not 75 or more. In T13 it had 90. Where nobody dies it was 62.

So a space that lasts seems to make a smaller heap than one that folds up. But the six worlds differ much, from 49 to 93 of 100, so this is not shown. And 66 of 100 is still a heap.

## T17. Many equal lumps instead of one heap?
**Why.** In the cores of atoms, parts pull each other when they are very near, and push each other from a little farther. That is why there are many cores and not one. Physics knows this well. The question is whether it works in our living space, where the places themselves die and are born.

**The rule.** As in T16. Two packets that are linked still pull. **Two packets that are two steps apart push each other away.** The size of a lump is written nowhere.

**Tried by hand on 26 December 2026,** one world of each kind. Without the push all 72 packets ran into one heap. With it there were 9 or 10 lumps, the largest with 13 to 15 packets.

**Played:** 1,500 agents, 75 tokens of each colour, pull 0.5, push 0.12, seeds 51 to 56, six kinds: without the push, with it, both once more in a world four times larger with four times the tokens, with the push and cooled four times slower, and with a push that comes only after the heap has formed. Then the world is warmed to 0.27 and cools again. **Closest earlier experiment:** T16, without the push and with a pull of 0.25. Read with `lab/matter.py push`.

"Usual lump" is the size of the lump in which a packet stands on average.

**Predictions, written on 26 December 2026 before these worlds were played,** for the middle of six worlds, at heat 0.14:

57. Without the push the largest lump has at least 80 of 100 packets.
58. With the push the usual lump has 7 to 15 packets, and the largest at most 20.
59. In the world four times larger the usual lump is at most 1.3 times as large with the push, and at least twice as large without it.
60. Cooled four times slower, the usual lump with the push is at most 1.5 times as large.
61. A heap that already stands breaks up when the push comes: in the end the usual lump is less than half of what it was before.
62. Lumps last: of all pairs of packets that share a lump at least 70 of 100 still do in the end, while fewer than 70 of 100 agents are left.

**What would refute the idea:** lumps grow with the world, or a heap that already stands does not break up. Then the many lumps are only heaps that had no time.

## Results of T17
Played on 26 December 2026. All numbers are for heat 0.14.

57. **T17. Wrong.** Without the push the largest lump has 62 of 100 packets, not 80. Mostly there are two heaps, not one.
58. **T17. Held.** With the push the usual lump has 9.6 packets and the largest 14.
59. **T17. Half right.** In the world four times larger the usual lump with the push has 9.5 packets, the same as before. Without the push it has 61 instead of 37. That is 1.6 times as many, not twice.
60. **T17. Held.** Cooled four times slower, the usual lump has 11.2 packets instead of 9.6.
61. **T17. Held.** Heaps that already stood break up when the push comes. The usual lump falls from 38 to 12.
62. **T17. Held.** Of all pairs of packets that share a lump 87 of 100 still do in the end, and 56 of 100 agents are left.

**So the idea stands: the push makes many small lumps, and their size does not come from the size of the world.** A world four times larger has four times as many lumps, not larger ones: 30 instead of 7.5. And it does not matter whether they grow from below or come from a broken heap.

**It can be watched live on the page [Space](#/space),** with this very rule. There one can also turn the push off, change the heat, and stop dying.

So there are now three levels, each made of the one below and lasting longer than the agents: a space, packets of three tokens, and lumps of packets.

**What it does not say.** The lumps are of limited size, but they are **not equal**. With the push the middle half of all lumps of 4 or more has 6 to 11 packets in the large worlds, and the largest has 26. Packets still change from lump to lump: when 88 of 100 agents are replaced, 47 of 100 pairs are still together. And one pull and one push were tested, picked after a look at eight small worlds by hand. That a pull near by and a push from farther away make lumps is known in physics. New for us is that it also works in a space whose places die and are born.

## T18. Do the lumps stand in a regular pattern?
**Why.** The author's idea goes on from atoms to crystals. In a crystal everything stands at a regular distance, and that goes on far away. In a liquid there is order only near by: next to each part comes a gap, then a ring of neighbours, and soon after that all is even.

**How it is measured.** From a packet we go out step by step, and count how many of the places at each distance hold a packet. 1.00 means as many as everywhere. In a crystal the ups and downs go on with the distance. In a liquid they fade.

**Tried by hand on 26 December 2026,** six worlds with 3,000 agents. With the push and 0.1 tokens of each colour for each agent there was a gap at distance 3 (0.61), a ring at distance 5 (1.15), and after that little: 0.93, and then 1.02. That looks like a liquid.

**Played:** 6,000 agents, seeds 61 to 66, heat falling from 1 to 0.14 as in T17, in four kinds: 0.1 tokens of each colour for each agent with the push, the same where nobody dies, twice the tokens, and no push. Read ten times at the coldest heat. **Closest earlier experiment:** T17, with half the tokens, where only the sizes of lumps were read. Read with `lab/matter.py crystal`.

**Predictions, written on 26 December 2026 before these worlds were played,** for the middle of six worlds:

63. With the push there is a gap of 0.75 or less at a distance of 2 to 4, and a ring of 1.08 or more at 4 to 6.
64. It is a liquid and no crystal: from distance 8 on nothing rises more than half as far above 1.00 as the first ring does.
65. Dying does not spoil the order: the ring where nobody dies differs by at most 0.08.
66. With twice the tokens the lumps join: the usual lump is at least twice as large.
67. Without the push there is no ring at 4 to 6: nothing there reaches 1.05.

**What would show a crystal:** from distance 8 on there is a rise at least half as high as the first ring, in at least 5 of 6 worlds.

## T19. Does a space live in the engine of the page World?
**Why.** So far the living space was played outside our engine, by a program of its own. The author asked for 3D worlds, and the page Space should go once World can do the same.

**What the engine learned on 2 January 2027.** It already knew two of the rules of T12 to T15: a mother shares her links along a border, and a death leaves no trace. Three things were missing. They are now answers like all others, and can be mixed with every other rule:
- **A fair border, or no child** (the rule of T15). Of two neighbours who would divide at the same moment only one does.
- **Who has the most links has a child:** whoever has at least as many links as each of its neighbours.
- **No death where nobody can pay for closing the gap.** This was a gap in an older answer: it only asked who could close it without a trace, not who could pay.

**The law.** Tokens even out between neighbours. Who has the most links around it has a child, along a fair border. A link costs 5 tokens and holds them. Agents die by chance, 1 in 100 in each step, but only where it leaves no trace. Nobody fights, and no mind is asked. Every rule looks at the neighbours only. Nothing says how many agents there may be: the tokens do. And nothing names a number of dimensions, but the start does: eight agents in four pairs, as in T2.

**Closest earlier experiment:** T15, with a cap on agents from outside and one agent acting at a time. New here: the engine of World, no cap, and a version in which all act at once. A **lifetime** is as many steps as an agent lives on average, here about 100.

**Tried by hand on 2 January 2027,** seed 1 only. After 20 lifetimes 3,518 agents had room 3.15 and walk 3.24, all of them in a clean space. With free links a world folded up slowly, as in T12. So the first three predictions are not blind.

**Played** (`lab/spaces.py`): 14 kinds of worlds with new seeds 101 to 106, measured as all of this branch. Where a rule is taken away, a common one stands in its place.

**Predictions, written on 2 January 2027 before these worlds were played:**

68. After 40 lifetimes at least 11 of 12 worlds of the law are spaces of three dimensions that hold, 6 in turn and 6 all at once. In each at least 99 of 100 agents stand in a clean space.
69. All 3 worlds with four times the tokens are, after 20 lifetimes.
70. The rate of deaths is not tuned: with 0.3% and with 3% at least 5 of 6 worlds each are spaces after 4,000 steps.
71. The price matters. If links are free, no world is a space of three dimensions after 40 lifetimes. If a link costs 2, at most 3 of 6 are, and if it costs 10, at least 5 of 6.
72. Without the most links first, without the fair border, or without the care in dying, at most 1 of 6 worlds is a space.
73. That tokens even out is not needed: without it at least 3 of 6 are.
74. From a start with three pairs all 6 worlds are clean surfaces after 40 lifetimes, with at least 99 of 100 agents.
75. From a start where links lead anywhere no world is a space. The law keeps a space, but does not make one out of a tangle.

**What would refute the idea:** fewer than 9 of the 12 worlds of the law are spaces after 40 lifetimes.

## T20. Is there another way to three dimensions?
**Why.** The law of T19 was built for a space. The author's question was whether a 3D network can emerge. So here nobody builds anything: laws are changed one answer at a time by chance, and what comes nearer to a space stays.

**Closest earlier experiments:** T6, T7 and U7, which only looked at drawn worlds and found none. New here: a search that goes on from what is near, and the new engine.

**How.** 12 worlds that are awake are drawn by chance from U17 and U18, with 16,384 tokens. Each is the beginning of two climbs with up to 400 changes. A change stays if the network comes nearer to three dimensions by both numbers, is in one piece, has 1,000 agents, is awake, and does not fall apart when 3 of 10 links are torn. One climb may use every rule. The other may not use the three answers that were made for spaces: the two borders and the clean death. **No other law is left out, but for brains with more than one layer,** which are slow. In the end each law is played with 16 times more of everything and three new seeds, and measured as all of this branch (`lab/climb.py`).

**A way to three dimensions is found** if at least 2 of these 3 worlds are spaces that hold.

**Predictions, written on 2 January 2027 before any climb:**

76. Without the rules made for spaces at most 1 of 12 climbs finds a way.
77. With all rules at most 3 of 12 do. A space needs several rules together and the right start, and one change at a time seldom finds them.
78. At least half of all climbs come near at 16,384 tokens, by 0.5 or less, and most of these fail when the world is larger. Small networks look like many things.

**What it cannot tell:** if nothing is found, a way may still exist. 24 climbs see few of all laws.

**Changed on 2 January 2027, before any climb.** The author asked to start now.
- U18 is not finished. So the 12 worlds are drawn from what is played of it, and from U17. They stand in `notebook/data/climb-starts.json`.
- The two rules of T22 came later. The climb with all rules may use them. The other may not, since they were made for spaces too.
- The mark for “near” was tried on spaces that we know. By distances, small ones seem to have 3.5 or 3.6 dimensions. So 2.9 to 3.6 now counts as three there, and 2.8 to 3.2 for the walker. Before, a true space would have been 0.5 away from the goal. The marks for the large worlds at the end stay as they were.
- The predictions are not changed.

**Changed while it ran, on 2 January 2027.** The author wants every world that is played in the Atlas. So after six climbs the search was stopped and started again, and now it hands over each world it tries. Ended climbs were kept. The two that were being climbed began again from their first step, with the same luck. The rules, the marks and the predictions are the same.

## Results of T19
Played on 2 January 2027, 126 readings of 78 worlds.

**First a mistake of mine.** I wrote that 4,000 steps are 40 lifetimes. But who would leave a trace may not die, so agents live longer than their bad luck says. Counted by real deaths, 4,000 steps of the law are **27 lifetimes**. With a death rate of 0.3% they are 4, and with 3% they are 113. So the kinds of worlds were not read at the same age.

68. **Held.** All 12 worlds are spaces that hold, 6 in turn and 6 all at once. Every single agent stands in a clean space. Room is 3.26 and 3.22 in the middle, walk 3.13 and 3.19.
69. **Held.** All 3 worlds with four times the tokens are spaces, with some 13,500 agents.
70. **Half wrong.** With 0.3% all 6 are, but after 4 lifetimes this says little. With 3% none is. Each of these worlds has become a long thread: room 1.07, walk 1.00.
71. **Wrong.** The price hardly matters. If a link costs 2, or 10, all 6 worlds are spaces. Even with free links 3 of 6 are. They do fold slowly, from 7.42 links for each agent to 7.60, and room stands right at our limit of 3.5.
72. **Half right.** Without the fair border no world is a space, and no agent stands in a clean one. Without the care in dying all 6 worlds die out. But without the most links first 4 of 6 are still spaces.
73. **Wrong.** Tokens must even out. Without it all 6 worlds become threads too, with room near 1.3.
74. **Held.** All 6 worlds from three pairs are clean surfaces, every agent, after 40 lifetimes.
75. **Held,** but it says less than I thought. From a tangle nothing happens at all: nobody finds a fair border, and nobody may die. T15 could begin with a tangle, because its links were made by other rules.

**So a living space works in World,** without a cap on agents, and also if all act at once. That was the first aim of this branch. What it needs is a fair border, care in dying, and tokens that even out.

**The surprise are the threads.** Every agent in them still stands in a clean space of three dimensions. Yet the whole is a long thin thread, and only the whole shows it. So clean places alone do not make a large space.

**What this leaves open.** With 3% deaths one world was looked at more closely afterwards. It kept 6.9 links for each agent for 30 lifetimes, and then lost them. The law itself was read for 27 lifetimes only. Perhaps it becomes a thread as well, only later. T21 asks this.

## T21. Does the space last, or does it become a thread later?
**Closest earlier experiment:** T19, the same law, read at most after 27 lifetimes. New here: new seeds 201 to 206, and up to 32,000 steps, which are some 220 lifetimes. That is twice the age at which all worlds with 3% deaths were threads. These are played again as well, and read earlier.

**Predictions, written on 2 January 2027 before these worlds were played:**

79. After 16,000 steps at least 10 of 12 worlds of the law are spaces that hold, in turn and all at once together.
80. After 32,000 steps at least 8 of 12 still are.
81. All 3 worlds with four times the tokens are after 16,000 steps.
82. With 3% deaths at least 5 of 6 worlds are spaces after 1,000 steps (30 lifetimes), and at most 2 after 2,000 steps (59 lifetimes). So these begin as spaces and turn into threads.

**What would refute the idea of a lasting space:** fewer than 6 of the 12 worlds are spaces after 32,000 steps. Then the law only delays the thread.

## Results of T21
Played on 2 January 2027, 63 readings of 21 worlds.

79. **Wrong.** After 16,000 steps only 5 of 12 worlds are spaces: none of the 6 in turn, after 108 lifetimes, and 5 of the 6 all at once, after 79 lifetimes.
80. **Wrong.** After 32,000 steps 1 of 12 is, and its agents lie farther apart than before.
81. **Wrong.** None of the 3 worlds with four times the tokens is a space after 16,000 steps. So size does not protect it.
82. **Held.** With 3% deaths 5 of 6 worlds are spaces after 1,000 steps, and none after 2,000.

**By the mark we set before, the idea of a lasting space is refuted for this law.** In turn, all worlds are still spaces after 28 lifetimes, and after 108 all are threads or on the way. In the middle two agents are then 83 steps apart after 32,000 steps, where they were 7 apart. All agents still stand in clean places, and the network stays in one piece.

**What goes with it.** The links for each agent fall from 7.1 to about 6. With free links they rose instead, and that network folded up. So the law seems to have two ends, a tangle and a thread, and a good space lies between them and is left sooner or later. Physicists who built spaces out of small pieces by chance met the same two ends, as far as I remember.

**What this says about older results.** T15 read its worlds for at most 40 lifetimes, outside our engine. They may become threads later as well. That was not tested.

**Next idea:** a rule that pushes back before the thread forms. It must see something nearby that is different in a thread, for example that few links lead away from a neighbourhood. That each place is clean is not enough.

## T22. Does the space last if links are spread evenly when somebody dies?
**Why.** T21 showed that the space becomes a thread. The author said yes to a rule against it.

**Where the thread came from.** In our law the neighbour who needed the fewest new links closed the gap of a dead one. So each death took as many links away as it could, and nothing pushed back.

**Two new rules,** each looks at the neighbours only, and names no number that is aimed at:
- **Who takes over:** of those who can close a gap without a trace, the one who then has the **fewest links**.
- **Whom bad luck strikes:** only an agent with the **fewest links around**. This mirrors the rule for births, where the one with the most links divides.

Both are new answers in World, under Deaths. Bad luck can also be left to the mind: then only who is ready to go dies. An agent may now live long, so bad luck comes more often here, in 30% of all steps instead of 1%.

**Closest earlier experiments:** T19 and T21, the same law without the two rules.

**Tried by hand on 2 January 2027,** seeds 301 to 304, about 14 mixtures of rules, in a copy of the engine. Who takes over alone: one of two worlds was a thread after 16,000 steps. Who dies alone: both were. With both rules both worlds were spaces after 16,000 steps, also all at once, and with four times the tokens after 4,000. Two more were still spaces after 48,000. Giving the child a longer border instead made tangles. So these predictions are not blind, but all seeds are new, and the runs are longer.

**Played** (`lab/spaces.py`, the kinds that begin with “even”): seeds 401 to 406. 4,000 steps of the law in turn are about 190 lifetimes, and all at once about 66. So 48,000 steps are some 2,250 and 800. In T21 all worlds were threads, or on the way, after 108.

**Predictions, written on 2 January 2027 before these worlds were played:**

83. In turn at least 5 of 6 worlds are spaces that hold, after 16,000 and after 48,000 steps.
84. All at once the same.
85. All 3 worlds with four times the tokens are after 16,000 steps.
86. The rate is not tuned: with bad luck in 10% and in 3% of all steps at least 5 of 6 worlds each are after 16,000 steps.
87. Both rules are needed: with only one of them at most 2 of 6 worlds are, for each of the two.
88. If a link costs 2, or 10, at least 5 of 6 worlds each are. If links are free none is: these fold up.
89. From three pairs all 6 worlds are clean surfaces after 16,000 steps, with at least 99 of 100 agents.

**What would refute the idea:** fewer than 9 of the 12 worlds of 83 and 84 are spaces after 48,000 steps.

**What it cannot tell:** where three dimensions come from. The start still gives them. And nothing lasts for ever because it lasted for 48,000 steps.

## Results of T22
Played on 2 January 2027, 87 readings of 63 worlds.

83. **Held.** In turn 6 of 6 worlds are spaces after 16,000 steps, and 5 of 6 after 48,000.
84. **Held.** All at once 6 of 6 are, both times. Nothing drifts: links for each agent and distances are the same after 4,000 and after 48,000 steps.
85. **Wrong.** None of the 3 worlds with four times the tokens is a space after 16,000 steps.
86. **Held.** With bad luck in 10% and in 3% of all steps 6 of 6 worlds each are spaces.
87. **Held.** With only one of the two rules none of 6 worlds is, for each of the two. All became threads.
88. **Held.** If a link costs 2, or 10, all 12 worlds are spaces. If links are free none is: with 14 links for each agent they folded up.
89. **Held.** All 6 worlds from three pairs are clean surfaces, and every agent stands in a clean place.

**By the mark we set before, the idea is not refuted:** 11 of 12 worlds are spaces after 48,000 steps. So both rules together stop the thread, at this size.

**How the large worlds fail.** They are not threads: the links for each agent stay at 7.3, and every agent stands in a clean place. They are pinched. The large world with seed 401 is three lumps of 4,341, 2,193 and 406 agents, and only 18 and 35 links join them (`lab/spaces.py necks`). The one small world of 83 that failed is the same: two lumps of 1,056 and 640 agents, joined by 23 links. The two other large worlds have narrow cuts of 19 and 23 links as well. In the good worlds every cut through the middle that we tried goes through more than 600 links.

**One world that we counted as a space is pinched too:** with a link price of 10, seed 401 has a cut of 26 links. Our two numbers for three dimensions did not see it. So for 88 it is fairer to say 11 of 12. All other worlds that we counted were checked and have no narrow cut.

**What this may mean.** A neck can perhaps form by chance at any place. A larger world has more places, and so it gets one sooner. That is a guess. We do not know either whether a neck can open again, or whether it closes until the world falls apart. By hand, two large worlds were still whole after 4,000 steps.

**Next idea:** find out first how necks begin, with worlds of several sizes read often. Then look for a rule that an agent in a neck could follow.

## T23. How does a large space pinch?
**Why.** All three larger worlds of T22 pinched into lumps. The author said yes to finding out how.

**The guess of T22 is already weak.** If necks came by chance at any place, a world four times larger would get one four times sooner. But 1 of 12 small worlds had one after 48,000 steps, and 3 of 3 large ones after 16,000. That is many times sooner.

**Closest earlier experiment:** T22, the same law with both rules, but read only once to three times. New here: five sizes, read every 200 steps, and a number for the tightest place.

**The number.** A cut parts the agents into two sides. The border of a round side with m agents has about m^(2/3) links, times some constant. *Tight* is the border of the best cut we find, divided by m^(2/3). So a round space has about the same value at every size. Spaces that we made by hand have 6 to 8, and worlds of this law begin at 11. Two lumps joined by 18 links have 0.1 (`lab/necks.py known`). We call it a **neck** if the value is under 2.

**Tried by hand on 2 January 2027,** seeds 301 and 302 with 1,048,576 tokens, 16,000 steps. Both worlds began at 11. In the first the value sank slowly to 6 at step 10,000, then faster, to 2.4 at step 14,000 and 0.1 at step 16,000. The second stood at 11 until step 8,400, and at 3.3 at the end. Near the narrowing agents had as many links, births and deaths as elsewhere. So these predictions are not blind, but all seeds are new, and no other size was looked at for long.

**Played** (`lab/necks.py`): seeds 501 to 506 with 131,072, 262,144 and 524,288 tokens for 48,000 steps, and with 1,048,576 for 32,000. Seeds 501 to 503 with 1,048,576 all at once, and with 2,097,152, for 32,000.

**Predictions, written on 2 January 2027 before these worlds were played:**

90. With 1,048,576 tokens at least 5 of 6 worlds get a neck, and all at once at least 2 of 3.
91. With 131,072 and with 262,144 tokens at most 2 of 6 worlds each do.
92. With 524,288 tokens it is between: 2 to 5 of 6.
93. With 2,097,152 tokens all 3 do.
94. It is a slow change of the whole shape. In at least 4 of 5 worlds with a neck, at least 2,000 steps lie between the last value over 8 and the first under 2.
95. There is a point of no return. Of the worlds that come under 4, at least 9 of 10 get a neck before they are over 8 again. And no neck opens again to a value over 6.
96. Nothing special happens at the narrowing. In three large worlds, read at a value near 3, births and deaths within two links of the cut differ from those farther away by less than a tenth.

**What would refute the slow change:** if in most worlds the value falls from over 8 to under 2 within 400 steps. Then a neck is an accident at one place.

**What it cannot tell:** whether the same happens with slower deaths. And the best cut is searched for, not proven, so a bent neck may be seen late.

## Results of T23
Played on 2 January 2027, 30 worlds (`lab/necks.py`).

| tokens | agents | steps | worlds with a neck | when |
|---|---|---|---|---|
| 131,072 | about 880 | 48,000 | 0 of 6 | |
| 262,144 | about 1,740 | 48,000 | 1 of 6 | 41,600 |
| 524,288 | about 3,460 | 48,000 | 6 of 6 | 7,000 to 42,400 |
| 1,048,576 | about 6,900 | 32,000 | 6 of 6 | 11,400 to 31,800 |
| 2,097,152 | about 13,800 | 32,000 | 3 of 3 | 9,000 to 16,200 |
| 1,048,576, all at once | about 11,400 | 32,000 | 0 of 3 | |

90. **Wrong.** In turn 6 of 6 worlds got a neck, as foreseen. All at once none of 3 did, and we had said at least 2.
91. **Held.** 0 of 6 and 1 of 6 worlds.
92. **Wrong.** With 524,288 tokens all 6 worlds got a neck, not 2 to 5. The change from safe to lost is sharper than we thought.
93. **Held.** 3 of 3.
94. **Held.** In all 16 worlds with a neck it took 3,200 to 8,800 steps from the last value over 8 to the first under 2.
95. **Held.** 17 worlds came under 4. 16 of them got a neck, none came back over 8, and one was still on its way at the end. No neck opened again: the highest value after one was 2.0.
96. **Held.** We replayed the first three seeds with 1,048,576 tokens near the value 3. Within two links of the cut births are 4 to 7 in 100 rarer than farther away, and deaths as well. That is under a tenth, but it is not luck: the error is 2 in 100.

**So a neck is no accident at one place.** The mark that would have refuted the slow change was not met in any world. The guess of T22, that necks come by chance at any place, does not fit: from 262,144 to 524,288 tokens there are twice as many places, but 6 of 6 worlds pinched and not 1 of 6.

**What we see.** A small world wobbles and comes back to its round shape. A large one wobbles, stretches, and does not come back. At the end the lumps hang together by 18 to 35 links, in a large world as in a small one. One world had only just got its neck when we stopped, and still had 295.

**What we do not know.**
- Why size decides. Perhaps every agent keeps its own place fair, but nobody feels the shape of the whole. We did not test this.
- Whether acting all at once protects, or only delays. **Seen only after the result was online:** these worlds live 2.6 times more slowly. Only 1.42 children are born for each 100 agents and step, and 3.66 in turn. So 32,000 steps were not as long a life, and the comparison in the table is not fair. These worlds hold more agents and still have no neck. But in one the value had sunk to 3.2 at the end, and in another it was sinking slowly.
- Whether the same happens with slower deaths.

**Next idea:** play the worlds where all act at once for longer, and with more seeds. If they last, we have a larger space for nothing. If not, we need a rule that lets agents feel more than their neighbours.

## T24. Does acting all at once stop the pinching?
**Why.** In T23 none of 3 large worlds pinched where all act at once. The author asked for more of them, and for longer.

**Closest earlier experiment:** T23, the same law and the same number for the tightest place. New here: more seeds, three sizes, and 96,000 steps instead of 32,000.

**Why so long.** Where all act at once, agents are replaced more slowly (`lab/necks.py lives`):

| tokens | in turn: agents, births for 100 agents and step | all at once |
|---|---|---|
| 262,144 | 1,727, 3.80 | 2,852, 1.48 |
| 524,288 | 3,466, 3.78 | 5,710, 1.45 |
| 1,048,576 | 6,838, 3.66 | 11,445, 1.42 |

So one step in turn is worth about 2.6 steps all at once. The worlds in turn with 1,048,576 tokens had their neck after 14,300 steps in the median. Lived as slowly, that is step 37,000. We play until step 96,000, which is worth 37,000 steps in turn.

**Played:** all at once, with 1,048,576 tokens seeds 501 to 509, with 524,288 and with 262,144 seeds 501 to 506, read every 200 steps.

**Not blind:** seeds 501 to 503 of the largest size are those of T23, played on. None had a neck by step 32,000, and one was near it.

**Predictions, written on 2 January 2027 before these worlds were played:**

97. It only delays. With 1,048,576 tokens at least 7 of 9 worlds get a neck before step 96,000.
98. Size decides here too: with 524,288 tokens at least 4 of 6 worlds do, and with 262,144 at most 3 of 6.
99. Counted in lives and not in steps they pinch as fast as in turn: with 1,048,576 tokens the median step of the neck lies between 22,000 and 63,000.
100. The end is the same. No neck opens again to a value over 6, and of the worlds that were watched for 8,000 steps after their neck at least 9 of 10 hang together by 40 links or fewer.

**What would refute the delay:** if at most 3 of the 9 largest worlds have a neck at the end. Then acting all at once protects, and we ask why.

**What it cannot tell:** whether the number of lives is the right clock. It is only the simplest one.
