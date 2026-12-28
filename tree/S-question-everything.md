---
id: S
title: Question everything
status: open
choice: author
recommendation: follow
closest: A12, A13, N1, N2, G-E07, G-E08
---
## Summary
- **Asked:** Which of our findings hang on something we never tested, first of all on the ring that worlds begin with?
- **Found:** Growth does not hang on the ring: 13 of 14 laws also grow from another start. The ring hid loops, but mostly in worlds that freeze. In drawn worlds the first network changes only the room, and the order of births and contest shows nothing (U6). None of 19 rejected laws holds up. In the first project's program, changing brains make worlds alike. Two claims were corrected, in trees B and N.
- **Open:** Everybody still acts at the same moment, and tokens are still scarce.
- **Stands:** Followed. The first project’s algorithm plays here, link for link (S11).

*Covers all up to S11. Updated on 28 December 2026.*

## Question
Which of our findings hang on something we never tested? And do the findings of the first Graph of Life come out again when its algorithm is really the same?

## Why
**The author asked for it,** and pointed at the start: the first Graph of Life did not begin with a plain ring. That is right. Its worlds began as a small world of Watts and Strogatz, with p = 0.2:

| | the first Graph of Life | here, until now |
|---|---|---|
| founders | one for 100 tokens | one for 4 tokens, or 32 in all |
| tokens of a founder | 100 | 4, or all shared by 32 |
| links of a founder | 4: the two nearest on each side | 2: a plain ring |
| shortcuts | every fifth link leads to a founder drawn by chance | none |

The ring has fooled us before: of ten laws that seemed to grow, two were left (A12 to A14).

**A flaw in what we said about the first project.** Its founders had one link for every hundred founders, and four at least. So they had 4 links up to 50,000 tokens, but 10 with 102,400, 20 with 204,800 and 40 with 409,600. In B2 we said that its networks clump more the larger the world is. The step up lies where the links at the start go up too. Both changed at once, and nobody noticed.

## What we take for granted
| what we assume | what could be wrong with it | tested |
|---|---|---|
| a ring is a harmless start | it leaves one long loop, and long ways | A12 to A14, now S2 and S3 |
| the first project's worlds grow by their rules | their founders had more links in larger worlds | S5, S8 |
| our law C3D2F1P2-B1H3-X2-L2K2 is the first Graph of Life | see the list below | S1, S4, S9, S10. **No, it is only like it: S11** |
| three to six worlds are enough | medians of three have misled us | A13, A16, S8 |
| the random twin is the right thing to compare with | a sparse twin falls into pieces | K |
| clumping is structure | another ruler might name other laws | S6 |
| 4,096 steps are long | some worlds need 16,384 | I4 |
| everybody acts at the same moment | taking turns can change such worlds a lot | open |
| tokens are few, 2 to 10 for each agent | richer worlds may be other worlds | open |

**Where our law differs from the first program,** read from its code: there every living brain changes with a chance of one in five after every game, not only copies. Its brains are 50 times larger and take in messages of 30 numbers. The tokens of the dead go to everybody by chance. In the game each agent spreads all its tokens by shares, not by three plain choices. Links live only if a stake passed over them. The last two are alike here in spirit, not in detail.

## The new rule
`Rl4` links each founder to its four nearest on the ring, and `Rp20` moves 20 of 100 links to a founder drawn by chance. With `Rf40` at 4,096 tokens this is the start of the first Graph of Life.

## The experiments
**S1. The old program itself.** `lab/original.py` copies the program of the first Graph of Life and runs it, so here the algorithm is the same to the last line. 3,200 tokens, 200 iterations, seeds 1 to 6: as it was; with no link moved (p = 0); from our ring (800 founders with 4 tokens and 2 links); and with brains that never change. Closest: G-E07, G-E08.

**S2. Did the ring choose our laws?** The first screen (A1) played 400 laws once, from the ring, and 20 passed. Those 20 and 180 of the others are played again, by the same rule: from the ring with another seed, and from the old start. The ring with another seed shows how much is luck.

