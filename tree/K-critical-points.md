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

**Read so far, 23 December 2026. Not finished:** some of the largest worlds took too long and are played again. In five laws one start is still missing, and in 403104200 both. The numbers are from `lab/critical.py`.

- **Zoom:** 403103240, 402103200 and 403103200 go on, and of the older laws 211103211, 213203200 and 322103210. 402103220, 402314240, 212303200 and 322103200 do not. Open are 402303240, 402104240, 403104200 and 101103201. So predictions 1, 2 and 3 are **open**.
- **Pieces:** they grow with the world in 402103220, 403103240, 402103200 and 403103200, and in none of the older laws read so far. Prediction 4 allowed two laws beside 402103220 and there are three, so it is **wrong**.
- **Both:** 403103240, 402103200 and 403103200 pass both rules. Prediction 5 allowed two laws, so it is **wrong**.

**This does not yet show a critical point.** In these laws the broken-off pieces grow nearly as fast as the world itself, 2.3 to 4.2 times with each step by four, and the largest holds 31 to 48 of 100 agents. That can also mean that a world now and then breaks nearly in two, while all else that breaks off is small. At a critical point there must be pieces of every size between. So the sizes of all pieces have to be counted next.

## K4. Would any network break like this?
In K1 pieces of every size break off (`lab/broken.py`). That alone says little. In a tree every link holds a part of it on, so any tree breaks into pieces of many sizes. Do our worlds do more than a network by chance would, with as many agents and as many links for each?

**Played again:** the eight laws of the flow world from K1, 16,384 and 65,536 tokens, both starts, seeds 13 to 15, 16,384 steps: 96 worlds. In the last network we look for every link that holds a piece on, and count the agents that would fall off with it. The same is done in the random twin, in its largest piece.

- **More than chance:** at 65,536 tokens an agent that falls off is on average in a piece at least 5 times larger than in the twin, from both starts.
- **Grows:** that piece is at least 1.5 times larger than at 16,384 tokens, from both starts.

**Closest earlier experiment:** K1, which counted what broke off while a world was played, with no twin beside it.

**Seen before the prediction:** all of K1. The worlds have 1.9 to 2.8 links for each agent. A tree has 1.

**Prediction, written on 23 December 2026 before this count:**
1. In the twins that piece stays below 10 agents, in all laws and at both sizes.
2. At least 6 of the 8 laws break into larger pieces than chance.
3. In at least 4 of the 8 laws the pieces grow.

Counted and read with `lab/broken.py cut`.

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

**Result, 22 December 2026.** 588 worlds, none died.

1. **Right.** Two of the 7 laws hold, 403103240 when everybody meets somebody in every step, and 403103200 at 87.5 of 100. 402103220 and 402314240 crumble at every rate.
2. **Wrong.** A critical rate was to show in at least 3 laws. By the rule it shows in one, 403103240, and only by a hair: 1.31 where 1.3 was asked for. And the rule was badly made, see below. So this is **not shown**.
3. **Right.** Structure rises in no law at any rate. In the two laws that hold, the largest piece clumps at most about as much as its random twin.

**So meeting by chance is not the local rule we look for.** It can hold a world together, but only if at least about every second agent meets somebody in every step. That makes a random network, not one with regions.

**What we had not expected: two states.** The rule put both starts together, and they end in different worlds. Law 403103240 with 16,384 tokens, the middle of three seeds, read one start at a time after the result (`lab/states.py first`):

| meet, of 100 | ring: largest piece | ring: others | ring: tokens held by an agent | 32 founders: largest piece | 32 founders: tokens held |
|---|---|---|---|---|---|
| 25 | 0.01 | 4.9 | 1.3 | 0.01 | 1.7 |
| 37.5 | 0.02 | 11.6 | 1.4 | 0.22 | 1.8 |
| 50 | 0.10 | 27.4 | 1.6 | 0.97 | 2.7 |
| 62.5 | 0.29 | 8.3 | 1.6 | 1.00 | 7.3 |
| 75 | 0.40 | 7.1 | 1.7 | 1.00 | 9.3 |
| 100 | 0.58 | 4.6 | 1.8 | 1.00 | 18.7 |

“Others” is the size of the piece of an agent outside the largest one.

- **From the ring the world is crowded.** There are about 8,000 poor agents. Who has few links gets children cheaply, and who holds one or two tokens has no room for more links. The largest piece grows step by step with the rate, and the other pieces are largest at about 50 of 100.
- **From 32 founders it is roomy,** where agents meet often. There are some hundred rich agents, all in one piece.

