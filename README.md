# Graph of Life 2

Agents stand on a network and hold tokens. They see only their neighbours, contest, breed, die, and move their links. The number of tokens never changes.

Every world has one number, like a cellular automaton. `C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1` is a whole world: capital letters ask questions, such as what is contested (C) or what happens when an agent dies (X), and the digits behind them are the answers. The nine questions about the law alone have 115,648 sets of answers (7,040 of them play the same worlds as another one), and more settings stand behind them.

**The question:** for which simple laws does the network, seen as one whole, get more complex the larger the world is, without limit? And can that be predicted from the rules alone?

- [The goal and what counts as a finding](CHARTER.md)
- [What earlier projects found](KNOWN.md)
- [How a world is numbered](CLAUDE.md#the-number-of-a-world)

```
cd engine
cargo test --release
cargo run --release -- run C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1 1024
```

The website: https://graphoflife.github.io/GraphOfLife2/. Its page [Learn](https://graphoflife.github.io/GraphOfLife2/#/learn) shows one step of any world in slow motion.

By Stefan Beeler. MIT licence.
