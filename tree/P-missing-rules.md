---
id: P
title: Rules that were missing
status: open
choice: author
recommendation: follow
closest: G-E14, G-E15, G-E17, S-E032, S-E039
---
## Question
Which rules of the two older projects are not here yet, and what do they do to a world?

## Why
**The author asked for it.** This project should replace the first Graph of Life and OEE-Sandbox. The notebook page "Every rule of the two older projects, and where it is now" lists all their rules. These were missing and are built now. Each is one letter at the end of an address:

| letter | rule | comes from |
|---|---|---|
| `-a7` | **Old age.** In each step an agent dies with a chance of 1 in 2^7, and its neighbours share its tokens. | first Graph of Life (B2) |
| `-b1` | **Two parents.** The mind of a child is mixed from its parent's and that of a neighbour of the parent. `-b2`: of the richest neighbour. | first Graph of Life (E17 to E22) |
| `-c10` | **A smallest child:** born with at least 10 tokens. | first Graph of Life (B2) |
| `-h1` | **Home counts more.** Three tenths of the stakes stay at home, and there each token counts one and a half times. | first Graph of Life (B2) |
| `-i3` | **Infection.** Who loses takes over the mind of the winner, with a chance of 1 in 2^3. | OEE-Sandbox (E032) |
| `-l8` | **Living minds change,** with a chance of 1 in 2^8 in each step, not only when they are copied. | both (B1, S-E039) |

Minds that grow are in branch Q, springs and veins in branch R.

## P1. What does each rule do?
Six laws: three that were liked in the first round of the tournament (300123110, 101103001, 402013010) and three others that live long (212303300, 323222332, 403004300). Each is played as it is and with one more rule: 4,096 tokens, 32 founders, 4,096 steps, seeds 1 to 6. Two numbers differ if the middle values are a fifth apart and at most 5 of the 36 pairs point the other way, as in branch F.

**Closest earlier experiments:** G-E17 (mixed brains made richer worlds), S-E032 (genes that spread like an infection brought the most new types), S-E039 (living genomes that change doubled the new types). All of them were one world design. Here it is six laws.

**Prediction, written on 24 December 2026 before these worlds were played.** Each rule had been seen in one or two single worlds before, to check that it works.
- *Old age* raises the births in at least 4 of 6 laws, and the kinds of lives in at most 2.
- *Two parents*, either way, changes the number of agents or the kinds of lives in at most 1 of 6 laws. Minds are too small here for a mix to matter.
- *Infection* lowers the kinds of mind (in bits) in both laws where it can act.
- *Living minds that change* raise the kinds of mind in at least 4 of 6 laws, and change nothing else in more than 1.

## P2. The second set of rules of the first Graph of Life
Its author improved the first rules (B1) to a second set, B2, whose network cannot break. It can be played here now: 321212020 with small nets, `-a7 -c10 -h1` and one founder for 100 tokens. 16,384 tokens, 1,024 steps, ten worlds, and the same with each of the three rules taken out, and with all three taken out.

**Not the same as then:** the tokens of the dead go to the neighbours, not to everybody. Agents die of old age by chance, not at 100 steps. And one copy in 4 has a mistake, not one in 5.

*Found then (G-E14, G-E15):* 52% of the agents held a single token. Without old age 84%, with children of any size 97%, and without tokens kept at home all ten worlds died within 47 steps.

**Prediction:** at least 9 of 10 whole worlds live. Fewer than half of their agents hold a single token. Without a smallest child, more than half do. Without home at most 3 of 10 die: here a stake can stay at home because the mind says so.
