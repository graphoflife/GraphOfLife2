# Graph of Life 2

Read `CHARTER.md` first: it holds the goal and what counts as a finding. `KNOWN.md` says what earlier projects found.

## Where things are

- `engine/` (Rust, no dependencies): `law.rs` numbers the laws, `games.rs` the games, `mind.rs` the minds, `world.rs` plays a step, `structure.rs` measures any network, `measure.rs` reads a world, `deal.rs` deals the links of a living world out again (tree J), `groups.rs` follows dense groups from step to step (tree G), `trace.rs` records one step in slow motion for the page Learn. The program `gol2` prints JSON lines.
- `lab/` (Python 3.12, numpy): chooses, plays and judges runs. `variety.py` says which worlds are healthy and how many kinds of lives they hold (tree M). `forecast.py` says from the digits which laws make loops (tree E). `atlas/` holds its database, which is not committed.
- `lab/organic.py` searches for worlds with wide loops, long ways and no hubs (O3 in tree O).
- `lab/missing.py` plays the rules of the two older projects that were built last, and springs, veins and head counts (tree P to R).
- `lab/original.py` runs the program of the first Graph of Life itself, from a copy, and `lab/start.py` asks what hangs on the start (tree S).
- `engine/src/rules.rs` reads and writes the one number that says which world is played, for our laws and for the first Graph of Life, whose settings stand there under their old names. `engine/src/world/` holds the parts of a step (`contest`, `births`, `links`, `deaths`, `look`, `food`), each with our rules and those of the first project side by side: `Parts` says which are played. `lab/same.py` compares the first project's rules with the old program: `luck` gives both the same luck, `play` each its own (tree S11). `lab/portrait.py` draws networks of both side by side. `site/js/settings.js` holds all settings in simple words for the page World; `node tests/settings.mjs` compares them with the engine and tries every choice.
- `lab/space.py` says whether a network is a space and of how many dimensions. `lab/tissue.py` grows worlds by dividing like cells, outside the engine (`strict` is its best rule so far), `lab/matter.py` lets tokens form packets in such a world and packets form lumps (`push`), and `lab/cores.py` searches our own laws for a core of three dimensions (tree T).
- `tree/U-from-scratch.md`: since 27 December 2026 every question is asked again over all settings, in worlds drawn by chance (`lab/fresh.py`), never picked from an older result. `lab/small.py` says how small a world may be (4,096 tokens and 1,024 steps for a first look), `lab/shared.py` plays 1,000 worlds and asks which settings decide, `lab/bigger.py` which of them grow. `lab/cost.py` measures which settings make a world slow.
- `build.sh` builds the engine for the browser into `site/`. `lab/export.py` writes what the site shows, `lab/server.py` serves it on this computer (port 8020).
- `site/js/page-compare.js` shows two worlds side by side and asks which one is liked more (tree O). The choices made on this computer go to the table `votes` of the database and are never published. `lab/beauty.py` chooses the worlds and reads the choices.
- `site/js/graph.js` draws a network on the graphics card, `site/js/looks.js` holds its colour presets. `site/js/views.js` has the buttons for both, for the pages World and Compare.
- `site/js/explain.js` says in words and as a Python program what a law does, for the page Learn. A rule changed in `world.rs` must be changed there too; `node tests/program.mjs 60 /usr/bin/python3.12` compares them.
- `site/js/matter.js` is the same rule for the browser, for the page Space (`page-space.js`, `matter-worker.js`). A rule changed in `lab/tissue.py` `strict` or `lab/matter.py` `push` must be changed there too; `node tests/matter.mjs /usr/bin/python3.12` compares them, link for link.
- `META.md`: all branches on at most three A4 pages, for the page Meta-analysis. The branches stand in three groups by how telling they are, not by how new. `tests/site.mjs` refuses the page if a limit is broken: do not raise a limit to fit something new in, take something weaker out.
- `tree/`: one file per research branch. `notebook/`: findings. `site/`: the website. `known/`: earlier experiments, one row each.

## Commands

- Cargo is at `~/.cargo/bin/cargo` and not on the PATH. Test: `cd engine && ~/.cargo/bin/cargo test --release`.
- Python is `/usr/bin/python3.12`. `python3` is another version, without numpy.
- One world: `engine/target/release/gol2 run 321213222-g0-m3-u4-t4096-s1 1024`.
- Every command takes any world: `gol2 run B2,contested=food,seed=3 1000`. `gol2 name B2,contested=food,seed=3` gives its number, `gol2 words NUMBER` the words. `gol2 first B2,valence=0,seed=3 1000` gives the readings under the names of the first project. `lab/again.py` plays its experiments again (tree N7, B5), `lab/memory.py` lets its 200 rules written by hand play in place of brains (tree N8). After a change in `engine/src/world/`: `python3.12 lab/same.py luck` (4 minutes, no world may differ), and `lab/names.py` (3 minutes: number and words must give the same world).

## An address

