---
id: M
title: Healthy and diverse
status: open
choice: author
recommendation: follow
closest: G-E38, G-E17, S-E029
---
## Summary
- **Asked:** Which worlds are healthy, and which hold many kinds of lives?
- **Found:** Healthy worlds are rare: 3 of 400 drawn from all settings. But one change makes the world B2 healthy: never cut unused links. All five such worlds stayed healthy with new seeds, in 28 of 30 worlds, and three of them also with four times the tokens. Variety does not grow: these three then hold 18, 17 and 32 kinds of lives, not more than before. In 300 worlds drawn by chance the same change made only one healthy (U5).
- **Open:** What near B2 makes “never cut” work. What would let a larger world hold more ways to live.
- **Stands:** M8 is judged. Nothing is running here.

*Covers all up to M8. Updated on 28 December 2026.*

## Question
Is there a law that agents can follow whose worlds are healthy and hold many kinds of lives side by side?

## Why
**The author asked for it.** In the first Graph of Life we looked for "healthy" worlds: no centre, hard to cut, with room, mixed, and uneven. 50 worlds with settings drawn by chance were judged there, and none was healthy (`G-E38`). Rich mixed worlds did appear, but they did not last (`G-E17`). In OEE-Sandbox variety grew more slowly than the world (`S-E029`).

So far this project has asked for growing structure only. The laws that grow best may be dull inside: everybody has about the same.

## What healthy means here
The lines are those of the first Graph of Life. A world is healthy when it meets all five, with at least 100 agents alive:

| line | what is asked |
|---|---|
| no centre | nobody is linked with more than 5% of the others, and an agent has 3 to 12 links on average |
| hard to cut | at least 80% of the agents are in loops or between them; losing one agent or one link cuts off at most 15% |
| has room | two agents are at least 1.3 times as far apart as in the random twin, and the dimension is 2 to 5 |
| mixed | fewer than 80% of the agents have the same number of tokens, of links, or the same age; and there are at least as many kinds of mind as two equally common ones |
| uneven | the inequality of the tokens (Gini) is at least 0.46 |

Three things are different from then. We look once at the end and not at the average of all steps. We do not ask how often agents choose to have a child, because in most laws they do not choose. And we do not ask how many tokens are dropped with broken pieces.

## What diverse means here
**Kinds of lives.** Two agents lead the same kind of life when their tokens, links and age are about the same: within the same doubling (1, 2 to 3, 4 to 7 and so on). The kinds are counted as if all were equally common, so a few odd ones add little. This number has no line. The author asked for scores without lines, so laws are ranked by it, by the poorer of their two starts.

## What the atlas says already
Six of the old lines can be read from the 7,249 worlds that were played before with 16,384 tokens for 4,096 steps or longer, and that still live. **Nine worlds meet all six, and they belong to eight laws.** So this looks like luck of the seed, not like a law. The line missed most often is the inequality. 422 of the 466 worlds that miss only one line miss this one.

Nearly all laws played so far are flow laws. Of the laws with fights and with rules that agents can follow, more than 82,000 were never played, and only 253 were.

## M1. A wide first look
**Played:** 276 laws with 16,384 tokens for 4,096 steps, from the ring and from 32 founders, with seed 71, which no world here has had:

- 200 laws drawn by chance: with fights, with a local rule for the dead, never played before. The options of all digits are spread evenly.
- The 60 local laws that come closest to healthy in the atlas.
- The 14 laws whose structure grows.
- Two laws with the old rule that only the largest piece lives on: the first Graph of Life itself, and C3D1F1P2-B0H3-X2-L2K2.

**Closest earlier experiment:** `G-E38`. It drew settings of one game. Here the rules themselves are drawn.

**Seen before the prediction:** the atlas as told above, and the new number for three worlds after 1,024 steps: 8.5 kinds of lives in C4F3P1-B0H3-X2-L4K0, which grows without a scale, 18 in the first Graph of Life and 46 in C3D1F1P2-B0H3-X2-L2K2.

**Prediction, written on 23 December 2026 before these worlds were played:**
1. At most 3 of the 200 drawn laws are healthy from both starts, and at most 6 of all 276.
2. Among the living, the inequality is the line missed most often in each of the first three groups.
3. The laws that grow hold few kinds of lives. Their middle is below the middle of the drawn laws that live.
4. At least 7 of the 10 laws with the most kinds of lives let agents fight over places (C 3).

