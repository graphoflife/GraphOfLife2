"""U19: what becomes of a world of the new engine when it is 4 and 16 times larger?  V1 goes on from here.

    python3.12 lab/larger.py ask      puts the worlds in the queue of lab/worlds.py (branch U19). Needs the draws U17 and U18
    python3.12 lab/larger.py          reads what there is

A larger world has more of everything that belongs to the whole world: tokens, new tokens in each step, springs and founders.
Else most worlds would not be larger: nearly all that stay busy live on new tokens, and their number says how many agents there is food for.
Each law is played from two starts: as it was drawn, and from the other kind of start, where links lead anywhere instead of along a ring, or the other way round.
Growth counts only if both starts show it.
"""
import json, random, statistics, sys
import worlds

TIMES, STEPS, MANY, LEAST = (1, 4, 16), 1024, 120, 50


def told(world):
    return json.loads("".join(worlds.life("settings", world)))


def sized(world, times, seed=None, turned=False):
    """The same law with so many times more of all that belongs to the whole world."""
    now = told(world)
    words = [f"{k}={int(now[k]['is']) * times}" for k in ("tokens", "new_tokens", "springs") if not now[k]["idle"]]
    if ":" not in now["founders"]["is"]: words.append(f"founders={int(now['founders']['is']) * times}")
    if turned: words.append(f"moved={0 if float(now['moved']['is']) >= 0.5 else 1}")
    if seed: words.append(f"seed={seed}")
    return worlds.life("name", f"{world};{';'.join(words)}")[0]


def awake(readings):
    """It lives, and agents are born and die."""
    return (readings.get("agents") or 0) >= LEAST and readings["births"] > 0 and readings["deaths"] > 0


def clumps(r):
    """How many times more a world clumps than its random twin. The ruler looks as far as the network goes."""
    return r["clump_far"] / r["twin.clump_far"] if r.get("clump_far") and r.get("twin.clump_far") else 0.0


def drawn(db):
    """All drawn worlds of the new engine that are awake at the last step."""
    rows = db.execute("select * from runs where branch in ('U', 'U18') and why like 'drawn%' and steps=? and state='done' and ending='asked' order by id", (STEPS,))
    return [r for r in map(dict, rows) if awake(json.loads(r["readings"]))]


def chosen(db):
    """So many of them by chance, whatever they look like."""
    return [r["world"] for r in random.Random(1900).sample(drawn(db), MANY)]


def family(world):
    """All worlds that are played for one law: for each size, one from each start."""
    return {k: [sized(world, k, 7001 + turned, turned) for turned in (False, True)] for k in TIMES}


def ask(db):
    for n, world in enumerate(chosen(db)):
        for k, pair in family(world).items():
            try: worlds.ask(db, pair, STEPS, "U19", f"{k} times larger", 100 + k + n / 1000)
            except Exception as why: print("cannot be made larger:", world, why)


def seen(db, world):
    """The last readings of a world: None if it is not played, {} if it does not live."""
    row = db.execute("select * from runs where world=? and steps=?", (world, STEPS)).fetchone()
    if not row or row["state"] in ("waiting", "playing"): return None
    r = json.loads(row["readings"] or "{}")
    return r if row["state"] == "done" and row["ending"] == "asked" and (r.get("agents") or 0) >= LEAST else {}


def families(db):
    """Of each law that is played in all sizes: for each start the three readings."""
    out = {}
    for world in chosen(db):
        all_ = [[seen(db, pair[start]) for pair in family(world).values()] for start in (0, 1)]
        if all(r is not None for line in all_ for r in line): out[world] = all_
    return out


def rises(line, of=clumps):
    """Whether it clumps at least twice as much as its twin in the largest world, and 1.4 times more than in the one before, twice."""
    a, b, c = (of(r) if r else 0.0 for r in line)
    return c >= 2 and c >= 1.4 * b and b >= 1.4 * a and a > 0


def read(db):
    have = families(db)
    live = {w: f for w, f in have.items() if all(r for line in f for r in line)}
    print(f"{len(have)} of {MANY} laws are played in all sizes from both starts, {len(live)} live in all of them")
    if not live: return
    middle = lambda of: [statistics.median(v) for v in zip(*[[x[1] / max(x[0], 1e-9), x[2] / max(x[1], 1e-9)] for f in live.values() for x in [[of(r) for r in line] for line in f] if x[0] > 0])]
    for name, of in (("agents", lambda r: r["agents"]), ("clumping over the twin", clumps), ("kinds of lives", lambda r: r.get("life_kinds") or 0), ("links for each agent", lambda r: r["links_per_agent"]), ("largest hub", lambda r: r["top_hub"])):
        print(f"   the middle rise of {name}: " + ", then ".join(f"{x:.2f}" for x in middle(of)))
    grow = [w for w, f in live.items() if all(rises(line) for line in f)]
    once = [w for w, f in live.items() if any(rises(line) for line in f)]
    print(f"\n{len(grow)} laws grow from both starts, {len(once) - len(grow)} from one start only")
    for w in sorted(grow, key=lambda w: -min(clumps(line[2]) for line in live[w])):
        last = [line[2] for line in live[w]]
        print("  ", "  |  ".join(" -> ".join(f"{clumps(r):.2f}" for r in line) for line in live[w]), f"  agents {last[0]['agents']:.0f}  hub {max(r['top_hub'] for r in last):.3f}  in loops {min(r['in_core'] for r in last):.2f}  ", w)
    varied = [w for w, f in live.items() if all((c := [r.get("life_kinds") or 0 for r in line])[2] >= 1.2 * c[1] and c[1] >= 1.2 * c[0] > 0 for line in f)]
    print(f"\n{len(varied)} laws hold 1.2 times as many kinds of lives in each step of size, from both starts")
    for w in varied: print("  ", "  |  ".join(" -> ".join(f"{r.get('life_kinds') or 0:.1f}" for r in line) for line in live[w]), "  ", w)


if __name__ == "__main__":
    db = worlds.connect()
    ask(db) if sys.argv[1:2] == ["ask"] else read(db)
