---
id: U
title: Every question again, from scratch
status: open
choice: author
recommendation: follow
closest: F1, M6, S11
---
## Summary
- **Asked:** What if all is asked again, over all settings?
- **Found:** Large brains show no difference (U1). Small worlds rank rules as large ones (U2). Half of all worlds live in the old engine (U3). In the new one one in six does, and no single question decides it (U16, U17). One living world in five clumps more when larger (U4), nearly half of those go on (U8). Cutting every unused link makes dust, safe cuts do not (U9). Springs with veins wake worlds (U13). The rules alone tell for 71% of worlds whether they live (U12). Variety rose with size in 20 worlds (U10), but in none twice (U15).
- **Open:** Whether growth ever ends.
- **Stands:** Running: U18, U19, U20.

*Covers all up to U20. Updated on 2 January 2027.*

## Why
Since 27 December 2026 one engine plays every mixture of all settings, and since 28 December they stand in one list. Before, most branches looked only at a small part of it: the 115,648 laws. A "we did not find it" there says nothing about the rest. The author asked for a new start of all branches, and from scratch, because old answers would lead us to the same places again.

## The rules of this round
1. **Worlds are drawn by chance, never picked from an older result.** Six questions have one large answer, that brings many settings of its own, and several small ones: what is contested, births, deaths, links, minds, and what comes first. Each gets its large answer with even chances, else each of the small ones is as likely. Every second other setting is drawn anew, all values alike. The others have their usual value. We do not begin with B1, B2 or our favourites.
2. **One draw serves many questions.** The same worlds are measured for growth, health, groups and critical points. A question about one rule plays each drawn world twice, with and without it.
3. **Luck is measured too.** The same world with another seed says how far two worlds are apart by chance alone.
4. **What counts is written down before a run.** Old results are compared only when a new one is in.
5. **What looks good in one draw is played again** with new seeds, larger and longer, before we say so.
6. **A world lives** if it goes on and its largest piece has 50 agents or more. A world of many tiny pieces is dust and does not live.

We cannot forget what we know. The predictions still come from somebody who has seen the old results. The draw and the marks do not.

## What each old branch searched

| Branches | Searched | Not searched |
|---|---|---|
| A, C, D, E, F, G, H, I, J, K, L, O, P, Q, R | the small answers | the large answers, and all mixtures |
| B, N | the small answers, then the large ones | mixtures |
| M | the small answers up to M5, mixtures in M6 | M6 draws half of its settings around older worlds |
| S | all small, or all large | mixtures |
| T | rules outside our engine, and the small answers | the large answers, and all mixtures |

## The order
First what makes everything after it faster: large brains (U1), then how small a world may be and still tell the truth (U2). With small worlds we must be careful, since growth shows only in large ones.

Then the shared draw is measured for all questions that need no change of a rule: growth (A, B, E, I), left over or made (J), critical points (K), seen from afar (L), groups (G), health and variety (M), space (T).

Then the questions about a single rule. We let chance choose their order, so that no favourite comes first: two trades (H), springs and veins (R), minds that grow (Q), taking turns (S), links by choice (C), games (D), kinds of minds (F), old age, mixed minds and counted heads (P), the start (S). Beauty (O) needs the author and waits.

**How far each branch is, on 28 December 2026:**

| Branch | Asked again over all settings? |
|---|---|
| F, minds | in part: large brains against small ones and our net (U1) |
| M, health and variety | yes for drawn worlds (M6, U3); M7 and M8 stayed near B2; variety grows in few of them, in one step of size (U10); whether it goes on is waiting (U15) |
| A, B, I, growth | first look done (U4); without the rule that sees the whole network fewer live and fewer grow (U11); nearly half of those that grew go on at 65,536 tokens (U8) |
| E, forecasts | yes (U12) |
| links that are cut | yes (U5, U9) |
| C, D, H, P, Q, R, S, single rules | yes, all in one run of pairs (U6); three questions it left open too (U13) |
| G, J, K, L, T | yes: one set of worlds, looked at in five ways (U7) |
| N, the first experiments | most repeat fixed recipes, so there is nothing to draw; the one open finding is not shown, but nearly (U14) |
| O, beauty | waits for the author |

M7 and M8 were a detour. They followed good worlds near B2, while most branches had not begun again. So single rules are now asked all together.

## What makes a world slow
`lab/cost.py` plays every setting beside two plain worlds and takes the computing time for one agent and one step.

- Five layers of 30 cells cost 3.1 times as much as one layer of 16. The first project's full brain (50, 45, 40, 35 and 30 cells) costs more still. Its world died too early to say how much.
- Our own small net costs an eighth of the brain with 16 cells.
- Tokens staked one by one cost 2.6 to 2.8 times as much, and a mind that changes in every child 2.1 times. In worlds with our net, rules that never cut a link cost up to 3 times as much, because there are more links.
- Nothing else costs more than double. The rest is the number of agents.

There is one world for each setting, so small differences are not to be trusted.

## U1. Do large brains make other worlds?
**Closest earlier experiments:** F1, which compared nets of two sizes under our own laws, and N7c, which played the raffle of the first project with a large and a small brain. New here: worlds of all mixtures, drawn by chance, and luck measured beside it.

**Played** (`lab/fresh.py`): 100 worlds that have brains, with 4,096 tokens and 1,024 steps. Each is played four ways: with the first project's full brain, with one layer of 16 cells, with that small brain and another seed, and with our own small net in place of a brain. Our net can play only some of them, because some rules ask what only a brain can answer.

**Read at the end:** agents, births, inequality, kinds of lives, links for each agent, share of agents in loops, how many neighbours are linked, and the steps between two agents. A world lives if it has 50 agents or more. For each reading all worlds are put in order, from place 0 to place 1. The **shift** is how much higher a world stands with the other brain. **Apart** is how far two ways to play a world lie from each other.

**The influence is big** if a shift is 0.1 or more in any reading, or if large and small are farther apart than two small ones by 0.05 or more, or if the numbers of living worlds differ by 10 or more. If none of this is so, small brains play from then on, and a few last checks use large ones. If fewer than 40 worlds live in all three ways, 100 more are drawn.

**Prediction, written on 27 December 2026 before these worlds were played:**
1. **U1a.** With large and with small brains, the numbers of living worlds differ by less than 10.
2. **U1b.** Between large and small brains no reading shifts by 0.1 or more.
3. **U1c.** Large and small are not farther apart than two small ones by 0.05 or more, in any reading.
4. **U1d.** Our own net is another matter: at least one reading shifts by 0.1 or more.

**After the first 100 worlds, 27 December 2026:** only 31 lived in all three ways, fewer than the 40 set above. So 100 more were drawn by the same rules.

**Result, 27 December 2026.** All 200 worlds are played, 733 runs. 84 of them live in all three ways.

| | shift, large against small | apart, large and small | apart by luck | shift, our net | apart, our net |
|---|---|---|---|---|---|
| agents | -0.02 | 0.08 | 0.09 | -0.01 | 0.13 |
| births | -0.03 | 0.06 | 0.04 | -0.07 | 0.15 |
| inequality | +0.01 | 0.11 | 0.08 | +0.07 | 0.20 |
| kinds of lives | -0.05 | 0.11 | 0.10 | -0.04 | 0.16 |
| links for each agent | -0.00 | 0.09 | 0.10 | -0.02 | 0.15 |
| share in loops | -0.00 | 0.08 | 0.09 | -0.01 | 0.13 |
| neighbours that are linked | -0.01 | 0.08 | 0.09 | -0.03 | 0.14 |
| steps between two agents | +0.01 | 0.09 | 0.10 | +0.02 | 0.16 |

1. **U1a. Held.** 104 worlds live with large brains, 99 and 101 with small ones.
2. **U1b. Held.** The largest shift is 0.05: a little fewer kinds of lives with large brains. That is more than luck gives, but too small to matter by the marks set before.
3. **U1c. Held.** Large and small are farther apart than two small ones by 0.03 at most.
4. **U1d. Failed.** With our own net no reading shifts by 0.1. But single worlds change much more than by luck: births lie 0.11 farther apart, inequality 0.12. They change in both directions, so the middle hides it. By the marks set for large brains, that is a big influence.

**What follows.** Small brains with one layer of 16 cells play from now on. A world took 41 seconds in the middle with the large brain and 7 with the small one. Our own net takes less than one second, but it cannot stand in for a brain. It stays one of the kinds of mind that are drawn.

**What it cannot tell:** whether large brains matter in larger worlds or after many more steps. So U2 looks at both.

## U2. How small and how short may a world be?
**Closest earlier experiments:** M3 and K4, which played picked laws in several sizes. New here: worlds of all mixtures, drawn by chance, and the question itself. We do not ask whether a reading grows. We ask whether small worlds put the rules in the same order as large ones.

