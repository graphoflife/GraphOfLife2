"""Branch S: which findings hang on how a world starts, and how close is our copy to the first Graph of Life?

    python3.12 lab/design.py start    asks for the worlds of S2 to S5
    python3.12 lab/start.py           reads them. A part that is not finished says so

The start of the first Graph of Life: one founder for 100 tokens, linked to the four nearest on a ring, and every fifth link moved to a founder drawn by chance.
"""
import json, random, statistics
import atlas, first, flow, forecast, growth
from export import ratio

SIZES, SIX, TWELVE = (4096, 16384, 65536), range(1, 7), range(1, 13)
LAWS = {law: 4096 for law in growth.GROWING} | {law: 16384 for law in flow.GROW}
NEAR = 1.5  # Two starts end alike if the middle clumping of one is at most so many times that of the other.


def old_start(tokens, links=4):
    return f"-f{tokens // 100}-q{links}-p20"


# S2. The first screen of branch A again: the 20 laws that passed, and 180 of the others.
def screened(db):
    laws = {law: (r[4096, 1], r[16384, 1]) for law, r in growth.by_law(db, "A").items() if (4096, 1) in r and (16384, 1) in r and "-" not in law}
    won = sorted(law for law, pair in laws.items() if growth.passes(*pair))
    return won, sorted(random.Random(5).sample(sorted(set(laws) - set(won)), 180))


def look(law, tokens, kind):
    base = f"{law}-g{8 if law[0] == '1' else 0}-m{3 if law[3] in '23' else 2}-u4-t{tokens}"
    return f"{base}-s2" if kind == "ring" else f"{base}-s1{old_start(tokens)}"


# S3. The laws that grow.
def grown(law, tokens, seed):
    return forecast.address(law, tokens, seed, old_start(tokens))


# S4. The original's law, closer and closer to the first program.
ORIGINAL = {
    "our start, copies change": ("u4", lambda t: ""),
    "our start, every mind changes": ("u4", lambda t: "-l2"),
    "old start, copies change": ("u4", lambda t: old_start(t)),
    "old start, every mind changes": ("u4", lambda t: f"-f{t // 100}-l2-q4-p20"),
    "our start, minds never change": ("u63", lambda t: ""),
    "old start, minds never change": ("u63", lambda t: old_start(t)),
}


def original(kind, tokens, seed):
    u, end = ORIGINAL[kind]
    return first.world(tokens, seed, u=u, end=end(tokens))


# S5. More links at the start, as the larger worlds of the first project had.
MANY, STEPS = (4, 16, 40), (600, 4096)
THREE = ("321213222", "101103201", "212303200")


def linked(law, links, seed):
    base = first.world(16384, seed) if law == "321213222" else forecast.address(law, 16384, seed, "")
    return base + old_start(16384, links)


def wanted(db):
    for tokens in SIZES:
        for law, steps in LAWS.items():
            for seed in SIX:
                yield grown(law, tokens, seed), steps, "do the growing laws grow from the start of the first Graph of Life too?"
    for kind in ORIGINAL:
        for seed in TWELVE:
            yield original(kind, 16384, seed), 4096, "how close is our copy to the first program?"
        for tokens in SIZES[:2]:
            for seed in SIX:
                yield original(kind, tokens, seed), 600, "has the original's world the old shape when it starts and changes like the old one?"
    for law in THREE:
        for links in MANY:
            for steps in STEPS:
                for seed in SIX:
                    yield linked(law, links, seed), steps, "do more links at the start make more structure?"
    for laws in screened(db):
        for law in laws:
            for tokens in SIZES[:2]:
                for kind in ("ring", "old"):
                    yield look(law, tokens, kind), 1024, "did the ring at the start decide which laws passed the first screen?"