**S3. Do the growing laws grow from the old start too?** The six older laws and the eight of the flow world, at 4,096, 16,384 and 65,536 tokens, seeds 1 to 6. A law grows if the middle rises at both steps and is at least 2 at the end, as in E2. It ends *as before* if the middle at 65,536 tokens is at most 1.5 times larger or smaller than from one of the two other starts.

**S4. Closer to the first program.** The original's law with large nets, from both starts, with minds that change only in copies, all the time (`Ml2`, one in four, the closest we have), or never. As in N2: 16,384 tokens, 4,096 steps, seeds 1 to 12. As in N1: 600 steps, seeds 1 to 6.

**S5. More links at the start.** Founders with 4, 16 and 40 links, 16,384 tokens, after 600 and 4,096 steps, seeds 1 to 6, in the original's law and in the two laws of A14 that last.

**S6. Other rulers.** The 14 growing laws as they are recorded, read with six rulers instead of one (`lab/rulers.py`). Nothing is played. Read before a prediction was written, so it is an observation:

| ruler | laws of 14 that rise at both steps from both starts |
|---|---|
| clumping of links over the random twin, the one we use | 14, they were chosen by it |
| the same without the twin | 14 |
| how long the ways are, against the twin | 12 |
| how much one half tells about the other, less the twin | 8 |
| clumping of who sits in loops | 1 |
| clumping of triangles | 0 |

So growth does not hang on the twin, and it is more than one ruler's fancy: the ways get longer against chance too. But "more structure" is too large a word. **Far regions differ more and lie farther apart. The network does not get more tangled.** The ruler closest to the goal in the charter, how much one half tells about the other, rises in 8 laws only, and we know that it can be fooled by hubs (B1).

**Corrected before any world of S1 or S4 was played:** the first plan took the old program's default settings (a change of one in two, messages of five numbers). The old experiments used a fixed set of settings called B1. S1 and S4 follow B1 now. The predictions are unchanged.

**A mistake in prediction 5, found before S4 was played:** the "2.7 and more" of the first project counts the ends of links. As we count, it had 1.4 to 1.85 links for each agent. So fewer than 2 is what the first project had too.

## Predictions
Written on 25 December 2026, before any of these worlds was played. Only two worlds had been run for 8 steps, to see that they start.

1. **S1.** From p = 0 the old program ends as from p = 0.2: the middle number of agents and of links for each agent differ by less than 1.5 times. From our ring too.
2. **S1.** With brains that never change the worlds differ more in size than as it was, as in G-E07.
3. **S2.** Of the 20 laws, 6 to 13 pass from the ring again, and at most 6 from the old start. Of the 180 others at most 9 pass from the old start.
4. **S3.** At least 10 of the 14 laws grow from the old start, and at least 10 end as before.
5. **S4.** The start changes little: from both starts the same number of worlds die, give or take 4 of 12, and there are still fewer than 2 links for each agent. In the first project it was 2.7 and more.
6. **S4.** When every mind changes all the time, worlds still do not get more alike than with minds that never change. So N2 stays the opposite of G-E07.
7. **S5.** After 600 steps founders with 40 links have made at least 1.5 times the clumping of founders with 4, in at least two of the three laws. After 4,096 steps in none.

**What would shake us most:** if 4 is wrong, growth hangs on the start again. If 7 holds, the growth we read from the first project's recordings (B2) is not shown any more.

## Results of S1 to S5
**S1, 25 December 2026.** Our run of the old program gives the recorded world of 3,200 tokens and seed 1 exactly: 649 agents and 1,569 links at iteration 149. So this is the same algorithm. 24 worlds, read with `lab/original.py`. After 200 iterations, middle of the worlds that live:

