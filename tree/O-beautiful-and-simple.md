---
id: O
title: Beautiful and simple
status: open
choice: author
recommendation: follow
closest: M1
---
## Summary
- **Asked:** Which worlds does the author find beautiful, and can simple rules make them?
- **Found:** 82 choices hinted at near trees with a few loops (O1). Later the author asked for more loops and no centre, and five laws of 1,568 pass our tests for that (O3). In 17 worlds marked by the author no number tells what is liked (O4), and a hint about extremes did not hold (O6). But they can be simpler: 29% of the lines can go in the middle case. Half of the simple worlds passed a second test (O7).
- **Open:** Do the simple worlds look the same to the author?
- **Stands:** Waits for the author's eye on the page Simpler worlds.

*Covers all up to O7. Updated on 2 January 2027.*

## Question
Which laws make worlds that look alive and beautiful, with rules as simple as possible?

## Why
**The author asked for it.** A very simple law whose world is a little less beautiful is worth as much as a beautiful one with more rules. No number in this project says what is beautiful, so the author decides, two worlds at a time.

## The tournament
The page **Compare** plays two worlds side by side. Beside the pictures stand the numbers that matter for the choice: kinds of lives, kinds of mind, births, inequality, and how long the program is that plays the same rules (the one on the page Learn). One can say that one is better or slightly better, call them equally good, or like neither. Both can skip 1,000 steps at once, and the colours can show wealth, age, mind, links, loops or neighbourhoods, always the same in both.

- **Who takes part:** laws from the atlas with rules that agents can follow, whose worlds have at least 100 agents and nobody who is linked with everybody. Agents must live for a while and then make room for others: at most 8 births a step for 100 agents, at least 1 in 5 steps, and half of the agents older than 8 steps but younger than 0.6 of the world. Faster worlds flicker, slower ones stand still. For each kind of contest up to ten, chosen to be as unlike each other as possible. Three guests are there for comparison: the original law, the healthy law of branch M, and the same with two trades.
- **All begin alike:** 4,096 tokens, 32 founders.
- **Points as in chess:** a win against a strong world counts for more. "Slightly better" lies halfway between a win and a draw. With "neither" both lose points. Each world is shown a few times first. Then those with about the same points meet.

`lab/beauty.py` reads the choices. It says who leads, and what the preferred worlds have more of.

## O1. What do the liked worlds have in common?
**First round, 23 December 2026:** 82 choices between 41 worlds. A world's liking is the average over its meetings: 1 for better, 0.75 for slightly better, 0.5 for equally good, 0.25 and 0 for the other side, and 0 for both when neither was liked (`lab/taste.py`).

**The liked worlds lie in the middle: they are nearly trees, but with a few loops.**

| kind of world | worlds | liking, on average | at 0.5 or more |
|---|---|---|---|
| a few loops: at most 1.15 links for each agent, and 10 to 65% of the agents in loops or between them | 12 | 0.52 | 8 |
| a pure tree: fewer than 10% there | 15 | 0.16 | 0 |
| more loops than that | 14 | 0.19 | 1 |

The numbers beside the pictures say little: the preferred world had more kinds of lives in 27 of 44 choices, and the shorter program in 20 of 44. Half of the choices foresee the other half with a rank correlation of 0.46, so the taste is steady but not sharp.

**This was found by looking.** The lines between the three kinds were drawn after seeing the choices. So it needs a test with worlds nobody has seen.

## O2. Does it hold for new worlds?
**The second round:** up to 14 new worlds with a few loops, up to 5 pure trees and 5 with more loops, and the 8 liked best in the first round. All new laws come from the atlas and were not in the first round. All live and are busy, as before. The page does not say which world is of which kind, but the author has read the pattern, so the test is not blind.

**Closest earlier experiment:** O1. The same page and the same measure, with other worlds.

**Prediction, written on 23 December 2026 before these worlds were shown:** after at least 45 new choices, the new worlds with a few loops have an average liking at least 0.2 higher than the new pure trees, and at least 0.2 higher than the new worlds with more loops.

## O3. Organic, and without a centre
**Asked for by the author:** worlds that look less like trees, more organic and more decentralized. No number says "organic". So this is a translation into numbers, made by looking at pictures of a few worlds. Whether it is a good one, only the author can say.

