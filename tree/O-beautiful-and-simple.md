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
The page **Compare** plays two worlds side by side. Beside the pictures stand the numbers that matter for the choice: kinds of lives, kinds of mind, births, inequality, and how long the program is that plays the same rules (the one on the page Learn). One can prefer the left one or the right one, call them equally good, or like neither.

- **Who takes part:** laws from the atlas with rules that agents can follow, whose worlds have at least 100 agents and nobody who is linked with everybody. Agents must live for a while and then make room for others: at most 8 births a step for 100 agents, at least 1 in 5 steps, and half of the agents older than 8 steps but younger than 0.6 of the world. Faster worlds flicker, slower ones stand still. For each kind of contest up to ten, chosen to be as unlike each other as possible. Three guests are there for comparison: the original law, the healthy law of branch M, and the same with two trades.
- **All begin alike:** 4,096 tokens, 32 founders.
- **Points as in chess:** a win against a strong world counts for more. Each world is shown a few times first. Then those with about the same points meet.

`lab/beauty.py` reads the choices. It says who leads, and what the preferred worlds have more of.

## Next
With some 60 choices we can ask which readings go with being preferred. Then the lab can look for such worlds by itself among the laws nobody has played, and bring the best of them back into the tournament.
