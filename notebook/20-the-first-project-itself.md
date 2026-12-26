# The first project itself

The author asked: can every world of the first Graph of Life be made here? **The answer was no, although we had said yes. Now it is yes.** This page tells what was missing, how we know that it is right now, and which of our results stay.

## What was missing

Our laws were made to be simple and fast. An agent acts once in a step and picks from a few answers. In the first project a step has two halves, births and then the game. Each brain is a neural net that works with real numbers and writes messages to its neighbours. No digits of ours could give that. Our law 321213222, which we called "the original", is only like it.

## What is here now

The algorithm itself, with all 70 settings under their old names, in every combination the old program allows. On the page [World](#/world/B2,seed=1) choose "The first project" and change what you like. Some worlds to begin with:

- `B1,seed=1`: the plain first Graph of Life, with large brains. It plays slowly.
- `B2,seed=1`: its second baseline, whose network cannot break.
- `B2,valence=0,seed=1`: the same without a limit on links.
- `B2,contest=lottery,allow_revolutions=off,seed=1`: chance decides who wins a place.

## How we know that it is the same

A world hangs on luck, so two programs never make the same one by themselves. So we gave both the same luck. The old program wrote down every random number it drew, and ours read them. We did this for 55 worlds, and every value of every setting was used in at least one. Only the network at the start was handed over ready made. **After every step both had the same agents, the same tokens and the same links.** One setting has a limit: if brains see no random numbers, the two part after some 20 to 50 steps, because then the last digit of a sum decides. Later we added 200 rules that the first project wrote by hand to play in place of brains. Six worlds full of them were the same too.

Then both programs played B1 and B2 for 1,000 steps, each with its own luck: 8 worlds of each kind in the old program, 24 in ours. Such worlds should look alike, but not be the same. **They do: none of 42 readings differs more than chance allows.** Middle worlds:

| after 1,000 steps | B1, old program | B1, ours | B2, old program | B2, ours |
|---|---|---|---|---|
| agents | 1,388 | 1,342 | 2,996 | 3,224 |
| links for each agent | 1.57 | 1.68 | 2.88 | 2.75 |
| steps between two agents | 9.6 | 9.8 | 5.3 | 5.5 |
| inequality of tokens | 0.46 | 0.46 | 0.50 | 0.50 |
| births, for each agent and step | 0.035 | 0.033 | 0.010 | 0.010 |
| tokens staked at home | 0.28 | 0.30 | 0.79 | 0.81 |
| seconds for one world | 3,764 | 278 | 7,015 | 48 |

## Which results stay

No address of ours has changed its meaning. So whatever we found out about our own laws stays true.

| branch | what happens |
|---|---|
| A, C, D, E, F, G, H, I, J, K, L, M, O, Q, R, T | stay. They ask about our own laws. Where they say "the original law", read "our simple relative of it" |
| B1, B2, S1, S10 | stay. They read the real worlds of the first project |
| P1, P3, P4 | stay, as results about our laws |
| S2 to S9 | stay |
| B3, B4 | must be played again: which rule makes larger worlds more structured? |
| N1 to N6 | must be played again: do the findings of the first project come out again? |
| P2 | must be played again: what do the rules of B2 do? |

So nine experiments of some hundred must be played again, and no branch starts from zero.

## What we plan

The first two are being played since the evening of 26 December 2026.

1. **N7 and N8.** The six findings, and the rules of B2, in the true copy and with more worlds than the first project had.
2. **B5.** Change one setting at a time, and see which one makes larger worlds more structured.
3. **M6.** Search all the settings for healthy worlds with many kinds of lives. The first project looked at 50 and found none.

One thing is still not possible: to mix both kinds of rules in one world, such as springs and veins from here with the brains from there.