**Five tests, fixed before the search** (`lab/organic.py`). A world passes if all hold:
1. *Alive and always in motion:* busy, as on the page Compare.
2. *Wide loops:* at least 30% of the agents are in loops or between them, with 1.03 to 1.5 links for each agent, and few triangles (clustering at most 0.1).
3. *No hub:* nobody has more than 16 links, and the numbers of links are not spread out widely.
4. *Nobody holds it together:* if the most important agent goes, at most 30% are cut off.
5. *Long ways:* from one agent to another it takes at least 1.3 times as many steps as in the same network dealt out by chance. Without this a net looks like a tangled ball. With it there are places that are far from each other.

**Played:** 4,096 tokens, 32 founders, only laws that agents can follow (X is not 2).
- *First stage, one world of 2,048 steps for each law:* 800 laws with contests, drawn by chance (200 with moves on links, 200 with stakes on links, 400 with stakes on places), and all 768 laws of the flow world that drop food at the own place, with 8 springs and veins (`Ce8 Cv1`).
- *Second stage:* each law that passes, with five new seeds (2 to 6) and twice as many steps. **A law counts if at least 3 of the 5 new worlds pass.** The first world does not count, because whoever is picked out of many is partly lucky.

**Closest earlier experiments:** O1, I6 (all laws of the flow world, but without springs, and looking for growth) and R2.

**Seen before the prediction:** 28 of the 1,568 laws, one of them passes: C4F2P3-B1H3-X0-L5K0 with springs and veins. The tests were made with its picture in mind.

**Prediction, written on 24 December 2026 before these worlds were played.**
1. Between 20 and 80 laws pass the first stage.
2. Springs and veins have a larger share of laws that pass than contests have.
3. At least half of the laws that pass the first stage count after the second.
4. C4F2P3-B1H3-X0-L5K0 with springs and veins is one of them.

**Result, 24 December 2026** (`lab/organic.py`, 1,568 worlds and then 135):

| first stage | laws | pass |
|---|---|---|
| contests: moves on links | 200 | 1 |
| contests: stakes on links | 200 | 0 |
| contests: stakes on places | 400 | 0 |
| springs and veins | 768 | 26 |

1. **Held.** 27 laws pass the first stage.
2. **Held, clearly.** 26 of 768 laws with springs and veins pass, and 1 of 800 with contests.
3. **Wrong.** Only 5 of the 27 count after the second stage, not half.
4. **Wrong.** C4F2P3-B1H3-X0-L5K0 passes in 2 of 5 new worlds.

**The five laws, all with `Ce8 Cv1`,** middle values of five worlds:

| law | worlds that pass | links for each agent | in loops | ways, against chance | kinds of lives |
|---|---|---|---|---|---|
| C4F2P3-B0H4-X1-L3K0 | 4 of 5 | 1.38 | 78% | 1.9 | 24.6 |
| C4F2P3-B1H3-X0-L7K0 | 4 of 5 | 1.06 | 38% | 1.4 | 15.3 |
| C4F2P3-B1H0-X0-L5K0 | 3 of 5 | 1.07 | 34% | 2.2 | 13.1 |
| C4F2P1-B0H4-X0-L1K0 | 3 of 5 | 1.43 | 84% | 2.0 | 22.4 |
| C4F2P3-B0H4-X1-L1K0 | 3 of 5 | 1.46 | 88% | 1.4 | 20.6 |

**Why so few pass twice** (`lab/organic.py watch`, looked at afterwards, not predicted). The tests look at one moment, and these worlds do not keep still. Read every 256 steps from step 1,024 on, each of the five laws passes at 31 to 42 of 65 moments. Many worlds swing: one world of C4F2P3-B0H4-X1-L1K0 falls to 57 agents and comes back to 1,389. The two laws of R3 with hubs like stars, C4F2P0-B0H3-X0-L2K0 and C4F2P2-B0H4-X0-L0K0, never pass, and their size changes by a tenth at most. So here steady worlds have hubs, and worlds without hubs rise and fall. That is seven laws, and no test of a cause. *(A hint.)*

**What the tests miss:** in some of these worlds most agents sit in one dense crowd with a few arms (C4F2P1-B0H4-X0-L1K0, C4F2P3-B0H4-X1-L3K0). Nobody is a hub there, and still it is a centre. None of the five tests sees that. Whether these worlds look organic is for the author to say.

## O4. What do the marked worlds have that random ones do not?
**Asked for by the author**, in the plan of 30 December 2026: numbers for beauty, found from worlds that the author marked. There are 17 of them in `lab/interesting.json`, each with a few words like "very 3D" or "very organic and still decentralized". All were found with the button "Random world" of the old engine.

