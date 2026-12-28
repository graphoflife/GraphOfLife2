"""U6: one question of each branch that is about a single rule, asked again over all settings. Every drawn world is played twice, and only that rule differs.

    python3.12 lab/singles.py choose           draws the worlds and writes them to notebook/data/fresh-singles-chosen.json. Done once
    python3.12 lab/singles.py play [workers]   plays them, one line for each world in notebook/data/fresh-singles.jsonl
    python3.12 lab/singles.py                  what is shown for each question. With the name of a question: all of its readings
"""
import json, os, random, sys
from concurrent.futures import ThreadPoolExecutor
import fresh, healthy, pairs

CHOSEN, STORE = (f"{healthy.HERE}/notebook/data/fresh-singles{x}" for x in ("-chosen.json", ".jsonl"))
WORLDS, STEPS, PATIENCE = 150, 1024, 1800
# Name: branch, what is asked, what every world of the question must have, and the two ways to play it.
QUESTIONS = {
    "luck": ("U", "the same world with another seed", "", {"a seed": "", "another": "seed+"}),
    "aim": ("C", "does it matter whom a parent chooses for its child?", "child_links=chosen", {"chosen": "trial=0", "by chance": "trial=8"}),
    "raffle": ("D", "does it matter if the larger stake always wins?", "", {"larger": "winner=larger", "lottery": "winner=lottery"}),
    "game": ("D", "does it matter which small game is played on a link?", "contested=moves", {"game 8": "game_of_moves=8", "game 20": "game_of_moves=20"}),
    "memory": ("F", "does it matter if a mind can do more than one thing?", "", {"fixed": "minds=0", "remembers": "minds=2"}),
    "trades": ("H", "what do two trades change?", "contested=food", {"one": "trades=0", "two": "trades=6"}),
    "old age": ("P", "what does death of old age change?", "", {"never": "max_age=0", "at 100": "max_age=100"}),
    "mates": ("P", "what do two parents change?", "", {"one": "two_parents=no", "two": "two_parents=any"}),
    "heads": ("P", "what if a coalition counts heads?", "winner=coalition", {"tokens": "wealth_guard=off", "heads": "wealth_guard=heads"}),
    "long lists": ("Q", "do minds that can grow make other worlds?", "", {"remembers": "minds=2", "can grow": "minds=7"}),
    "springs": ("R", "what if food comes up at 8 places only?", "contested=food", {"everywhere": "springs=0", "8 springs": "springs=8"}),
    "veins": ("R", "what if links grow wider with use?", "contested=food", {"no veins": "veins=off", "veins": "veins=on"}),
    "start": ("S", "does it matter how the first network looks?", "", {"thin ring": "ring_links=2,ring_moved=0", "mixed ring": "ring_links=4,ring_moved=20"}),
    "order": ("S", "does it matter if births come before the contest?", "", {"contest": "round=contest_first", "births": "round=births_first"}),
}


def pair(world, seed, need, ways):
    """The same world in both ways, or nothing if the rule means nothing in it, or if more than this one rule would have to change."""
    if need and not (world := healthy.name(f"{world};{need}")): return None
    two = [healthy.name(f"{world},{c}" if c not in ("", "seed+") else f"{world},seed={seed + 500 * (c == 'seed+')}") for c in ways.values()]
    if None in two or two[0] == two[1]: return None
    a, b = map(healthy.told, two)
    if need and any(a[k][0] != v for k, v in [x.split("=") for x in need.split(",")]): return None
    allowed = {x.split("=")[0] for c in ways.values() for x in c.split(",")} | ({"seed"} if "seed+" in ways.values() else set())
    differ = {k for k in a if a[k][0] != b[k][0] and (a[k][1] or b[k][1])}
    return two if differ and differ <= allowed else None


def drawn(job):
    number, (question, (branch, why, need, ways)) = job
    luck, options, out, tried = random.Random(1100 + number), healthy.options(), [], 0
    while len(out) < WORLDS and tried < 40 * WORLDS:
        tried, seed = tried + 1, 10000 + 1000 * number + len(out)
        if two := pair(healthy.name(f"{fresh.draw(luck, options, False)};seed={seed}"), seed, need, ways): out.append(two)
    print(f"{question:<11} {len(out)} pairs from {tried} drawn worlds", flush=True)
    return question, out


def choose():
    with ThreadPoolExecutor(3) as pool: chosen = dict(pool.map(drawn, enumerate(QUESTIONS.items())))
    json.dump(chosen, open(CHOSEN, "w"), indent=0)


def jobs():
    """Turn by turn from all questions, so that every one can be read early."""
    if not os.path.exists(CHOSEN): return []
    chosen = json.load(open(CHOSEN))
    return [(q, a, STEPS) for k in range(WORLDS) for q, two in chosen.items() if k < len(two) for a in two[k]]


def read(only=None):
    seen, rows = {r["address"]: r for r in fresh.rows(STORE)}, []
    print(f"{len({a for _, a, _ in jobs()} & set(seen))} of {len({a for _, a, _ in jobs()})} worlds are played, {sum(r['seconds'] for r in seen.values()) / 3600:.1f} hours")
    for q, two in json.load(open(CHOSEN)).items():
        have = [[seen[a] for a in p] for p in two if all(a in seen for a in p)]
        if only and q != only or not have: continue
        out, keep = sys.stdout, open(os.devnull, "w")
        if not only: sys.stdout = keep
        shown = pairs.compare(have, tuple(QUESTIONS[q][3]))
        sys.stdout = out
        lives = [sum(fresh.alive(p[k]) for p in have) for k in (0, 1)]
        rows.append(f"{QUESTIONS[q][0]}  {q:<11}{len(have):4} pairs, live {lives[0]:3} and {lives[1]:3}, both {sum(all(map(fresh.alive, p)) for p in have):3}; shown for “{list(QUESTIONS[q][3])[1]}”: " + (", ".join(f"{k} {x:+.2f}" for k, x in shown) or "nothing"))
    print("\n".join(rows))


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else None
    if what == "play": fresh.run(list({j[1]: j for j in jobs()}.values()), int(sys.argv[2]) if len(sys.argv) > 2 else 4, STORE, PATIENCE)
    elif what == "choose": choose()
    else: read(what)
