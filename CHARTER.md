# The goal

> **Find simple laws whose network, seen as one whole structure, gets more complex the larger the world is, without limit. Then predict that from the rules alone.**

## Why this question can be answered

- A network of T tokens can be described in about T log T bits. A purely random network already comes near that, so more bits is not more structure.
- If regions far apart know nothing of each other, twice the world is only twice the complexity. Growth beyond that needs order that reaches across the world.
- So we measure **shared structure**: how much one half of a network tells about the other. As the world grows it can stop, grow like a logarithm, or grow as a power law without limit.

## What every world obeys

1. The total number of tokens never changes, and nothing can explode: the work of a step is in proportion to the tokens.
2. Agents see and change only their neighbourhood. One option breaks this and is marked: only the largest piece of the network survives, the rule of the original Graph of Life.
3. No tuned constants. The one rate that cannot be avoided is the chance of a change when a mind is copied. It is never tuned: a finding is repeated at three values.
4. A world is its address. The same address gives the same world, on every computer.

## What counts as a finding

- Every reading is taken on the network and on its **random twin**, which has as many links for every agent and is otherwise chance. Only the difference counts.
- The prediction is written down before the run and never reworded. What was read afterwards is marked as such.
- Growth is claimed only if the next size was predicted before it was played, and the prediction held.
- What the rules of a small neighbourhood fail to predict is what we call emergent.
- A finding from finite worlds supports a claim about endless ones. It does not prove it.