def read(db):
    seen = {}
    for r in db.execute("select address, steps, ending, readings from runs where state='done'"):
        if r["address"].split("-")[0] in WANTED or r["steps"] == 1024:
            seen[r["address"], r["steps"]] = {"ending": r["ending"], "readings": json.loads(r["readings"])}
    dead = lambda r: r["ending"] == "dead" or r["readings"].get("agents", 0) < first.DEAD
    value = lambda r: 0 if r["ending"] == "dead" else ratio(r["readings"]) or 0
    mid = lambda rows, key: statistics.median(r["readings"].get(key, 0) for r in rows)

    def rows(addresses, steps):
        found = [seen.get((a, steps)) for a in addresses]
        return None if None in found else found

    print("S2. The first screen once more: how many pass?")
    won, others = screened(db)
    for name, laws in (("passed the first time", won), ("did not pass", others)):
        for kind in ("ring", "old"):
            pairs = [rows([look(law, 4096, kind), look(law, 16384, kind)], 1024) for law in laws]
            if None in pairs:
                print(f"  {name:<22} {kind:<5} {sum(p is not None for p in pairs)} of {len(laws)} played")
                continue
            again = [law for law, pair in zip(laws, pairs) if growth.passes(*pair)]
            loops = sum(p[1]["readings"].get("links_per_agent", 0) > 1.05 for p in pairs)
            print(f"  {name:<22} {kind:<5} {len(again):>3} of {len(laws)} pass, {loops} have more than 1.05 links for each agent: {' '.join(again)}")

    print("\nS3. Clumping over the twin at 4,096, 16,384 and 65,536 tokens, middle of six seeds")
    grows = alike = done = 0
    for law, steps in LAWS.items():
        cells = {}
        for name, end in (("ring", lambda t: ""), ("32", lambda t: "-f32"), ("old", old_start)):
            parts = []
            for t in SIZES:
                found = [r for s in range(1, 20) if (r := seen.get((forecast.address(law, t, s, end(t)), steps)))]
                parts.append((statistics.median(map(value, found)), len(found)) if len(found) >= 6 else None)
            cells[name] = parts
        ok = None not in cells["old"]
        m = [p[0] for p in cells["old"]] if ok else []
        rises = ok and forecast.rises(m)
        near = ok and any(c[2] and max(c[2][0], m[2]) <= NEAR * max(min(c[2][0], m[2]), 1e-9) for c in (cells["ring"], cells["32"]))
        grows += rises; alike += near; done += ok
        print(f"  {law}  " + "   ".join(f"{name}: " + " ".join(f"{p[0]:6.1f}" if p else "     –" for p in parts) for name, parts in cells.items()) + f"   {'grows' if rises else ''} {'as before' if near else ''}")
    print(f"  {done} laws finished, {grows} grow from the old start, {alike} end within {NEAR} times one of the other two starts")

    print("\nS4. The original. 16,384 tokens, 4,096 steps, twelve seeds\n  kind                              died   agents  (fewest, most)    spread   links/agent   in loops   inequality   agents/token")
    for steps, sizes, seeds in ((4096, (16384,), TWELVE), (600, SIZES[:2], SIX)):
        for t in sizes:
            print(f"  {t:,} tokens, {steps:,} steps")
            for kind in ORIGINAL:
                v = rows([original(kind, t, s) for s in seeds], steps)
                if not v:
                    print(f"  {kind:<32} not finished")
                    continue
                live = [r for r in v if not dead(r)]
                if len(live) < 2:
                    print(f"  {kind:<32} {len(v) - len(live)} of {len(v)} died")
                    continue
                n = [r["readings"]["agents"] for r in live]
                print(f"  {kind:<32} {len(v) - len(live):>2}/{len(v)}  {statistics.median(n):7,.0f}  ({min(n):,}, {max(n):,})   {statistics.stdev(n) / statistics.mean(n):7.2f}   {mid(live, 'links_per_agent'):8.2f}   {mid(live, 'in_core'):8.2f}   {mid(live, 'gini'):8.2f}   {statistics.median(n) / t:8.2f}")

    print("\nS5. Links of a founder at the start, 16,384 tokens: clumping over the twin, and links for each agent")
    for law in THREE:
        for steps in STEPS:
            v = [rows([linked(law, links, s) for s in SIX], steps) for links in MANY]
            print(f"  {law}  {steps:>5} steps   " + "   ".join(f"{links}: {statistics.median(map(value, r)):6.2f}, {mid(r, 'links_per_agent'):5.2f}" if r else f"{links}: not finished" for links, r in zip(MANY, v)))


WANTED = {*LAWS, *THREE}

if __name__ == "__main__":
    read(atlas.connect())