**What follows:** one seed finds candidates, no more. The best twelve are then played with six new seeds, four times larger and four times longer.

**Result, 23 December 2026. None of the 276 laws is healthy, not even from one start.** Three of the four predictions were wrong. Read with `lab/variety.py`.

| group | laws | live from both starts | healthy | kinds of lives, the middle law | the best |
|---|---|---|---|---|---|
| drawn by chance | 200 | 168 | 0 | 3.8 | 37.1 |
| closest in the atlas | 60 | 59 | 0 | 30.9 | 37.0 |
| growing | 14 | 14 | 0 | 8.8 | 15.1 |
| old | 2 | 1 | 0 | 32.2 | 32.2 |

1. *Few healthy laws: right.* There are none.
2. *Inequality is missed most often: wrong* in two groups of three. The drawn laws mostly miss "no centre" (87%). Those closest in the atlas mostly miss "has room" (71%). Only the growing laws mostly miss "uneven" (93%).
3. *The growing laws hold fewer kinds than the drawn ones: wrong.* They hold 8.8, the drawn laws that live only 3.8. Most laws drawn by chance are dull. But the growing laws are far behind the best, which hold about 37.
4. *Fights over places give the most kinds: wrong.* Two of the ten best let agents fight over places. The other eight are flow laws, where nobody fights.

**What we learned.** Many laws with a rich mix of lives have the shape of a random network: two agents are no farther apart than in the random twin. They are mixed because everything is stirred. Laws with room are mostly even. The lines do not forbid each other, but nothing brings them together either.

**Three laws miss a single line, the same one from both starts:** C4F3P0-B0H4-X3-L0K0 and C4F3P2-B0H4-X3-L0K0 are only too even, and C3D2F3P2-B2H2-X3-L3K2 only has no room.

## M2. Next door to healthy
**Played:** the three laws that miss one line, and every local law that differs from one of them in a single digit. For the two flow laws also three other rates at which tokens wear off (`Cw4`, `Cw6`, `Cw7`). Both starts, seed 71, 16,384 tokens, 4,096 steps. 106 worlds, 20 of them known from M1.

**Closest earlier experiments:** M1, and I2 for the rates.

**Prediction, written on 23 December 2026 before the other 86 worlds were played:**
1. At most two of these laws are healthy from both starts.
2. When tokens wear off more slowly (`Cw6`), both flow laws become less even, but stay below the line of 0.46.

**What follows:** a law that is healthy here has been picked out of many, so it may be luck. It counts only if at least 8 of 12 worlds with new seeds are healthy too.

**Result, 23 December 2026. No law is healthy from both starts, but two are from one start: C3D2F3P1-B2H2-X3-L3K2 and C3D2F3P2-B2H3-X3-L3K2.** They are the first healthy worlds of this branch. Read with `lab/variety.py near`.

1. *At most two laws healthy from both starts: right.* There is none.
2. *Slower wearing off makes flow laws less even, but not enough: right for `Cw6`.* The inequality rises from about 0.30 to 0.40 at most. With `Cw7` it goes on to 0.49 and 0.50 from 32 founders, which is over the line. But then one agent is linked with 6 or 7% of the others, and the line for "no centre" is 5%.

**What we learned.** C3D2F3P1-B2H2-X3-L3K2 holds about 42 kinds of lives, more in its poorer start than all but one of the laws beside it (C3D1F3P2-B2H2-X3-L3K2, with about 55, whose shape is like chance). In 7 of the 18 other laws next to C3D2F3P2-B2H2-X3-L3K2 everybody dies, or nearly. So these laws live close to an edge.

**Then we looked at the healthy world of C3D2F3P1-B2H2-X3-L3K2, and it is no place to live.** 441 agents are left, and the richest of them holds 13% of all tokens. A few giants own nearly everything. Our lines let this pass: they ask that nobody has too many links, not that nobody has too many tokens. The first Graph of Life gave worlds a lower score for it, but drew no line. We leave the lines as they are, because moving them after a look would be cheating. From now on the share of the richest stands beside the result.

