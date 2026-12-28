---
id: C
title: Links by choice
status: open
choice: none
recommendation: stop
closest: S-E067, Z-R3, A-24, G-E14
---
## Summary
- **Asked:** Does it matter with whom an agent links, if its mind may choose?
- **Found:** Not shown. Worlds with chosen links do not differ from worlds where chance picks as many. In one law of two, minds buy links to richer agents more often than chance does, and it changes nothing.
- **Open:** A small difference stays possible: chosen links lean towards less clumping.
- **Stands:** Finished. We recommend to stop. Searched our own laws only: tree U asks again.

*Covers all up to C2. Updated on 27 December 2026.*

## Question
Does more structure grow when minds choose which links are made?

## Why
In the original Graph of Life the parent's mind chose which of its neighbours the child is linked with, and which links it hands over. Here chance does that. No law here lets a mind choose a new link at all. The laws that keep growing have many loops, and in all of them a child gets as many links as it has room for (H 3). So who makes the loops matters.

**What speaks against it:** in earlier projects selection never tuned how agents rebuild links (Z-R3), bodies almost never built a link by choice (S-E067), and links paid for were not aimed (A-24). In none of these was the child's place among its parent's neighbours the choice.

## The new rules
- **H 4:** the parent's mind says yes or no to each of its neighbours. The child is linked with those that got a yes, as far as it has room.
- **L 4 to 7:** links move as under L 0 to 3, and agents can buy links. In each step everybody meets one neighbour of a neighbour, by chance. After a yes it pays that agent one token and the two are linked. The token is the room the other needs for the link.

Minds know the same as when they fight. These answers change at the same rate as the rest of the mind, but on their own, so the rest changes as fast as before.

**Chance in the place of choice (`Xt8`):** the mind still says how many links there are, but chance says with whom. So a world and its `Xt8` twin differ only in who was chosen.

## C1. Does it matter who is chosen?
The plan above wanted to compare the number of loops at the same number of links. That was a mistake: loops are links minus agents plus one, so the two always go together. Clustering and clumping take their place.

**Played:** the two laws that keep growing, C1F1P1-B0H3-X2-L0K1 and C2D1F2P3-B0H3-X2-L0K0, and the original C3D2F1P2-B1H3-X2-L2K2, which gets mind 4, because with a list of answers nearly all its worlds die (F3). Each law as it is, then with H 4 and with buying (L 4, in the original L 6). Both new rules also with `Xt8`, and with minds that never change (u 63). 4,096 and 16,384 tokens, seeds 11 to 22, 4,096 steps, 504 worlds. **Closest earlier experiment:** S-E067, where bodies almost never built a link. It had no twin in which chance chose.

**Two kinds of world differ** in a reading if the medians are at least a fifth apart and at most 27 of the 144 pairs of worlds fall the other way. It counts if this holds at both sizes in one law, or in two laws. The readings are agents, links per agent, clustering and clumping over the twin.

**Minds aim** if at least 10 of 12 worlds at both sizes say yes more often to the richer than to the poorer, or at both sizes the other way round, and the `Xt8` twins do not.

**Prediction, written on 22 December 2026 before these runs.** While building I had looked at each rule in one world, seed 99.
1. Who is chosen does not matter: no difference that counts between choice and `Xt8`, for a child or for buying.
2. Buying makes more links per agent than the same law without it, in both growing laws.
3. Minds do not aim, neither for a child nor when buying.
4. Buying dies down: in both growing laws the median world says yes to fewer than half of the strangers it could meet.

**It is worth going on** at 65,536 tokens if point 1 or 3 is wrong, or if a new rule clumps more than the old law by the rule above.

### Result of C1
Read with `lab/choice.py`, all 504 worlds after 4,096 steps.

