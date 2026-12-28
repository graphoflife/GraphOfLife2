---
id: D
title: Who beats whom
status: open
choice: none
recommendation: follow
closest: S-E066, Z-F03
---
## Summary
- **Asked:** Does it matter which game two agents play?
- **Found:** In one law not shown, as long as somebody can lose: 45 of 51 games differ by no more than luck. In three others nobody can lose, and in three one agent is linked with a third of the world or more. In worlds drawn by chance it does matter (U6): where a move can never lose, there are fewer births and fewer kinds of lives. The safe move itself is the reason, not that fewer fights are won (U13).
- **Open:** Nothing.
- **Stands:** Finished. Its doubt, that structure may be left over from the beginning, became tree J. Asked again over all settings in U6 and U13.

*Covers all up to D1. Updated on 28 December 2026.*

## Question
Does the game that is played on the links shape the network?

## Why
There are 51 games of who beats whom. Every world so far played rock, paper, scissors. A game without a circle has a best move, and then everybody makes it and nothing changes hands. A game with circles keeps the tokens moving. One of the two laws that keep growing, C1F1P1-B0H3-X2-L0K1, is played with a game.

**What speaks against it:** colours that beat each other in a circle did not make bodies more complex in an earlier project (S-E066). It did not look at the network.

## D1. All 51 games
C1F1P1-B0H3-X2-L0K1 with each of the 51 games, 4,096 and 16,384 tokens, seeds 1 to 3, from the ring, for 4,096 steps, 306 worlds. 12 of the games have a circle of moves that beat each other, 39 have none.

**Then**, with new seeds 4 to 9 and from both starts, the three games with the highest clumping at 16,384 tokens and the three with the lowest, at 4,096, 16,384 and 65,536 tokens, 216 worlds. The rule for growing is the usual one: the median rises at both steps and ends at 2 or more, from both starts. Three seeds cannot rank 51 games, so only the new seeds count for that.

**A difference counts** if it holds at both sizes: of all pairs of one game with a circle and one without, at least three quarters lie the same way (by the median of three seeds).

**Closest earlier experiments:** S-E066, which looked at bodies and not at the network, and A2, where this law was found with rock, paper, scissors only.

**Prediction, written on 22 December 2026 before these runs:**
1. With a circle more tokens change hands per agent and step. This counts.
2. With a circle the network clumps more. This counts.
3. All three best games grow with the new seeds, and none of the three worst.
4. Rock, paper, scissors is not among the three best.

**Result, 22 December 2026: which game is played was not shown to matter, as long as somebody can lose.** Read with `lab/games.py` and `lab/games.py again`, 522 worlds.

1. **Wrong.** With a circle not clearly more tokens change hands: 59 and 62 of 100 pairs of games lie that way at the two sizes, where 75 were asked for.
2. **Wrong.** With a circle the network does not clump more: 55 and 47 of 100 pairs. The middle game has 10.9 with a circle and 11.0 without at 16,384 tokens.
3. **Half wrong.** Two of the three best games grow from both starts with new seeds, 6 and 13. Game 12 does not grow from the small start (4.4, 3.6, 4.4). None of the three worst grows from both.
4. Held, but it says nothing, because the games cannot be told apart.

**The games do not differ by more than luck.** Leaving out six games that stand apart, the means of the other 45 spread by 0.62 at 16,384 tokens (log2 of 1 + clumping). Seeds alone would give 0.65. So the ranking of 51 games is a ranking of luck, and rock, paper, scissors was as good a choice as any.

The six that stand apart:
- In games 0, 2 and 9 nobody can lose. From the ring nothing ever happens.
- In games 23, 32 and 36 one agent is linked to 30% or more of the world.

**Read afterwards, not foreseen, and perhaps the most important line here:** from 32 founders the games in which nobody can lose do grow structure: 3.4, 7.1 and 10.6. There is no contest in these worlds and nobody dies. Agents only pass tokens on and have children until the tokens are spread out, and then all stands still. Together with E3, where most of the new laws come to a stop too, this raises a doubt about the whole search: **is the structure we measure left over from the time when the world filled up, and not something that agents keep making?** That needs its own experiment.