## M4. Law or luck?
**Played:** the two laws with a healthy world, C3D2F3P1-B2H2-X3-L3K2 and C3D2F3P2-B2H3-X3-L3K2, and the two flow laws that missed one line by little, C4w7F3P0-B0H4-X3-L0K0 and C4w7F3P2-B0H4-X3-L0K0. Six new seeds (72 to 77) from both starts, with 16,384 and with 65,536 tokens, 4,096 steps. 96 worlds.

**Closest earlier experiment:** M2, the same laws with one seed and one size.

**The bar, set before:** a law is healthy when at least 8 of its 12 worlds are.

**Prediction, written on 23 December 2026 before these worlds were played:**
1. No law reaches the bar with 16,384 tokens.
2. In the larger worlds the largest hub is a smaller share of all agents, in all four laws.
3. Because of this, each of the four has at least as many healthy worlds with 65,536 tokens as with 16,384.

**Result, 23 December 2026. One law clears the bar, and another one is the better find.** Read with `lab/variety.py fair`. Healthy worlds, from the ring + from 32 founders, of six each:

| law | 16,384 tokens | 65,536 tokens | kinds of lives, larger | the richest holds | inequality |
|---|---|---|---|---|---|
| C3D2F3P1-B2H2-X3-L3K2 | 0 + 0 | **6 + 6** | 49 | 6.2% | 0.88 |
| C3D2F3P2-B2H3-X3-L3K2 | 2 + 0 | 4 + 0 | 14 | 1.3% | 0.57 |
| C4w7F3P0-B0H4-X3-L0K0 | 0 + 0 | 0 + 3 | 37 | 0.2% | 0.44 |
| C4w7F3P2-B0H4-X3-L0K0 | 0 + 0 | 0 + **6** | 38 | 0.2% | 0.41 |

1. *No law reaches the bar in the small worlds: right.*
2. *The largest hub becomes a smaller share in larger worlds: right* in all four.
3. *At least as many healthy worlds in the larger size: right* in all four.

**C3D2F3P1-B2H2-X3-L3K2 is healthy by the letter: 12 of 12 larger worlds, with new seeds, from both starts.** But it is a world of a few giants. In the world we followed, 10,824 agents lived after 128 steps and 939 after 4,096. In the twelve larger worlds the richest agent holds 4 to 10% of all tokens. Our lines do not ask about this. In small worlds it misses "has room", mostly because the dimension stays just below 2.

**C4w7F3P2-B0H4-X3-L0K0 is what we were looking for, when it begins small.** From 32 founders all six larger worlds are healthy. Some 7,000 agents live there, the richest holds 0.2 to 0.5% of the tokens, the dimension is 2.7 to 3.0, and there are about 42 kinds of lives. Nobody fights in this world, and all its rules are local. From the ring it fails, and we think we know why: it is still the thin ring it began as, with a dimension of 1.1. So it does not clear the bar, which asked for both starts.

## M5. Does the healthy flow world stand?
**Played:** C4w7F3P2-B0H4-X3-L0K0 and its neighbour C4w7F3P0-B0H4-X3-L0K0, with six new seeds (78 to 83) and 65,536 tokens: from 4, 32 and 256 founders, from 32 founders four times longer, from the ring four times longer, and from 32 founders with 262,144 tokens. 72 worlds.

**Closest earlier experiment:** M4. The seeds are new, because the six healthy worlds there were what drew our eye.

**Prediction, written on 23 December 2026 before these worlds were played:**
1. C4w7F3P2-B0H4-X3-L0K0 is healthy in at least 5 of 6 worlds from 4, from 32 and from 256 founders.
2. It stays so in at least 5 of 6 when played four times longer, and in the larger world.
3. From the ring it is healthy in none of the six, even four times longer. A thin ring of this size does not close in that time.
4. The kinds of lives in the larger world are fewer than a quarter more. Variety grows more slowly than the world.

**Result, 23 December 2026. From 32 founders the flow worlds are healthy again and again. From other starts they are not, and with age it fades.** Read with `lab/variety.py stands`. Healthy worlds of six:

| beginning | C4w7F3P0-B0H4-X3-L0K0 | C4w7F3P2-B0H4-X3-L0K0 |
|---|---|---|
| 32 founders | 3 | 5 |
| 32 founders, four times larger | **6** | **6** |
| 32 founders, four times longer | 2 | 3 |
| 4 founders | 1, and 5 died | 1, and 4 died |
| 256 founders | 0 | 0 |
| the ring, four times longer | 0 | 0 |

1. *Healthy from 4, 32 and 256 founders: wrong.* Only from 32. With 4 founders most worlds die at once. With 256 they are still thin rings, with a dimension of 1.6.
2. *Healthy when longer and when larger: wrong for longer, right for larger.* After 16,384 steps only 3 of 6 are healthy. The others became too even: the inequality fell from 0.51 to 0.46, which is the line.
3. *Never from the ring: right.*
4. *Few new kinds of lives in the larger world: right.* 42 kinds with 65,536 tokens, 41 with 262,144.

**So no law is shown to be healthy by itself.** Counting M4, C4w7F3P2-B0H4-X3-L0K0 gave 17 healthy worlds of 18 from 32 founders with 65,536 tokens or more, after 4,096 steps. In the picture one such world (C4w7F3P2-B0H4-X3-L0K0-M3-R0f32-T65536-S72) is a necklace of about seven dense towns. The founders began on a ring, and we think the necklace is what is left of it. So the room in these worlds comes from the beginning. The rules keep it for a while, but do not make it.

**The variety does not grow with the world.** Four times the tokens and four times the agents bring no new kinds of lives. That is what `S-E029` found, even more sharply.

## M3. Does the variety last?
**Played:** the twelve laws with the most kinds of lives in M1. Many of the best are almost the same law, so a law is left out if it differs from a better one in two digits or fewer. Each with six new seeds (72 to 77) from both starts: with 16,384 tokens for 4,096 steps, four times longer, and four times larger. 432 worlds.

**Closest earlier experiments:** `G-E17`, where rich mixed worlds did not last, and `S-E029`, where variety grew more slowly than the world.

**Prediction, written on 23 December 2026 before these worlds were played:**
1. At least 9 of the 12 keep at least 90% of their kinds of lives when played four times longer, from both starts.
2. At most 3 of the 12 hold a quarter more kinds in the world that is four times larger, from both starts.
3. Of the 144 worlds of the first stage, at most 3 are healthy.

**Result, 23 December 2026: variety lasts, but does not grow.** All 432 worlds were played. Kinds of lives, the middle of six worlds, from the ring and from 32 founders (`lab/variety.py lasts`):

| law | 16,384 tokens, 4,096 steps | four times longer | four times larger |
|---|---|---|---|
| C3D1F1P2-B0H3-X2-L2K2 | 45, 41 | 56, 48 | 51, 47 |
| C4F3P0-B0H2-X3-L4K0 | 40, 36 | 43, 43 | 36, 24 |
| C3D1F0P0-B0H3-X1-L3K2 | 38, 38 | 38, 40 | 35, 35 |
| C4F2P0-B1H4-X3-L2K0 | 37, 30 | 38, 29 | 37, 31 |
| C3D0F0P3-B0H3-X0-L3K2 | 37, 36 | 43, 43 | 35, 33 |
| C4F3P0-B0H3-X1-L7K0 | 36, 35 | 36, 35 | 42, 40 |
| C4F3P0-B1H3-X3-L0K0 | 34, 36 | 33, 33 | 34, 35 |
| C4F3P0-B0H4-X0-L5K0 | 33, 35 | 34, 34 | 41, 38 |
| C4F3P2-B0H4-X3-L0K0 | 32, 34 | 32, 32 | 32, 33 |
| C1F1P2-B0H1-X3-L6K0 | 31, 29 | 31, 29 | 31, 32 |
| C2D1F1P0-B0H1-X3-L1K0 | 27, 35 | **10, 11** | 30, 37 |
| C3D2F0P0-B0H3-X3-L7K2 | 27, 26 | 27, 27 | 27, 26 |

