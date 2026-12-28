---
id: H
title: Two trades
status: answered
choice: author
recommendation: follow
closest: A-24, A-25, A-26
---
## Summary
- **Asked:** What happens if agents have two trades, and the waste of one is the food of the other?
- **Found:** Both trades last in all 96 worlds, and live side by side, though nobody can see a trade: who has no neighbour of the other trade starves. It is clear in two laws of four. The network does not get more structured, and there are no more kinds of lives. In worlds drawn by chance two trades leave fewer agents, and tokens are less equal (U6).
- **Open:** More than two trades, and trades that arise by themselves.
- **Stands:** Answered. Asked again over all settings in U6.

*Covers all up to H1. Updated on 28 December 2026.*

## Question
Does a second kind of token, which agents need but cannot make, build new structure?

## Why
The old attempts left one sign of something new, and it was never decided: with two trades that need each other, agents paid 1.4 to 1.6 times as often for links to the other trade as blind choice would, and knew their partners by their messages (A-26, 2 of 3 seeds). Nobody asked what this does to the network when the world gets larger.

**What speaks against it:** the network got sparser, and its groups did not change.

## The rule
It is an addition to the flow world (C 4), where nobody fights, tokens wear off as food, and food runs downhill.

- Every agent has one of two trades. There are two kinds of food, and each trade eats only one.
- What wears off an agent is food for the **other** trade. So each lives on what the other one leaves.
- Each kind of food runs downhill by itself.
- A child has the trade of its parent. With a chance of 1 in 2^y it has the other one. Of the founders, every second one has the second trade.

Nothing in it needs a view of the whole world, and the number of tokens still never changes. In the number it is written `Cy6`, for 1 in 64.

**The twin of each world (`Xt11`):** the trades are there as names only. All food feeds everybody. This is, to the last token, the world without trades (a test checks it). But we can see how the names are spread there, by descent alone.

**No mind sees a trade.** In laws with signals a mind could show one signal in one trade and another in the other, since a child gets both its mind and its trade from the same parent.

## H1. What do two trades do to a world?
**Played:** four laws whose rules agents can follow. C4w7F3P2-B0H4-X3-L0K0 gave healthy worlds from 32 founders (M4, M5). In C4F3P0-B0H2-X3-L4K0 and C4F3P0-B0H2-X3-L6K0 minds buy links, and the clumping grows (I8, I9). C4F3P2-B0H2-X3-L4K0 is the first of these two with signals, and nobody has played it. Each with two trades (`Cy6`) and with names only (`Xt11 Cy6`), from the ring and from 32 founders, with 16,384 and 65,536 tokens, six new seeds (84 to 89), 4,096 steps. 192 worlds.

**Closest earlier experiments:** A-24 to A-26. There the trades came with fights, links between trades were paid for, and the worlds were small. Here nothing is paid. The other trade is simply where the food comes from.

**Two kinds of world differ** in a reading if the middle values are at least a fifth apart and at most 5 of the 36 pairs of worlds fall the other way, as in F1. It counts for a law if this holds with 65,536 tokens from both starts.

**Prediction, written on 23 December 2026 before these worlds were played.** Three short worlds were run to see that the engine works. Their readings were not looked at.
1. Both trades last. The rarer trade has at least 0.35 of the agents in the middle world of every law, size and start, and at most 5 of the 96 worlds with two trades die or lose a trade.
2. Trades that feed each other mix. The share of links between trades, over blind mixing, is higher than in the twin in all four laws. In the twins it is below 0.9, because children stay near their parents.
3. No new structure: in at most one law the clumping (over its random twin, seen from afar) differs upwards.
4. No new variety: in no law are there more kinds of lives.
5. Fewer agents: with two trades more food lies on the ground in all four laws, because some of it lies where nobody can eat it.

**Result: two trades last and mix, but they build nothing new.** All 192 worlds were played. The numbers below are middle values of six worlds with 65,536 tokens (`lab/trades.py`).

| law | start | links between trades, names only → two trades | food on the ground | agents | kinds of lives |
|---|---|---|---|---|---|
| C4w7F3P2-B0H4-X3-L0K0 | ring | 0.38 → **1.27** | 0.8% → **1.6%** | 10,611 → 9,033 | 34 → 38 |
| C4w7F3P2-B0H4-X3-L0K0 | 32 founders | 0.38 → **1.35** | 1.8% → 4.0% | 7,369 → **5,995** | 42 → 48 |
| C4F3P0-B0H2-X3-L4K0 | ring | 0.86 → **1.05** | 4.0% → **7.4%** | 5,783 → **3,659** | 36 → **24** |
| C4F3P0-B0H2-X3-L4K0 | 32 founders | 0.89 → **1.08** | 4.0% → **7.4%** | 4,537 → 3,772 | 21 → 19 |
| C4F3P0-B0H2-X3-L6K0 | ring | 0.99 → 1.03 | 4.1% → **7.8%** | 3,636 → **2,961** | 16 → **11** |
| C4F3P0-B0H2-X3-L6K0 | 32 founders | 0.95 → 1.04 | 4.1% → **7.6%** | 3,460 → 3,026 | 7 → 6 |
| C4F3P2-B0H2-X3-L4K0 | ring | 0.96 → 1.02 | 4.1% → **8.1%** | 3,895 → **2,908** | 23 → **11** |
| C4F3P2-B0H2-X3-L4K0 | 32 founders | 0.98 → 1.04 | 4.2% → **7.6%** | 3,546 → 3,025 | 11 → 6 |

Links between trades: 1 is what blind mixing gives. **Bold:** the two kinds of world differ by the rule above.

1. **Held.** No world with two trades died or lost one, 0 of 96. The rarer trade had 0.41 to 0.50 of the agents in every middle world.
2. **Failed.** By the rule it is shown in two laws of four, C4w7F3P2-B0H4-X3-L0K0 and C4F3P0-B0H2-X3-L4K0. In the other two the middle values point the same way, but the gap is too small to count. There the names alone are already mixed nearly as blind chance would (0.95 to 0.99, and we had said below 0.9), so little room was left.
3. **Held.** The clumping differs upwards in no law.
4. **Held.** There are more kinds of lives in no law. From the ring, the three laws with bought links even have fewer.
5. **Just missed.** About twice as much food lies on the ground in the middle worlds of all four laws. By the rule it counts for three. The middle worlds also have fewer agents everywhere, but in no law does this differ from both starts.

**What we learn.** The clear case is C4w7F3P2-B0H4-X3-L0K0. In the pictures (seed 84, 16,384 tokens) many towns have one trade when it is a name only, because children stay near their parents. With two trades the towns hold both. No mind can see a trade, so nobody chooses this: who has no neighbour of the other trade finds less food. **The need for each other changes who lives beside whom, but not the shape of the network.** A-26 found the same about groups, with fights and paid links.

The large worlds of C4w7F3P2-B0H4-X3-L0K0 from 32 founders were healthy (tree M) in 6 of 6 cases, with two trades and without.

**Not tried:** minds that see the trade of a neighbour, more than two trades, and a world that starts with one trade and has to find the second.