| the old program | live | agents | links for each agent | in loops | inequality | spread of size at 100, 150, 200 iterations |
|---|---|---|---|---|---|---|
| as it was | 4 of 6 | 256 | 1.24 | 0.32 | 0.43 | 0.27, 0.43, 0.71 |
| no link moved | 4 of 6 | 461 | 1.40 | 0.41 | 0.47 | 0.22, 0.22, 0.20 |
| from our ring | 4 of 6 | 416 | 1.52 | 0.53 | 0.52 | 0.46, 0.16, 0.21 |
| brains never change | 6 of 6 | 338 | 1.43 | 0.73 | 0.31 | 0.57, 0.85, 0.71 |

1. **S1. Half wrong.** The links for each agent stay within 1.5 times, as foreseen. The number of agents does not: at the end 1.8 times as many with no link moved, 1.6 times as many from our ring. But 50 iterations earlier the three starts were alike (386, 378 and 404), and four living worlds of each kind are few. *Not shown* that the start matters.
2. **S1. Half right.** After 100 and 150 iterations worlds with brains that never change differ about twice as much, as in G-E07. At the end they differ just as much as the worlds as they were. Four and six living worlds cannot settle this. So it is played again in S9.

**Not foreseen:** in each of the three kinds with changing brains 2 of 6 worlds died, all within 5 iterations. With brains that never change none died.

**S2 to S5, 25 December 2026.** 1,230 worlds. Read with `lab/start.py`.

3. **S2. Half wrong.** From the ring with another seed 6 of the 20 pass again, from the old start 6. But of the 180 others 12 pass from the old start, and at most 9 were foreseen. Another 8 pass from the ring, only because the seed is another one. **So passing the first screen once says little.** It is better than nothing, since 6 of 20 pass again and only 8 of 180 others do. But 8 of 180 are some 17 of all 380, so the screen missed about as many laws as it found.
4. **S3. Held.** 13 of the 14 laws grow from the old start too, and 12 end as before. The one that does not is C2D1F3P2-B0H3-X2-L0K0 (2.4, 5.0, 4.0), the weakest from every start. C1F1P1-B0H3-X2-L0K1 grows, but ends twice as high (37.1).
5. **S4. Held.** After 4,096 steps 1 of 12 worlds died from our start and 2 from the old one. All kinds of worlds have fewer than 2 links for each agent.
6. **S4. Half right.** See the table. From our start worlds with minds that always change differ more than worlds with minds that never change, as we said. From the old start they differ a little less, with only four worlds alive.
7. **S5. Wrong.** Ten times as many links at the start make no more structure in the two laws that grow, neither after 600 steps nor after 4,096. In the original's law the numbers rise, but they stay below 1 after 600 steps, which is less than chance.

**How different are worlds of one kind?** The spread of the number of agents, living worlds only, 16,384 tokens, 4,096 steps:

| minds | died, our start | died, old start | spread, our start | spread, old start |
|---|---|---|---|---|
| change in copies | 1 of 12 | 2 of 12 | 0.95 | 0.63 |
| change all the time | 8 of 12 | 8 of 12 | 0.92 | 0.47 |
| never change | 1 of 12 | 0 of 12 | 0.46 | 0.53 |

**What N2 said does not stand any more.** There, changing minds made worlds twice as different, the opposite of the first project. From the old start the three kinds differ by about the same. So the opposite does not hold from another start. The finding of the first project, that change makes worlds more alike, is not repeated either.

**Not foreseen: minds that never stop changing kill the world.** 8 of 12 worlds died, from both starts, against 0 or 1 of 12 where minds never change.

**Not foreseen: the ring hid loops.** After 1,024 steps 66 of the 200 laws of S2 have more than 1.05 links for each agent from the old start, and only 26 from the ring. It is not just links left over from the start: of the 42 laws that have loops only from the old start, 40 link a child to several agents (H 2 or 3). In those laws loops could grow, and from the ring they did not begin.

## S7. What did the ring hide?
**Played:** the 42 laws with loops only from the old start, 16,384 tokens, 4,096 steps, seeds 4 to 6. And the 19 laws of the 180 that pass only in the second screen, 4,096 to 65,536 tokens, seeds 4 to 9. Always from both starts. **Closest earlier experiments:** S2, one seed and 1,024 steps; A13, the ten laws from a small start. New are the laws. A law has loops if the middle world has more than 1.05 links for each agent. It grows by the rule of E2.

