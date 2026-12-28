---
id: J
title: Is the structure only left over?
status: open
choice: none
recommendation: stop
closest: A14, D1
---
## Summary
- **Asked:** Is the structure made all the time, or left over from when the world filled up?
- **Found:** We dealt the links of living worlds out again and watched. Where food runs downhill the structure came back in eight laws of eight. Where agents fight it came back in three of eight, and only one of those also grows with size. In worlds drawn by chance from all settings it came back in 13 of 23, also with fights: in 12 of 20 (U7).
- **Open:** Whether births are what repairs. U7 gives a hint. Whether it also comes back when the rates are changed.
- **Stands:** Finished. It is one of our clearest results. Asked again over all settings in U7.

*Covers all up to J2. Updated on 28 December 2026.*

## Question
Do agents keep making the structure we measure, or is it left over from the time when the world filled up?

## Why
Two results raise the doubt. In the laws that keep growing hardly any child is born once the world is old, and many of their worlds stop completely (A14, E3). And in branch D worlds in which nobody can lose anything built growing structure from 32 founders within about 100 steps, and then stood still. A crystal also gets a richer shape the larger it is, and nobody would call it alive.

If the structure is left over, "the network gets more complex the larger the world is" is still true. But it is a statement about how worlds fill up, not about how they live.

## J1. Deal the links out again
A world is played for 4,096 steps. Then its links are dealt out again by chance. Every agent keeps its tokens, its mind and its number of links, and the network stays in one piece. So the structure is gone and all else is as it was. Then the world is played for another 4,096 steps. Its twin is left alone for as long (`gol2 deal` and `gol2 leave`).

**What comes back** is measured in doublings: the clumping over the random twin afterwards, as a share of what it was before. 1 is all of it, 0 is none. **The structure is made again** if the median share is at least 0.5 from both starts. **It is left over** if it is at most 0.25 from both starts.

**Played:** the six laws that keep growing, C1F1P1-B0H3-X2-L0K1, C2D1F2P3-B0H3-X2-L0K0, C2D1F1P1-B0H3-X2-L1K1, C2D1F3P2-B0H3-X2-L0K0, C3D2F2P1-B0H3-X2-L0K0 and C3D2F2P1-B0H3-X2-L1K0. And two laws in which children are born as long as the world lives: C3D2F1P3-B0H3-X2-L2K1, close to the original, and C2D0F0P1-B0H3-X2-L3K1. 16,384 tokens, seeds 7 to 12, from the ring and from 32 founders, 192 worlds. **Closest earlier experiments:** A14, which looked at the same laws at two ages, and D1.

**Seen before this was written:** C1F1P1-B0H3-X2-L0K1 and C2D1F2P3-B0H3-X2-L0K0 with seed 99 from the small start. Clumping went from 7.4 to 1.4 and from 7.9 to 1.7, and did not come back.

**Prediction, written on 22 December 2026 after that look and before the other runs:**
1. In all six laws that keep growing the structure is left over.
2. In both laws with lasting births it is made again.
3. Left alone, all eight laws keep at least 0.8 of it.

**Result, 22 December 2026.** 192 worlds. The middle of six seeds; “comes back” is the share after 4,096 steps:

| law | start | clumping before | 16 steps after | 4,096 steps after | comes back | left alone | verdict |
|---|---|---|---|---|---|---|---|
| C3D2F1P3-B0H3-X2-L2K1 | ring | 7.0 | 6.4 | 7.2 | 0.90 | 0.81 | made again |
| | small | 6.1 | 5.4 | 5.4 | 0.90 | 0.85 | |
| C2D0F0P1-B0H3-X2-L3K1 | ring | 2.0 | 1.8 | 2.1 | 0.70 | 0.99 | made again |
| | small | 2.5 | 2.4 | 2.2 | 0.81 | 0.44 | |
| C3D2F2P1-B0H3-X2-L1K0 | ring | 15.1 | 3.6 | 9.6 | 0.95 | 1.00 | made again |
| | small | 10.4 | 3.2 | 6.0 | 0.74 | 1.06 | |
| C3D2F2P1-B0H3-X2-L0K0 | ring | 10.5 | 2.9 | 10.1 | 1.22 | 1.00 | open |
| | small | 14.4 | 3.6 | 3.9 | 0.41 | 1.00 | |
| C1F1P1-B0H3-X2-L0K1 | ring | 8.0 | 1.9 | 2.5 | 0.35 | 1.11 | open |
| | small | 13.4 | 3.2 | 6.7 | 0.73 | 1.03 | |
| C2D1F2P3-B0H3-X2-L0K0 | ring | 12.3 | 2.5 | 4.0 | 0.47 | 1.00 | open |
| | small | 12.9 | 2.3 | 3.7 | 0.39 | 0.98 | |
| C2D1F1P1-B0H3-X2-L1K1 | ring | 5.9 | 3.3 | 2.8 | 0.40 | 1.00 | open |
| | small | 6.2 | 2.5 | 2.3 | 0.40 | 1.00 | |
| C2D1F3P2-B0H3-X2-L0K0 | ring | 6.8 | 1.4 | 1.8 | 0.20 | 1.00 | left over |
| | small | 2.9 | 1.0 | 1.1 | 0.03 | 1.00 | |

1. **Wrong.** The structure was to be left over in all six laws that keep growing. By the rule it is in only one, C2D1F3P2-B0H3-X2-L0K0. In C3D2F2P1-B0H3-X2-L1K0 it is even made again. The other four lie between.
2. **Right.** In both laws with lasting births it is made again.
3. **Wrong.** C2D0F0P1-B0H3-X2-L3K1 from the small start kept 0.44, not 0.8. It clumps so little that chance moves it a lot.

**Two ways to have structure.** In the two laws with lasting births it is back after 16 steps, because it is made all the time. In the laws that grow this takes hundreds of steps and mostly stays incomplete. Left alone, most of their worlds hardly change at all. Dealing the links out again wakes them up: some agents die, others have room, children are born, and the world builds until it is full once more.

So the structure of C3D2F2P1-B0H3-X2-L1K0 does come from its rules, not from its start. But the world does not go on making it. It is built, and then it stands. That is more like a crystal that grows back when it is broken than like something alive.

**None of the six older laws has both:** structure that grows with the size of the world, and that is made anew all the time.

## J2. The same for the flow world
Eight laws grow where nobody fights and food runs downhill (I1). In one of them, C4F2P1-B0H3-X2-L2K0, agents are replaced all the time.

**Played:** C4F2P1-B0H3-X2-L2K0, C4F2P3-B1H4-X2-L4K0, C4F2P3-B0H3-X2-L4K0, C4F3P1-B0H3-X2-L4K0, C4F2P1-B0H4-X2-L4K0, C4F3P1-B0H4-X2-L0K0, C4F2P1-B0H3-X2-L0K0 and C4F3P1-B0H3-X2-L0K0, as in J1: 16,384 tokens, seeds 7 to 12, both starts, dealt out again and left alone, 192 worlds. The same rules decide. **Closest earlier experiment:** J1.

**Prediction, written on 22 December 2026 before these runs, and before J1 was read:**
1. In C4F2P1-B0H3-X2-L2K0 and C4F2P3-B1H4-X2-L4K0 the structure is made again. In 4,096 steps each agent there is replaced about 30 times or more.
2. In C4F2P1-B0H3-X2-L0K0, C4F3P1-B0H3-X2-L0K0, C4F3P1-B0H4-X2-L0K0 and C4F2P1-B0H4-X2-L4K0 it is left over.
3. In C4F2P3-B0H3-X2-L4K0 and C4F3P1-B0H3-X2-L4K0 a part comes back, more than 0.25 and less than 0.5 of it.