**Closest earlier experiment:** O1. There the author compared pairs of our own small laws. New here: worlds from all settings, numbers of movement beside those of shape, and random worlds to hold them against.

**How** (`lab/liked.py`):
- *To compare with:* 340 random worlds, drawn by the code of the same button, 20 for each marked world and as large in tokens. We do not know which limits the author had set for the button. We use those it begins with.
- *When:* every 8 steps from step 64 to step 120, on the old engine, because the author saw them there. Later is not possible: one marked world has too many links at step 130, another dies at step 122.
- *Who counts:* worlds whose largest piece has at least 50 agents at each of these moments.
- *Twelve numbers,* chosen before the run. Shape: links for each agent, share in loops, linked neighbours, largest hub, two kinds of dimension, how hard it is to cut in two, how well it falls into groups. Movement: births, links made and cut, how much the number of agents changes, how much the shape changes.
- *What counts:* for each number the two heaps are held against each other. We look for the limit that parts them best, so a heap in the middle is seen too. With twelve numbers chance has twelve tries. So a number counts only if chance alone does as well in fewer than 1 of 240 cases.
- *All twelve together:* each number has three fields, with a third of the random worlds in each. A world gets points for lying where marked worlds often lie. It is always judged without having been used for the points itself.

**Seen before the prediction:** how the marked worlds look at step 1,024, in the record of the old engine. Nothing was held against random worlds. One marked world, C3i4k0.5D0F3P1-B1c20H1-X4c1h4n10o50-L6K1-M2l6r4u3-R0f3-T16384-S3569, dies in its first step in every copy of the old engine. Its number is probably not the one the author looked at, so at most 16 count.

**Prediction, written on 1 January 2027 before these worlds were played.**
- **O4a.** At least 3 of the 12 numbers part the marked worlds from the random ones.
- **O4b.** At least 11 of the marked worlds have a smaller hub than the middle random world.
- **O4c.** All twelve together tell the marked world from the random one in at least 70% of the pairs, and chance does as well in fewer than 1 of 20 cases.
- **O4d.** Beauty belongs to the law, not to the seed: with other seeds at least 12 of the laws still lie above the middle of the random worlds.
- **O4e.** All three worlds marked "3D" are wide in every direction (a random walker finds at least 1.8 dimensions, and the network is hard to cut in two: 0.25 or more). At most 3 in 10 random worlds are.

**Result, 1 January 2027** (442 worlds, `lab/liked.py`). 16 marked worlds and 165 of the 340 random ones have a piece of 50 agents at every moment.
- **O4a. Wrong.** None of the twelve numbers parts the two heaps. The best is how well a world falls into groups, and chance does as well in 1 of 16 cases.
- **O4b. Right.** 12 of 16 have a smaller hub than the middle random world.
- **O4c. Right, but weak.** All twelve together tell the marked world in 73% of the pairs. Guessing gives half. Chance does as well in 1 or 2 of 100 cases.
- **O4d. Right.** With other seeds 14 of 16 laws still lie above the middle of the random worlds. So what the numbers see belongs to the law.
- **O4e. Half right.** All three "3D" worlds are wide. But so are 92 of 165 random worlds, where at most 3 in 10 were foreseen. So this measure does not say what the author saw.

**Seen afterwards, not foreseen:** in nearly every number the marked worlds lie *inside* the random ones. They are never the most linked, the busiest or the loosest. Counted over all twelve numbers, the marked world lies closer to the middle of the random ones in 77% of the pairs, and chance gets there in fewer than 1 of 1,000 cases. That one plain count does better than the twelve points. So the author's worlds may be those *without extremes*. *(A hint, because we looked after the run. O6 did not find it again.)*

**What this cannot say:** 16 worlds are few. A number that passes here is a candidate. It counts for good only if it also finds worlds that the author marks later.

## O5. Why does one look so 3D, and why does one collapse?
**Two remarks of the author** beside the marked worlds: "very 3D: why?" and "starts very nicely, then collapses: why?". `lab/marked.py`, on the old engine.

**Closest earlier experiments:** T (its measure of a space is used here) and the record of these worlds.

**Seen before the prediction:** in the world that collapses, births fall from one for two agents in each step to one for a hundred within 50 steps, and its size falls after that. Carried over to the new engine it does not collapse in six seeds. Of the 3D worlds the dimension by room at step 1,024 is known: 2.4, 2.8 and 3.1. And one world without a contest (seed 50005) was played to try the program: it died before step 450, which speaks against the idea below.