## S8. More links at the start, in the old program itself
S5 asked our copy. Its worlds are nearly trees, where the old program's are not, so the question is open for the old program. **Played:** the program of the first Graph of Life with 12,800 tokens, 150 iterations, seeds 1 to 6, with 4 links for each founder, as it was, and with 40, as its world of 409,600 tokens had. **Closest earlier experiments:** B2 and S5.

**Predictions for S7 and S8, written on 25 December 2026 before these worlds were played:**

8. **S7.** Of the 42 laws at least 25 have loops from the old start after 4,096 steps too, and at most 15 from the ring.
9. **S7.** At most 4 of the 19 laws grow from both starts. More of the 19 grow from the old start than from the ring.
10. **S8.** After 150 iterations the clumping over the twin differs by less than 1.5 times between 4 and 40 links. So B2 does not come from the links at the start.

## S9. Do changing brains make worlds alike, in the old program itself?
**Played:** the old program as it was and with brains that never change, 3,200 tokens, 200 iterations, twelve new seeds (7 to 18). **Closest earlier experiments:** G-E07, 10,000 tokens and 3,000 iterations, and S1, six seeds.

**Predictions, written on 25 December 2026 after S1 and before these worlds were played,** for the twelve new seeds alone:

11. **S9.** After 200 iterations the spread of size is at least 1.5 times as large where brains never change.
12. **S9.** At least 2 of 12 worlds die as it was, and at most 1 of 12 where brains never change.

## Results of S7 to S9
Played on 25 December 2026. S7 is read with `lab/start.py again`, S8 and S9 with `lab/original.py links` and `alike`.

8. **S7. Held.** After 4,096 steps 33 of the 42 laws have loops from the old start, and 4 from the ring. So the loops last. *Read afterwards, not foreseen:* a loop that lasts is not a sign of life. The founders of the old start bring 164 loops along. In 26 of the 42 laws the world has more than twice as many, so it made new ones. But only in 4 of these 26 are agents still being replaced at the end (at least half of them within the last 2,048 steps): C3D2F3P3-B0H3-X1-L0K0, C3D2F1P1-B0H2-X2-L3K1, C3D2F1P0-B2H2-X0-L3K2 and C2D1F3P3-B0H2-X1-L2K2. The two with the most links for each agent, C3D2F1P0-B2H3-X0-L1K1 (3.73) and C3D2F0P2-B2H3-X0-L1K1 (2.75), stand still. **So what the ring hid was mostly networks that are built once and then freeze.**
9. **S7. Held.** None of the 19 laws grows from both starts. Four grow from the old start and one from the ring. **So the first screen missed no law that holds up.** What it missed had passed by luck.
10. **S8. Wrong.** The two differ by 1.6 times, and the other way round: worlds whose founders had 4 links clump more (2.1) than those with 40 (1.3). With six worlds each this may be luck. But what we feared is not seen: more links at the start do not make a world clump more after 150 iterations.
11. **S9. Wrong.** After 200 iterations the spread is 0.45 where brains never change and 0.39 as it was, so 1.15 times as large. After 50, 100 and 150 iterations it is even a little smaller. All 18 seeds of S1 and S9 together say the same, 0.53 against 0.46.
12. **S9. Wrong.** 2 of 12 worlds died as it was, as foreseen, but also 3 of 12 where brains never change. With all 18 seeds it is 4 and 3. So the early deaths of S1 were no rule.

**Not foreseen: three seeds had misled us in B2.** Our run gives the three recorded worlds of 12,800 tokens again, with the same numbers of agents. They have 1.2, 1.0 and 0.8 times the clumping of the twin. The next three seeds give 3.1, 4.7 and 2.9. So the middle at this size is 2.1, not 1.0. After 149 iterations the largest worlds clump some 4 times as much as these, not 7 times.

