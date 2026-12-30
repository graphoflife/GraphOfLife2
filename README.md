# Graph of Life 2

Agents stand on a network and hold tokens. They see only their neighbours, contest, breed, die, and move their links. Tokens are never made or lost by accident.

Every world has one number, like a cellular automaton. `Ocbud-C2-B0-H0n1-U0-K0-D0-M1-W1:4-T4096-S1` is a whole world. The first part says what happens in a step, and in which order: here contest, births, links that end, deaths. Then capital letters ask questions, such as what is contested (C) or how the gap closes when an agent dies (D), and what stands behind them is the answer.

**The question:** for which simple laws does the network, seen as one whole, get more complex the larger the world is, without limit? And can that be predicted from the rules alone?

- [The goal and what counts as a finding](CHARTER.md)
- [What earlier projects found](KNOWN.md)
- [How a world is numbered](CLAUDE.md#the-number-of-a-world)

```
cd engine
cargo test --release
cargo run --release --bin life -- run start 1024
```

The website: https://graphoflife.github.io/GraphOfLife2/. Its page [Learn](https://graphoflife.github.io/GraphOfLife2/#/learn) shows one step of any world in slow motion.

By Stefan Beeler. MIT licence.