**The idea about the collapse:** whoever wins a place copies its mind there. A mind that gives nothing to children keeps more tokens, so it wins more places. So minds without children spread, although this ruins the world. We change one rule at a time, six seeds each, 1,000 steps. A world runs down if it ends with less than half of the most agents it ever had.

**Prediction, written on 1 January 2027 before these worlds were played.**
- **O5a.** The world as it is runs down in at least 4 of 6 seeds.
- **O5b.** If nothing is contested, no mind is copied to a loser, and it runs down in at most 2 of 6.
- **O5c.** If minds are copied without mistakes, it still runs down in at least 4 of 6: the founders differ enough.
- **O5d.** The world marked "very 3D" is no space of three dimensions by our measure of branch T. Both dimensions lie between 2 and 2.5, and it falls apart when 3 of 10 links are cut, because agents have only 2.4 links.

**Result, 1 January 2027** (`lab/marked.py`):

| The world that collapses, with | Runs down |
|---|---|
| all its rules | 6 of 6 |
| minds copied without mistakes | 5 of 6 |
| mistakes in every copy | 5 of 6 |
| a parent that may not hand over its place | 4 of 6 |
| nothing contested, so no mind copied to a loser | 3 of 6 |
| nobody dying by chance | 2 of 6 |

- **O5a. Right.** It runs down with every seed. So it is the law, not bad luck.
- **O5b. Wrong.** Without a contest it still runs down in 3 of 6. Minds that take places may be a part of the cause, but not all of it.
- **O5c. Right.** Without mistakes it runs down in 5 of 6.
- **O5d. Half right.** The "very 3D" world falls apart when 3 of 10 links are cut: 16 of 100 agents stay in one piece. But both dimensions lie near three (2.7 and 3.0), and not between 2 and 2.5.

**What the collapse looks like:** births fall, and in 3 of 6 worlds nobody is born any more at the end. But agents still die by chance. Nobody takes the places of the dead, so the world shrinks. Without deaths by chance most worlds stay larger, but in five of six nobody is born any more at step 1,000. They stand still and do not live. Six seeds are few: 3 of 6 and 2 of 6 are not told apart.

**Why does one look so 3D?** Not foreseen, and looked at afterwards (`lab/marked.py mixed`). We took its network and let links swap their ends by chance, again and again. Every agent kept its number of links, and all else was chance. The mixed network has the same dimensions (2.7 and 2.9) and the same waist. So the look comes from one plain thing: nearly everybody has two or three links, nobody has one, and the largest hub has five. A network like that fills the picture evenly in all directions. It is not a space, for a space has neighbourhoods and this one has none that we can measure. It also warns branch T: near 5,000 agents, a thin network made by chance can show three dimensions. Only the test of cutting links tells it from a real space.

The world marked "3D, stable, quiet" is a little different. A walker finds 2.5 dimensions in it, and 3.6 once it is mixed. So it does have neighbourhoods. With 83 of 100 agents in one piece after the cut, it just misses our line for a space (90).

## O6. Do the marked worlds avoid extremes in the new engine too?
**Closest earlier experiment:** O4, which saw this on the old engine, but only after the run. So here it is foreseen and asked again, with other worlds to hold against.

**How** (`lab/middle.py`): the 17 marked laws are carried over to the new engine and get 4,096 tokens, like the drawn worlds of U17. All those drawn worlds are played again from step 64 to 120. Numbers and limits are those of O4. One seed stands for each law, the first of six that lives. The twelve numbers, each as a place among the drawn worlds, give one answer: how far does a world lie from the middle?

**Seen before the prediction:** with their own tokens and seeds 14 of the 17 live in the new engine at these steps. Their numbers were not looked at.

**Prediction, written on 1 January 2027 before these worlds were played:**
- **O6a.** The marked world lies closer to the middle than a drawn one in at least 65% of the pairs, and chance gets there in fewer than 1 of 20 cases.

**Result, 2 January 2027** (1,098 worlds, `lab/middle.py`). 229 of the 996 drawn worlds live at these steps, and 14 of the 17 marked laws.
- **O6a. Wrong.** The marked world lies closer to the middle in 55% of the pairs, and chance gets there in more than 1 of 4 cases. Three marked worlds are very near the middle, three are far out.

**What it means.** The hint of O4 did not hold. Either it was luck, which is likely when one looks after a run, or the worlds lost it on the way: they are only roughly the same in the new engine, and all have 4,096 tokens here. So we have no number that finds what the author likes.

**What this cannot say:** the laws are the same as in O4, so this is a second look at the same taste and not a new one. Only worlds that the author marks later can show that the number finds what the author likes.

