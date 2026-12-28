---
id: G
title: Groups that outlive their members
status: open
choice: none
recommendation: stop
closest: A-17, A-18, A-23
---
## Summary
- **Asked:** Do dense groups stay while the agents in them are replaced?
- **Found:** No. In eleven laws and 264 worlds dense groups are far more common than by chance, but nearly all fall apart before their first members are gone. A group is a passing knot, not a thing of its own. The same in worlds drawn by chance from all settings: in none of 75 do groups outlive their members (U7).
- **Open:** Larger regions, such as whole branches, were not followed.
- **Stands:** Finished. Tree T asks the question again for other rules.

*Covers all up to G2. Updated on 28 December 2026.*

## Question
Do dense groups in the network stay while the agents in them are replaced?

## Why
So far each world was measured at one moment. A group that keeps its form while its members change would be a thing of its own, one level above the agents. C2D1F2P3-B0H3-X2-L0K0 has many groups of all sizes, C1F1P1-B0H3-X2-L0K1 a few dense cores. Nobody knows whether they are the same groups a thousand steps later.

**What speaks against it:** earlier projects found that only stars share a fate (A-17) and that no kind of group forms a population that evolves (A-18). Those worlds were mostly stars. The two laws here are not.

## First: are members replaced at all?
If nobody dies, a group stays and it means nothing. So we first read worlds that were already played (`lab/groups.py age`): laws with loops, at 16,384 and 65,536 tokens, after 4,096 steps. A world is **young** if half of its agents were born in the last 1,024 steps. It has **stopped** if nothing at all happened for 64 steps.

| law that grows | worlds | young | stopped |
|---|---|---|---|
| C1F1P1-B0H3-X2-L0K0 | 24 | 17 | 0 |
| C2D1F1P1-B0H3-X2-L1K1 | 24 | 8 | 1 |
| C3D2F2P1-B0H3-X2-L1K0 | 24 | 5 | 12 |
| C2D1F2P3-B0H3-X2-L0K0 | 27 | 4 | 7 |
| C3D2F2P1-B0H3-X2-L0K0 | 24 | 1 | 8 |
| C2D1F3P2-B0H3-X2-L0K0 | 24 | 0 | 24 |

**In most laws that grow, the question has no meaning for most worlds.** The network is built early and then rests. C2D1F3P2-B0H3-X2-L0K0 always stops, after 275 to 2,120 steps. Only in C1F1P1-B0H3-X2-L0K0 are agents still replaced in most worlds.

**Six laws, not seven:** C1F1P1-B0H3-X2-L0K1 is missing in the table because it is C1F1P1-B0H3-X2-L0K0. The two differ only in what a link costs, a place or a locked token. A locked token matters only where agents put down stakes, and here they do not. All 24 worlds that both laws played with the same start are the same to the last bit.

In other laws agents are always replaced. Those are laws that do not grow.

## The measure
**A group** is a set of links. Each of them lies in at least two triangles made of links of the group, and one gets from each to any other by going from triangle to triangle. It has at least five agents. The first idea, links in many short loops, joined where they share an agent, was dropped: in C2D0F0P1-B0H3-X2-L3K1 one such group held 1,744 of 1,892 agents.

**The same group** at two looks: more than half of the members of each are in the other. We look at every step. A group may be out of sight for 16 looks.

**Renewed:** not one member of an earlier look is left. Then it is compared with the new look from there on. What became of a group:

| | |
|---|---|
| core | at some look it held more than a tenth of all agents |
| kept | there to the end, and some of its first members too |
| ended | gone before all its first members were |
| slid | renewed, but most of those who are gone live on outside: the group went along the network |
| moved | renewed because members died, but it no longer touches most of those who stood beside it and still live |
| reshaped | renewed in its place, but now more than twice or less than half as large |
| **outlived** | renewed in its place, and still of its size |

All shares are shares of looks: pick a look and a group in it by chance, how often is it of this kind? Groups that flicker for one step do not blur that.

**Two controls:** how many groups there are after the links were dealt out by chance, and how fast agents die in regions of the same size drawn by chance.

**Tested on networks whose groups are known** (`engine/src/groups.rs`):
- 20 planted groups whose members die and are replaced one by one: more than 95% outlived.
- Planted groups that lose link after link: all ended.
- A random network with births and deaths: no groups.
- A dense place that runs along a row of agents: slid. One that is born ahead and dies behind: moved.
- One great core: core. A world that rests: kept.
- **A limit:** if 5 of 12 members are replaced between two looks, groups are still followed. With 7 of 12 they are lost.

## G1. Do groups outlive their members?
**What changed from the first plan:** C2D1F2P3-B0H3-X2-L0K0 was to be one of the two laws. Only 4 of its 27 worlds are young. And 24 worlds were few: only some worlds of a growing law can answer.

**The laws:** the two growing laws in which at least a quarter of the worlds are young, and five laws with at least one loop per agent in which nearly all worlds are young, picked so that the median age of their agents goes from 82 steps to 2.

