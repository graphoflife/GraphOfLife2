"""M7: do the best worlds of M6 stay healthy with new seeds and twice as many steps?

    python3.12 lab/stays.py choose           takes them from the results of M6 and writes them to notebook/data/healthy-again-chosen.json. Done once
    python3.12 lab/stays.py play [workers]   plays them, one line for each world in notebook/data/healthy-again.jsonl
    python3.12 lab/stays.py                  reads what there is
    python3.12 lab/stays.py larger           M8: reads three of those that are healthy as laws, in worlds four times larger
    python3.12 lab/stays.py play-larger [workers]   plays them, one line for each world in notebook/data/healthy-larger.jsonl
"""
import collections, json, statistics, sys
import fresh, healthy
from number import name as numbered, read as read_number

CHOSEN, STORE = (f"{healthy.HERE}/notebook/data/healthy-again{x}" for x in ("-chosen.json", ".jsonl"))
SEEDS, STEPS, EARLIER, RICHEST, PATIENCE = range(911, 917), 4096, (1024, 2048), 4, 7200

# M8: two plain versions of B2 whose links are never cut, and the healthy world that lies farthest from B2.
LARGER, SIZE, NEW = f"{healthy.HERE}/notebook/data/healthy-larger.jsonl", 65536, range(921, 927)
THREE = ("C5i1.5k0.3D2P0-B3c10k1l2-X4c1m1o100-L8n2p3v8K2-M8-R1f1:100l4p20-T16384-S901", "C5i1.5k0.3D2P0-B3c10k1l2-X4c1m1o100-L4v8K0-M8-R1f1:100l4p20-T16384-S901",
         "C5k0.3D2r1P0-B3c10k1l2-X4c1m1o100-L4v8K0-M8c0e0p1-T16384-S901")


def choose():
    drawn, rows = json.load(open(healthy.CHOSEN)), [r for r in healthy.rows() if r["end"] == "asked" and healthy.reads(r) != ["alive"]]
    # Two numbers whose worlds read the same in everything are one world. A question that only one of them asks reads 0 or nothing.
    best = {json.dumps({k: v for k, v in r["readings"].items() if v}): r["address"] for r in rows if not healthy.reads(r)}
    rich = sorted((r for r in rows if healthy.reads(r) and r["address"] in drawn["drawn by chance"]), key=lambda r: -r["readings"]["life_kinds"])[:RICHEST]
    chosen = {"healthy": sorted(best.values()), "B2 itself": drawn["beside B2"][:1], "most kinds of lives": [r["address"] for r in rich]}
    json.dump(chosen, open(CHOSEN, "w"), indent=0)
    print({k: len(v) for k, v in chosen.items()})


def seeds(address):
    return [numbered(f"{address}-S{s}") for s in SEEDS]


def jobs():
    every = [a for v in json.load(open(CHOSEN)).values() for a in v]
    # The first 25 worlds were read at the earlier steps without a random twin. So they are played once more up to step 2,048.
    bare = [r["address"] for r in fresh.rows(STORE) if r["steps"] == STEPS and r["before"] and not any("twin.distance" in b for b in r["before"].values())]
    # Seed by seed, so that every world is read early.
    return [("again", a, STEPS) for some in zip(*map(seeds, every)) for a in some] + [("its twins", a, max(EARLIER)) for a in bare]


def grown(address, seed):
    """The same world with more tokens. Where every hundredth token founds an agent the start has 6 links for each then, as M8 was played."""
    return numbered(f"{address}-T{SIZE}-S{seed}" + "-Rl6" * (read_number(address).get("Rf") == "1:100"))


def larger():
    return [("larger", grown(a, s), STEPS) for s in NEW for a in THREE]


def read_larger():
    import shared
    old, new = ({r["address"]: r for r in fresh.rows(store) if r["steps"] == STEPS} for store in (STORE, LARGER))
    print(f"{len(new)} of {len(larger())} worlds are played, {sum(r['seconds'] for r in new.values()) / 3600:.1f} hours\n tokens  played  healthy  good   agents  room/twin  clumping/twin  kinds of lives   lines missed / world")
    for a in THREE:
        for tokens, six in ((healthy.TOKENS, [old[x] for x in seeds(a)]), (SIZE, [new[x] for s in NEW if (x := grown(a, s)) in new])):
            if six:
                middle = lambda f: statistics.median(f(r["readings"]) for r in six)
                lost = collections.Counter(x for r in six for x in healthy.reads(r))
                print(f"{tokens:7}  {len(six):6}  {sum(not healthy.reads(r) for r in six):7}  {sum(map(healthy.good, six)):4}  {middle(lambda r: r.get('agents') or 0):7.0f}  {middle(lambda r: (r.get('distance') or 0) / (r.get('twin.distance') or 1e9)):9.2f}  "
                      f"{middle(lambda r: shared.over(r) or 0):13.2f}  {middle(lambda r: r.get('life_kinds') or 0):14.1f}   {', '.join(f'{k} {n}' for k, n in lost.most_common())} / {a}")


def read():
    seen, half = ({r["address"]: r for r in fresh.rows(STORE) if r["steps"] == steps} for steps in (STEPS, max(EARLIER)))
    for a, h in half.items():
        seen[a]["before"] = {**h["before"], str(h["step"]): h["readings"]}
    print(f"{len(seen) + len(half)} of {len(jobs())} worlds are played, {sum(r['seconds'] for r in seen.values()) / 3600:.1f} hours")
    room = lambda r: r["distance"] / r["twin.distance"] if r.get("twin.distance") else 0.0
    at = lambda row, step: row["readings"] if step == STEPS else row["before"].get(str(step), {})
    for group, worlds in json.load(open(CHOSEN)).items():
        print(f"\n{group}\n  played  healthy  good    room over the twin at step 1,024, 2,048, 4,096    kinds of lives, the same steps    lines missed / world")
        for a in worlds:
            six = [seen[x] for x in seeds(a) if x in seen]
            if not six:
                continue
            middle = lambda f: "  ".join(f"{statistics.median(f(at(r, s)) for r in six):6.2f}" for s in (*EARLIER, STEPS))
            lost = collections.Counter(x for r in six for x in healthy.reads(r))
            print(f"  {len(six):6}  {sum(not healthy.reads(r) for r in six):7}  {sum(map(healthy.good, six)):4}    {middle(room):<46}    {middle(lambda r: r.get('life_kinds') or 0):<30}    {', '.join(f'{k} {n}' for k, n in lost.most_common())} / {a}")


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) > 1 else "read"
    if what == "play": fresh.run(jobs(), int(sys.argv[2]) if len(sys.argv) > 2 else 4, STORE, PATIENCE, EARLIER)
    elif what == "play-larger": fresh.run(larger(), int(sys.argv[2]) if len(sys.argv) > 2 else 4, LARGER, 2 * PATIENCE)
    else: {"choose": choose, "read": read, "larger": read_larger}[what]()
