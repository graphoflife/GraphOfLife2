"""Branch S: which findings hang on how a world starts, and how close is our copy to the first Graph of Life?

    python3.12 lab/design.py start    asks for the worlds of S2 to S5
    python3.12 lab/start.py           reads them. A part that is not finished says so
    python3.12 lab/design.py start-again  asks for the worlds of S7, once S2 is played
    python3.12 lab/start.py again     reads S7: which laws did the ring hide from us?

The start of the first Graph of Life: one founder for 100 tokens, linked to the four nearest on a ring, and every fifth link moved to a founder drawn by chance.
"""
import json, random, statistics, sys
import atlas, first, flow, forecast, growth
from export import ratio
from number import bare, name as numbered

SIZES, SIX, TWELVE = (4096, 16384, 65536), range(1, 7), range(1, 13)
LAWS = {law: 4096 for law in growth.GROWING} | {law: 16384 for law in flow.GROW}
NEAR = 1.5  # Two starts end alike if the middle clumping of one is at most so many times that of the other.


def old_start(tokens, links=4):
    return f"-Rf{tokens // 100}-Rl{links}-Rp20"


# S2. The first screen of branch A again: the 20 laws that passed, and 180 of the others.
def screened(db):
    laws = {law: (r[4096, 1], r[16384, 1]) for law, r in growth.by_law(db, "A").items() if (4096, 1) in r and (16384, 1) in r and bare(law) == law}
    won = sorted(law for law, pair in laws.items() if growth.passes(*pair))
    return won, sorted(random.Random(5).sample(sorted(set(laws) - set(won)), 180))


def look(law, tokens, kind):
    base = f"{law}-M3-T{tokens}"
    return numbered(f"{base}-S2" if kind == "ring" else f"{base}-S1{old_start(tokens)}")


# S3. The laws that grow.
def grown(law, tokens, seed):
    return forecast.address(law, tokens, seed, old_start(tokens))


# S4. The original's law, closer and closer to the first program.
ORIGINAL = {
    "our start, copies change": ("Mu4", lambda t: ""),
    "our start, every mind changes": ("Mu4", lambda t: "-Ml2"),
    "old start, copies change": ("Mu4", lambda t: old_start(t)),
    "old start, every mind changes": ("Mu4", lambda t: f"-Rf{t // 100}-Ml2-Rl4-Rp20"),
    "our start, minds never change": ("Mu63", lambda t: ""),
    "old start, minds never change": ("Mu63", lambda t: old_start(t)),
}


def original(kind, tokens, seed):
    u, end = ORIGINAL[kind]
    return first.world(tokens, seed, u=u, end=end(tokens))


# S5. More links at the start, as the larger worlds of the first project had.
MANY, STEPS = (4, 16, 40), (600, 4096)
THREE = ("C3D2F1P2-B1H3-X2-L2K2", "C1F1P1-B0H3-X2-L0K1", "C2D1F2P3-B0H3-X2-L0K0")


def linked(law, links, seed):
    base = first.world(16384, seed) if law == "C3D2F1P2-B1H3-X2-L2K2" else forecast.address(law, 16384, seed, "")
    return numbered(base + old_start(16384, links))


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
        if bare(r["address"]) in WANTED or r["steps"] == 1024:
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
        for name, end in (("ring", lambda t: ""), ("32", lambda t: "-Rf32"), ("old", old_start)):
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
LOOPS = 1.05  # More links than this for each agent: the world has loops.
FRESH = (4, 5, 6, 7, 8, 9)
STARTS = {"ring": lambda t: "", "old": old_start}


def hidden(db):
    """What S2 left behind: laws with loops from the old start and none from the ring, and laws that pass only now."""
    seen = {r["address"]: {"ending": r["ending"], "readings": json.loads(r["readings"])}
            for r in db.execute("select address, ending, readings from runs where state='done' and steps=1024")}
    won, others = screened(db)
    has = lambda law, kind: (r := seen[look(law, 16384, kind)]["readings"]).get("agents", 0) >= first.DEAD and r.get("links_per_agent", 0) > LOOPS
    late = [law for law in others if any(growth.passes(*(seen[look(law, t, kind)] for t in SIZES[:2])) for kind in STARTS)]
    return sorted(law for law in won + others if has(law, "old") and not has(law, "ring")), late, {kind: sum(has(law, kind) for law in won + others) for kind in STARTS}