| law | mind | median age |
|---|---|---|
| C1F1P1-B0H3-X2-L0K0 (game 8), grows | 2 | 107 |
| C2D1F1P1-B0H3-X2-L1K1, grows | 2 | 2,128 |
| C1F1P1-B0H3-X2-L4K1 (game 8) | 2 | 82 |
| C3D1F1P2-B0H3-X2-L2K2 | 3 | 16 |
| C3D1F0P3-B0H3-X2-L2K0 | 3 | 12 |
| C3D2F1P3-B0H3-X2-L2K1 | 3 | 3 |
| C2D0F0P1-B0H3-X2-L3K1 | 2 | 2 |

**The test:** 16,384 and 65,536 tokens, from the ring and from 32 founders, seeds 11 to 16, 168 worlds. Each is played for 4,096 steps, then watched for 2,048. The 84 smaller worlds are watched a second time with a kinder rule: one triangle instead of two. That checks the measure and does not decide.

**The rule:** a world can be asked if at least half of the agents alive at the end were born while we watched. A law is judged at a size if at least 4 of its 12 worlds can be asked. Worlds that died count, with 0. A law **has groups that outlive their members** at a size if in the median of these worlds they fill at least a tenth of all looks at groups, and if there are less than half as many groups after the links were dealt out by chance.
- **Shown:** at least two laws, or one law at both sizes.
- **Not shown:** fewer than that, or no law, but in some law at least a quarter of the worlds reach a tenth.
- **Too small to matter:** neither.

**Closest earlier experiments:** A-17, A-18, A-23. They asked for a shared fate and for evolution of groups. Here a group is only followed, and most of these networks are not stars.

**Seen before the prediction:** worlds with seed 99 only.
- All seven laws were played as above, 42 watches. Groups that outlived their members filled at most 0.4% of the looks.
- C3D1F1P2-B0H3-X2-L2K2 was also played with mind 2: at most 0.7%.
- Nine other laws were tried shortly while the measure was made, with a first form of it that did not yet tell moved from outlived. None had more than 1%. Only C3D1F1P2-B0H3-X2-L2K2 with mind 2 had more: about 2%, and 8% in one world if only groups of ten or more agents were followed.

So this prediction is not bold. It says that seed 99 was no exception.

**Prediction, written on 22 December 2026 before the first measured run:**
1. No law has groups that outlive their members, at either size: too small to matter. In every law that can be judged the median share is below 2%.
2. In the five laws that do not grow, a group lives shorter than its members: the median life of a group is less than the time until half of the agents in a group are dead, at least in 8 of these 10 cases of law and size.
3. In C1F1P1-B0H3-X2-L0K0 a group lives about as long as its members: between half and twice that time.
4. Where a group is renewed, it mostly slid: in C1F1P1-B0H3-X2-L0K0, C1F1P1-B0H3-X2-L4K1 and C3D1F0P3-B0H3-X2-L2K0 more than moved, reshaped and outlived together, at both sizes.
5. The groups are no accident: in all laws but C3D1F1P2-B0H3-X2-L2K2 there are fewer than a tenth as many after the links were dealt out by chance.
6. The kinder rule gives the same answer in every law.

**Played with** `lab/groups.py play`, **read with** `lab/groups.py read`. The readings are in `notebook/data/groups.jsonl`.

**It is worth going on** if groups that outlive their members are shown in any law. If not, this branch should stop, unless a law is found that grows and goes on replacing its agents.

**Result, 22 December 2026.** 168 worlds, none died. **Too small to matter: groups do not outlive their members.** The middle of the worlds that can be asked:

| law | tokens | can be asked | groups at a look | half of the members dead after | life of a group | ended | slid | outlived |
|---|---|---|---|---|---|---|---|---|
| C1F1P1-B0H3-X2-L0K0 | 16,384 | 6 of 12 | 165 | 50 steps | 85 steps | 0.89 | 0.07 | 0.000 |
| | 65,536 | 4 of 12 | 728 | 35 | 116 | 0.86 | 0.09 | 0.000 |
| C2D1F1P1-B0H3-X2-L1K1 | 16,384 | 4 of 12 | 154 | 29 | 40 | 0.92 | 0.06 | 0.000 |
| | 65,536 | 3 of 12 | too few | | | | | |
| C1F1P1-B0H3-X2-L4K1 | 16,384 | 11 of 12 | 62 | 103 | 21 | 0.93 | 0.04 | 0.000 |
| | 65,536 | 11 of 12 | 256 | 75 | 18 | 0.92 | 0.05 | 0.001 |
| C3D1F1P2-B0H3-X2-L2K2 | 16,384 | 12 of 12 | 47 | 14 | 12 | 0.94 | 0.02 | 0.002 |
| | 65,536 | 12 of 12 | 151 | 23 | 8 | 0.95 | 0.02 | 0.002 |
| C3D1F0P3-B0H3-X2-L2K0 | 16,384 | 12 of 12 | 138 | 18 | 23 | 0.88 | 0.10 | 0.000 |
| | 65,536 | 12 of 12 | 540 | 16 | 20 | 0.90 | 0.09 | 0.000 |
| C3D2F1P3-B0H3-X2-L2K1 | 16,384 | 12 of 12 | 31 | 3 | 1 | 0.96 | 0.00 | 0.000 |
| | 65,536 | 12 of 12 | 153 | 4 | 1 | 0.99 | 0.00 | 0.000 |
| C2D0F0P1-B0H3-X2-L3K1 | 16,384 | 12 of 12 | 68 | 3 | 1 | 0.99 | 0.00 | 0.000 |
| | 65,536 | 12 of 12 | 251 | 3 | 1 | 0.99 | 0.00 | 0.000 |

