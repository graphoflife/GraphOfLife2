---
id: P
title: Rules that were missing
status: open
choice: author
recommendation: stop
closest: G-E14, G-E15, G-E17, S-E032, S-E039
---
## Summary
- **Asked:** What do the rules of the two older projects do that were still missing here?
- **Found:** Old age, mixed minds, infection and others change who thinks what and how often somebody is born, but not the shape of a world. One matters: if a coalition counts heads instead of tokens, nobody gets very rich, in 11 of the 12 laws where somebody did.
- **Open:** Whether such worlds are also busier. That held for six picked laws, not for laws drawn by chance.
- **Stands:** Finished. P2 was only like the first project's second baseline. Played with its own algorithm, the old findings came back almost to the number (N7). Searched our own laws only: tree U asks again.

*Covers all up to P4. Updated on 27 December 2026.*

## Question
Which rules of the two older projects are not here yet, and what do they do to a world?

## Why
**The author asked for it.** This project should replace the first Graph of Life and OEE-Sandbox. The notebook page "Every rule of the two older projects, and where it is now" lists all their rules. These were missing and are built now. Each is one letter at the end of an address:

| letter | rule | comes from |
|---|---|---|
| `Xa7` | **Old age.** In each step an agent dies with a chance of 1 in 2^7, and its neighbours share its tokens. | first Graph of Life (B2) |
| `Bm1` | **Two parents.** The mind of a child is mixed from its parent's and that of a neighbour of the parent. `Bm2`: of the richest neighbour. | first Graph of Life (E17 to E22) |
| `Bc10` | **A smallest child:** born with at least 10 tokens. | first Graph of Life (B2) |
| `Ci1.5k0.3` | **Home counts more.** Three tenths of the stakes stay at home, and there each token counts one and a half times. | first Graph of Life (B2) |
| `Cc3` | **Infection.** Who loses takes over the mind of the winner, with a chance of 1 in 2^3. | OEE-Sandbox (E032) |
| `Dw1` | **Heads count.** In a coalition everybody counts one, however little they stake, and so does the largest stake. Two who join take a place from anybody. (Built later on the same day, for P3.) | first Graph of Life (E66) |
| `Ml8` | **Living minds change,** with a chance of 1 in 2^8 in each step, not only when they are copied. | both (B1, S-E039) |

Minds that grow are in branch Q, springs and veins in branch R.

## P1. What does each rule do?
Six laws: three that were liked in the first round of the tournament (C3D0F0P1-B2H3-X1-L1K0, C1F1P1-B0H3-X0-L0K1, C4F2P0-B1H3-X0-L1K0) and three others that live long (C2D1F2P3-B0H3-X3-L0K0, C3D2F3P2-B2H2-X3-L3K2, C4F3P0-B0H4-X3-L0K0). Each is played as it is and with one more rule: 4,096 tokens, 32 founders, 4,096 steps, seeds 1 to 6. Two numbers differ if the middle values are a fifth apart and at most 5 of the 36 pairs point the other way, as in branch F.

**Closest earlier experiments:** G-E17 (mixed brains made richer worlds), S-E032 (genes that spread like an infection brought the most new types), S-E039 (living genomes that change doubled the new types). All of them were one world design. Here it is six laws.

**Prediction, written on 24 December 2026 before these worlds were played.** Each rule had been seen in one or two single worlds before, to check that it works.
- *Old age* raises the births in at least 4 of 6 laws, and the kinds of lives in at most 2.
- *Two parents*, either way, changes the number of agents or the kinds of lives in at most 1 of 6 laws. Minds are too small here for a mix to matter.
- *Infection* lowers the kinds of mind (in bits) in both laws where it can act.
- *Living minds that change* raise the kinds of mind in at least 4 of 6 laws, and change nothing else in more than 1.

