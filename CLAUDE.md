# Graph of Life 2

Read `CHARTER.md` first: it holds the goal and what counts as a finding. `KNOWN.md` says what earlier projects found.

## Where things are

- `engine/` (Rust, no dependencies): `law.rs` holds the laws, `names.rs` their numbers, `games.rs` the games, `mind.rs` the minds, `world.rs` plays a step, `structure.rs` measures any network, `shape.rs` describes one quickly in some forty numbers and says how far two are apart (`gol2 shape NUMBER STEPS`, `gol2 shape-names`; `lab/shape_scales.py` finds its units), `measure.rs` reads a world, `deal.rs` deals the links of a living world out again (tree J), `groups.rs` follows dense groups from step to step (tree G), `trace.rs` records one step in slow motion for the page Learn. The program `gol2` prints JSON lines.
- `lab/` (Python 3.12, numpy): chooses, plays and judges runs. `variety.py` says which worlds are healthy and how many kinds of lives they hold (tree M). `forecast.py` says from the answers of a law whether it makes loops (tree E). `atlas/` holds its database, which is not committed.
- `lab/organic.py` searches for worlds with wide loops, long ways and no hubs (O3 in tree O).
- `lab/missing.py` plays the rules of the two older projects that were built last, and springs, veins and head counts (tree P to R).
- `lab/original.py` runs the program of the first Graph of Life itself, from a copy, and `lab/start.py` asks what hangs on the start (tree S).
- `engine/src/names.rs` reads and writes the number of a world and holds the table of all settings. `engine/src/rules.rs` says which settings mean something beside which others. `engine/src/world/` holds the parts of a step (`contest`, `births`, `links`, `deaths`, `look`, `food`). Six questions have one large answer each, with many details (C 5, B 3, X 4, L 8, M 8, R 1), and small ones: `Parts` says which are played. The large ones came from the first Graph of Life. `lab/same.py` compares a world that has all of them with its old program: `luck` gives both the same luck, `play` each its own (tree S11). `lab/portrait.py` draws networks of both side by side. `site/js/settings.js` holds all settings in simple words, as 80 menus in 12 groups for the pages World and Learn: one menu may stand for several settings that go only together, and `LOCKS` says what a setting needs to mean something. A locked menu only stands on the page: the number of a world may still name such a detail. `site/js/menus.js` draws them. `node tests/settings.mjs` compares locks and answers with the engine and tries every choice (`PART=1/3` plays a third of it).
- The button "Random world" on the page World: `site/js/draw.js` draws a whole world within limits, `site/js/limits.js` is the dice beside each menu where they are set. `node tests/draw.mjs` asks for every answer of every menu once and checks that it comes.
- `lab/space.py` says whether a network is a space and of how many dimensions. `lab/tissue.py` grows worlds by dividing like cells, outside the engine (`strict` is its best rule so far), `lab/matter.py` lets tokens form packets in such a world and packets form lumps (`push`), and `lab/cores.py` searches our own laws for a core of three dimensions (tree T).
- `tree/U-from-scratch.md`: since 27 December 2026 every question is asked again over all settings, in worlds drawn by chance (`lab/fresh.py`), never picked from an older result. `lab/small.py` says how small a world may be (4,096 tokens and 1,024 steps for a first look), `lab/shared.py` plays 1,000 worlds and asks which settings decide, `lab/bigger.py` which of them grow, `lab/grown.py` whether that goes on. `lab/pairs.py` plays each drawn world twice, with and without one rule, and `lab/singles.py` does so for 13 rules of seven branches. `lab/cuts.py` plays each drawn world with strict, mild and no cutting of unused links. `lab/later.py` holds U10, U11, U13, U14 and U15 (`gol2 run NUMBER STEPS 9223372036854775808 lives` also prints how many agents lead each kind of life, `gol2 agents NUMBER STEPS` lists tokens, links and age of every agent for its fair count), `lab/fate.py` forecasts the fate of a drawn world from its rules. `lab/remaining.py` looks at one set of drawn worlds in five ways (G, J, K, L, T). `lab/cost.py` measures which settings make a world slow.
- `build.sh` builds the engine for the browser into `site/`. `lab/export.py` writes what the site shows, `lab/server.py` serves it on this computer (port 8020).
- `site/js/page-compare.js` shows two worlds side by side and asks which one is liked more (tree O). The choices made on this computer go to the table `votes` of the database and are never published. `lab/beauty.py` chooses the worlds and reads the choices.
- On the page World the rules stand in six coloured columns at the bottom (`column` in `GROUPS` of `site/js/settings.js`), the number and its buttons stay at the top, and `site/js/afloat.js` keeps the picture in sight as a small window that can be moved and sized.
- `site/js/graph.js` draws a network on the graphics card, `site/js/looks.js` holds its colour presets. `site/js/views.js` has the buttons for both, for the pages World and Compare.
- `site/js/explain.js` says in words and as a Python program what a law does, for the page Learn. A rule changed in `world.rs` must be changed there too; `node tests/program.mjs 60 /usr/bin/python3.12` compares them.
- `site/js/matter.js` is the same rule for the browser, for the page Space (`page-space.js`, `matter-worker.js`). A rule changed in `lab/tissue.py` `strict` or `lab/matter.py` `push` must be changed there too; `node tests/matter.mjs /usr/bin/python3.12` compares them, link for link.
- `engine/src/geo.rs` grows graphs from points in a box without an edge, for the page 3DWorldGen (`page-worldgen.js`, `grow-worker.js`) and the lab. No law and no world: the number of such a graph begins with `G`, as in `GP5s2-K4f2-N4096-S1`. All its settings, their words and the menus of the page come from one table, `engine/src/geo/number.rs`. `geo/` also holds `points`, `links`, `tree` (who is near) and `plain` (mathematics that gives the same digits in every browser; do not use `sin`, `exp`, `ln` or `powf` there). `gol2 grow NUMBER` prints facts and readings, `gol2 grow NUMBER links` the links, `gol2 grow-settings` the table. `node tests/worldgen.mjs` compares browser and laptop.
- `engine/src/cousin.rs` searches for the cousin of a network: the settings of `geo.rs` whose graphs look most like it by `apart` in `shape.rs`. `gol2 cousin 300` (rounds) or `gol2 cousin 60s` reads links from the standard input (for the same world at another size give the smaller one's cousin as third argument: its settings then stay alike), `cousin_open` and `cousin_round` in `web.rs` do the same for a page. It begins from `engine/src/cousin/library.txt`, which `lab/cousin.py library` makes again (a test says when: after a change of the generator or of the scales). `lab/cousin.py hidden` and `worlds` check how good it is, `node tests/cousin.mjs` compares browser and laptop.
- `META.md`: all branches on at most three A4 pages, for the page Meta-analysis. The branches stand in three groups by how telling they are, not by how new. `tests/site.mjs` refuses the page if a limit is broken: do not raise a limit to fit something new in, take something weaker out.
- `tree/`: one file per research branch. `notebook/`: findings. `site/`: the website. `known/`: earlier experiments, one row each.

## Commands

- Cargo is at `~/.cargo/bin/cargo` and not on the PATH. Test: `cd engine && ~/.cargo/bin/cargo test --release`.
- Python is `/usr/bin/python3.12`. `python3` is another version, without numpy.
- One world: `engine/target/release/gol2 run C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1 1024`.
- Every command takes any world, in a number or in words: `gol2 run B2,contested=food,seed=3 1000`. `gol2 first B2,valence=0,seed=3 1000` gives the readings of N and S. `lab/again.py` plays the experiments of the first project again (tree N7, B5), `lab/memory.py` lets its 200 rules written by hand play in place of brains (tree N8). After a change in `engine/src/world/`: `python3.12 lab/same.py luck` (4 minutes, no world may differ), and `lab/names.py` (3 minutes: number and words must give the same world), and `tests/replay.py 500` (recorded worlds must end in the same state).

## The number of a world

**Every world has one number, whatever its settings are, and records, pages and texts use only that.** For example `C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1`. A capital letter asks a question, and the digit behind it is the answer. Small letters behind a capital are details of it: `C3i1.5k0.3` is C 3 with a home stake that counts 1.5 times (`Ci`) and three tenths of the tokens kept at home (`Ck`). The dashes are only for the eye.

| | question | answers |
|---|---|---|
| C | what is contested | 0 nothing, 1 links by a small game, 2 links by stakes, 3 places by equal stakes, 4 nothing: food runs downhill, 5 places by stakes of any size |
| D | who wins | 0 larger stake, 1 lottery, 2 larger unless a coalition outbids it |
| F | where the lost tokens go | 0 back, 1 winner, 2 ground, 3 neighbours |
| P | what else passes | 0 nothing, 1 tokens, 2 signals, 3 both |
| B | when a child is born | 0 enough for two, 1 by choice, 2 after a win, 3 by choice, with a share of any size |
| H | the child's links | 0 parent, 1 half the parent's handed over, 2 one of the parent's neighbours too, 3 as many as it has room for, 4 those the parent's mind says yes to |
| X | when an agent dies | 0 neighbours join hands, 1 one heir takes its links, 2 links vanish and only the largest piece survives, 3 one heir, and who hangs on one link or only passes between two strangers goes too, 4 links vanish and the tokens are shared out |
| L | how links move | 0 never, 1 the loser steps on, 2 unused ones are cut, 3 both, 4 to 7 the same as 0 to 3 and agents may buy a link to a neighbour's neighbour for a token, 8 they lapse, by rules with many details |
| K | what a link costs | 0 room, 1 a token locked at each end, 2 nothing, 3 a token held by one of the two |
| M | the mind | 0 one fixed move, 1 compares wealth, 2 remembers, 3 listens, 4 a small neural net, 5 a large one, 6 a large one that also sees tokens and links, 7 rules that can grow, 8 a brain with real numbers |
| R | what comes first | 0 contest, then births, 1 births, then contest, 2 only births |
| I | do neighbours with the same brain play as one | 0 no, 1 yes |
| T, S | tokens, seed | |

- **What a number leaves out:** a detail at its usual value, a question that means nothing in this world, and R and I at 0. So every world has exactly one number, and two numbers are two worlds.
- **All settings** stand in one table, `SETTINGS` in `engine/src/names.rs`: letters, name, words, usual value. `gol2 all-settings` prints it. A new setting gets a new letter, so that no number changes its meaning.
- **To type a world,** pieces may come in any order and later ones count: `C3D2F1P2-X2-Rf32-S7`. Words work too: `contested=places,winner=coalition,seed=3`, also behind a number or behind one of the examples `gol-1`, `B1`, `B2`. A setting that means nothing beside the others is refused in words. A `;` in place of a `,` means a wish: what does not fit it any more is left out.
- `gol2 name B2,contested=food,seed=3` gives the number, `gol2 words NUMBER` the words, `gol2 settings NUMBER` every setting and whether it means something there.
- In the lab, `lab/number.py` reads and changes numbers. Never cut a number apart by hand.
- **Details that the texts name often:** `Rf32` starts with 32 founders (usual: one for every four tokens, `1:4`), `Rl4p20` with 4 links each on a ring and 20 of 100 moved by chance. `Mu6` one copy in 2^6 has a mistake (usual 4, `Mu63` never). `Cw6` tokens wear off with 1 in 2^6, `Cy6` two trades, `Ce8v1` eight springs and veins (all C 4). `Dw1` coalitions count heads. `Xa7` an agent dies with 1 in 2^7. `Bm1` a child's mind is mixed from two. `Ml8` a living mind changes with 1 in 2^8. `Mr5` every second founder has mind 5. `Xt1` to `Xt12` are trials of single experiments, no laws (`engine/src/law.rs`): with `Xt9` pieces that break off live on, `Xj64` lets strangers meet, `Xk8` drops pieces of at most 8 agents.

Until 28 December 2026 numbers looked otherwise (`321213222-g8-m2-u4-t4096-s1`), and there were two lists of settings, ours and those of the first Graph of Life. All records were renamed. The old numbers are not read any more.

## How research is done

1. Look in `KNOWN.md` and in the atlas first. Reading is cheaper than running.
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