**S9 did not ask quite what the first project asked.** That is a mistake in our plan. The first project played 10,000 tokens for 3,000 iterations. It took the mean size of each world from iteration 500 on, when worlds have settled. S9 looked at single moments up to iteration 200. So S9 says that the difference is not there in young worlds. It does not say that G-E07 was wrong.

## S10. The same question, asked as the first project asked it
**Played:** the old program with 10,000 tokens, as it was and with brains that never change, set as in G-E07 (`mutation_sparsity` 0). Twelve new seeds, 31 to 42. The size of a world is the mean of eleven looks, from iteration 500 to 1,000. Worlds that die before are left out. **Closest earlier experiment:** G-E07, seeds 1 to 30 and 3,000 iterations. Its spreads were 0.17 as it was and 0.45 where brains never change. New are the seeds. We stop at 1,000 iterations, because 3,000 would take most of a day.

**Predictions, written on 25 December 2026 before these worlds were played:**

13. **S10.** The spread of size is at least twice as large where brains never change, the line the first project had drawn.
14. **S10.** As it was, the spread is below 0.3.

## Results of S10
Played on 25 December 2026, read with `lab/original.py settled`. All 24 worlds live.

| | spread of size | without the smallest and the largest world | agents |
|---|---|---|---|
| as it was | 0.21 | 0.12 | 748 to 1,995 |
| brains never change | 0.54 | 0.33 | 89 to 3,909 |

13. **S10. Held.** The spread is 2.5 times as large where brains never change. The first project had 0.45 against 0.17, which is 2.6 times. If all worlds are mixed by chance, a gap like this comes in about 3 of 100 cases.
14. **S10. Held.** As it was, the spread is 0.21.

**So the finding of the first project comes out again with new seeds.** But it needs time: in worlds of 200 iterations it was not there (S9). In our own engine it was not seen from either start (N2, S4). The programs differ in many ways: there every living brain changes, and brains are much larger. We did not test which of these makes the difference.

## S11. Is our copy the same algorithm?
**Why.** The author asked: can every world of the first Graph of Life be made here? **The honest answer was no.** We had said "all old rules can now be played", and that was wrong. Our laws have rules that are *like* the old ones. But there everybody acts twice in a step, once to give birth and once to play. Each choice comes from a net that works with real numbers, and neighbours write each other 8 or 30 numbers. No digits of ours give that.

**Built on 26 December 2026:** the algorithm itself, with the settings of B1 and B2 under their old names. `gol2 first "B2 valence=0 seed=3"` plays B2 without its limit on links.

**Tested with the same luck** (`lab/same.py luck`): the old program writes down every random number it draws, and ours reads them. Seven worlds, both baselines and five mixtures of their rules, 12 to 130 steps. **After every step all agents, all tokens and all links are the same,** and so are 18 readings of how the agents live. *(Shown.)*

**Then every other setting,** later on the same day: all 70 that the old program has, under their old names and in every combination it allows. That is other games, islands, locks and keys, gifts, scouts, links that cost tokens, brains of -1, 0 and 1, and more. Each was played with the same luck as the old program, in 55 worlds of 1,000 to 6,000 tokens, together with the seven above. **All 55 are the same, link for link.** *(Shown.)* With no random numbers for the brains to see, this holds for some 20 to 50 steps only (we first wrote 50, but two more worlds parted after 22 and 24). Then neighbours who look alike get answers that differ in the 16th digit, and rounding decides.

**Also the rules written by hand,** added in the evening. The first project let 200 simple rules play in place of brains (G-E84, G-E85). They are here now too (`engine/src/world/hand.rs`), and six worlds full of them were the same link for link. For that we had to add up numbers in the same order as the old program does.

**What stays out:** its other rules written by hand (raiders, hoarders and masks over a brain), and five trial rules that the old program itself refuses (brains that grow new units, a price for each unit, and three senses), because the file with them is missing in its folder.

