# Graph of Life 2

Read `CHARTER.md` first: it holds the goal and what counts as a finding. `KNOWN.md` says what earlier projects found.

## Where things are

- `engine/src/life/` (Rust, no dependencies) is **the engine**. Read `engine/src/life/DESIGN.md` before you change it: it says how a step works, and the rules for its code. One table, `table.rs`, holds all settings with their words. Numbers, menus, texts and programs are made from it. `phases/` holds the parts of a step, `mind/` the minds, `program/` writes a world as a Python program, `story.rs` its slow motion for the page Learn, `draw.rs` worlds by chance.
- Beside it, for any network: `structure.rs` measures it, `shape.rs` describes it in some forty numbers and says how far two are apart. `geo.rs` and `geo/` grow graphs from points in a box (page 3DWorldGen, numbers like `GP5s2-K4f2-N4096-S1`). `cousin.rs` finds the graph of 3DWorldGen that looks most like a network. In `geo/` do not use `sin`, `exp`, `ln` or `powf`: `plain` has versions that give the same digits in every browser.
- **The old engine** is everything else in `engine/src/`, with the program `gol2`. `known/old-engine.md` explains its numbers, its parts and its commands. You need it to read findings from before 30 December 2026. Build nothing new on it.
- `lab/` (Python 3.12, numpy): `worlds.py` asks for worlds, plays them and keeps them in `atlas/worlds.db`, which is not committed. **Every world that is played belongs there, whatever it is played for,** because the Atlas shows what stands there: an experiment puts its worlds in the queue with `ask`, or hands them over with `keep`. `everything.py` brings in what experiments kept elsewhere. `export.py` writes what the site shows, `server.py` serves it on this computer (port 8020). `interesting.json` holds the worlds the author marked, `carry.py` carries numbers of the old engine over, `hold.py` compares both engines. `cousin.py` tests the search for cousins and makes its library. The runs on the new engine: `spaces.py` (T19), `climb.py` (T20), `rules.py` (U18), `larger.py` (U19), `remade.py` (U20), `huge.py` (V1). Most other files belong to older experiments: each says so at its top.
- `site/`: the website. `js/app.js` lists the pages. World is `page-life.js` with `life-*.js`, Learn `page-life-learn.js`, Cousin `page-cousin.js`, Simpler `page-simpler.js` (the marked worlds beside what is left of them; not in the menu, the tree links to it), Atlas `page-atlas.js`, 3DWorldGen `page-worldgen.js`. `graph.js` draws a network, `looks.js` holds the colours. `build.sh` builds the engine for the browser.
- The page Space plays rules of its own (`matter.js`, the same as `lab/tissue.py` `strict` and `lab/matter.py` `push`). It goes when World can do the same.
- Choices on Compare and remarks on World stay on this computer and are never published.
- `META.md`: all branches on at most three A4 pages, for the page Meta-analysis. The branches stand in three groups by how telling they are, not by how new. `tests/site.mjs` refuses the page if a limit is broken: do not raise a limit to fit something new in, take something weaker out.
- `tree/`: one file per research branch. `notebook/`: findings. `known/`: earlier experiments, one row each.

## Commands

- Cargo is at `~/.cargo/bin/cargo` and not on the PATH. Test: `cd engine && ~/.cargo/bin/cargo test --release`.
- Python is `/usr/bin/python3.12`. `python3` is another version, without numpy.
- One world: `engine/target/release/life run start 1024`. Every command takes a number, an example (`life examples`) or words: `life name "start;births=mind;seed=3"`. `life settings NUMBER` tells every setting, `life all-settings` the table, `life any LIMITS HOW_MANY LUCK` draws worlds by chance (`births=1*5|2`: the first answer five times as often), `life program NUMBER` writes the Python program, `life cousin NUMBER STEPS ROUNDS` finds the cousin, `life dealt NUMBER AT STEPS` deals all links out again and plays on.
- After a change in `engine/src/life/`: the cargo tests, `python3.12 tests/life_program.py` (the Python programs must play the same worlds: **a rule changed in the engine must be changed in `program/` too**), `./build.sh`, then `node tests/life_menus.mjs`, `node tests/life_learn.mjs` and `node tests/life_cousin.mjs`.
- After a change in `geo.rs`, `shape.rs` or `cousin.rs`: `node tests/worldgen.mjs`, `node tests/cousin.mjs`, and `python3.12 lab/cousin.py library` if a cargo test asks for it.
- Always: `node tests/site.mjs`.

## The number of a world

**Every world has one number, whatever its settings are, and records, pages and texts use only that.** For example `Ocbud-C2-B0-H0n1-U0-K0-D0-M1-W1:4-T4096-S1`.

- `O` comes first and holds the order of a step, one small letter for each phase: `i` tokens come and go, `f` tokens run, `g` gifts, `c` contest, `b` births, `n` new links, `u` links end, `d` deaths, `m` minds change. All of them come in every step. A phase may stand there twice, and one that is not there is not played.
- `q` behind a capital says whether a mechanic is played all at once (left out), or one after another: `q1` by chance, `q2` the richest first, `q3` the poorest first. `Uo` says it for paying for links.
- Each other capital letter asks a question, and what stands behind it is the answer. Small letters behind a capital are details of it. The dashes are only for the eye. `T` is the tokens, `S` the seed.
- **What a number leaves out:** a detail at its usual value, and a question that means nothing in this world.
- A new setting gets a new letter, so that no number changes its meaning.
- In the lab, let the engine read and change numbers. Never cut a number apart by hand.

## How research is done

1. Look in `KNOWN.md` and in the Atlas first. Reading is cheaper than running.
2. Every experiment names the closest earlier one and says what is different.
3. Write the prediction, then run, then look after each run whether another one is needed.
4. A result is *shown*, *too small to matter*, or *not shown within the budget*.
5. The author picks branches on the tree. Until then, follow the recommendation. Picked branches get four fifths of the CPU time.
6. After each branch result, rewrite the `## Summary` at the top of its file in `tree/`: asked, found, open, where it stands, at most 130 words. It names the newest experiment and the date, and `tests/site.mjs` refuses one that lags behind. A new branch starts with one. Correct also the summaries of other branches that the result touches.
7. Then weigh all branches again in `META.md`, change its date, and check its sentences against the tree.
8. After each branch result, report it in a few sentences with at most three suggestions.

## Limits

Four workers at the lowest priority, 6 GB of memory, 10 GB of disk, no question over one day. Every run is visible on the Lab page.

## Never touch

- The folders `GraphOfLife`, `OEE-Sandbox` and `GraphOfLife-OEE` next to this one are archives: read only.
- Ports 8000 to 8012 belong to other programs. This project uses 8020.
- Never publish personal details other than the byline on the site.

## Writing

Simple English and short sentences. No unexplained terms. Numbers on pages come from committed scripts. Check the automatic tests after every push.
