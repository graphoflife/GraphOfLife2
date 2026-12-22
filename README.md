# Graph of Life 2

Agents stand on a network and hold tokens. They see only their neighbours, contest, breed, die, and move their links. The number of tokens never changes.

Every world has a number, like a cellular automaton. There are 115,648 laws (7,040 of them play the same worlds as another one), and an address such as `321213222-g0-m3-u4-t4096-s1` is a whole world.

**The question:** for which simple laws does the network, seen as one whole, get more complex the larger the world is, without limit? And can that be predicted from the rules alone?

- [The goal and what counts as a finding](CHARTER.md)
- [What earlier projects found](KNOWN.md)
- [How the law is numbered](CLAUDE.md#an-address)

```
cd engine
cargo test --release
cargo run --release -- run 321213222-g0-m3-u4-t4096-s1 1024
```

The website: https://graphoflife.github.io/GraphOfLife2/. Its page [Learn](https://graphoflife.github.io/GraphOfLife2/#/learn) shows one step of any world in slow motion.

By Stefan Beeler. MIT licence.