**Result, 24 December 2026** (`lab/missing.py rules`, 192 worlds): three of the four predictions held.
- *Old age, as predicted:* more births in 4 of 6 laws, and more kinds of lives in 1. One surprise: in C3D2F3P2-B2H2-X3-L3K2 all six worlds died with it. As it is that law has only about 77 agents, and it lives.
- *Two parents, as predicted:* no law has more or fewer agents or kinds of lives. Only the kinds of mind rise, in 4 of 6 laws.
- *Infection, wrong:* it does not make minds more alike. In C1F1P1-B0H3-X0-L0K1 the kinds of mind even rise a little (3.5 to 4.4 bits), in C2D1F2P3-B0H3-X3-L0K0 they do not differ. A mind that is taken over can carry a mistake too, and that brings in new ones.
- *Living minds that change, as predicted:* more kinds of mind in 5 of 6 laws, and nothing else in more than one.

**In short:** these rules change who thinks what, and how often somebody is born. They do not change what a world looks like. The three liked laws stay of the liked kind in 76 of 78 worlds with a rule more. *(Too small to matter for the shape.)*

## P2. The second set of rules of the first Graph of Life
Its author improved the first rules (B1) to a second set, B2, whose network cannot break. **Corrected on 26 December 2026:** this section played only something like it. B2 itself can be played since S11, and this must be played again there. What we played: C3D2F1P2-B1H2-X0-L2K0 with small nets, `Xa7 Bc10 Ci1.5k0.3` and one founder for 100 tokens. 16,384 tokens, 1,024 steps, ten worlds, and the same with each of the three rules taken out, and with all three taken out.

**Not the same as then:** the tokens of the dead go to the neighbours, not to everybody. Agents die of old age by chance, not at 100 steps. And one copy in 4 has a mistake, not one in 5.

*Found then (G-E14, G-E15):* 52% of the agents held a single token. Without old age 84%, with children of any size 97%, and without tokens kept at home all ten worlds died within 47 steps.

**Prediction:** at least 9 of 10 whole worlds live. Fewer than half of their agents hold a single token. Without a smallest child, more than half do. Without home at most 3 of 10 die: here a stake can stay at home because the mind says so.

**Result, 24 December 2026** (`lab/missing.py second`, 50 worlds, middle values): the old findings come back, all three in the same direction.

| | worlds that live | agents with a single token | then |
|---|---|---|---|
| all three rules | 10 of 10 | 12% | 52% |
| without old age | 10 of 10 | 57% | 84% |
| without a smallest child | 10 of 10 | 50% | 97% |
| without home | 1 of 10 | | all ten died |
| none of the three | 10 of 10 | 54% | not played |

- *At least 9 of 10 live, and fewer than half hold a single token:* held.
- *Without a smallest child more than half do:* wrong by a hair, it is 49.8%.
- *Without home at most 3 of 10 die:* wrong, nine died. I thought that a mind would learn to keep tokens at home. It does not learn it in time.
- **Home is only needed because of the other two rules.** With none of the three all ten worlds live. *(Shown.)*

## P3. Does a head count stop the rich?
In the first Graph of Life a single agent that hoards could end a world of equals. Only one of three rules stopped it for good: a coalition counted by heads (G-E66 to G-E68). It is built here now, as `Dw1`.

Nobody here is made to hoard. But in some laws one agent ends up with much of all there is. So these are the six laws with coalitions in the atlas where the richest agent held most, in worlds of 4,096 tokens after at least 2,048 steps: C3D2F1P0-B1H2-X1-L1K0, C3D2F1P3-B1H2-X0-L6K2, C3D2F3P1-B0H2-X0-L0K0, C3D2F1P1-B1H1-X1-L2K2, C3D2F1P3-B1H2-X0-L2K2 and C3D2F3P2-B2H2-X3-L3K2. There it held 11% to 75% of all tokens. Each is played with coalitions counted by tokens and by heads: 32 founders, 4,096 steps, seeds 1 to 6, 72 worlds (some have been played before).

**Closest earlier experiment:** G-E66, with a hoarder put in by hand and one world design.

**Prediction, written on 24 December 2026 before these worlds were played.** No world with this rule had been seen, apart from small tests of 100 steps.
- *The richest holds less than half as much* in at least 4 of 6 laws, by the middle of six worlds.
- *At least one and a half times as many agents* in at least 4 of 6 laws, because what one held feeds many.
- *Nothing dies of it:* in every law at least 5 of 6 worlds live by heads.