1. **Not shown that it matters who is chosen**, as predicted. No difference between choice and its `Xt8` twin counts, for a child or for buying. One came close: in C2D1F2P3-B0H3-X2-L0K0 with 16,384 tokens, chosen buying clumps less than bought links by chance (1.8 against 8.6). The other growing law leans the same way (4.0 against 9.4), but too many pairs fall the other way.
2. **Not shown:** buying makes no more links per agent by the rule above. The medians go from 2.2 to 2.5, 2.5 to 2.5, 2.1 to 2.4 and 2.4 to 2.2.
3. **Not shown that minds aim**, as predicted, but again it was close. With 16,384 tokens 10 and 11 of 12 worlds with chosen buying say yes more often to the richer, their twins 7 and 7. With 4,096 tokens it is 9 and 5. For a child there is no sign of it.
4. **Half wrong:** the median world says yes to 0.52, 0.35, 0.38 and 0.32 of the kinds of strangers. One of the four is above a half.

What does count: a child that gets only the links its parent says yes to has fewer of them. In both growing laws links per agent fall from more than 2 to about 1.3, there are more agents, and with 16,384 tokens clumping falls from 16.2 to 1.9 and from 15.1 to 1.1. The twins by chance do the same. So here it is the number of links that does it, and nothing shows that it matters with whom.

Neither new rule clumps more than the old law, so there is no run at 65,536 tokens.

## C2. Two loose ends of C1
Both were noticed in the results of C1, so they need new worlds.

- **Does chosen buying clump less than bought links by chance?** C1F1P1-B0H3-X2-L4K1 and C2D1F2P3-B0H3-X2-L4K0 and their `Xt8` twins, 16,384 tokens, 4,096 steps, 24 new seeds (31 to 54), 96 worlds. **Closest earlier experiment:** C1. New are the seeds, and twice as many of them.
- **Do the new rules keep the original law alive?** In C1, with minds that never change, only 2 of 48 worlds of the original law with a new rule died, against 15 of 24 of the old law with changing minds. But C1 did not play the old law with minds that never change. Now it is: C3D2F1P2-B1H3-X2-L2K2, mind 4, u 63, seeds 11 to 22, 4,096 and 16,384 tokens, 24 worlds. **Closest earlier experiment:** F3, 1,024 steps only.

The rule for a difference is the one of C1, with the same share of pairs: at most 108 of 576. It counts if it holds in both laws. **Minds aim** if at least 20 of 24 worlds in both laws say yes more often to the richer and the twins do not.

**Prediction, written on 22 December 2026 after C1 and before these runs.**
1. Chosen buying clumps less than its twin by the rule in C2D1F2P3-B0H3-X2-L4K0. In C1F1P1-B0H3-X2-L4K1 the median is lower too, but the rule is not met. So it does not count.
2. Minds aim at the richer when buying, in both laws.
3. The old law with minds that never change loses at most 3 of 12 worlds at each size. So it is the still minds that keep these worlds alive, not the new rules.

### Result of C2
Read with `lab/choice.py again`, all 120 worlds.

1. **The difference in clumping was not shown again.** Chosen buying against its twin: 5.0 and 7.1 in C1F1P1-B0H3-X2-L4K1, 6.3 and 7.4 in C2D1F2P3-B0H3-X2-L4K0, with 188 and 178 of 576 pairs the other way, where 108 were allowed. No other reading differs either. The prediction that it would hold in C2D1F2P3-B0H3-X2-L4K0 was wrong. The medians lean the same way as in C1, so a small difference stays possible.
2. **Minds aim in one law only**, so it does not count by the rule, and the prediction was half wrong. In C1F1P1-B0H3-X2-L4K1, 22 of 24 worlds say yes more often to the richer, their twins 9. In C2D1F2P3-B0H3-X2-L4K0 it is 12 of 24, the twins 14. In the first law this fits C1 (10 of 12 at the same size, the twins 7).
3. **Still minds keep the original law alive, with or without the new rules**, as predicted: 2 of 12 and 0 of 12 worlds died.

**In short:** minds can learn whom to link with, but no reading of the network shows it. How many links there are matters. With whom was not shown to matter. The recommendation is to stop here: the question of the branch has its first answer, and nothing in it calls for larger worlds.
