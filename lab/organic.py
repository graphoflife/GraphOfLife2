"""Branch O, O3: worlds that look organic and have no centre. Wide loops, no hubs, long ways, and always somebody being born.

    python3.12 lab/organic.py draw      draws the laws of the first stage and writes them to notebook/data/organic.json. Done once
    python3.12 lab/design.py organic    asks for the worlds: one of each law, and after that five new ones of each law that passed
    python3.12 lab/organic.py watch     plays the worlds of the laws that count once more, and of two steady laws, and reads them every 256 steps
    python3.12 lab/organic.py           which laws pass, and why the others do not
"""
import collections, json, os, statistics, subprocess, sys
import atlas, beauty, missing
from export import ratio
from number import digit, law as law_of, read as read_number

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FOUND = f"{HERE}/notebook/data/organic.json"
TOKENS, FIRST, AGAIN, SEEDS = 4096, 2048, 4096, range(2, 7)
WATER = "-Ce8-Cv1"


def stretch(r):
    """How long the ways through the network are, against the same network dealt out by chance."""
    a, b = r.get("distance"), r.get("twin.distance")
    return a / b if a and b else 0


# Fixed on 24 December 2026, before the search. All must hold.
TESTS = {
    "alive and always in motion": lambda r, steps: beauty.busy(r, steps),
    "wide loops": lambda r, steps: r.get("in_core", 0) >= 0.3 and 1.03 <= r["links_per_agent"] <= 1.5 and r.get("clustering", 0) <= 0.1,
    "no hub": lambda r, steps: r["top_hub"] * r["agents"] <= 16 and r.get("degree_spread", 9) <= 0.8,
    "nobody holds it together": lambda r, steps: r.get("agent_cut", 1) <= 0.3,
    "long ways": lambda r, steps: stretch(r) >= 1.3,
}


def fails(r, steps):
    """The first test that a world does not pass, or None."""
    return next((name for name, holds in TESTS.items() if not holds(r, steps)), None) if r and r.get("agents", 0) >= 100 else "alive and always in motion"


def draw():
    from design import laws, spread
    every = [law for law in laws() if digit(law, "X") != "2"]
    fights = {c: sorted(spread([law for law in every if digit(law, "C") == c], n, 30 + int(c))) for c, n in (("1", 200), ("2", 200), ("3", 400))}
    flows = [law for law in every if digit(law, "C") == "4" and digit(law, "F") == "2"]
    json.dump({"fights": [law for c in fights for law in fights[c]], "springs and veins": flows}, open(FOUND, "w"), indent=0)
    print({c: len(v) for c, v in fights.items()}, len(flows))


def cases():
    drawn = json.load(open(FOUND))
    return [(law, "") for law in drawn["fights"]] + [(law, WATER) for law in drawn["springs and veins"]]


def stored(db):
    out = {}
    for r in db.execute("select address, steps, ending, readings from runs where state='done' and tokens=?", (TOKENS,)):
        if read_number(r["address"]).get("Rf") != "32": continue
        out[r["address"], r["steps"]] = {} if r["ending"] == "dead" else json.loads(r["readings"])
    return out


def passed(seen):
    return [(law, more) for law, more in cases() if (missing.address(law, TOKENS, 1, more=more), FIRST) in seen
            and fails(seen[missing.address(law, TOKENS, 1, more=more), FIRST], FIRST) is None]


def wanted(db):
    for law, more in cases():
        yield missing.address(law, TOKENS, 1, more=more), FIRST
    for law, more in passed(stored(db)):
        for seed in SEEDS:
            yield missing.address(law, TOKENS, seed, more=more), AGAIN


