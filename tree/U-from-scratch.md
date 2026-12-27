---
id: U
title: Every question again, from scratch
status: open
choice: author
recommendation: follow
closest: F1, M6, S11
---
## Summary
- **Asked:** What do we find if every question is asked once more, over all settings of both projects, and nothing is taken over from the old answers?
- **Found:** Nothing yet. First comes what makes worlds slow. For the same number of agents, no setting costs as much time as large brains.
- **Open:** Everything. The old branches stay as they are, but as records: most of them searched only our own laws.
- **Stands:** Running. U1 asks whether large brains make other worlds than small ones. If not, small ones play from then on.

*Covers all up to U1. Updated on 27 December 2026.*

## Why
Since 27 December 2026 one engine plays every mixture of the rules of both projects. Before, most branches looked only at our own laws. A "we did not find it" there says nothing about the mixtures. The author asked for a new start of all branches, and from scratch, because old answers would lead us to the same places again.

## The rules of this round
1. **Worlds are drawn by chance, never picked from an older result.** Each of the six parts of a step follows either project with even chances, and then each rule of that project is as likely. Every second other setting is drawn anew, all values alike. The others have their usual value, that of the first project's oldest settings. We do not begin with B1, B2 or our favourites.
2. **One draw serves many questions.** The same worlds are measured for growth, health, groups and critical points. A question about one rule plays each drawn world twice, with and without it.
3. **Luck is measured too.** The same world with another seed says how far two worlds are apart by chance alone.
4. **What counts is written down before a run.** Old results are compared only when a new one is in.
5. **What looks good in one draw is played again** with new seeds, larger and longer, before we say so.

We cannot forget what we know. The predictions still come from somebody who has seen the old results. The draw and the marks do not.

## What each old branch searched

| Branches | Searched | Not searched |
|---|---|---|
| A, C, D, E, F, G, H, I, J, K, L, O, P, Q, R | our own laws | the first project's rules, and all mixtures |
| B, N | our own laws, then the first project's own rules | mixtures |
| M | our own laws up to M5, mixtures in M6 | M6 draws half of its settings around older worlds |
| S | both projects, each by itself | mixtures |
| T | rules outside our engine, and our own laws | the first project's rules, and all mixtures |

## The order
First what makes everything after it faster: large brains (U1), then how small a world may be and still tell the truth (U2). With small worlds we must be careful, since growth shows only in large ones.

Then the shared draw is measured for all questions that need no change of a rule: growth (A, B, E, I), left over or made (J), critical points (K), seen from afar (L), groups (G), health and variety (M), space (T).

Then the questions about a single rule. We let chance choose their order, so that no favourite comes first: two trades (H), springs and veins (R), minds that grow (Q), taking turns (S), links by choice (C), games (D), kinds of minds (F), old age, mixed minds and counted heads (P), the start (S). Beauty (O) needs the author and waits.

## What makes a world slow
`lab/cost.py` plays every setting beside two plain worlds and takes the computing time for one agent and one step.

- Five layers of 30 cells cost 3.1 times as much as one layer of 16. The first project's full brain (50, 45, 40, 35 and 30 cells) costs more still. Its world died too early to say how much.
- Our own small net costs an eighth of the brain with 16 cells.
- Tokens staked one by one cost 2.6 to 2.8 times as much, and a mind that changes in every child 2.1 times. In worlds with our net, rules that never cut a link cost up to 3 times as much, because there are more links.
- Nothing else costs more than double. The rest is the number of agents.

There is one world for each setting, so small differences are not to be trusted.

## U1. Do large brains make other worlds?
**Closest earlier experiments:** F1, which compared nets of two sizes under our own laws, and N7c, which played the raffle of the first project with a large and a small brain. New here: worlds of all mixtures, drawn by chance, and luck measured beside it.

**Played** (`lab/fresh.py`): 100 worlds that have brains, with 4,096 tokens and 1,024 steps. Each is played four ways: with the first project's full brain, with one layer of 16 cells, with that small brain and another seed, and with our own small net in place of a brain. Our net can play only 66 of the 100, because some rules ask what only a brain can answer.

**Read at the end:** agents, births, inequality, kinds of lives, links for each agent, share of agents in loops, how many neighbours are linked, and the steps between two agents. A world lives if it has 50 agents or more. For each reading all worlds are put in order, from place 0 to place 1. The **shift** is how much higher a world stands with the other brain. **Apart** is how far two ways to play a world lie from each other.

**The influence is big** if a shift is 0.1 or more in any reading, or if large and small are farther apart than two small ones by 0.05 or more, or if the numbers of living worlds differ by 10 or more. If none of this is so, small brains play from then on, and a few last checks use large ones. If fewer than 40 worlds live in all three ways, 100 more are drawn.

**Prediction, written on 27 December 2026 before these worlds were played:**
1. **U1a.** With large and with small brains, the numbers of living worlds differ by less than 10.
2. **U1b.** Between large and small brains no reading shifts by 0.1 or more.
3. **U1c.** Large and small are not farther apart than two small ones by 0.05 or more, in any reading.
4. **U1d.** Our own net is another matter: at least one reading shifts by 0.1 or more.

**After the first 100 worlds, 27 December 2026:** only 31 lived in all three ways, fewer than the 40 set above. So 100 more are drawn by the same rules, and the verdict waits for them.

**What it cannot tell:** whether large brains matter in larger worlds or after many more steps. So U2 looks at both.