**Result, 22 December 2026.** 192 worlds. **In all eight laws the structure is made again.** The middle of six seeds:

| law | start | clumping before | 16 steps after | 256 | 4,096 | comes back | left alone | births per 1,000 agents and step |
|---|---|---|---|---|---|---|---|---|
| C4F2P1-B0H3-X2-L2K0 | ring | 3.8 | 1.3 | 5.0 | 4.0 | 1.10 | 1.07 | 68.7 |
| | small | 3.2 | 1.1 | 3.8 | 2.9 | 0.92 | 1.04 | 68.2 |
| C4F2P3-B1H4-X2-L4K0 | ring | 11.2 | 6.7 | 7.2 | 12.3 | 1.00 | 1.05 | 4.2 |
| | small | 12.0 | 6.4 | 10.3 | 14.8 | 1.10 | 1.06 | 5.6 |
| C4F2P3-B0H3-X2-L4K0 | ring | 10.7 | 4.2 | 2.6 | 10.7 | 1.05 | 0.97 | 2.3 |
| | small | 11.4 | 4.3 | 2.9 | 8.5 | 0.97 | 1.00 | 1.5 |
| C4F3P1-B0H3-X2-L4K0 | ring | 13.2 | 2.5 | 2.9 | 10.6 | 0.94 | 0.95 | 1.5 |
| | small | 12.0 | 2.0 | 3.3 | 13.7 | 1.03 | 0.99 | 1.2 |
| C4F2P1-B0H4-X2-L4K0 | ring | 12.9 | 4.8 | 5.7 | 10.2 | 0.83 | 1.24 | 0.7 |
| | small | 12.1 | 4.2 | 5.6 | 16.6 | 1.15 | 0.87 | 0.6 |
| C4F3P1-B0H4-X2-L0K0 | ring | 19.1 | 3.4 | 2.3 | 17.3 | 1.02 | 1.03 | 1.1 |
| | small | 22.7 | 5.1 | 3.3 | 20.5 | 1.01 | 0.86 | 1.2 |
| C4F2P1-B0H3-X2-L0K0 | ring | 14.5 | 1.7 | 2.5 | 4.0 | 0.61 | 1.01 | 0.7 |
| | small | 15.0 | 2.0 | 3.0 | 11.3 | 0.81 | 0.91 | 0.4 |
| C4F3P1-B0H3-X2-L0K0 | ring | 15.6 | 1.9 | 2.8 | 9.8 | 0.88 | 0.79 | 0.5 |
| | small | 13.3 | 1.7 | 2.7 | 9.7 | 0.83 | 0.99 | 0.3 |

1. **Right.** In C4F2P1-B0H3-X2-L2K0 and C4F2P3-B1H4-X2-L4K0 the structure is made again.
2. **Wrong.** C4F2P1-B0H3-X2-L0K0, C4F3P1-B0H3-X2-L0K0, C4F3P1-B0H4-X2-L0K0 and C4F2P1-B0H4-X2-L4K0 were to have left-over structure. It is made again there too, only slowly.
3. **Wrong.** In C4F2P3-B0H3-X2-L4K0 and C4F3P1-B0H3-X2-L4K0 all of it comes back, not a part.

**The difference to J1:** tokens wear off, so no agent can rest. Left alone, these worlds go on replacing agents, and none has come to a stop. In the laws with fights a full world can stand still for ever. So the structure of the flow world is no monument. It is kept up, or made anew when it is lost.

**How fast?** In C4F2P1-B0H3-X2-L2K0 it is back after 64 steps, about eight times the median age of its agents. In the slow laws it takes 1,000 steps and more.

## Where this leaves the question
**In the older growing laws the structure is mostly built once and then stands. In the flow world it is made all the time.** Its eight laws are the first we know that have both: structure that grows with the size of the world, and that comes back when it is destroyed. Seven of the eight still grow when their worlds are played four times longer, and they grow at other rates too (tree I2, I4). Whether the structure also comes back at other rates was not tried.