1. **Held.** 11 of 12 laws keep their variety. The one that does not is C2D1F1P0-B0H1-X3-L1K0: more than half of its agents stop dying. Their middle age goes from under 10 steps to more than 10,000, and all twelve worlds end with 10 or 11 kinds of lives.
2. **Held.** No law holds a quarter more kinds in the larger world, 0 of 12.
3. **Held.** None of the 144 worlds is healthy. Most miss "has room" and "uneven": they are rich inside, but shaped like a random network, or everybody owns about the same.

**What we learn.** `G-E17` saw rich worlds fade. Here they do not, except where agents stopped dying. But the middle worlds stay below 60 kinds, also when they are longer or larger. In C3D1F1P2-B0H3-X2-L2K2, the law with the most kinds, the single worlds differ widely, from 4 to 64.

## M6. All settings mixed
*In this part "either project" means the two lists of settings that there were then. They are one list since 28 December 2026. The worlds are named by their numbers since the afternoon of 27 December 2026. The draw is the same. 47 of the 581 are a little different since then: brains no longer carry a question that nobody asks (tree S). One of them had been played, and it is played again.*

**Why.** Since 27 December 2026 each part of a step can follow the rules of either project. Most of these worlds nobody has ever seen. The author picked this search.

**Closest earlier experiments:** M1, which drew 200 of our own laws, and `G-E38`, which drew 50 worlds of the first project. Neither found a healthy one. New here: the rules of both are mixed, and brains with real numbers are among them.

**Played** (`lab/healthy.py`): one world of each, seed 901, 16,384 tokens, 2,048 steps.

- **400 worlds drawn by chance.** Each of the six parts of a step follows either project with even chances. One other setting in three is drawn anew.
- **124 worlds beside B2,** the first project's second baseline: every single change of one setting, and B2 itself.
- **57 worlds beside C4w7F3P2-B0H4-X3-L0K0 from 32 founders,** the healthiest world of M4 and M5, in the same way.

**The lines for healthy stay as they are.** M2 found that they let worlds of a few giants pass, and other branches found worlds that look rich but have stopped. So two more marks are set now, before anything is played. A world is **good** if it is healthy, its richest agent holds at most 2% of all tokens, and in each step at least 1 agent in 1,000 has a child.

**What is left out:** rules that make or take tokens, worlds without a game or with a fixed network, tokens staked one by one, islands with other than their usual settings, trials of single experiments, and brains with more than 32 units in a layer. A world that needs more than 30 minutes is stopped and counted as too slow. Where every brain has its own name, the mark "as many kinds of mind as two" is met by itself.

**Seen before the prediction:** how long five worlds take, among them B2, B2 with our small nets and B2 with food, for 256 to 2,048 steps, but not their readings. And on the days before, sixteen mixed worlds of 6,000 tokens: how many agents, links, births and deaths they had.

**Prediction, written on 27 December 2026 before these worlds were played:**
1. **M6a.** At least a quarter of the 400 drawn worlds die out or end with fewer than 100 agents.
2. **M6b.** At most 4 of the 400 are healthy, and at most 2 are good.
3. **M6c.** Beside B2 at most 12 of 124 are healthy, and the line missed most often there is "has room".
4. **M6d.** No world that lives holds more than 70 kinds of lives. In M3 no middle of six worlds was above 56.

**What follows:** one seed finds candidates, no more. The best are then played with six new seeds, larger and longer, and that gets a prediction of its own.

**Result, 28 December 2026.** All 581 worlds are played, and none was too slow.

| | played | live | healthy | good | kinds of lives, the middle world |
|---|---|---|---|---|---|
| drawn by chance | 400 | 303 | 3 | 1 | 15 |
| beside B2 | 124 | 119 | 11 | 11 | 28 |
| beside the flow world | 57 | 54 | 0 | 0 | 35 |

1. **M6a. Failed,** by three worlds. 97 of the 400 died out or ended with fewer than 100 agents, and a quarter would be 100.
2. **M6b. Held.** 3 of 400 are healthy, 1 of them is good.
3. **M6c. Held.** 11 of 124 are healthy, and "has room" is missed most often, by 79% of the living.
4. **M6d. Failed.** Three drawn worlds hold more than 70 kinds of lives. The one with 81 was stopped at step 122, because its links had grown past the limit. The other two, with 72 and 73, played to the end, but both have a centre and no room.