**Played** (`lab/small.py`): 100 new drawn worlds, with every kind of mind. Brains have 16 cells.
- With 1,024, 4,096 and 16,384 tokens, and with 4,096 tokens once more with another seed. All for 4,096 steps, and read also at step 1,024.
- The first 40 of them that have brains also with 16,384 tokens and the first project's large brain, and once more with the small one and another seed, for 1,024 steps. So we see whether large brains matter in larger worlds.

**The mark.** For each of the eight readings of U1 the worlds are put in order. **Alike** is how well two orders agree (rank correlation: 1 is the same order, 0 is no relation). A size tells the truth in a reading if its order agrees with that at 16,384 tokens by 0.8 or more. In the same way step 1,024 must agree with step 4,096. Only worlds that live in both count. A size or a length is **good enough** if it tells the truth in at least six of the eight readings. The other readings then need the larger world. The two worlds of 4,096 tokens that differ only in luck show what can be reached at all. If they agree by less than 0.8 in a reading, that reading cannot judge and is left out, and three quarters of the others must pass. If more than four are left out, 100 more worlds are drawn. Which worlds live is told beside it. For large brains the marks of U1 hold.

**Prediction, written on 27 December 2026 before these worlds were played:**
1. **U2a.** 4,096 tokens are good enough.
2. **U2b.** 1,024 tokens are not.
3. **U2c.** Of the 100 worlds at least 10 more live with 16,384 tokens than with 1,024.
4. **U2d.** 1,024 steps are good enough, at 4,096 tokens.
5. **U2e.** With 16,384 tokens large brains still have no big influence.

**What it cannot tell:** whether something *grows* with size. A question about growth always needs several sizes.

**Result, 28 December 2026.** All 480 runs are played, and none was too slow. The numbers say how well two orders agree.

| | 1,024 tokens | 4,096 tokens | by luck | 1,024 steps |
|---|---|---|---|---|
| worlds that live in both | 16 | 41 | 39 | 44 |
| agents | 0.80 | 0.90 | 0.93 | 0.95 |
| births | 0.83 | 0.98 | 0.83 | 0.91 |
| inequality | 0.86 | 0.88 | 0.89 | 0.89 |
| kinds of lives | 0.58 | 0.96 | 0.92 | 0.85 |
| links for each agent | 0.89 | 0.87 | 0.87 | 0.92 |
| share in loops | 0.79 | 0.90 | 0.91 | 0.95 |
| neighbours that are linked | 0.89 | 0.89 | 0.84 | 0.91 |
| steps between two agents | 0.50 | 0.79 | 0.74 | 0.72 |

By luck, the steps between two agents agree by 0.74 only. So this reading cannot judge and is left out, as set before. Six of the other seven must pass.

1. **U2a. Held.** With 4,096 tokens all seven pass.
2. **U2b. Held,** but barely: with 1,024 tokens five of seven pass, and the share in loops misses by 0.01.
3. **U2c. Held.** 46 worlds live with 16,384 tokens, 44 with 4,096 and 20 with 1,024.
4. **U2d. Held.** With 1,024 steps all seven pass.
5. **U2e. Held,** on few worlds. The largest shift is 0.04, and large and small brains are farther apart than luck by 0.03 at most. 19 worlds live with large brains, 17 and 17 with small ones. But only 16 live in all three ways. So a shift of 0.1 is not ruled out for every reading.

**Read afterwards, not foreseen:** steps 1,024 and 4,096 come from one and the same run, so they share their luck. That makes U2d easier than it should be. Between two runs with different seeds, births agree by 0.71 and 0.82, and all other readings but the steps between agents by 0.78 to 0.91. And a small short world (4,096 tokens, 1,024 steps) agrees with a large long one (16,384 tokens, 4,096 steps) by 0.71 to 0.90 in these seven readings. Births and inequality agree least.

**What follows.** First looks are played with 4,096 tokens for 1,024 steps. What stands out there is played again larger and longer, above all if it is about births or inequality.

## U3. The shared draw: which settings decide what a world becomes?
**Closest earlier experiments:** E1 to E8, which asked which digits of our own laws make loops, and M6, which draws half of its settings around older worlds. New here: all settings, a neutral draw, and a second half of worlds that checks the first.

**Played** (`lab/shared.py`): 1,000 new worlds, drawn as in U1 with every kind of mind, 4,096 tokens, 1,024 steps, one seed each.

