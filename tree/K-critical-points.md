---
id: K
title: Critical points
status: open
choice: follow
recommendation: follow
closest: G-S03, G-S09
---
## Question
Is there a critical point for a network, as there is for water and steam? And do worlds stand near one by themselves?

## Why
**Asked by the author,** after [a video on phase change](https://www.youtube.com/watch?v=itRV2jEtV8Q). A fluid has one special temperature at which it looks the same however far one zooms out: there are droplets of every size within droplets of every size. A little warmer or colder, and from far away everything looks even. At the critical point there is no typical size. We say it has **no scale**.

A network can have no scale in two ways, and both can be measured:

- **Zoom.** Every agent averages the number of its links over larger and larger surroundings. If the network has a scale, the averages become alike beyond it. If it has none, regions go on differing at every size, by a power of the size. This is our clumping. So we have measured one half of this question all along.
- **Pieces.** Take links away by chance, and at one exact share the network is just about to fall apart. At that point pieces of every size break off. Below and above, pieces have a typical size. This is the best known critical point of networks.

A world of ours sets its own number of links. Nobody turns a knob. If it still has no scale, it went to a critical point by itself. That is what a pile of sand does, where one grain can set off a slide of any size.

**Known before:** in the first Graph of Life the big cuts had no scale (G-S03), but there was no other sign of a critical state (G-S09).

## A mistake this question brought to light
Our ruler for clumping took at most 512 steps. In nearly all worlds with 262,144 tokens it ended there. It saw surroundings of about 200 agents where it could have seen 1,000, hardly more than in worlds a quarter as large. So where A11, A16, I3 and I4 say that a law levels off or does not go on at 262,144 tokens, that is **not shown**. What was found to go on is not touched by this. Up to 16,384 tokens the ruler was long enough in nearly all worlds, and at 65,536 in about half.

**The new ruler** goes on until only some thirty surroundings fit side by side. Checked on networks we know, with 16,384, 65,536 and 262,144 agents:

| network | old ruler | new ruler |
|---|---|---|
| regions within regions, no scale | 25, 80, 130 | 25, 80, 283 |
| grid with links added by chance | 1.8, 1.3, 1.7 | 1.8, 1.3, 1.7 |

(`gol2 known regions 9`)

**Pieces, checked too:** a grid that keeps each link with a fixed chance. In how large a piece is an agent, on average, if the largest piece is left out? (`lab/critical.py check`)

| links kept | 16,384 places | 65,536 | 262,144 |
|---|---|---|---|
| 40% | 31 | 31 | 32 |
| 50%, the critical point | 138 | 223 | 2,171 |
| 60% | 2.7 | 2.9 | 3.2 |

At the critical point the pieces grow with the grid. Beside it they do not. The numbers in the middle row vary a lot from seed to seed.

**The two are not the same.** The torn grid at its critical point shows nothing in the zoom: its clumping stays flat. So both must be measured.

**The random twin has a flaw.** The twin of a very sparse network falls into pieces, and pieces apart from each other clump. Then our ratio comes out too low, never too high. So the largest piece of the twin is read as well.

## K1. Do worlds have a scale of their own?
**Played:** the eight laws of the flow world from I4 for 16,384 steps, and the six older laws of A16 for 4,096 steps. 16,384, 65,536 and 262,144 tokens, both starts, new seeds 13 to 18: 504 worlds.

**Zoom:** a law **goes on** if with the new ruler the median clumping over the twin at 262,144 tokens is at least 1.2 times that at 65,536, from both starts. This is the rule of A16.

**Pieces:** counted is every piece that breaks off and is dropped in the second half of a run. Their size **grows with the world** if, from both starts, the piece of an agent that breaks off is on average at least 1.5 times larger with each step of the tokens by four.

**No scale** needs both.

**Closest earlier experiments:** A16 and I4, the same laws with the ruler that was too short.

**Seen before the prediction:** two worlds with seed 99. In 402103220 (65,536 tokens, 1,024 steps) pieces of 1 to 5,224 agents broke off, and each doubling of the size was a bit rarer than the one before. In 403103200 (262,144 tokens, 256 steps) only single agents and pairs broke off, and clumping rose with the surroundings by a power of 0.41.

**Prediction, written on 22 December 2026 before these runs:**
1. At least 5 of the 8 laws of the flow world go on. With the short ruler 2 did.
2. 402303240 and 402104240 are among them.
3. At least 4 of the 6 older laws go on. With the short ruler 3 did.
4. The pieces grow with the world in 402103220, and in at most 2 of the other 7 laws of the flow world. The calm laws shed only crumbs.
5. So at most 2 of the 14 laws have no scale in both ways.

Queued with `lab/design.py critical`. Read with `lab/critical.py`.

## K2. Pieces meet again
**Picked by the author.** In I7 pieces that broke off lived on by themselves, and every world crumbled, because nothing joined the pieces again. Here they meet. Links break as before and nobody is dropped (`-d9`). Besides, in each step every agent meets one other out of all with a fixed chance. If both have room for one more link, the two are linked. Neither knows whether the other belongs to the same piece. The chance stands at the end of the address: `-j16384` is 16,384 in 65,536, so 25 of 100.

**This is a knob, and we turn it on purpose.** No rate is chosen because it looks good. The question is whether there is a special rate. Below it all pieces stay small. Above it one piece takes in most agents. Exactly there pieces of every size should lie side by side. That is the critical point of networks.

**Is the rule local?** Nobody needs to know the whole network. But the other one can be anywhere, as if the pieces drifted about and touched. So news can jump between pieces, and also within one.

**Played:** the seven laws of I5 and I7 at seven rates, from 25 to 100 of 100. 4,096 and 16,384 tokens, both starts, seeds 1 to 3, 4,096 steps: 588 worlds.

- **A law holds** at a rate if in every one of the 12 worlds the largest piece has at least half of all agents, as in I7.
- **A critical rate shows** if the other pieces, all but the largest, are largest at a rate inside the range, and there at least 1.3 times larger in the larger world, but not so at both ends of the range. “How large” is the size of the piece in which one of their agents is on average, the middle of six worlds.
- **Structure rises** at a rate if the law holds there, and the clumping of the largest piece over its twin goes up from both starts and is at least 2 at 16,384 tokens, with a largest hub below a tenth.

**Closest earlier experiments:** I7, the same laws without meetings, or with one for lone agents only. And the torn grid of K1, a critical point we know.

**Seen before the prediction:** the seven laws with seed 99, 4,096 tokens, 1,024 steps, from the ring, at rates of 0, 0.1, 0.8, 6, 25 and 100 of 100. Up to 25 no largest piece had more than 4 of 100 agents. At 100 it had 66 in 403103240 and 403103200, 45, 44 and 36 in 402303240, 402104240 and 402103200, and 1 or less in 402314240 and 402103220.

**Prediction, written on 22 December 2026 before these runs:**
1. At least 2 of the 7 laws hold at some rate. 402103220 and 402314240 do not hold at any.
2. A critical rate shows in at least 3 of the 7 laws.
3. Structure rises in no law at any rate. To hold together, nearly everybody must meet somebody in every step. Links dealt out by chance so often leave no regions.

Queued with `lab/design.py meet`. Read with `lab/meet.py`.
