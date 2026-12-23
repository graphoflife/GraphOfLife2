---
id: O
title: Beautiful and simple
status: open
choice: author
recommendation: follow
closest: M1
---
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

## Next
If it holds, the lab can look for such worlds by itself among the laws nobody has played. If it does not, the second round says what the first one missed.