**On the page World** begin with B1 or B2. Its number there is `C5i1.5k0.3D2P0-B3c10k1l2-X4c1m1o100-L8n2v8K2-M8-R1f1:100l4p20-T10000-S1`.

**One engine since 27 December 2026.** Until then the copy stood beside our own laws. Now one number names any world, and each of six parts of a step can follow the rules of either project, as in `C4F2P0-B3c10k1l2-X4c1m1o100-L8n2v8K0-M8-R1f1:100l4p20-T10000-S3`, which is B2 with food in place of fights. The 61 worlds of the old program are still the same link for link, and so are 240 worlds of our engine before the change. Nobody has studied the mixed worlds yet.

**One number for every setting, also since 27 December 2026.** At first a mixed world was named in words. Now its number holds all settings of both projects, and all records carry it. We played 1,396 worlds twice, from words and from the number (`lab/names.py`): no link differs. The first try failed in 64 worlds, because brains also carried a question that nobody asked. That is mended, and 47 of the 581 worlds of M6 are a little different by it. Only one of them had been played, and it is played again.

**Now each with its own luck:** 10,000 tokens and 1,000 steps, 8 worlds of B1 and 8 of B2 in the old program (seeds 201 to 208), 24 of each in ours (seeds 301 to 324). **Closest earlier experiment:** S10, which played B1 in the old program only. Read with `lab/same.py`: 23 readings of the network and of what the agents do, taken at step 1,000 or over the last 100 steps.

**Predictions, written on 26 December 2026 before these worlds were played:**

15. **S11.** At most 2 of all readings together are further apart than chance gives in one of 100 cases.
16. **S11.** In every world alive in either program the number of agents lies between half and twice the middle of the other program's worlds, in at least 9 of 10 cases.
17. **S11.** Ours needs at most a tenth of the time.

**Result, 26 December 2026** (`lab/same.py`, 64 worlds): all worlds of both programs lived.

15. **S11. Held.** None of 42 readings is further apart than chance gives in one of 100 cases.
16. **S11. Held.** 63 of 64 worlds lie between half and twice the middle of the other program's.
17. **S11. Held.** B1 took 278 seconds and not 3,764, B2 48 and not 7,015. The computer was busy with other work, so these are rough.

| middle world after 1,000 steps | B1, old program | B1, ours | B2, old program | B2, ours |
|---|---|---|---|---|
| agents | 1,388 | 1,342 | 2,996 | 3,224 |
| links for each agent | 1.57 | 1.68 | 2.88 | 2.75 |
| share of agents in loops | 0.54 | 0.56 | 1.00 | 1.00 |
| steps between two agents | 9.6 | 9.8 | 5.3 | 5.5 |
| inequality of tokens | 0.46 | 0.46 | 0.50 | 0.50 |
| births, for each agent and step | 0.035 | 0.033 | 0.010 | 0.010 |
| tokens staked at home | 0.28 | 0.30 | 0.79 | 0.81 |
| places won by another | 0.56 | 0.54 | 0.09 | 0.08 |
| different minds, for each agent | 0.64 | 0.63 | 0.46 | 0.46 |

Eight old worlds of each kind show only large differences. The proof that the rules are the same is the test with the same luck. This one shows that nothing goes wrong over a long time either. The largest gap is in B1: ours hands more links over to a child (1.2 and not 0.5). Chance gives so much in 2 of 100 cases, and with 42 readings one such gap is expected.

**One list of settings, 28 December 2026.** Until now there were two lists, ours and that of the first project, and a number was made of both. The author asked for one, whatever project a rule came from. Settings that did the same are one now, and a number is built from questions and answers (`CLAUDE.md`, "The number of a world"). All records were renamed. 20 worlds had been recorded twice under two names and are one record now. `tests/replay.py` then played recorded worlds from their new numbers, picked by chance: 150 with up to 4,096 tokens, and all ended in the same state as before. The test with the same luck was done once more too, now with 61 worlds, and none differs. `lab/names.py` found one kind of world in which the number did not say everything: worlds with births alone. That is corrected, and no recorded world was of that kind.
