# A world without fights builds structure too, and repairs it

In all worlds so far agents took tokens from each other, or shared them. In the flow world nobody fights. **Even so, seven of its laws build structure that grows up to worlds of 65,536 tokens. And when we destroy the structure, it comes back.** In four of them it goes on growing at 262,144 tokens.

## The new rule

It comes from an older project of the author and is the answer C 4.

- **Eat, or dam.** Everybody eats one token of the food at its own place. Or it dams the place: then it eats nothing, and no food leaves.
- **Food runs downhill.** From each place without a dam one token goes to the neighbour with the least food.
- **Tokens wear off.** Each token an agent holds falls off with a chance of 1 in 32 and becomes food again.

So nobody can rest. Who gets no food wears away.

## Growing with the size of the world

We played forty of these laws, and eight grew. Then we played the eight four times longer, for 16,384 steps, because some of their large worlds had not been finished. Seven still grow. Clumping over the random twin, the middle of six worlds:

| world | from the ring: 4,096, 16,384 and 65,536 tokens | from 32 agents |
|---|---|---|
| `C4F2P1-B0H3-X2-L2K0-M2-R0f32-T4096-S1` | 3.0, 4.1, 5.6 | 2.6, 4.3, 6.0 |
| `C4F2P3-B1H4-X2-L4K0-M3-R0f32-T4096-S1` | 6.9, 14.2, 22.3 | 8.2, 13.0, 20.6 |
| `C4F2P3-B0H3-X2-L4K0-M3-R0f32-T4096-S1` | 3.8, 8.7, 15.2 | 4.1, 7.2, 13.2 |
| `C4F3P1-B0H3-X2-L4K0-M2-R0f32-T4096-S1` | 4.9, 12.6, 27.9 | 4.4, 12.7, 35.0 |
| `C4F2P1-B0H4-X2-L4K0-M2-R0f32-T4096-S1` | 5.5, 8.7, 18.6 | 3.4, 9.7, 28.2 |
| `C4F2P1-B0H3-X2-L0K0-M2-R0f32-T4096-S1` | 5.6, 9.4, 26.9 | 3.0, 12.5, 24.3 |
| `C4F3P1-B0H3-X2-L0K0-M2-R0f32-T4096-S1` | 5.7, 13.9, 26.6 | 5.8, 13.8, 28.0 |

The eighth, C4F3P1-B0H4-X2-L0K0, fell back when it was played longer.

And four times larger, with new seeds and a longer ruler. A law goes on if clumping is at least 1.2 times larger at 262,144 tokens than at 65,536, from both starts:

| law | from the ring: 65,536 and 262,144 tokens | from 32 agents | goes on |
|---|---|---|---|
| C4F2P1-B0H3-X2-L2K0 | 4.8, 8.8 | 6.7, 6.9 | no |
| C4F2P3-B1H4-X2-L4K0 | 17.2, 16.0 | 17.6, 19.1 | no |
| C4F2P3-B0H3-X2-L4K0 | 20.0, 39.0 | 26.7, 32.0 | no, by a hair |
| C4F3P1-B0H3-X2-L4K0 | 26.0, 63.3 | 30.3, 57.5 | yes |
| C4F2P1-B0H4-X2-L4K0 | 22.1, 42.5 | 19.6, 43.6 | yes |
| C4F3P1-B0H4-X2-L0K0 | 42.4, 36.6 | 26.0, 39.2 | no |
| C4F2P1-B0H3-X2-L0K0 | 27.7, 36.2 | 33.0, 68.9 | yes |
| C4F3P1-B0H3-X2-L0K0 | 22.3, 44.5 | 33.5, 41.0 | yes |

This does not hang on the two rates that had to be chosen. When tokens wear off twice as fast or half as fast, or when copies change twice or half as often, 7 or 8 of the 8 laws grow each time.

## Coming back after being destroyed

We let a world grow, dealt its links out again by chance, and let it go on. Every agent kept its tokens, its mind and its number of links. Only the structure was gone.

- **In the flow world it came back in all eight laws**, from both starts.
- **In the six older laws that grow**, with fights, it clearly came back in one, C3D2F2P1-B0H3-X2-L1K0, and not in another, C2D1F3P2-B0H3-X2-L0K0. The other four lie between. Most of these worlds build their network once, and then it stands.

In C4F2P1-B0H3-X2-L2K0 half of the agents are younger than ten steps. Its structure is back after about 64 steps. Later we searched all 2,048 laws of the flow world and found one more that grows and is about as busy, C4F3P1-B0H3-X2-L2K0.

## What is not there

- **No groups that last.** We followed small dense groups for 2,048 steps, in four laws of the flow world and in seven others. Hardly any group kept its place while all its members were replaced. So the structure as a whole is kept up, while every knot in it comes and goes.
- **The older flow world itself does not grow.** The two laws nearest to it stay nearly pure trees.

## What we foresaw and what we did not

- That at least 5 of the 17 most promising laws grow: wrong, 3 did.
- That the finding holds at other rates, and in worlds played four times longer: foreseen, and right.
- That structure comes back in only two of the eight laws for sure: wrong, it came back in all.
- That at least 5 laws go on in worlds four times larger still: wrong, 1 did, but the ruler was too short. With the longer ruler we said again at least 5: wrong, 4 did.

## How sure is this?

- **Beyond 65,536 tokens four laws go on, and four are not shown to.** The four that go on are marked in the table below. This page once said that most laws level off there. That was a mistake: our ruler ended too early in worlds of that size. It is longer now, and all these worlds were played again with new seeds.
- Clumping goes up and down over time, so single worlds of one law differ a lot. When we draw the six worlds of a law again by chance, each of the seven laws still grows in 78 to 100 of 100 cases.
- In all eight laws only the largest piece of the network lives on. That rule is not local: no agent could know it. We put six rules in its place that agents can follow. With none of them a law grows. In the search through all laws two were found that grow with a rule agents can follow, and in which agents come and go: C4F3P0-B0H2-X3-L4K0 and C4F3P0-B0H2-X3-L6K0. But both have one crowded centre, where other laws get more and more centres. And neither stood every test: when tokens wear off twice as fast they build little, and at 262,144 tokens neither goes on from both starts. Their structure does come back after it was destroyed. Three more local laws pass our test for growth, but they are at rest: hardly anyone is born in them. We also let pieces break off and live on by themselves. Then the world falls into thousands of tiny pieces.
- Four of the eight laws had been picked after a first look with another seed. The other four came out of 34 laws nobody had looked at.
