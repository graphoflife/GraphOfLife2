# The original Graph of Life grows more structured with size

The worlds of the first project, from 800 to 409,600 tokens, had been recorded. We read them again, and no new world had to be played.

**We expected** that likeness between regions ends at some distance, whatever the size of the world. **That was wrong.** In the largest worlds clumping still rises in surroundings of 650 agents, with no sign of an end.

Compared with its random twin, a world's clumping is 1 to 2 times as strong at 12,800 tokens, and 7 to 9 times at 409,600. In this range it grows roughly as the square root of the world's size.

| tokens | world over twin, iteration 149 | 299 | 599 |
|---|---|---|---|
| 12,800 | 1.0 | 1.5 | 2.3 |
| 25,600 | 2.1 | 2.0 | 3.8 |
| 51,200 | 1.8 | 2.2 | 3.7 |
| 102,400 | 2.2 | 4.2 | 6.4 |
| 204,800 | 5.4 | 6.2 | 5.7 |
| 409,600 | 7.5 | 6.8 | 8.9 |

## Corrected on 25 December 2026

We ran the program of the first project again, with three more worlds of 12,800 tokens. The three recorded ones were low by luck. With six worlds the first number in the table is 2.1, not 1.0. So clumping still rises with size, but **only about half as much as this page said**: some 4 times from 12,800 to 409,600 tokens after 149 iterations, not 7 times.

There was a second doubt. In the largest worlds the founders began with up to 40 links, in the smaller ones with 4. We gave 40 links to founders of a small world, and it did not clump more. So this is probably not the reason. More is on the page [Question everything](#/notebook/question-everything).

## How sure is this?

- Each number is the median of three worlds, and single worlds differ widely, from 1.4 to 22.
- Three worlds a size cannot tell a power from a slower kind of growth.
- The table was read after the prediction had failed. It is an observation and must be predicted once before it counts.
- We do not know yet which rule causes it. The new engine plays the same rules with tiny minds, so each rule can be taken away alone.