**Read afterwards, not foreseen:**
- **Corrected on 28 December 2026, an hour later.** Here stood that none of the healthy worlds was healthy at an earlier look, because "has room" was missing. That was a mistake of our program: it compared a world with its random twin only at the last look, so nobody could meet this line earlier. Whether they had room before was not measured. B2 itself misses only this line, at the last look: agents are 1.14 times as far apart as in its twin, and 1.3 is asked. So the healthy ones may have passed the line by luck.
- Two of the 11 beside B2 are the same world under two numbers: links that never move, and links that are never cut. All their readings are the same. And one of the 3 drawn ones had stopped: nothing changed in it any more.
- Some mixtures hold far more kinds of lives than any of our own laws did, but so far never in a healthy world. The healthy ones hold 38 at most.

## M7. Healthy as a law, or by luck?
**Closest earlier experiment:** M4, which asked the same of four of our own laws with new seeds. New here: worlds with the rules of both projects, and twice the steps of M6.

**Played** (`lab/stays.py`): the 12 healthy worlds of M6 that are different and had not stopped, B2 itself, and the four drawn worlds that held the most kinds of lives and played to the end. Each with six new seeds, 16,384 tokens and 4,096 steps, read also at steps 1,024 and 2,048.

**The mark.** A world is **healthy as a law** if at least 4 of its 6 new worlds are healthy at step 4,096. The lines stay as they are.

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **M7a.** At most 4 of the 12 are healthy as laws.
2. **M7b.** B2 itself is not.
3. **M7c.** The only good world among the 400 drawn ones, C5D2P0-B0m1H3-X2-L6K0-M2c0, is not. At step 1,024 it still missed three lines.
4. **M7d.** Worlds gain room with age: in at least 8 of the 12 the middle world is farther above its twin at step 4,096 than at step 2,048.
5. **M7e.** At least one of the four rich worlds keeps more than 56 kinds of lives in the middle of its six, the most of M3. None keeps more than 70.

**What follows:** what is healthy as a law is played in larger worlds, with a prediction of its own.

**Corrected on 28 December 2026, after 25 of the 102 worlds were played and before anybody read them.** The program now reads the random twin at steps 1,024 and 2,048 too, as M7d needs. The first 25 worlds are played once more up to step 2,048 for that. The worlds stay the same, to the last bit. The predictions stay as they are. The reason given for M7c is weaker than it says: of the three lines missed at step 1,024, only two were really read.

**Result, 28 December 2026.** All 102 worlds are played. The numbers are the middle of six worlds at step 4,096.

| world | unused links | healthy | room over the twin | clumping over the twin | kinds of lives |
|---|---|---|---|---|---|
| C5D2P0-B3-X4c1-L8p3-M2c0 | never cut | 6 of 6 | 1.47 | 1.9 | 18 |
| C5D2P0-B3-X4c1-L4K0-M2c0 | never cut | 6 of 6 | 1.43 | 1.4 | 17 |
| C5D2P0-B3-X4c1-L5K0-M2c0 | never cut | 6 of 6 | 1.39 | 1.4 | 18 |
| C5D2P0-B3-X4c1-L1K0-M2c0 | never cut | 5 of 6 | 1.39 | 1.5 | 19 |
| C5D2r1P0-B3-X4c1-L4K0-M2c0 | never cut | 5 of 6 | 2.00 | 5.4 | 30 |
| six more beside B2 | cut | 0 to 3 of 6 | 1.18 to 1.30 | 2.8 to 4.1 | 24 to 41 |
| B2 itself | cut | 0 of 6 | 1.18 | 3.0 | 27 |
| C5D2P0-B0m1H3-X2-L6K0-M2c0, drawn by chance | cut | 0 of 6 | 2.98 | 5.8 | 33 |
| four with the most kinds of lives | cut in two | 0 of 24 | 1.00 to 1.55 | 1.1 to 2.4 | 46 to 87 |

The names are shortened here. The whole numbers are in `notebook/data/healthy-again-chosen.json`.