## O7. How simple can the marked worlds be?
**Asked for by the author** in the plan of 30 December 2026: take away one law after another as long as a world keeps its look.

**Closest earlier experiments:** O3, which looked for simple worlds among small laws, and B, where one rule at a time was taken out of the first Graph of Life. New here: whatever can go stays away, and what counts as the same look is fixed before.

**How** (`lab/simpler.py`, new engine, each world with its own number of tokens):
- *What is taken away:* a whole phase of the step, an answer that is not the usual one, or the mind for a smaller one. What saves the most lines of code is tried first. It goes up to three times through everything.
- *What looks the same:* the twelve numbers of O4, in the middle of three seeds, against eleven seeds of the marked world. The limit is set by the marked world itself: of three other seeds of its own, 19 in 20 lie nearer. It is always held against the marked world, so small changes cannot add up unseen.
- *At the end:* eleven fresh seeds of the simple world, and four seeds of both at step 1,024.
- *Left out:* worlds that live with fewer than 8 of 11 seeds.

**Seen before the prediction:** one drawn world that nobody marked, to try the program. It went from 361 to 286 lines, lost its whole contest, and still looked the same with fresh seeds.

**Prediction, written on 1 January 2027 before these worlds were played:**
- **O7a.** In the middle at least 25% of the lines can go.
- **O7b.** Of the worlds with a brain or a net, at least half look the same with a simpler mind.
- **O7c.** With fresh seeds at least 8 in 10 of the simple worlds still lie within the limit.
- **O7d.** Of the marked worlds that live at step 1,024 in three of four seeds or more, at least 8 in 10 still do so when made simple.

**Result, 2 January 2027** (`lab/simpler.py`). 14 of the 17 marked worlds live with enough seeds. See each beside what is left of it on the page [Simpler worlds](#/simpler).

| The author said | Lines | Distance with fresh seeds | Phases that went |
|---|---|---|---|
| very 3D: why? | 353 → 202 | 0.89 | Minds change, New links |
| also 3D and stable, but not much happens | 350 → 256 | 0.83 | Deaths |
| very organic and still decentralized | 426 → 291 | 1.24 | Minds change |
| kind of 3D, more structure, but very inactive | 379 → 331 | 0.32 | Minds change, New links |
| kind of organic | 477 → 236 | 0.65 | Tokens run, Minds change, Tokens come and go |
| starts very nicely, then collapses: why? | 456 → 302 | 0.63 | Links end |
| kind of organic, but not loose enough | 376 → 298 | 0.89 | Minds change |
| kind of stable, slow, decentralized, but a few nodes have many links | 454 → 381 | 1.15 | Minds change |
| also kind of organic | 370 → 354 | 0.66 | Deaths |
| looks alien | 459 → 304 | 1.003 | Minds change, Deaths |
| looks really dynamic | 368 → 244 | 1.01 | Deaths, Tokens run |
| also dynamic | 422 → 382 | 1.64 | Gifts |
| several rich ones lead to trails of births | 322 → 235 | 1.11 | Minds change, Deaths |
| decentralized, but not much is happening | 398 → 238 | 2.71 | Tokens run, Tokens come and go |

A distance up to 1 counts as the same look.

- **O7a. Right.** Between 4% and 51% of the lines went, 29% in the middle.
- **O7b. Right.** Of 11 worlds with a brain or a net, 7 do with a simpler mind. In 6 of these it is the simplest of all, which always makes the same move.
- **O7c. Wrong.** With fresh seeds only 7 of 14 still lie within the limit. Four more miss it by less than a sixth. Three miss it clearly, and one of them looks quite different. The search tried many things with the same three seeds, so some passed by luck.
- **O7d. Right.** All 13 that live at step 1,024 still do when made simple.

**What is needed and what is not.** No world could do without births, and none of the eight with a contest could do without it. That minds change could go in 8 of 12 worlds. So for the look in the first 120 steps, who fights and who is born counts, and learning hardly does. That fits what other branches say about minds (F, U1).

**How sure:** the 7 that passed twice are good candidates for the same look. The others need a search with more seeds. And one world can look quite unlike itself with another seed, so the two should be compared with a few.

**What this cannot say:** whether the author sees the two as the same. Twelve numbers at steps 64 to 120 are not a look. So the simple worlds are shown beside the marked ones, and the author judges.

## Next
The author looks at the simple worlds. Then the search is repeated with more seeds for those that fell short. New marked worlds would show whether any number finds them.
