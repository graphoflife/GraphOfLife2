# How we measure structure

A network can be large without being complex, and a random one is full of detail that means nothing. So every reading is taken twice: on the network, and on its **random twin**, which has as many links for every agent and is otherwise chance.

## Clumping

Give every agent a number: how many links it has. Now let every agent average that number over its surroundings, and make the surroundings larger step by step. By chance the averages soon become alike everywhere. If busy agents stand together in busy regions, the averages stay different for longer.

Clumping compares the two: the spread of the averages, divided by the spread when the same numbers are dealt out at random.

- It stays **flat** when agents are alike only nearby.
- It goes on **rising as a power** when there are regions within regions within regions.
- It goes on **falling** when the network is more regular than chance, like a crystal or a perfect nest.

## Checked on networks we know

| network of 65,536 agents | power of growth |
|---|---|
| closed grid | 0 |
| random links | 0.1 |
| random links with hubs | 0.1 |
| grid with links added by chance | -0.1 to 0 |
| grid with links added by regions within regions | 0.6 to 0.8 |
| perfect nest of fours | -1.0 |

## A measure that did not work

Our first idea was to cut the network into halves, quarters and so on, and ask what one part tells about the part beside it. On test networks it worked. On networks with large hubs the random twin showed as much shared structure as the world. The cutting itself made parts alike. So its results are not used.