1. **M7a. Failed.** 5 of the 12 are healthy as laws, and at most 4 were foreseen. In these five, 28 of 30 worlds are healthy, and all 28 are good.
2. **M7b. Held.** None of six worlds of B2 is healthy. All miss "has room".
3. **M7c. Held.** C5D2P0-B0m1H3-X2-L6K0-M2c0 is healthy in none of six.
4. **M7d. Failed.** Room grows from step 2,048 to step 4,096 in 5 of 12 only. It mostly shrinks a little.
5. **M7e. Failed.** C5D2P0-B0H3-X0-L7K2-M2c0 keeps 87 kinds of lives, more than any world before. All its worlds have a centre and no room.

**Read afterwards, not foreseen: whether unused links are cut decides it.** The five that are healthy as laws are exactly the five whose links are never cut for lack of use. In M6 it was the same: beside B2, all five rules that never cut gave a healthy world. All four of our rules that cut did not, and neither did other ways to cut in B2. Links still come and go there, one new link for ten agents in each step, mostly through births and deaths. But this holds near B2 only: two of the four rich worlds never cut links either, and they are not healthy.

There is a price. These worlds hold fewer kinds of lives than B2, and most clump less. One is different: C5D2r1P0-B3-X4c1-L4K0-M2c0 is healthy, has twice the room of its twin, clumps 5.4 times as much and holds 30 kinds of lives. There the contest comes before the births, agents send no messages, a stake at home counts no more than one elsewhere, and all brains change after every game.

## M8. Do they stay healthy when larger?
**Closest earlier experiment:** M3, where four times the room brought no new kinds of lives. New here: worlds that are healthy as laws, with rules of both projects.

**Played** (`lab/stays.py play-larger`): three of the five: C5D2P0-B3-X4c1-L8p3-M2c0, where links are never cut, C5D2P0-B3-X4c1-L4K0-M2c0, where agents may buy a link, and C5D2r1P0-B3-X4c1-L4K0-M2c0. With 65,536 tokens, six new seeds and 4,096 steps. They are compared with their worlds of 16,384 tokens in M7.

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **M8a.** All three are healthy as laws, with at least 4 of 6 worlds.
2. **M8b.** C5D2r1P0-B3-X4c1-L4K0-M2c0 clumps at least 1.4 times as much over its twin as with 16,384 tokens, so 7.5 times or more.
3. **M8c.** Variety does not grow: none of the three holds 1.2 times as many kinds of lives as before, or more.

**What it cannot tell:** whether "never cut" makes other worlds healthy than those near B2. For that, worlds drawn by chance must be played with and without it (tree U).

**Result** (`lab/stays.py larger`, 18 of 18 worlds, 8.8 hours; middle of six worlds each):

| world | tokens | healthy | agents | room over the twin | clumping over the twin | kinds of lives |
|---|---|---|---|---|---|---|
| C5D2P0-B3-X4c1-L8p3-M2c0 | 16,384 | 6 of 6 | 6,584 | 1.47 | 1.9 | 18.2 |
| | 65,536 | 6 of 6 | 26,739 | 1.35 | 1.3 | 17.8 |
| C5D2P0-B3-X4c1-L4K0-M2c0 | 16,384 | 6 of 6 | 6,342 | 1.43 | 1.4 | 16.9 |
| | 65,536 | 4 of 6 | 25,990 | 1.34 | 1.1 | 16.8 |
| C5D2r1P0-B3-X4c1-L4K0-M2c0 | 16,384 | 5 of 6 | 3,980 | 2.00 | 5.4 | 29.5 |
| | 65,536 | 6 of 6 | 15,303 | 1.84 | 7.0 | 31.7 |

1. **M8a. Held.** All three stay healthy: 6, 4 and 6 of 6 worlds.
2. **M8b. Failed.** C5D2r1P0-B3-X4c1-L4K0-M2c0 clumps 7.0 times as much as its twin, and 7.5 was foreseen. That is 1.3 times as much as before, not 1.4.
3. **M8c. Held.** The kinds of lives stay within 0.98 and 1.08 times what they were.

**What it means.** Health is no matter of size here. But a larger world is only more of the same: four times the agents, and no new ways to live. In all three the room over the twin shrinks a little, and in two the clumping too. Only the third clumps more when it is larger. So it is the one to watch if larger worlds should also become richer in form.

One thing was not equal: the larger worlds of the first two begin with 6 links for each founder and the smaller ones with 4, because they have more founders.
