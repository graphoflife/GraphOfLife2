# Worlds without a size of their own

The author asked whether a network can have no size of its own, as water has none at its critical point. **It can, and two of our laws do it by themselves.** Nobody turned a knob to get them there. Whether they stand at a true critical point is not shown.

Zoom into a coastline and it still looks like a coastline. Nothing in the picture says how large it is. We say it has **no scale**. Water has this too, at one exact temperature and pressure, its critical point. There, droplets of every size lie within droplets of every size.

## Two ways to look

- **Zoom out.** Every agent averages the number of its links over larger and larger surroundings. With a scale, the averages become alike at some size. Without one, regions go on differing at every size.
- **Watch what breaks off.** With a scale, broken-off pieces have a typical size. Without one, there are pieces of every size, and the largest are as large as the world allows.

We played 14 laws with 16,384, 65,536 and 262,144 tokens, six worlds from each of two starts. Four laws have no scale in both ways, all from the [world without fights](#/notebook/a-world-without-fights): C4F3P1-B0H3-X2-L4K0, C4F2P1-B0H4-X2-L4K0, C4F2P1-B0H3-X2-L0K0 and C4F3P1-B0H3-X2-L0K0.

These are the pieces that broke off in `C4F3P1-B0H3-X2-L4K0-M2-T16384-S13`, in larger worlds of this law, and with five more seeds:

| agents in the piece | 16,384 tokens | 65,536 | 262,144 |
|---|---|---|---|
| 8 to 15 | 497 | 901 | 2,206 |
| 32 to 63 | 201 | 401 | 1,132 |
| 128 to 255 | 73 | 163 | 482 |
| 512 to 1,023 | 51 | 78 | 185 |
| 2,048 to 4,095 | | 43 | 88 |
| 8,192 to 16,383 | | | 62 |

Each time the size doubles, about two thirds of the pieces are left. This is so in all three sizes of the world.

## Would any network break like this?

No. We dealt out the links of each world again by chance. Every agent kept its number of links. In such a network one broken link takes off about one agent, or nobody. In our worlds with 65,536 tokens an agent that falls off with one broken link is on average in a piece of 877 to 2,018 agents in C4F3P1-B0H3-X2-L4K0, and of 1,240 to 1,989 in C4F2P1-B0H3-X2-L0K0. So whole regions hang on a single link, although there are plenty of links.

Both laws also stand this last test: their pieces grow with the world, from both starts. In C4F2P1-B0H4-X2-L4K0 and C4F3P1-B0H3-X2-L0K0 this was not so each time.

## Turning a knob on purpose

We also made a critical point by hand. Broken-off pieces lived on and could meet again by chance. When few agents meet, all stay in small pieces. When many meet, one large piece forms. Between the two, when 44 to 50 of 100 agents meet somebody in each step, pieces grow with the world, about as fast as theory says. One law passed our rule and another missed it by little, so this is likely, not shown.

But the network there is no more structured than a random one. **So a critical point alone does not build structure.**

## How sure is this?

- **No scale** is shown up to 262,144 tokens, which makes 33,000 to 41,000 agents. Nobody can play an endless world.
- **A critical point is a border between two states.** We have not seen the two sides in the laws that go there by themselves. That would need a knob.
- In all four laws only the largest piece lives on. That rule itself cuts off whatever hangs loose, and no agent could know it. The two best laws with a rule that agents can follow [do not go on growing](#/notebook/a-world-without-fights).
- Of the five predictions for the 14 laws one was right, one half right and three wrong. We had foreseen fewer laws without a scale than there are. The three predictions for the test with single links were right.