The same law at the same rate, and two worlds. Water does this too: it can stay liquid for a while where ice would last. But the roomy worlds may only be young. At 25 of 100 they were whole for 2,048 steps as well, and then crumbled.

## K3. A critical rate, and two states?
Both were read off K2 afterwards, in three seeds. So they are tested here, one start at a time, in the two laws that hold: 403103240 and 403103200.

**Played:**
1. **The critical rate,** from the ring only: seven rates between 25 and 75 of 100, now with 4,096, 16,384 and 65,536 tokens, new seeds 4 to 9, 4,096 steps: 252 worlds. It shows if the other pieces are largest at a rate inside the range, there become at least 1.4 times larger with both steps of the size, and at both ends of the range less than 1.3 times with the last step. The middle of six seeds counts.
2. **The two states,** from both starts and four times longer: 50, 75 and 100 of 100, 4,096 and 16,384 tokens, seeds 4 to 9, 16,384 steps: 144 worlds. A world is roomy if an agent holds 3 tokens or more on average.

**What theory says:** where links are laid by chance, the other pieces at the critical point grow like the cube root of the network. That is 1.6 times for each step by four.

**Closest earlier experiment:** K2.

**Prediction, written on 22 December 2026 before these runs:**
1. A critical rate shows in both laws. It lies between 43 and 63 of 100.
2. There, from 4,096 to 65,536 tokens, the other pieces grow between 2 and 3.6 times. By theory it is 2.5.
3. From the ring no world is roomy at any rate, also after 16,384 steps.
4. At 100 of 100 at least 18 of the 24 worlds from 32 founders are still roomy after 16,384 steps. At 50 of 100 at most 6 of 24 are. So there are two states at high rates, and only one at low ones.

Queued with `lab/design.py meet-states`. Read with `lab/states.py`.

**Result, 23 December 2026.** 396 worlds, none died.

**The critical rate.** From the ring, the middle of six seeds, at 4,096, 16,384 and 65,536 tokens:

| meet, of 100 | 403103240: largest piece | others | 403103200: largest piece | others |
|---|---|---|---|---|
| 25 | 0.02, 0.01, 0.00 | 4.3, 4.7, 4.8 | 0.02, 0.01, 0.00 | 3.8, 4.4, 4.7 |
| 37.5 | 0.04, 0.02, 0.01 | 8.5, 10.2, 11.7 | 0.03, 0.01, 0.01 | 8.7, 11.6, 12.3 |
| **43.75** | 0.04, 0.03, 0.02 | 10.7, 16.9, 25.0 | 0.06, 0.04, 0.02 | **9.9, 17.5, 27.2** |
| **50** | 0.09, 0.11, 0.07 | **14.5, 19.5, 32.3** | 0.10, 0.12, 0.15 | 17.2, 18.6, 16.6 |
| 56.25 | 0.22, 0.23, 0.21 | 12.5, 17.7, 16.1 | 0.22, 0.21, 0.26 | 10.4, 18.0, 11.1 |
| 62.5 | 0.29, 0.29, 0.29 | 9.4, 10.1, 11.0 | 0.29, 0.31, 0.31 | 12.2, 8.3, 9.1 |
| 75 | 0.42, 0.42, 0.43 | 6.4, 7.5, 7.0 | 0.40, 0.42, 0.43 | 6.8, 6.5, 6.5 |

1. **Half right.** By the rule a critical rate shows in 403103200, at 43.75. In 403103240 the others are largest at 50, inside the range named, but the first step is 1.34 times and 1.4 was asked for.
2. **Right.** At the peak the others grow 2.2 and 2.7 times from the smallest to the largest world, and theory says 2.5. With the seeds drawn again, 9 of 10 cases lie between 1.5 and 3.4, so this does not prove the theory.
3. **Right.** From the ring no world is roomy.
4. **Wrong.** Of the 24 worlds from 32 founders at 100 of 100 none is roomy after 16,384 steps.

**There is only one state.** The roomy worlds of K2 were young. At 75 and 100 of 100 every world from 32 founders was roomy up to step 2,048, most still at 4,096, and all became crowded by 16,384. So the start is forgotten, only slowly.

**The critical rate** fits what is known of networks, in all it shows. Below it the largest piece is a smaller and smaller share of a larger world. Above it the share stays. Between the two, at 44 to 50 of 100, the other pieces grow with the world. One law passes the rule and the other misses it by little. So we call it **likely, not shown**.

**What this means for the question:** yes, a network has a critical point, and we can turn a world of ours through it. But the network there is a random one: the large piece clumps no more than its twin. So standing at such a point does not give structure by itself. Whether the growing laws go to a critical point by themselves is asked in K1.