1. **Right.** No law passes. Groups that outlived their members fill 0.2 of 100 looks at most in the median, and less than 1 of 100 in the best single world.
2. **Right.** In 8 of 10 cases a group lives shorter than its members. The other two are C3D1F0P3-B0H3-X2-L2K0.
3. **Wrong.** In C1F1P1-B0H3-X2-L0K0 a group lives 1.7 times as long as its members at the smaller size, but 3.3 times at the larger. It was to be twice at most.
4. **Right.** Where a group is renewed, it mostly slid along the network.
5. **Right.** The groups are no accident: with links dealt out by chance there are fewer than 2 for every 100.
6. **Right.** The kinder rule gives the same answer in every law.

**What this means:** these worlds are full of dense groups, far more than chance makes. But a group is a passing knot. About 9 of 10 looks fall on groups that come apart before their first members are all gone.

## G2. The same in the flow world
This branch was to stop unless a law is found that grows and goes on replacing its agents. Now there are some (I1, J2).

**Played:** the four laws of the flow world that grow and replace their agents fastest: C4F2P1-B0H3-X2-L2K0, C4F2P3-B1H4-X2-L4K0, C4F2P3-B0H3-X2-L4K0 and C4F3P1-B0H3-X2-L4K0. All else as in G1, with the same rules: 96 worlds, and 48 watched with one triangle. **Closest earlier experiment:** G1.

**Not looked at before:** no group was followed in any world of these laws, not even with seed 99.

**Prediction, written on 22 December 2026 before these runs, and before G1 was read:**
1. No law has groups that outlive their members: the median share is below 0.1 everywhere.
2. In C4F2P1-B0H3-X2-L2K0 half of the looks are at groups that ended before all their first members were gone.
3. In at least one of the four laws the median share is larger than in every law of G1.

**Played with** `lab/groups.py play flow`, **read with** `lab/groups.py read flow`.

**Result, 22 December 2026.** 96 worlds, none died. **Too small to matter here too.**

| law | tokens | can be asked | groups at a look | half of the members dead after | life of a group | kept | ended | slid | outlived |
|---|---|---|---|---|---|---|---|---|---|
| C4F2P1-B0H3-X2-L2K0 | 16,384 | 12 of 12 | 146 | 13 steps | 12 steps | 0.01 | 0.91 | 0.07 | 0.000 |
| | 65,536 | 12 of 12 | 618 | 8 | 13 | 0.01 | 0.91 | 0.08 | 0.000 |
| C4F2P3-B1H4-X2-L4K0 | 16,384 | 12 of 12 | 73 | 303 | 55 | 0.03 | 0.97 | 0.01 | 0.000 |
| | 65,536 | 12 of 12 | 322 | 244 | 55 | 0.04 | 0.95 | 0.01 | 0.000 |
| C4F2P3-B0H3-X2-L4K0 | 16,384 | 12 of 12 | 124 | 508 | 160 | 0.07 | 0.92 | 0.01 | 0.000 |
| | 65,536 | 12 of 12 | 590 | 327 | 188 | 0.08 | 0.89 | 0.03 | 0.000 |
| C4F3P1-B0H3-X2-L4K0 | 16,384 | 10 of 12 | 225 | 554 | 601 | 0.24 | 0.72 | 0.03 | 0.000 |
| | 65,536 | 12 of 12 | 889 | 666 | 712 | 0.27 | 0.69 | 0.04 | 0.000 |

1. **Right.** No law has groups that outlive their members.
2. **Right.** In C4F2P1-B0H3-X2-L2K0 more than half of the looks, 91 of 100, are at groups that ended.
3. **Wrong.** In no law of the flow world is the median share larger than in every law of G1. It is 0 in all four.

Groups here are small, about six agents, and the links dealt out by chance have none.

## Where this leaves the question
**Eleven laws, 264 worlds, and no group that is more than its members.** This holds for groups made of triangles, followed step by step, with five agents or more. Larger regions, such as whole branches of the network, were not followed.

So in the flow world the **structure as a whole** is made again and again (J2), while each single knot in it comes and goes. The recommendation is to stop this branch.