**Result, 24 December 2026** (`lab/missing.py heads`, 72 worlds). By tokens and by heads, middle values of six:

| law | the richest agent holds | agents | largest hub, share of all agents | worlds that are busy |
|---|---|---|---|---|
| C3D2F1P0-B1H2-X1-L1K0 | 73%, 6% | 238, 952 | 71%, 25% | 0, 0 |
| C3D2F1P3-B1H2-X0-L6K2 | 37%, 2% | 843, 1,040 | 12%, 1% | 2, 5 |
| C3D2F3P1-B0H2-X0-L0K0 | 17%, 0.1% | 1,512, 1,775 | 47%, 0.3% | 2, 6 |
| C3D2F1P1-B1H1-X1-L2K2 | 31%, 11% | 1,377, 1,291 | 21%, 2% | 1, 4 |
| C3D2F1P3-B1H2-X0-L2K2 | 36%, 8% | 448, 1,156 | 7%, 2% | 3, 6 |
| C3D2F3P2-B2H2-X3-L3K2 | 8%, 5% | 77, 225 | 17%, 14% | 0, 3 |

- *The richest holds less than half as much in at least 4 of 6 laws:* held, in 5.
- *One and a half times as many agents in at least 4 laws:* wrong, in 3.
- *Nothing dies of it:* held.

**The old finding comes back, and there is more to it.** Not foreseen: with heads counted 24 of 36 worlds are busy, with tokens counted 8. In C3D2F3P1-B0H2-X0-L0K0 one agent was linked with half of the world. By heads nobody stands out, and all six worlds are busy and of the kind the author liked: nearly a tree with a few loops. That law has minds, stakes, children linked to their parent only, and gifts. Nothing else. *(Shown for laws in which one agent gets rich.)*

## P4. And in laws drawn by chance?
The six laws of P3 were picked because somebody gets rich in them. Here are 24 others, drawn by `lab/missing.py draw` from all laws with coalitions whose rules agents can follow. By tokens and by heads, 4,096 tokens, 32 founders, 2,048 steps, seeds 1 to 3. 144 worlds, the same test as R2.

**Closest earlier experiments:** P3 and R2.

**Prediction, written on 24 December 2026 before these worlds were played.**
1. The richest agent holds less in at least 16 of 24 laws, but less than half in fewer than 8. In most laws nobody gets rich.
2. At least 4 laws become busy, and at most 1 stops being busy.
3. More kinds of lives in at least 14 of 24 laws.
4. At most 2 laws that live by tokens die by heads.

**Result, 24 December 2026** (`lab/missing.py any`, 144 worlds): the head count stops the rich, and does nothing more.

1. **Half wrong.** The richest agent holds less in 12 laws, not in 16. Less than half in 7, as predicted fewer than 8.
2. **Half wrong.** No law stops being busy, but none becomes busy either. I had said at least 4.
3. **Wrong.** More kinds of lives in 7 laws, not in 14.
4. **Held.** No law dies of it.

**Read afterwards:** in six of the 24 laws the richest agent held more than 5% of all tokens. In all six it holds less than half as much by heads:

| law | the richest holds, by tokens | by heads |
|---|---|---|
| C3D2F1P0-B2H4-X0-L6K0 | 36% | 0.6% |
| C3D2F1P3-B0H0-X1-L1K0 | 22% | 10% |
| C3D2F3P0-B2H4-X1-L5K0 | 15% | 0.6% |
| C3D2F0P0-B1H2-X1-L7K2 | 11% | 0.1% |
| C3D2F1P2-B0H3-X3-L7K2 | 9% | 2% |
| C3D2F2P0-B1H0-X0-L0K0 | 9% | 3% |

**So P3 has to be read with care.** Heads against wealth works in 11 of the 12 laws where somebody got rich. That worlds become busy as well holds for the six laws of P3, but not for laws drawn by chance.