**Every world has one number, and records, pages and texts use only that.** `402030480-m8-t5000-s3-o1-Ck0.3-B01l2c10-X1a100-Ln2v8-M110h16w8p0.2` is the first project's B2 with food in place of fights. First the nine digits of the law (below); there a C of 5, a B of 3, an X of 4 and an L of 8 stand for the first project's rule. Then small letters for our settings; `-m8` are its brains, `-o1` its order of a step. Then its other settings in blocks with a capital letter (`BLOCKS` in `rules.rs`): S start, C contest, B births, X deaths, L links, M minds, I islands. Behind it one digit for each menu, then letters for amounts. What is usual (as in `gol-1`) is left out, and so is what nothing in this world asks for: `quiet` sets that to its usual value. New settings go to the end of a block, so that every number keeps its meaning.

To type a world, words work too: a start (`B1`, `B2`, `gol-1` or a number), then settings, as `B2,contested=food,total_tokens=5000,seed=3`. Six settings say who plays a part: `round`, `contested`, `births`, `links`, `deaths`, `minds`. Their first value is the first project's rule (`births_first`, `shares`, `shares`, `lapse`, `estate`, `brain`), the others are ours. `gol2 our-settings` and `gol2 first-settings` list all names and values. A setting that nothing reads is refused. A `;` in place of a `,` means a wish: what does not fit it any more is left out. A world that is purely one of our laws has a short number:

`LAW-gG-mM-uU-tT-sS`, for example `321213222-g8-m2-u4-t4096-s1`. The law has nine digits, C D F P B H X L K:

| | question | options |
|---|---|---|
| C | what is contested | 0 nothing, 1 links by moves, 2 links by stakes, 3 places by stakes, 4 nothing: food runs downhill (tree I) |
| D | who wins | 0 larger stake, 1 lottery, 2 larger unless a coalition outbids it |
| F | where the lost tokens go | 0 back, 1 winner, 2 ground, 3 neighbours |
| P | what else passes | 0 nothing, 1 tokens, 2 signals, 3 both |
| B | when a child is born | 0 enough for two, 1 by choice, 2 after a win |
| H | the child's links | 0 parent, 1 half the parent's handed over, 2 one of the parent's neighbours too, 3 as many as it has room for, 4 those the parent's mind says yes to |
| X | when an agent dies | 0 neighbours join hands, 1 one heir takes its links, 2 links vanish and only the largest piece survives, 3 one heir, and who hangs on one link or only passes between two strangers goes too |
| L | how links move | 0 never, 1 the loser steps on, 2 unused ones are cut, 3 both, 4 to 7 the same as 0 to 3 and agents may buy a link to a neighbour's neighbour for a token |
| K | what a link costs | 0 room, 1 a token locked at each end, 2 nothing |

`g` is the game (used when C is 1), `m` the mind (0 one fixed move, 1 compares wealth, 2 remembers, 3 listens, 4 a small neural net, 5 a large one, 6 a large one that also sees tokens and links, 7 rules that can grow), `u` the changes: one in 2^u copies (63: never), `t` the tokens, `s` the seed. Digits without a meaning beside the others are set to 0. `-d1` to `-d6` behind an address are trials of other rules in the place of X (tree A5 to A7, `law.rs`); they are no laws. `-d8` goes with H 4 and L 4 to 7: the mind only says how many links, chance says with whom (tree C1). `-d9` and `-d10` go with X 2: pieces that break off live on, and with `-d10` who has no link meets a stranger (tree I7). `-j64` behind `-d9`: in each step every agent meets one other out of all with a chance of 64 in 65,536, and the two are linked if both have room (tree K2). `-k8` behind `-d9`: a piece that breaks off dies if it has at most 8 agents, and its tokens fall where it broke off (tree I10). `-f32` starts the world with so many founders instead of one for every four tokens (tree A12). `-r5` gives every second founder mind 5 instead: which kind spreads? (tree F2) `-w6`, where food runs downhill (C 4), lets tokens wear off with 1 in 2^6 in place of 1 in 2^5 (tree I2). `-y6`, also where food runs downhill: agents have one of two trades, what wears off one is food for the other only, and one child in 2^6 changes its trade (63: never); with `-d11` the trades are names only (tree H). Rules like those of the older projects stand behind the address too (tree P to R, `MORE` in `law.rs`): `-a7` old age, an agent dies with 1 in 2^7; `-b1` a child's mind is mixed with that of a neighbour (`-b2`: the richest); `-c10` a child has at least 10 tokens; `-e8` eight springs, where all that wears off comes up again (C 4); `-h1` home counts more (C 3); `-i3` who loses takes over the winner's mind with 1 in 2^3 (C 1 and 2); `-l8` a living mind changes with 1 in 2^8; `-n1` coalitions count heads, not tokens (C 3 with D 2); `-v1` links grow wider with use, like veins (C 4). `-q4 -p20` behind `-f40` starts a world of 4,096 tokens like the first Graph of Life: founders with 4 links on a ring, and 20 of 100 links moved by chance (tree S). Mind 7 is a list of rules that can grow and that read how a neighbour looks; with `-d12` nobody has looks.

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
