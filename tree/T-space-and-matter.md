---
id: T
title: Space first, then matter
status: open
choice: author
recommendation: follow
closest: G-S01, G-S04, G-S11, G-E14, G1, L1
---
## Summary
- **Asked:** Can simple rules make a large network that is a stable space of three dimensions, and later lasting packets in it, like particles that join to larger things?
- **Found:** A first hint. Agents that divide like cells, where neighbours at the border keep both, grow worlds of two or three dimensions that stay whole when 30 of 100 links are cut. The dimension comes from the first few agents.
- **Open:** Whether it holds in larger worlds, whether such a space can live while its agents die and are replaced, and everything about matter.
- **Stands:** Followed. T2, larger worlds with new seeds, is next.

*Covers all up to T4. Updated on 25 December 2026.*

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
**Planned, not built.** Agents die, and their neighbours close the hole, while others divide. The question: does the space keep its dimension when every agent has been replaced several times? Then the rule goes into the engine, with tokens and minds, so that such worlds can be watched on the page World.

## T4. Matter
**Planned, not built.** What we would call a particle: a packet of tokens or links that stays together much longer than the agents it stands on live, and that can move. What we would call a larger thing: particles that stay near each other much longer than chance allows. Both can be measured by following them from step to step, as in tree G.

A first idea for the rule comes from how matter formed: packets attract each other when they are close, a place cannot hold more than so much, and the world cools slowly. When it is hot everything flies apart. While it cools, the firmest bonds last first, and the weaker ones between larger things later.
