---
id: V
title: Huge worlds foreseen
status: open
choice: author
---
# V. Huge worlds foreseen

## Summary
- **Asked:** Can we say how a world with a million tokens will look, from smaller worlds of the same law?
- **Found:** Nothing yet.
- **Open:** All of it. V1 compares three ways to foresee the network, and then plays the real world.
- **Stands:** V1 waits for the worlds of U19.

*Covers all up to V1. Updated on 2 January 2027.*

## Question
Can the shape of a very large world be foreseen from smaller ones of the same law, before it is played?

## Why
**The author asked for it.** Open-ended growth is a question about very large worlds, and these are slow. If a law can be followed from size to size and foreseen, we can speak about sizes we cannot play. And if the real world is not as foreseen, something new happens there. That is just what we are looking for.

The charter asks the same: growth is claimed only if the next size was predicted before it was played.

## What is known
- In a first look at 24 worlds of the old engine, simple numbers of the next size were foreseen within 1 to 7% by drawing a straight line. It was no test.
- Most young worlds are still changing. In U17 only 26 of 162 living worlds had settled at step 1,024. So here a world is foreseen at the same age, not in its final state.
- 3DWorldGen grows graphs of any size from a few rules. For 82 of the 372 worlds in the Atlas that reached the last step, it has a graph that looks much like them. But for 41 of these a network by chance looks just as much like the world.

## V1. A million tokens
**Closest earlier experiments:** U8 on the old engine, where only “does it go on growing” was foreseen, and K3, which went to 262,144 tokens. New here: the whole shape is foreseen, in some forty numbers, and the size is 1,048,576 tokens.

**Played** (`lab/huge.py`): 24 laws, drawn by chance from those of U19 that live in all sizes and whose largest world takes less than an hour. So slow minds are left out. Each is played with 262,144 tokens, two seeds, 1,024 steps. Then the computer writes down how the world with 1,048,576 tokens will look. Only then is that world played, with two seeds.

**Three ways to foresee it:**
- **last:** it looks like the world that is four times smaller.
- **line:** each number goes on as it went over the last three sizes.
- **cousin:** the graph of 3DWorldGen that looks most like the smaller world, grown with four times as many points.

**Two marks:** how far two seeds of the real world are apart (nothing can be much better), and how far a network by chance is, with as many links for everybody (everything should be better).

**Predictions, written on 2 January 2027 before U19 was played:**
1. **V1a.** The line is nearer to the real world than the last size in 13 to 20 of the 24 laws.
2. **V1b.** The line is nearer than chance in at least 18.
3. **V1c.** In the middle the line is at most twice as far from the real world as its second seed.
4. **V1d.** The grown cousin is nearer than chance in at least 12 laws, but nearer than the line in at most 4. So to foresee numbers, numbers are better. The cousin's use is another one: it can be looked at.
5. **V1e.** The number of agents is foreseen within 5% in at least 20 laws. Kinds of lives are less than 1.1 times as many as in the world four times smaller, in the middle.

**What would be a discovery:** a law whose real world is much farther from the line than its two seeds are from each other. Then something happens in large worlds that small ones do not show. Each such law is looked at by itself.