**Read at the end:** three things. Does the world live, with 50 agents or more? How many times more does it clump than its random twin (the charter's question, for A, B, E and I)? How many kinds of lives does it hold (for M)? The other old questions, about groups, critical points, far parts and space, take more computing time. They get the living worlds of this same draw later.

**How a setting is judged.** Each value of a setting is compared with all other values of it, but only among worlds that read this setting at all. A value **seems to matter** if the first 500 worlds show a difference of three times its own error. It is **confirmed** if the other 500 show the same direction with twice the error. Each value needs 15 worlds on each side. For the last two readings the living worlds are put in order, from place 0 to place 1.

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **U3a.** 40% to 55% of the worlds live.
2. **U3b.** The largest confirmed difference in living comes from one of the six parts of a step, not from another setting.
3. **U3c.** At most 10 of the 78 settings are confirmed to matter for living.
4. **U3d.** At most one living world in five clumps twice as much as its twin.
5. **U3e.** Fewer than one living world in a hundred meets all five lines for a healthy world (branch M).

**The judging was tried first on made-up results** with these same worlds. Where only chance decided, nothing was confirmed in 40 tries. A planted difference of 0.3 in living was found in 19 of 20.

**What it cannot tell:** some settings only come together with others, so a difference may belong to the other one. What is confirmed here is only a hint. Then each drawn world must be played twice, with and without that value. And growth needs several sizes: that comes next, with the living worlds of this draw.

**Result, 28 December 2026.** 999 of the 1,000 worlds are played. One cannot start: it has too few tokens to pay for the links of its start.

1. **U3a. Held.** 499 live, 50%. 153 died out, 82 stopped changing, 72 grew too many links, and in 193 no piece had 50 agents at the end.
2. **U3b. Failed.** The largest confirmed difference does not come from one of the six parts, but from what happens to pieces that break off.
3. **U3c. Held.** 4 settings are confirmed.
4. **U3d. Held.** 71 of the 499 living worlds clump twice as much as their twin, 14%.
5. **U3e. Held.** One of 499 is healthy.

| confirmed for living | worlds that live | the others |
|---|---|---|
| the pieces that broke off are dropped (`Xc1`) | 59% | 24% |
| children get a share of any size (`B3`) | 38% | 61% |
| children are born after a win | 67% | 47% |
| children are born when there is enough for two | 63% | 47% |
| links lapse (`L8`) | 40% | 60% |
| an unused link is always cut | 32% | 55% |
| an unused link is cut only if its ends share a neighbour | 61% | 35% |

"The others" are all worlds that read the setting but have another value.

**For structure nothing is confirmed.** Four values seemed to matter in the first half, and none came back in the second. For kinds of lives one value is confirmed: where a child may begin with a single token, there are fewer kinds.

**Read once more on 28 December 2026,** when settings that had stood in two lists became one. For what lives nothing changed. For kinds of lives a second value is confirmed now: where agents keep nothing at home, there are more kinds. Nobody foresaw it, so it counts as a hint only.

**Read afterwards, not foreseen:**
- Without the rule about pieces many worlds fall to dust: in 203 of these 487 worlds at least 50 agents are left, 1,701 in the middle, but no piece has 50. This is the end that B5 and N7 found too. **Corrected on 28 December 2026.** Before, we said here that these worlds shrink, and that this is another end than dust. That was wrong: our reading "agents" counts only the largest piece.
- Clumping in one small world is mostly luck. In U2 two worlds with 4,096 tokens that differ only in their seed agree by 0.60, and 4 of 38 would pass as "growing" from one seed to the other. So "nothing confirmed" does not mean that nothing matters.

## U4. Which worlds get more structure when they are larger?
**Closest earlier experiments:** A1 and A3, which asked this of our own laws, and B5 for the first project's rules. New here: all mixtures, drawn by chance, and a group of worlds that did not seem to grow, played beside the others.

**Played** (`lab/bigger.py`):
- **First look.** All 499 living worlds of U3 once more with 16,384 tokens, 1,024 steps and the same seed. A world **seems to grow** if it clumps at least twice as much as its twin there, and at least 1.4 times as much over its twin as with 4,096 tokens. These are the marks of branch A.
- **Again.** Everything that seems to grow is played with three new seeds in both sizes. So are 40 of the other worlds, drawn by chance. A world **grows again** if the middle of its three new worlds meets the same marks. A world that does not live counts as 0.

The 40 others are needed because luck alone lets some worlds pass, as seen above.

**Seen before the prediction:** in U2, with 4,096 steps, the middle rise was 1.2, and 7 of 41 worlds seemed to grow.

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **U4a.** Of all living worlds, the middle one rises by less than 1.4 times.
2. **U4b.** 10% to 25% of the worlds seem to grow at the first look.
3. **U4c.** At most a third of these grow again.
4. **U4d.** Of the 40 others at most 4 grow.

**What it cannot tell:** whether growth goes on. Earlier claims fell because of short runs, few seeds and the start. So whatever grows again here gets six seeds, 4,096 steps and 65,536 tokens, and the charter asks that this size is predicted first.

**Result, 28 December 2026** (`lab/bigger.py`, all 1,249 worlds, 17 hours of computing):

| | worlds | grow again with three new seeds |
|---|---|---|
| seem to grow at the first look | 85 of 499, 17% | 46, 54% |
| 40 of the others, drawn by chance | 40 | 5, 13% |

1. **U4a. Held.** The middle world clumps 1.09 times as much over its twin when it is four times larger.
2. **U4b. Held.** 17% seem to grow at the first look.
3. **U4c. Failed.** 46 of 85 grow again, more than half. At most a third was foreseen.
4. **U4d. Failed.** 5 of the 40 others grow, and at most 4 were foreseen.

**What it means.** Most drawn worlds do not get more structured with size. But the first look tells much more than luck: 54% against 13%. If the 40 stand for all others, about one living world in five grows from 4,096 to 16,384 tokens. That is more than I thought. It is one step in size only, with young worlds, so it is **no claim of growth** yet.

**Read afterwards, not foreseen:**
- Not all of this is what we look for. Of the 51 worlds that grew twice, 14 have an agent that is linked with more than 5% of the others. 21 have no such hub, are awake and have at least 80% of their agents in loops.
- They are of all kinds. Every answer to what is contested is among them, and every kind of mind that was left among the living worlds.
- **Larger worlds hold no more kinds of lives.** In the 479 worlds that live in both sizes the middle rise is 1.04, and in those that grew twice it is 1.08. This was known for picked laws (tree M). Now it holds in the middle of worlds drawn from all settings.
- 3 of the 479 are healthy.

## U5. Does it matter whether unused links are cut?
**Closest earlier experiments:** M7 and M8, where never cutting made worlds near B2 healthy, and U3, where worlds with other rules for links were not played in pairs. New here: worlds drawn by chance, each played twice, and only this one rule differs.

**Played** (`lab/pairs.py`): 200 worlds with 4,096 tokens and 1,024 steps. Each is played once with unused links cut and once with no such cut, from the same start and with the same seed. If fewer than 80 live in both ways, 100 more are drawn.

**Left out by the draw:** 44 more worlds, 43 of them with free links. If links cost nothing and nobody cuts them, the engine asks for a price, and then two rules would differ. So this test says little about worlds with free links: 4 of the 200 have them.

**How it is read:** for nine readings, all worlds that live in both ways are put in order, from place 0 to place 1. A difference counts as **shown** if the mean shift is at least three times its own error. Who lives is compared by the worlds that live in one way only, with the same mark. The five lines of health are counted too, but not judged, because healthy worlds are too rare.

**Seen before the prediction:** in U3, 48% of the worlds that cut lived, and 55% of those that never cut. Their middle room over the twin was 1.50 and 1.45, their links for each agent 1.30 and 1.56, their share of agents in loops 0.51 and 0.64, their kinds of lives 13.8 and 12.9. One was healthy, and it never cut. But those worlds differed in other rules too.

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **U5a.** If never cut, agents have more links and more of them are in loops. Both are shown.
2. **U5b.** Room over the twin does not become larger: no gain is shown.
3. **U5c.** Kinds of lives become fewer, but the shift is smaller than 0.1.
4. **U5d.** Who lives does not hang on this rule: no difference is shown.
5. **U5e.** At most 3 of all 400 worlds are healthy.

**On the way, 28 December 2026:** of the first 200 pairs only 65 live in both ways. That is fewer than 80, so 100 more were drawn, as planned.

**What it cannot tell:** what happens in larger or older worlds, and which of the rules around B2 make "never cut" work there.

**Result, 28 December 2026** (`lab/pairs.py`, 600 worlds, 2.5 hours of computing). 134 of 300 worlds live if unused links are cut, 155 if they never are. 101 pairs live in both ways:

| | middle, cut | middle, never cut | shift of places | in its own errors |
|---|---|---|---|---|
| links for each agent | 1.13 | 1.34 | +0.12 | +5.7, shown |
| births, for each agent and step | 0.029 | 0.016 | −0.10 | −4.3, shown |
| clumping over the twin | 0.65 | 1.05 | +0.11 | +4.0, shown |
| share of agents in loops | 0.38 | 0.47 | +0.06 | +2.9 |
| largest hub | 0.04 | 0.07 | +0.06 | +2.1 |
| kinds of lives | 11.7 | 11.2 | −0.03 | −1.3 |
| room over the twin | 1.38 | 1.41 | −0.02 | −1.0 |

Inequality and the number of agents differ by less than 1.5 of their errors.

1. **U5a. Failed.** More links are shown. More agents in loops are not, by a hair: 2.9 errors, and 3 were asked for.
2. **U5b. Held.** Room does not become larger.
3. **U5c. Held.** Kinds of lives shift by −0.03. That is too little to be shown.
4. **U5d. Held.** 33 worlds live only if links are cut, and 54 only if never. That is 2.3 errors, so no difference is shown.
5. **U5e. Held.** One of 600 worlds is healthy. Its links are never cut.

**What it means.** The rule matters: worlds that never cut have more links and clump more, but fewer are born there. It is no recipe for health. What made worlds near B2 healthy in M7 and M8 does not work in worlds drawn by chance.

**Read afterwards, not foreseen: two rules hide behind the word "cut"** (`lab/pairs.py apart`). In 136 pairs every unused link is cut, also where the network breaks. In 164 pairs only those are cut whose two ends share neighbours. The two do opposite things:

| | pairs | live only if cut | live only if never cut | in its own errors |
|---|---|---|---|---|
| all unused links are cut | 136 | 11 | 48 | +4.8 |
| only those whose ends share neighbours | 164 | 22 | 6 | −3.0 |

So the strict cut kills many worlds, and the mild cut seems to save some. Together they look like no difference, and that is why U5d held. Where a world survives the strict cut it is much busier: 0.27 births for each agent and step, against 0.03. Only 31 such pairs live in both ways. As this was not foreseen, it is a hint and needs a test of its own.

## U6. The single rules of seven branches, asked together
**Closest earlier experiments:** C1, D1, F1 to F3, H1, P1 to P4, Q1, R1 to R3 and S1, which asked these questions of our own laws, mostly of laws that had been picked. New here: worlds drawn by chance from all settings, a new draw for each question, and each world played twice so that only one rule differs.

**Played** (`lab/singles.py`): 13 questions and one yardstick, 4,200 worlds with 4,096 tokens and 1,024 steps. The yardstick is the same world with another seed: it shows how often luck alone would look like a finding. A world is drawn again if the question means nothing in it, or if a second rule would have to change.

| branch | question | the two ways | pairs | drawn for them |
|---|---|---|---|---|
| U | the same world with another seed | a seed / another | 150 | 150 |
| C | does it matter whom a parent chooses for its child? | chosen / by chance, always with `child_links=chosen` | 150 | 670 |
| D | does it matter if the larger stake always wins? | larger / lottery | 150 | 276 |
| D | does it matter which small game is played on a link? | game 8 / game 20, always with `contested=moves` | 150 | 150 |
| F | does it matter if a mind can do more than one thing? | fixed / remembers | 150 | 195 |
| H | what do two trades change? | one / two, always with `contested=food` | 150 | 151 |
| P | what does death of old age change? | never / at 100 | 150 | 382 |
| P | what do two parents change? | one / two | 150 | 168 |
| P | what if a coalition counts heads? | tokens / heads, always with `winner=coalition` | 150 | 262 |
| Q | do minds that can grow make other worlds? | remembers / can grow | 150 | 702 |
| R | what if food comes up at 8 places only? | everywhere / 8 springs, always with `contested=food` | 150 | 159 |
| R | what if links grow wider with use? | no veins / veins, always with `contested=food` | 150 | 151 |
| S | does it matter how the first network looks? | thin ring / mixed ring | 150 | 150 |
| S | does it matter if births come before the contest? | contest / births | 150 | 183 |

**How it is read:** as U5. Of the pairs that live in both ways, nine readings are compared by their places from 0 to 1. A difference is **shown** if the mean shift is at least three times its own error. Who lives is compared with the same mark.

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **U6a.** The yardstick shows at most one difference.
2. **U6b.** (C) It is not shown that it matters whom a parent chooses.
3. **U6c.** (D) The lottery makes tokens more equal, and this is shown. Which small game is played shows nothing.
4. **U6d.** (F, Q) A mind that remembers makes other worlds than one with a fixed move, in at least one reading. Minds that can grow show nothing.
5. **U6e.** (H) Two trades do not bring more kinds of lives.
6. **U6f.** (P) Death of old age brings more births, and this is shown. Two parents show nothing. If a coalition counts heads, tokens are more equal, and this is shown.
7. **U6g.** (R) With 8 springs there are more births, and this is shown. Veins show nothing.
8. **U6h.** (S) The first network shows no difference in clumping, room or share in loops. The order of births and contest shows nothing.

**What it cannot tell:** each question has few pairs, so only clear differences can be seen: "nothing shown" does not mean "no effect". Growth with size is not asked, since all worlds are small. And one form of each rule stands for all its forms, such as 8 springs for any number.

**Result, 28 December 2026.** All 4,200 worlds are played (`lab/singles.py`, and with the name of a question all of its readings). "Live" counts the worlds that live, of 150 each. Behind each difference stands how many of its own errors it measures. The mark is 3.

| branch | first way / second way | live | what the second way shows |
|---|---|---|---|
| U | a seed / another | 75 / 68 | nothing |
| C | a parent chooses / chance does | 94 / 97 | nothing |
| D | larger stake / lottery | 72 / 87 | more worlds live (+3.1) |
| D | game 8 / game 20 | 77 / 78 | fewer kinds of lives (−5.2), fewer births (−5.1) |
| F | fixed mind / one that remembers | 78 / 73 | nothing |
| H | one trade / two | 76 / 73 | fewer agents (−4.7), less equal (+3.2) |
| P | no old age / death at 100 | 81 / 64 | more births (+7.3), fewer worlds live (−3.3), smaller hubs (−3.0) |
| P | one parent / two | 74 / 78 | nothing |
| P | a coalition counts tokens / heads | 74 / 94 | more worlds live (+3.5), more equal (−3.4) |
| Q | remembers / can grow | 83 / 80 | nothing |
| R | food everywhere / 8 springs | 85 / 52 | fewer agents (−7.8), larger hubs (+6.5), fewer worlds live (−5.4) |
| R | no veins / veins | 77 / 83 | nothing |
| S | thin ring / mixed ring | 73 / 82 | less room (−3.1) |
| S | contest first / births first | 78 / 68 | nothing |

1. **U6a. Held.** The yardstick shows nothing.
2. **U6b. Held.** Chosen links show nothing in 90 pairs that live in both ways.
3. **U6c. Failed.** The lottery does not make tokens more equal: the shift is +0.01. And the small game does matter.
4. **U6d. Failed in its first half.** A mind that remembers shows no difference to a fixed one. The nearest is more births, with 2.4 errors. The second half held: minds that can grow show nothing.
5. **U6e. Held.** Two trades do not show more kinds of lives, but only by a hair: 2.9 errors, and 3 were asked for.
6. **U6f. Held.** Old age brings more births, two parents show nothing, and counting heads makes tokens more equal.
7. **U6g. Failed in its first half.** With 8 springs more births are not shown (2.0 errors). The second half held: veins show nothing.
8. **U6h. Failed in its first half.** On the mixed ring there is less room, so that is a difference. Clumping and loops show none. The second half held: the order of births and contest shows nothing.

**What it means.**
- **Of 13 questions 7 show a difference.** Four differences are far beyond the mark: old age, 8 springs, two trades and the small game. Seven others lie between 3.0 and 3.5 errors. We made 140 comparisons, so one of these seven may be luck.
- **A small game needs moves that can lose.** Game 8 is rock, paper, scissors: every move can lose. Game 20 has four moves, and two of them never lose. There fewer children are born, and there are fewer kinds of lives. We think that minds settle on a safe move and then nothing is won any more. This was not tested. Branch D had not seen the difference, in one law.
- **Old age keeps a world awake and kills some.** In the middle 54 are born for 1,000 agents in a step, and 12 without old age. But 22 worlds live only without it, and 5 only with it.
- **Springs alone starve small worlds.** The middle world shrinks from 543 agents to 154. This is as in R1. There veins made up for it, but here nobody played both together.
- **No rule makes worlds healthy.** Of 4,200 worlds 3 are healthy, each in another question.

## U7. Five looks at the same worlds: groups, left over or made, critical points, from afar, space
**Closest earlier experiments:** G1 and G2, J1 and J2, K1, L1 and T6. They looked at our own laws, mostly at laws that grow. New here: worlds drawn by chance from all settings, and the same worlds for all five questions. The engine had to learn to follow groups and to deal out links in worlds of every mixture. Older worlds read as before.

**Played** (`lab/remaining.py`): 120 worlds, drawn by chance from the 479 that live in U3 and also with 16,384 tokens in U4. Each has 16,384 tokens and 1,024 steps. The marks are those of the old branches:
- **J, left over or made:** the links are dealt out again, and the world plays 1,024 steps more. The same world is also left alone. Asked are worlds that clump more than their twin and keep at least half of that when left alone. The structure is **made again** if half of it or more comes back, and **left over** if less than a quarter does.
- **G, groups:** every dense group is followed for 512 steps. A world has **groups that outlive their members** if that holds for at least a tenth of all looks at groups, and there are more than twice as many groups as by chance. Asked are worlds in which half of the agents were replaced.
- **L, from afar:** neighbours are merged into one agent, again and again. A world **looks the same** if the links for each agent drift by at most 0.1.
- **T, space:** the core of the network is read. It is a space of three dimensions if it has 300 agents or more, room and walk are within a half of 3, and it holds when 30% of its links are torn.
- **K, critical points:** no new world. All 479 are read with 4,096 and with 16,384 tokens. Signs are pieces that break off and are at least 1.5 times as large in the larger world, and regions that differ at least 1.2 times as much there.

**Prediction, written on 28 December 2026 before these worlds were played.** Nothing of K was read in U4 before. The program was tried on six worlds that are not in the draw.
1. **U7a.** (J) In at least half of the worlds that can be asked, the structure is made again.
2. **U7b.** (G) At most 3 worlds have groups that outlive their members.
3. **U7c.** (L) Fewer than a quarter of the networks look the same from afar. More than half drift at least 0.1 less than their twins.
4. **U7d.** (T) No world has a core of three dimensions.
5. **U7e.** (K) At most 1 world in 20 shows both signs.

**What it cannot tell:** 1,024 steps are short, so slow worlds may still be filling up when their links are dealt out. Many networks are too small to be merged often. And K has only two sizes here, where K1 had three.

**Result, 28 December 2026** (all 480 parts, 21 hours of computing):

1. **U7a. Held.** 36 of the 120 worlds clump enough to ask, and 23 of these keep it when left alone. In 13 of the 23 the structure is made again, in 6 it was left over, and 4 lie between.
2. **U7b. Held.** Not one world has groups that outlive their members. In 75 worlds half of the agents were replaced, and 34 of these have dense groups, nearly always far more than by chance.
3. **U7c. Failed** in its first half. 51 of 78 networks look the same from afar, and fewer than a quarter were foreseen. The second half held: 65 of 78 drift less than their twins.
4. **U7d. Failed.** One world has a core of three dimensions by our marks. It does not hold up, see below.
5. **U7e. Held.** 8 of 479 worlds show both signs of a critical point, 1.7%.

**What it means.** Four of the five old answers also hold in worlds drawn by chance: groups are passing knots, signs of a critical point are rare, much of the structure is made again, and none of these worlds was shown to be a space.

**Read afterwards, not foreseen:**
- **Most networks that look the same are trees.** A tree stays a tree when it is merged, so that says little. 25 of the 51 are trees after one merging, and 11 nearly are. But of the 41 others 15 look the same too, and none of their twins does.
- **Structure can be alive with fights.** It is made again in 12 of 20 drawn worlds with fights. In our own laws that was so in three of eight. Only 3 drawn worlds without fights could be asked, too few to compare.
- **Births may be what repairs.** Where children are born (at least 1 for 1,000 agents and step), the structure comes back in 12 of 18 worlds, else in 1 of 5. That is few, so it is a hint.
- **The world with three dimensions** was played with six new seeds (`lab/remaining.py three`). Two of them pass again, and none of its random twins does. But no more than 1 agent in 100 of its core sits in a clean surface, and none in a clean space. And its network is so small, about six steps between two agents, that dimensions can hardly be told. So it is not shown to be a space.

## U8. Do the worlds that grew twice go on?
**Closest earlier experiments:** U4, which found them, and A1 to A3, where of ten growing laws two were left after longer runs, new seeds and another start. New here: they come from a draw over all settings.

**Played** (`lab/grown.py`): all 51 worlds that grew twice in U4, none left out, and 10 of the 35 that were played beside them and did not, drawn by chance. Each with 16,384 and with 65,536 tokens, six new seeds, 4,096 steps: 732 worlds.

**A world goes on growing** if the middle of its six large worlds clumps at least twice as much as its twin, and at least 1.4 times as much over its twin as with 16,384 tokens. A world that does not live counts as 0.

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **U8a.** At most 20 of the 51 go on growing.
2. **U8b.** At least 5 of them do.
3. **U8c.** At most 8 go on growing without a hub (nobody linked with more than 5% of the others), awake (at least 1 birth for 1,000 agents and step) and with 80% of the agents in loops.
4. **U8d.** Of the 10 others at most 2 go on.
5. **U8e.** Kinds of lives do not grow: among the worlds that live in both sizes, the middle rise is less than 1.2.

**What it cannot tell:** whether growth goes on without limit. A world that passes must have its next size foreseen, 262,144 tokens, before we claim it.

**Result, 2 January 2027** (all 732 worlds, 122 hours of computing). It is the last run of the old engine.

| | played | live in both sizes | go on growing | of these without a hub, awake and full of loops |
|---|---|---|---|---|
| grew twice in U4 | 51 | 45 | 23 | 12 |
| the others | 10 | 9 | 2 | 0 |

1. **U8a. Failed.** 23 of the 51 go on growing, not at most 20.
2. **U8b. Held.**
3. **U8c. Failed.** 12 go on without a hub, awake and full of loops, not at most 8.
4. **U8d. Held.** 2 of the 10 others go on.
5. **U8e. Held.** With four times the tokens there are 1.02 times as many kinds of lives in the middle.

**What it means.** Growing structure is less rare than we thought. Nearly half of the worlds that grew in U4 grow on from 16,384 to 65,536 tokens, with new seeds and longer runs. The 12 good ones stand on many different rules. In the strongest the clumping goes from 21 to 49 times its random twin. But the kinds of lives stay as many as before, also here. So more room gives more structure, and hardly ever more ways to live.

**With care:** 23 of 51 against 2 of 10 looks like a clear difference, but chance alone gives one as large in about one of eight draws. So it is not shown that growth in U4 foretells more growth. And no next size was foreseen here, so we do not claim that growth goes on without limit. V1 and U19 ask that on the new engine.

## U9. Cut every unused link, only the safe ones, or none?
**Closest earlier experiment:** U5, which played each world with and without cuts. Read afterwards, it looked as if two rules hide behind the word "cut": strict cuts kill many worlds, and mild ones save some. But strict and mild cuts were never played in the same world. The worlds with strict cuts may have been others in more than that. New here: new worlds, and each is played in all ways.

**Three ways:**
- **strict:** every unused link is cut, also where the network breaks there.
- **mild:** an unused link is cut only if its two ends share a neighbour. So no cut breaks the network.
- **never:** no link is cut because nobody uses it.

**Played** (`lab/cuts.py`): 400 worlds, drawn by chance as in U3, 996 runs with 4,096 tokens and 1,024 steps. All are played strict and mild. Only 196 are played without cuts too: in the 204 others links cost nothing, and there something must cut them. Within one draw the start, the seed and all other rules are the same.

**How it is read:** as U5, for each two of the three ways. A difference is **shown** if it measures at least three of its own errors. All is read once for all worlds, once for the 213 in which pieces that break off die, and once for the 187 in which they live on.

**Prediction, written on 28 December 2026 before these worlds were played.** The program was tried on 24 other worlds for 60 steps. The predictions were written before that and not changed after it.
1. **U9a.** More worlds live with mild cuts than with strict ones, and this is shown.
2. **U9b.** More worlds live without cuts than with strict ones, and this is shown.
3. **U9c.** Strict cuts kill because pieces that break off die. Where they die, more worlds live with mild cuts than with strict ones, and this is shown. Where they live on, no such difference is shown.
4. **U9d.** Mild cuts are not worse than none: it is not shown that more worlds live without cuts than with mild ones.
5. **U9e.** Strict cuts keep worlds awake: where a world lives with both, there are more births with strict cuts than with mild ones, and this is shown.
6. **U9f.** At most 5 of the 996 runs end healthy.

**What it cannot tell:** only worlds are asked in which the cutting of links has settings of its own (`links=lapse`), about half of all. "Mild" stands for one shared neighbour, not for two or three. And a world with 50 agents in many small pieces counts as living. (This last sentence was wrong. Only the largest piece counts.)

**Result, 28 December 2026** (all 996 worlds, 3.3 hours of computing):

| worlds that live | strict | mild | never | mild against strict, in its own errors |
|---|---|---|---|---|
| all 400 | 117 | 259 | | +11.0, shown |
| the 196 that also exist without cuts | 52 | 121 | 93 | |
| the 213 in which broken-off pieces die | 108 | 156 | | +5.7, shown |
| the 187 in which they live on | 9 | 103 | | +9.6, shown |

1. **U9a. Held.** 154 worlds live only with mild cuts, 12 only with strict ones.
2. **U9b. Held.** 60 worlds live only without cuts, 19 only with strict ones: 4.6 errors.
3. **U9c. Failed.** Strict cuts do not only kill where broken-off pieces die. Where these live on, the harm is even larger.
4. **U9d. Held.** Mild cuts are not worse than none. They are better, and this is shown: 32 worlds live only with mild cuts, 4 only without any (4.7 errors). Without cuts 31 of 196 worlds end with too many links, with mild cuts 6.
5. **U9e. Held.** Where a world lives with both, 0.155 children are born for each agent and step with strict cuts, and 0.034 with mild ones: 8.5 errors.
6. **U9f. Held.** One of the 996 is healthy, with mild cuts.

**What it means.** The strict cut breaks the network, whatever happens to the pieces afterwards. Where they die, the whole world often dies out. Where they live on, it falls to dust: in 161 of 187 worlds many agents are left, 2,405 in the middle, but nearly all stand alone or in tiny pieces. So a rule that spares the links which hold the network together keeps more than twice as many worlds alive. Agents can follow it by themselves: they only have to know whether they share a neighbour.

**But life with mild cuts is quieter,** also shown: fewer births, tokens more equal, no large hubs, and only 35% of the agents in loops, against 56% with strict cuts and 64% without any (the last in other worlds). We think that this is because links between common neighbours are the first to go, and they are what makes small loops. That was not tested.

**Read afterwards, not foreseen:** without cuts, worlds clump more than with mild ones (6.1 errors). So each of the three has its price: strict cuts cost life, mild ones loops, and none lets some worlds drown in links.

## The next line of experiments
Planned on 28 December 2026. The lab plays them by itself, the short ones first: U7, U9, U12, U13, U14, U11, U10, U8. U8 comes last because it takes longer than all others together, and none of them needs its result. All worlds are drawn as in U3. Differences are read as in U5: **shown** means at least three of its own errors. The reading was tried on made-up results: where only chance decided, nothing was shown, and planted differences were found.

## U10. Can a larger world hold more kinds of lives?
**Closest earlier experiments:** U4, where the middle world held no more kinds of lives when larger, and M8. New here: we ask for the exceptions. In U4, 78 of the 479 worlds that lived in both sizes held at least 1.4 times as many kinds with 16,384 tokens as with 4,096. That may be luck.

**Played** (`lab/later.py`): these 78 and 40 of the other 401, drawn by chance, in both sizes with three new seeds, 1,024 steps: 708 worlds. A world **rises again** if the middle of its three large worlds holds at least 1.4 times as many kinds as the middle of its three small ones.

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **U10a.** Between 16 and 35 of the 78 rise again.
2. **U10b.** At most 4 of the 40 others do.
3. **U10c.** Among the 78, the middle rise is between 1.1 and 1.3.

**What it cannot tell:** whether it goes on. One step in size is no claim. What rises again must be played larger, with its size foreseen.

**Result, 29 December 2026** (all 708 worlds, 7.4 hours of computing):

| | worlds | live in both sizes | rise again | the middle rise |
|---|---|---|---|---|
| rose in U4 | 78 | 64 | 22, 28% | 1.25 |
| others, drawn by chance | 40 | 38 | 3, 8% | 1.02 |

1. **U10a. Held.** 22 of the 78 rise again.
2. **U10b. Held.** 3 of the 40 others do.
3. **U10c. Held.** The middle rise of the 78 is 1.25.

**Read afterwards: is it real, or only better counted?** Two traps were looked at.
- **Few agents show too few kinds.** Many small worlds have only 100 to 300 agents. So we drew as many agents from each large world as its small one has, and counted again (`lab/later.py fair U10`). 17 of the 22 still hold at least 1.4 times as many kinds, and all 3 of the others.
- **A world may still be filling up.** Where the number of founders is fixed, a larger world begins emptier. Of those that live in both sizes, 11 of 37 with fixed founders still rise after the fair count, and 9 of 65 whose founders grow with the world. So this explains a part, but not all.

**What it means.** In most worlds variety does not grow, as we said before. But a few drawn worlds hold clearly more kinds of lives when they are four times larger, also with new seeds and a fair count. This is the **first sign of it in this project, and no claim:** it is one step in size, in worlds of 1,024 steps. These 20 must be played larger and longer, and the next size must be foreseen.

## U11. What does a world lose without the rule that sees the whole network?
**Closest earlier experiments:** B5, where the first project's own world fell to dust without it, and tree I, which looked for local rules that grow. U3 found this rule to be the strongest for living, but only by comparing different worlds. New here: the same drawn world with and without it, and with a local rule in its place.

**Three ways:**
- **whole view:** only the largest piece of the network lives on. To know it, somebody must see everything.
- **nothing:** pieces that break off live on.
- **join hands:** they live on too, but when an agent dies, its neighbours are linked in a ring round the gap. So no death can break the network. Every agent can do this by itself.

**Played** (`lab/later.py`): 160 worlds in which links vanish with the dead, three ways, with 4,096 and 16,384 tokens, 1,024 steps: 960 worlds. A world **seems to grow** by the marks of U4.

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **U11a.** With 16,384 tokens more worlds live with the whole view than with nothing, and this is shown.
2. **U11b.** More worlds live with joined hands than with nothing, and this is shown.
3. **U11c.** Between joined hands and the whole view no difference in living is shown.
4. **U11d.** At least 8 of the 160 seem to grow with joined hands. So growth does not need the whole view.

**What it cannot tell:** links that are cut can still break the network, in all three ways. There is one seed for each world, so "seems to grow" is only a hint.

**Corrected on 28 December 2026, before these worlds were played:** here stood that many small pieces count as living. That was wrong. Only the largest piece counts, and it needs 50 agents. The predictions are unchanged.

**Result, 29 December 2026** (all 960 worlds, 11.8 hours of computing). Of 160 worlds:

| | whole view | joined hands | nothing |
|---|---|---|---|
| live with 4,096 tokens | 97 | 68 | 42 |
| live with 16,384 tokens | 105 | 76 | 49 |
| seem to grow | 30 | 13 | 7 |

1. **U11a. Held.** With 16,384 tokens 63 worlds live only with the whole view, and 7 only with nothing: 6.7 errors.
2. **U11b. Held.** 34 live only with joined hands, 7 only with nothing: 4.2 errors.
3. **U11c. Failed.** The whole view is better than joined hands, and this is shown: 35 against 6, 4.5 errors.
4. **U11d. Held.** 13 worlds seem to grow with joined hands. But with the whole view more do: 23 only there, 6 only with joined hands (3.2 errors).

**What it means.** The rule that sees everything helps a drawn world more than any other we tried. Joined hands are a local rule that does part of the same. Where a world lives both ways, joined hands leave about as many agents, but more links, larger hubs and much less room. Without either rule the largest piece is six times smaller.

**Read afterwards, not foreseen: joined hands may be enough if no cut breaks the network.** Joined hands only mend what a death tears. So the worlds were split by how their links are cut:

| live with 16,384 tokens | worlds | whole view | joined hands | nothing |
|---|---|---|---|---|
| every unused link is cut | 47 | 26 | 5 | 3 |
| no strict cuts | 113 | 79 | 71 | 46 |

In the second group the whole view is ahead by 1.9 errors only, which is not shown, and with joined hands 7 worlds fall to dust, with nothing 47. So two rules together, joined hands and no strict cuts, may do for life what the whole view does, and agents can follow both by themselves. For growth it looks weaker: 13 of these worlds seem to grow, against 23. This is a hint and needs new worlds.

Four of the 960 are healthy: one with the whole view, and three with joined hands, two of which are one world in both sizes.

## U12. Can we tell from the rules alone what becomes of a world?
**Closest earlier experiments:** E1 to E8, which forecast loops in our own laws only. The charter asks for it: predict from the rules alone. New here: all settings, and four forecasts for each of 400 new worlds, written down before they are played.

**How the forecast is made** (`lab/fate.py`): it learned from 5,799 drawn worlds of U3, U5 and U6. Each answer a world gives has one number, and each two answers of the six large questions have one more. They are added up. On old worlds that it had not seen, this put so many pairs of worlds in the right order (chance gives 50%):

| | right order |
|---|---|
| who lives | 80% |
| births | 75% |
| kinds of lives | 67% |
| clumping over the twin | 64% |

**Played:** 400 new worlds, 4,096 tokens, 1,024 steps. The forecasts stand in `notebook/data/fresh-fate-chosen.json`. It says that 221 live.

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **U12a.** For who lives, at least 75% of the pairs are in the right order.
2. **U12b.** At least 68% of the worlds are told right as living or not.
3. **U12c.** For births at least 70% of the pairs are in the right order.
4. **U12d.** Structure stays the hardest: for clumping, less than 68%.

**What it cannot tell:** why a rule helps. And two worlds with the same rules differ by luck, so no forecast can reach 100%.

**Result, 28 December 2026** (all 400 worlds, 1.6 hours of computing):

| | right order, foreseen from old worlds | right order in the new worlds | so good is another seed of the same world |
|---|---|---|---|
| who lives | 80% | 77% (73 to 82) | 90% |
| births | 75% | 75% (72 to 78) | 90% |
| kinds of lives | 67% | 71% (67 to 74) | 85% |
| clumping over the twin | 64% | 67% (63 to 71) | 74% |

The numbers in brackets hold in 95 of 100 cases. The last column was read afterwards, from the 150 worlds that U6 played with two seeds.

1. **U12a. Held.** 77% of the pairs are in the right order for who lives.
2. **U12b. Held.** 283 of 400 worlds, 71%, are told right as living or not. Always saying the same would be right for 53%.
3. **U12c. Held.** 75% for births.
4. **U12d. Held.** 67% for clumping, the least of the four.

**What it means.** Much of what becomes of a world can be told from its rules, without playing it. The forecast also knows how sure it is: where it said that at most one world in five lives, 10% did, and where it said at least four in five, 79% did.

**Read afterwards, not foreseen** (`lab/fate.py few`):
- **Fate is mostly in the rules, not in luck.** The same world with another seed meets the same end in 90% of all cases. The forecast tells 71% right. So it finds about half of what could be known, and the rest must lie in how rules act together.
- **Four settings do most of it.** Whether an unused link is cut only when that is safe, when a child is born, what happens to the links of the dead, and whether only the largest piece lives on: these alone give 71% of the pairs. All settings together give 77%.
- **Clumping in small worlds is much luck.** Another seed gives only 74%, so the forecast with 67% is not far from what is possible at this size. This says nothing about growth.

## U13. Three questions that U6 left open
**Closest earlier experiment:** U6. Each question has 150 drawn worlds, played in two ways (`lab/later.py`), 900 worlds in all.

- **land** (R): springs alone starve worlds and veins alone show nothing. In our own laws both together woke worlds up. So here: 8 springs with veins, against even land without them.
- **safe moves** (D): are moves that never lose the reason why some games are quiet? Each world gets one of the 7 games with four moves that can all lose, and one of the 34 in which some move never loses, both drawn by chance.
- **net** (F): do worlds live longer if a mind is a small net, and not a list of answers?

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **U13a.** Fewer worlds live with springs and veins than on even land, and this is shown.
2. **U13b.** Where both live, no difference in births is shown for springs and veins. So the finding of tree R does not hold for all settings.
3. **U13c.** With a safe move there are fewer births, and this is shown.
4. **U13d.** With a safe move there are fewer kinds of lives, and this is shown.
5. **U13e.** No difference in living is shown between list and net.

**Result, 28 December 2026** (all 900 worlds, 1.5 hours of computing). Of the 150 worlds of each question so many live, and so much is shown where both live, in its own errors:

| | live | shown |
|---|---|---|
| springs with veins, against even land | 86 against 88 | births +5.0, kinds of lives +3.3, largest hub +5.4 |
| one move never loses, against all can lose | 74 against 75 | births −3.1, kinds of lives −3.1 |
| small net, against a list of answers | 73 against 78 | kinds of lives −3.1 |

1. **U13a. Failed.** Springs with veins do not kill: 9 worlds live only on even land, 7 only with springs and veins.
2. **U13b. Failed.** They bring more births, and this is shown. So the finding of tree R does hold over all settings.
3. **U13c. Held.** With a safe move there are fewer births.
4. **U13d. Held.** With a safe move there are fewer kinds of lives.
5. **U13e. Held.** 12 worlds live only with a list, 7 only with a net: 1.1 errors.

**What it means.** Springs alone starve worlds (U6), but veins make up for it, and then worlds are busier and hold more kinds of lives: 19.7 in the middle, against 16.6. The price is larger hubs. And a safe move makes a world quieter, as we thought in U6: who has found it can no longer be beaten.

**Read afterwards, not foreseen:** a game with a safe move also has fewer pairs of moves in which somebody wins at all, 3.8 of 6 against 5.2. That is not the reason. In the 36 worlds where both games are nearly alike in this, the safe move still brings fewer births (4.0 errors) and fewer kinds of lives (3.6 errors).

## U14. Do minds that change make worlds alike?
**Closest earlier experiments:** N2 and S9. In the first project's program, worlds with changing brains came out more alike than worlds whose brains never change. In our own law this did not come back. New here: all settings.

**Played** (`lab/later.py`): 120 drawn worlds, with minds that change at the usual rate and with minds that never do, four seeds each: 960 worlds, 4,096 tokens, 1,024 steps. Read is how far the four worlds with the same rules lie apart, in six readings. A world counts if at least three of its four seeds live in both ways.

**Prediction, written on 28 December 2026 before these worlds were played:**
1. **U14a.** In none of the six readings is it shown that changing minds make worlds more alike.
2. **U14b.** No difference in living is shown.

**What it cannot tell:** 1,024 steps may be too few for minds to become good at something.

**Result, 28 December 2026** (all 960 worlds, 1.9 hours of computing). In 48 of the 120 draws at least three of four seeds live in both ways. So far do worlds with the same rules lie apart, in places from 0 to 1:

| | minds never change | minds change | in its own errors |
|---|---|---|---|
| inequality | 0.112 | 0.068 | −2.99 |
| kinds of lives | 0.117 | 0.092 | −1.95 |
| agents | 0.094 | 0.069 | −1.93 |
| births | 0.070 | 0.055 | −1.34 |
| clumping over the twin | 0.100 | 0.085 | −1.18 |
| links for each agent | 0.059 | 0.060 | +0.19 |

1. **U14a. Held,** but by a hair. No reading reaches three errors. Inequality comes to 2.99.
2. **U14b. Held.** 237 of 480 worlds live without change and 228 with it: 1.1 errors.

**What it means.** *Not shown within the budget,* and that is not the same as no effect. Only 48 draws could be read, and five of the six readings lean the way the first project saw it.

**Read afterwards, not foreseen:** with all six readings in one, worlds with changing minds are closer together in 34 of 48 draws (2.6 errors). Where the mind is a brain, it is 15 of 18 (2.5 errors), with small minds 19 of 30 (1.2 errors). The first project had brains too. So this is a hint that needs a test of its own, with brains only and more draws.

## U15. Does variety go on growing?
**Closest earlier experiments:** U10, which found 20 worlds with clearly more kinds of lives when four times larger, and M8, where variety did not grow in three healthy worlds near B2. New here: a third size, worlds four times older, six new seeds, and a fair count in every step.

**Played** (`lab/later.py`): these 20, and 10 drawn by chance from the worlds of U10 that lived in both sizes and did not rise. Each with 4,096, 16,384 and 65,536 tokens, 4,096 steps, six seeds: 540 worlds. It is played before the rest of U8, seed by seed.

**How it is read.** For each step in size, both sizes are counted among equally many agents: as many as the smallest living world of the two has. A world **rises** in a step if the middle of its six larger worlds holds at least 1.4 times as many kinds as the middle of its six smaller ones. Variety **goes on growing** if it rises in both steps. A world that does not live counts as 0. The reading was tried on made-up results: planted rises were found, and no others. The fair count makes a rise look smaller than it is: twice as many kinds came out as 1.5 to 1.7 times as many.

**Prediction, written on 29 December 2026 before these worlds were played:**
1. **U15a.** At least 10 of the 20 rise again from 4,096 to 16,384 tokens, now that they are older.
2. **U15b.** At least 2 and at most 8 of the 20 go on growing.
3. **U15c.** Of the 10 others at most 1 goes on growing.

**What it cannot tell:** whether variety grows without limit. The kinds of lives are made of tokens, links and age only, each in doublings, so there is room for a few hundred of them at most. That is not yet open-ended evolution. What goes on here must have its next size foreseen, 262,144 tokens, before we claim it.

**Result, 30 December 2026** (all 540 worlds, 57.5 hours of computing, `lab/later.py U15`):

| | worlds | rise from 4,096 to 16,384 | from 16,384 to 65,536 | in both | the middle rise, first and second step |
|---|---|---|---|---|---|
| rose in U10 | 20 | 7 | 3 | 0 | 1.30 and 1.15 |
| others | 10 | 2 | 2 | 1 | 1.06 and 1.02 |

1. **U15a. Wrong.** Only 7 of the 20 rise again, and 10 were foreseen.
2. **U15b. Wrong.** None of the 20 goes on growing.
3. **U15c. Held.** One of the 10 others rises in both steps. It holds only 5 kinds of lives at the end, and its largest hub is linked with 4 of 10 agents. One in ten may be luck.

**One choice matters here.** Four of the 20 mostly die with 4,096 tokens, so their middle is 0. The reading does not count a rise from nothing, and this was fixed before the runs. But the text above does not say so. If a rise from nothing counted, 11 of the 20 would rise in the first step, and U15a would have held. Two would rise in both, and U15b would have held at its lowest edge. These worlds show that larger ones live more easily, not that a living world holds more kinds of lives when larger.

**What it means.** That variety goes on growing is *not shown within the budget*. The first sign from U10 fades: 65,536 tokens hold about 1.15 times as many kinds as 16,384 in the middle of the 20 worlds.

**Read afterwards, not foreseen:** 7 of the 20 rise by more than a tenth in both steps, and 1 of the 10 others. So variety may still grow slowly in some worlds. The test was not made to see that.

## U16. A first look at the new engine
**Closest earlier experiments:** U3, which drew 1,000 worlds of the old engine and asked which settings decide, and U12, which told from the rules whether a world lives. New here: another engine. It has one language for all rules, more phases, and new laws such as gifts, tax and flow that the mind does not steer. A random world now answers nine large questions, and whether a phase is played at all is one of the answers. So nothing of U3 may be taken over, and nothing is.

**Played** (`lab/worlds.py`): 1,000 worlds drawn by chance, with 4,096 tokens and 1,024 steps. Brains have one hidden layer, else the set would mostly show how slow large brains are. Beside them stand the examples of the page World and the 17 worlds that the author marked as interesting, carried over from the old engine. These 20 are not drawn, so they count in no answer below.

**How it is read.** A world **lives** if it reaches step 1,024 with 50 agents or more in its largest piece. Its shape has **settled** if six numbers of its network changed by less than a tenth over at least two doublings of its age. **Lines** are the lines of code of the world as a Python program.

**Prediction, written on 30 December 2026 before these worlds were played:**
1. **U16a.** Between 250 and 450 of the 1,000 live. In U3 it was about half, but now a whole phase is often missing.
2. **U16b.** Of the nine large questions, the one about the gap that a death leaves parts the living from the dead most clearly.
3. **U16c.** Of those that live, at most 3 in 10 have settled at step 1,024.
4. **U16d.** Longer laws do not make richer worlds: among the living, lines of code and kinds of lives go together with a rank correlation below 0.2.

**What it cannot tell:** nothing about larger or older worlds, and nothing about large brains.

**Result, 30 December 2026** (all 1,020 worlds, `lab/first_look.py`):

1. **U16a. Wrong.** Only 176 of the 1,000 live, and at least 250 were foreseen. 564 died out, and 45 made more links than we can play. Of the 384 that reached the last step, 208 had fewer than 50 agents left in their largest piece.
2. **U16b. Held.** The gap parts the living from the dead most clearly, and it is the only one of the nine questions that says more than chance does. The other eight, also the kind of mind, stay below what chance alone gives in 1 of 100 cases.

   | What closes the gap of a dead one | Drawn | Live |
   |---|---|---|
   | nobody dies | 167 | 43% |
   | an heir that brings no strangers together | 164 | 17% |
   | all neighbours, in a chain | 161 | 16% |
   | those who would lose touch, in a ring | 160 | 13% |
   | the richest neighbour takes over | 180 | 11% |
   | nothing | 168 | 6% |

3. **U16c. Held.** 38 of the 176 living ones have settled, about 2 in 10. So most shapes in the Atlas are still changing at step 1,024.
4. **U16d. Wrong.** Longer laws do have more kinds of lives: the rank correlation is 0.47. A part of it is simple. Where nobody is born or dies, the law is short and lives are alike. Among the 97 living worlds with births and deaths it is 0.25, just above what chance gives (0.20).

**What it means.** A law thrown together by chance mostly falls apart in the new engine, more often than in the old one. The best single advice is to close the gap that a death leaves. The link between long laws and varied lives is weak, and we looked at the 97 worlds only after we saw the first number. So it is a hint, not a finding.

**A change on the same day.** After these worlds were played, minds got a say in every phase. No number changed its world, but for brains that had several layers of different sizes and passed on only positive numbers. No world of U16 was one of these.

## U17. The first look again, without rhythms
**Why again:** Two things changed on 30 December 2026. Every phase comes in every step now. In U16 each phase had a rhythm by chance (every step, or every 2nd, 3rd, 4th or 8th), and nearly all of its worlds had one, so they cannot be played any more. And each mechanic has its own order: all at once, or one after another.

**Closest earlier experiment:** U16, with the same way of drawing, the same size and the same number of steps. New here: no rhythms, ten questions about the order in place of one, minds that have a say in every phase, and agents that may send tokens to themselves.

**Played** (`lab/worlds.py first`): 1,000 new worlds drawn by chance, with 4,096 tokens and 1,024 steps. Beside them stand the examples and the worlds that the author marked. They count in no answer below. It is read as U16 was.

**Prediction, written on 30 December 2026 before these worlds were played:**
1. **U17a.** Between 130 and 260 of the 1,000 live. In U16 it was 176. Without rhythms deaths come in every step, but so do births.
2. **U17b.** The gap that a death leaves again tells most of the nine large questions, and open gaps again leave the fewest alive.
3. **U17c.** Of those that live, at most 3 in 10 have settled at step 1,024.
4. **U17d.** The hint of U16 holds: among living worlds with births and deaths, longer laws have more kinds of lives, more clearly than chance gives in 1 of 20 cases.
5. **U17e.** Whether a mechanic is played all at once or one after another does not decide whether a world lives. For none of the ten questions about the order do the two shares of living worlds differ by more than chance gives in 1 of 1,000 cases.

**What it cannot tell:** nothing about larger or older worlds, nothing about large brains, and not whether the order changes how a living world looks.

**Result, 1 January 2027** (`lab/first_look.py`). 996 of the 1,000 worlds were played. Four took more than ten minutes each and were given up.

1. **U17a. Right.** 162 live. 591 died out, 43 made more links than we can play, and 194 reached the last step but had fewer than 50 agents left in their largest piece.
2. **U17b. Half right.** The gap again tells most. But open gaps did not leave the fewest alive: 11% live with them, and 9% where the richest neighbour takes over.

   | What closes the gap of a dead one | Drawn | Live | Live in U16 |
   |---|---|---|---|
   | nobody dies | 139 | 37% | 43% |
   | those who would lose touch, in a ring | 124 | 23% | 13% |
   | the mind of a neighbour decides | 143 | 15% | not asked |
   | nothing | 150 | 11% | 6% |
   | all neighbours, in a chain | 151 | 11% | 16% |
   | an heir that brings no strangers together | 150 | 10% | 17% |
   | the richest neighbour takes over | 139 | 9% | 11% |

3. **U17c. Right.** 26 of 162 have settled, 16%.
4. **U17d. Wrong.** Among the 107 living worlds with births and deaths, longer laws do not have more kinds of lives: the rank correlation is 0.04, and chance gives up to 0.19. The hint of U16 is gone.
5. **U17e. Right.** For none of the ten questions about the order does it matter for life. The clearest of them is one that chance gives in 1 of 4 cases.

**A correction to U16.** Most of what the gap tells is only whether anybody dies at all. Among worlds with deaths it tells 12 thousandths of a bit, and chance alone gives 12 in 1 of 100 cases. The ways to close a gap also changed their places between the two draws. So the advice of U16, to close the gap that a death leaves, is not shown.

**What may show:** the best ways to begin a life are those the mind decides (25% live) or an agent with enough tokens (20%). Where the winner of a place has the child it is 12%, and without births 7%. That too is close to chance once the worlds without births are left out.

**What it means.** About one drawn world in six lives in the new engine, with rhythms or without. No single question decides it, apart from the plain ones: does anybody die, and is anybody born.

## The line of the new engine
Planned on 2 January 2027, when the author asked to do the experiments again on the new engine. **Everything before U16 was played on the old one.** None of it is taken over. Few runs answer many branches at once:

| Run | Asks again |
|---|---|
| U18, 5,000 drawn worlds | C, D, F, P, R, S (single rules), E (forecast), U3, and the first look of T |
| U19, 120 laws in three sizes | A, B, I (growth), M (variety), U2, U4, U10 |
| U20, links dealt out again | J |
| V1, 1,048,576 tokens | A, K and M once more, and a new question: can it be foreseen? |
| T19 and T20 | T, a space that lives |

**Not asked again yet:** G (groups that last), K and L in full (critical points, seen from afar), and H (two trades), which the new engine cannot play. Beauty (O) waits for the author's eye.

**What a larger world is.** In the new engine nearly all worlds that stay busy live on new tokens: 94 of the 102 in U17. If only the tokens at the start grow, such a world is not larger, because its food is not. So a larger world has more of all that belongs to the whole: tokens, new tokens in each step, springs and founders.

**A change after U17.** Since 2 January 2027 an agent of old age or bad luck stays alive if nobody around it can pay for closing its gap, where gaps must close without a trace. 122 of the 1,000 worlds of U17 have this rule and a price or a limit on links. They were played again for the Atlas. Two answers are new as well: who has the most links has a child, and a fair border or no child (see T19).

## U18. 5,000 worlds: which rules matter?
**Closest earlier experiments:** U3, U6, U12 and U13 on the old engine, U17 on the new one. U17 asked only the large questions, of 1,000 worlds. New here: all settings, five times as many worlds, and two halves, so that what stands out in the first is tested in the second.

**Played** (`lab/rules.py`): 5,000 worlds drawn by chance from all settings, with 4,096 tokens and 1,024 steps. Nets have one hidden layer. For each answer to each question, worlds with it are held against worlds with another answer. What stands out by three of its own errors in the first 2,500 worlds is **confirmed** if it points the same way by two errors in the others. Asked is whether a world lives, and of those that are awake eight numbers.

**Predictions, written on 2 January 2027 before these worlds were played:**
1. **U18a.** Between 13% and 20% of the worlds live. In U17 it was 16%.
2. **U18b.** Nothing about minds decides whether a world lives: not their kind, their size, their memory or their messages. (F)
3. **U18c.** The kind of game does not decide it either. (D)
4. **U18d.** With springs fewer worlds live than with other ways to get new tokens. Links that widen with use change nothing that is confirmed. (R)
5. **U18e.** A limit on age brings more births among the worlds that are awake. (P)
6. **U18f.** How a new neighbour is found and who must agree changes nothing that is confirmed but the number of links. (C)
7. **U18g.** From the rules alone a living world of the second half is told from a dead one in 75% to 88% of the pairs. (E)
8. **U18h.** At the first look at most 30 worlds have near three dimensions. None of them is a space in all of three larger worlds with new seeds. (T)

**Made larger on 2 January 2027, while it ran.** The author asked for 10,000 worlds instead of 5,000. At that time 4,235 were played, and nobody had looked at which rules stand out, but the share that lives had been seen. The predictions were made for 5,000 worlds, and with more worlds more rules can be confirmed. So they are judged on the first 5,000 alone, as written. The further 5,000 come from the same draw and are a fresh test: what stands out in all of the first 5,000 is asked again in them (`lab/rules.py fresh`).

**Before the run** the scripts were tried on 600 other worlds of only 64 steps, to find mistakes in them. The predictions were written before that and not changed.

**What it cannot tell:** nothing about larger or older worlds, and nothing about large brains. An answer that matters only beside one other answer is easily missed.

## U19. What becomes of a world that is 4 and 16 times larger?
**Closest earlier experiments:** U4, U8, U10 and U15 on the old engine. New here: the new engine, larger worlds as explained above, three sizes, and two starts for each law.

**Played** (`lab/larger.py`): 120 laws drawn by chance from those of U17 and U18 that are awake, with 4,096, 16,384 and 65,536 tokens, for 1,024 steps. Each size is played from two starts: links along a ring or links that lead anywhere. Earlier claims of growth fell because of the start, so **growth counts only if both starts show it.** A law grows if it clumps at least twice as much as its twin in the largest world, and 1.4 times more in each step of size.

**Predictions, written on 2 January 2027 before these worlds were played:**
1. **U19a.** At least 80 of the 120 laws live in all six worlds.
2. **U19b.** In the middle a law clumps less than 1.2 times as much over its twin in each step of size.
3. **U19c.** At most 8 laws grow from both starts.
4. **U19d.** Agents go in step with size: the middle rise lies between 3.8 and 4.2 in both steps.
5. **U19e.** Kinds of lives do not grow: the middle rise is below 1.1 in both steps, and at most 3 laws hold 1.2 times as many in each step from both starts.

**What it cannot tell:** whether growth goes on without limit. V1 plays some of these laws 64 and 256 times larger.

## U20. Is the structure made, or left over?
**Closest earlier experiments:** J1, J2 and the first part of U7. New here: the new engine and 200 worlds.

**Played** (`lab/remade.py`): 200 worlds drawn by chance from those of U17 and U18 that are awake, four times larger, for 1,024 steps. Then all links are dealt out again by chance, and the world plays 1,024 steps more. It is also left alone. The marks are those of U7.

**Predictions, written on 2 January 2027 before these worlds were played:**
1. **U20a.** Between 50 and 120 of the 200 worlds have enough structure to ask, and keep it when left alone.
2. **U20b.** In more than half of these the structure is made again. In U7 it was 13 of 23.
3. **U20c.** The hint of U7 holds: with at least 1 birth for 1,000 agents and step it is made again more often than with fewer.
