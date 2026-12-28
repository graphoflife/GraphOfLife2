# The first project itself

The author asked: can every world of the first Graph of Life be made here? **The answer was no, although we had said yes. Now it is yes.** This page tells what was missing, how we know that it is right now, and which of our results stay.

## What was missing

Our laws were made to be simple and fast. An agent acts once in a step and picks from a few answers. In the first project a step has two halves, births and then the game. Each brain is a neural net that works with real numbers and writes messages to its neighbours. No digits of ours could give that. Our law C3D2F1P2-B1H3-X2-L2K2, which we called "the original", is only like it.

## What is here now

The algorithm itself, with all 70 settings under their old names, in every combination the old program allows. On the page [World](#/world/C5i1.5k0.3D2P0-B3c10k1l2-X4c1m1o100-L8n2v8K2-M8-R1f1:100l4p20-T10000-S1) begin with B1 or B2 and change what you like. Some worlds to begin with:

- B1, `C5D2P0-B3h1-X4c1-L8K2-M8c0f1h50.45.40.35.30w30-R1f1:100l4p20-T10000-S1`: the plain first Graph of Life, with large brains. It plays slowly.
- B2, `C5i1.5k0.3D2P0-B3c10k1l2-X4c1m1o100-L8n2v8K2-M8-R1f1:100l4p20-T10000-S1`: its second baseline, whose network cannot break.
- `C5i1.5k0.3D2P0-B3c10k1l2-X4c1m1o100-L8n2K2-M8-R1f1:100l4p20-T10000-S1`: B2 without a limit on links.
- `C5i1.5k0.3D1P0-B3c10k1l2-X4c1m1o100-L8n2v8K2-M8-R1f1:100l4p20-T10000-S1`: chance decides who wins a place.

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

Our laws play what they played before. So whatever we found out about our own laws stays true.

| branch | what happens |
|---|---|
| A, C, D, E, F, G, H, I, J, K, L, M, O, Q, R, T | stay. They ask about our own laws. Where they say "the original law", read "our simple relative of it" |
| B1, B2, S1, S10 | stay. They read the real worlds of the first project |
| P1, P3, P4 | stay, as results about our laws |
| S2 to S9 | stay |
| B3, B4 | must be played again: which rule makes larger worlds more structured? |
| N1 to N4, N6, P2 | were played again: the findings come back, see below |
| N5 | was played again as N8: memory does not win, as then |

So nine experiments of some hundred must be played again, and no branch starts from zero.

## Do its findings come back?

**Yes, all eight we asked about.** We played 430 worlds with new seeds, most parts with more worlds than the first project had.

| finding | then | now |
|---|---|---|
| agents grow in step with tokens, exponent | 1.00 | 1.01 |
| sizes spread more where brains never change | 0.45 against 0.17 | 0.45 against 0.11 |
| worlds that die if the highest bidder wins | 4 of 6 | 19 of 24 |
| worlds that die if there is a raffle | 0 of 12 | 0 of 24 |
| largest piece if broken-off pieces live on | under 1% | 0.07% or less |
| larger worlds live longer, rank correlation | 0.93 | 0.87 |
| worlds of B2 that never break | 9 of 10 | 16 of 16 |
| agents with a single token in B2 | 52% | 53% |
| agents that remember the last game, where half were dealt | 25% | 23% |

Three details came out differently. Small worlds of 3,200 tokens are fuller than larger ones, and half of them died. B2 holds together without a limit on links in 10 of 16 worlds, so that rule helps but is not needed. And if half of all tokens must stay at home, 46% of the agents are poor, not 37%.

Under our own law, which only looks like this one, most of these findings had not come back. So the two are different worlds. All numbers are on the [Tree](#/tree), branch N.

## What comes next

1. **Healthy worlds.** We searched all settings. Of 400 worlds drawn by chance, 3 were healthy, and of 124 that differ from B2 in one setting, 11. The first project looked at 50 and found none. One lucky world proves nothing, so we played the best 12 again with new seeds. Seven had been lucky, but five are really healthy: 28 of their 30 worlds. They share one thing: **a link is never cut because nobody uses it.** B2 itself, which cuts such links, is healthy in none of six worlds. Three of the five were played again with four times the tokens. They stay healthy, in 16 of 18 worlds. But they hold no more kinds of lives than before: a larger world is more of the same (branch M). And the rule is no recipe: of 300 worlds drawn by chance only one was healthy without such cuts, and none with them (branch U).
2. **Growth, from scratch.** We drew worlds by chance from all settings and played the 499 living ones four times larger. About one in five has clearly more structure then. But in the middle a larger world has only 1.04 times as many kinds of lives. The 51 worlds that grew twice are played again, larger and longer (branch U).
3. **Single rules, from scratch.** We drew 150 worlds for each of 13 questions and played each world twice, with one rule changed. Seven rules showed a difference. Death of old age brings over four times as many births, but fewer worlds live. Food from only 8 springs starves small worlds. Whom a parent chooses, whether a mind remembers, and whether births or the contest come first showed nothing (branch U).

## One engine for all worlds

At first the first project's algorithm stood beside our laws, as an engine of its own. Since 27 December 2026 both are one engine, and since 28 December they have one list of settings. Nothing in a number says any more from which project a rule came. A world is one number, and it names every setting that is not the usual one.

A step has six parts: what is contested, when a child is born, what happens at a death, how links move, which minds decide, and what comes first. **Each part can follow the rules of either project.** So there are worlds now that neither project could make:

- `C5i1.5k0.3D2P0-B3c10k1l2-X4c1m1o100-L8n2v8K2-M4-R1f1:100l4p20-T10000-S1`: B2 with our small neural nets in place of its brains. It plays some ten times faster.
- `C4F2P0-B3c10k1l2-X4c1m1o100-L8n2v8K0-M8-R1f1:100l4p20-T10000-S1`: B2 without fights. Food runs downhill, as in our quietest laws.
- `C3D2F1P2-B1H3-X4c1m1-L2K2-M2-T4096-S1`: one of our laws, where the dead are treated as in the first project.

Some rules only look alike in the two projects. Then both are there, under different names. Where two rules do not go together, the engine refuses and says why.

Nothing old has changed by this. 240 worlds of the engine before, and 61 worlds of the old program, came out the same, link for link. What the mixed worlds are like is not known yet. We have only checked that no token is lost and no link broken, in some 1,300 of them.