def again(db):
    """S7. New seeds, 4,096 steps, both starts."""
    loops, late, _ = hidden(db)
    for law in loops:
        for seed in FRESH[:3]:
            for end in STARTS.values():
                yield forecast.address(law, 16384, seed, end(16384)), "did the ring hide laws with loops, and do the loops last?"
    for tokens in SIZES:
        for law in late:
            for seed in FRESH:
                for end in STARTS.values():
                    yield forecast.address(law, tokens, seed, end(tokens)), "do the laws grow that passed only in the second screen?"


def read_again(db):
    loops, late, count = hidden(db)
    print(f"Laws of 200 with loops after 1,024 steps in S2: {count['ring']} from the ring, {count['old']} from the old start")
    seen = {r["address"]: {"ending": r["ending"], "readings": json.loads(r["readings"])}
            for r in db.execute("select address, ending, readings from runs where state='done' and steps=4096")}
    lost = [a for a, _ in again(db) if a not in seen]
    if lost:
        return print(len(lost), "worlds are missing")
    print(f"\n{len(loops)} laws that had loops only from the old start. Links for each agent after 4,096 steps, middle of three new seeds, 16,384 tokens")
    held = dict.fromkeys(STARTS, 0)
    # A founder brings 2 links along (4 ends), so the old start has one loop for each founder, and one more.
    brought, awake, made = 16384 // 100 + 1, [], []
    for law in loops:
        m = {kind: statistics.median(seen[forecast.address(law, 16384, s, end(16384))]["readings"].get("links_per_agent", 0) for s in FRESH[:3]) for kind, end in STARTS.items()}
        for kind in m:
            held[kind] += m[kind] > LOOPS
        old = [seen[forecast.address(law, 16384, s, old_start(16384))] for s in FRESH[:3]]
        rings = statistics.median(r["readings"].get("links", 0) - r["readings"].get("agents", 0) + 1 for r in old)
        # Half of all agents replaced, or more, in the last 2,048 steps. "still" of the engine asks for more: that not even a stake is put.
        busy = sum(r["ending"] == "asked" and 2048 * r["readings"]["deaths"] >= 0.5 for r in old)
        if m["old"] > LOOPS:
            made += [law] * (rings > 2 * brought)
            awake += [law] * (rings > 2 * brought and busy >= 2)
        print(f"  {law}   ring {m['ring']:5.2f}   old {m['old']:5.2f}   loops {rings:6.0f}   busy {busy} of 3")
    print("  with loops:", held)
    print(f"  from the old start, more than twice the {brought} loops the founders brought: {len(made)} laws. Of these still busy: {len(awake)}, {' '.join(awake)}")
    print(f"\n{len(late)} laws that passed only in the second screen. Clumping over the twin at 4,096, 16,384 and 65,536 tokens, middle of six new seeds; links for each agent in the largest")
    grow = {kind: set() for kind in STARTS}
    for law in late:
        line = f"  {law}"
        for kind, end in STARTS.items():
            rows = [[seen[forecast.address(law, t, s, end(t))] for s in FRESH] for t in SIZES]
            m = [statistics.median(0 if r["ending"] == "dead" else ratio(r["readings"]) or 0 for r in row) for row in rows]
            up = forecast.rises(m)
            if up:
                grow[kind].add(law)
            line += f"   {kind}: " + " ".join(f"{x:6.1f}" for x in m) + f"  {statistics.median(r['readings'].get('links_per_agent', 0) for r in rows[2]):5.2f}" + (" grows" if up else "      ")
        print(line)
    print("  grow:", {k: len(v) for k, v in grow.items()}, "from both:", sorted(grow["ring"] & grow["old"]))


if __name__ == "__main__":
    (read_again if "again" in sys.argv else read)(atlas.connect())
