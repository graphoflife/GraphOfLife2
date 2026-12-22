---
id: J
title: Is the structure only left over?
status: open
choice: none
recommendation: follow
closest: A14, D1
---
## Question
Do agents keep making the structure we measure, or is it left over from the time when the world filled up?

## Why
Two results raise the doubt. In the laws that keep growing hardly any child is born once the world is old, and many of their worlds stop completely (A14, E3). And in branch D worlds in which nobody can lose anything built growing structure from 32 founders within about 100 steps, and then stood still. A crystal also gets a richer shape the larger it is, and nobody would call it alive.

If the structure is left over, "the network gets more complex the larger the world is" is still true. But it is a statement about how worlds fill up, not about how they live.

## J1. Deal the links out again
A world is played for 4,096 steps. Then its links are dealt out again by chance. Every agent keeps its tokens, its mind and its number of links, and the network stays in one piece. So the structure is gone and all else is as it was. Then the world is played for another 4,096 steps. Its twin is left alone for as long (`gol2 deal` and `gol2 leave`).

**What comes back** is measured in doublings: the clumping over the random twin afterwards, as a share of what it was before. 1 is all of it, 0 is none. **The structure is made again** if the median share is at least 0.5 from both starts. **It is left over** if it is at most 0.25 from both starts.

**Played:** the six laws that keep growing, 101103201, 212303200, 211103211, 213203200, 322103200 and 322103210. And two laws in which children are born as long as the world lives: 321303221, close to the original, and 200103231. 16,384 tokens, seeds 7 to 12, from the ring and from 32 founders, 192 worlds. **Closest earlier experiments:** A14, which looked at the same laws at two ages, and D1.

**Seen before this was written:** 101103201 and 212303200 with seed 99 from the small start. Clumping went from 7.4 to 1.4 and from 7.9 to 1.7, and did not come back.

**Prediction, written on 22 December 2026 after that look and before the other runs:**
1. In all six laws that keep growing the structure is left over.
2. In both laws with lasting births it is made again.
3. Left alone, all eight laws keep at least 0.8 of it.

## J2. The same for the flow world
Eight laws grow where nobody fights and food runs downhill (I1). In one of them, 402103220, agents are replaced all the time.

**Played:** 402103220, 402314240, 402303240, 403103240, 402104240, 403104200, 402103200 and 403103200, as in J1: 16,384 tokens, seeds 7 to 12, both starts, dealt out again and left alone, 192 worlds. The same rules decide. **Closest earlier experiment:** J1.

**Prediction, written on 22 December 2026 before these runs, and before J1 was read:**
1. In 402103220 and 402314240 the structure is made again. In 4,096 steps each agent there is replaced about 30 times or more.
2. In 402103200, 403103200, 403104200 and 402104240 it is left over.
3. In 402303240 and 403103240 a part comes back, more than 0.25 and less than 0.5 of it.