def read():
    seen = stored(atlas.connect())
    why, done = collections.defaultdict(collections.Counter), collections.Counter()
    for law, more in cases():
        r = seen.get((missing.address(law, TOKENS, 1, more=more), FIRST))
        if r is not None:
            kind = {"1": "links by moves", "2": "links by stakes", "3": "places by stakes", "4": "springs and veins"}[digit(law, "C")]
            done[kind] += 1
            why[kind][fails(r, FIRST) or "passes"] += 1
    print("first stage, one world of each law: the first test it fails")
    print(f"{'':<20}{'laws':>6}" + "".join(f"{t:>28}" for t in (*TESTS, "passes")))
    for kind in done:
        print(f"{kind:<20}{done[kind]:>6}" + "".join(f"{why[kind][t]:>28}" for t in (*TESTS, "passes")))
    rows = []
    for law, more in passed(seen):
        worlds = [seen.get((missing.address(law, TOKENS, s, more=more), AGAIN)) for s in SEEDS]
        if None in worlds:
            continue
        lives = [r for r in worlds if r.get("agents", 0) >= 100]
        mid = lambda f: statistics.median(f(r) or 0 for r in lives) if lives else 0
        rows.append((sum(fails(r, AGAIN) is None for r in worlds), mid(stretch), law_of(law + more), mid(lambda r: r["agents"]), mid(lambda r: r["links_per_agent"]), mid(lambda r: r.get("in_core")),
                     mid(lambda r: r["top_hub"] * r["agents"]), mid(lambda r: r.get("agent_cut")), mid(ratio), mid(lambda r: r["births"]), mid(lambda r: r.get("life_kinds")),
                     collections.Counter(fails(r, AGAIN) for r in worlds if fails(r, AGAIN)).most_common(1)))
    print(f"\nsecond stage, five new worlds of each law, {AGAIN:,} steps. {sum(r[0] >= 3 for r in rows)} of {len(rows)} laws pass in at least three")
    print("passes  long ways  law                 agents  links/agent  in loops  most links  most cut off  clumping  births  kinds of lives   most often fails")
    for n, way, name, agents, links, core, hub, cut, clump, births, kinds, worst in sorted(rows, reverse=True):
        print(f"{n} of 5  {way:8.2f}   {name:<18} {agents:7.0f}  {links:9.2f}  {core:9.2f}  {hub:8.0f}  {cut:11.2f}  {clump:9.2f}  {births:7.4f}  {kinds:8.1f}         {worst[0][0] if worst else ''}")


# Two laws of R3 whose worlds were all busy, at every age and size.
STEADY = ("C4F2P0-B0H3-X0-L2K0", "C4F2P2-B0H4-X0-L0K0")


def watch():
    """How a world goes between its first and its last step. Only worlds that the lab has played are played again here."""
    from concurrent.futures import ThreadPoolExecutor
    db = atlas.connect()
    seen = stored(db)
    good = [law for law, more in passed(seen) if sum(fails(seen.get((missing.address(law, TOKENS, s, more=more), AGAIN)), AGAIN) is None for s in SEEDS) >= 3]

    def course(job):
        out = subprocess.run(["nice", "-n", "19", atlas.GOL2, "watch", missing.address(*job, more=WATER), str(AGAIN), "256"], capture_output=True, text=True, check=True).stdout
        return [(x["step"], x["readings"]) for x in map(json.loads, out.splitlines())]

    jobs = [(law, TOKENS, s) for law in (*good, *STEADY) for s in SEEDS]
    with ThreadPoolExecutor(4) as pool:
        courses = dict(zip(jobs, pool.map(course, jobs)))
    print("from step 1,024 on, read every 256 steps\nlaw        seed  fewest  most  times  passes, of 13  the first test it fails most often      agents")
    share = collections.defaultdict(list)
    for (law, _, seed), looks in courses.items():
        late = [(step, r) for step, r in looks if step >= 1024]
        size, say = [r["agents"] for _, r in late], [fails(r, step) for step, r in late]
        most = collections.Counter(x for x in say if x).most_common(1)
        share[law].append((max(size) / min(size), say.count(None)))
        print(f"{law}  {seed}    {min(size):5}  {max(size):5}  {max(size) / min(size):5.1f}  {say.count(None):6}         {most[0][0] if most else '':<32}  {' '.join(map(str, size))}")
    print("\nlaw        most over fewest, middle of five   moments that pass, of 65")
    for law, v in share.items():
        print(f"{law}  {statistics.median(a for a, _ in v):8.1f}  {sum(b for _, b in v):24}")


if __name__ == "__main__":
    {"draw": draw, "watch": watch}.get("".join(sys.argv[1:2]), read)()
