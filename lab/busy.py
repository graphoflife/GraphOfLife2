"""Branch I, experiments I6 and I8: which laws of the flow world are busy and grow as well? And which grow with local rules only?

    python3.12 lab/design.py flow-busy   I6: asks for what is still needed; call it again after each stage
    python3.12 lab/busy.py               I6: all three stages
    python3.12 lab/design.py flow-followed   I8: the same for laws that agents can follow
    python3.12 lab/busy.py local             I8

Busy: agents are replaced all the time. All 2,048 laws are played once, the good ones again, the best with new seeds until they are finished.
"""
import statistics, sys
from collections import Counter
import atlas, flow, forecast
from number import digit, nine

SMALL, STEPS, NEW, LONG = (4096, 16384), 4096, range(7, 13), 16384
BORN, YOUNG = 0.01, 0.1  # Births per agent and step, and the middle age as a share of the steps.
BEST, HUB, RICH = 12, 0.1, 10


def laws():
    from design import laws
    return [law for law in laws() if digit(law, "C") == "4"]


def cells(db):
    from export import ratio
    return {(r["address"], r["steps"]): (0 if r["ending"] == "dead" else ratio(r["readings"]) or 0, r["readings"]) for r in atlas.finished(db, "I")}


def rows(seen, law, sizes, seeds, steps):
    """For both starts and every size the worlds of these seeds. None if one is missing."""
    out = [[[seen.get((forecast.address(law, t, s, start), steps)) for s in seeds] for t in sizes] for start in forecast.STARTS]
    return None if any(v is None for start in out for size in start for v in size) else out


def middle(worlds, key):
    return statistics.median(r.get(key, 0) or 0 for _, r in worlds)


def clump(worlds):
    return statistics.median(v for v, _ in worlds)


def busy(both, steps):
    """At the largest size, from both starts."""
    return all(middle(start[-1], "births") >= BORN and middle(start[-1], "median_age") <= YOUNG * steps for start in both)


def rises(both):
    return all(forecast.rises([clump(size) for size in start]) and clump(start[-1]) >= 2 for start in both)


# I6 asks for busy laws. I8 asks for laws in which nobody has to know the largest piece.
ASKED = {"busy": lambda law, both: busy(both, STEPS), "local": lambda law, both: digit(law, "X") != "2"}


def good(seen, all_laws, seeds, asked="busy"):
    """Laws as asked for that rise. None: not all played yet."""
    out = {law: rows(seen, law, SMALL, seeds, STEPS) for law in all_laws}
    return None if None in out.values() else [law for law, both in out.items() if ASKED[asked](law, both) and rises(both)]


def best(seen, second):
    """Of the laws that are good with three seeds too, those that clump most from their worse start."""
    lower = lambda law: min(clump(start[-1]) for start in rows(seen, law, SMALL, (1, 2, 3), STEPS))
    return sorted(second, key=lambda law: (-lower(law), law))[:BEST]


def wanted(db, asked="busy"):
    seen = cells(db)
    first = good(seen, laws(), (1,), asked)
    second = None if first is None else good(seen, first, (1, 2, 3), asked)
    if second is not None:
        plan = best(seen, second), forecast.SIZES, NEW, LONG
    else:
        plan = (laws(), SMALL, (1,), STEPS) if first is None else (first, SMALL, (2, 3), STEPS)
    for law in plan[0]:
        for start in forecast.STARTS:
            for tokens in plan[1]:
                for seed in plan[2]:
                    yield tokens, forecast.address(law, tokens, seed, start), plan[3]


def read(db, asked="busy"):
    seen, every = cells(db), laws()
    done = {law: both for law in every if (both := rows(seen, law, SMALL, (1,), STEPS))}
    lively = [law for law, both in done.items() if busy(both, STEPS)]
    print(f"played once: {len(done)} of {len(every)} laws. Busy from both starts: {len(lively)}. Rise: {sum(rises(b) for b in done.values())}. Both: {sum(rises(done[l]) for l in lively)}")
    print("\nshare of busy laws, of laws that rise, and of both, by digit")
    for at, name in enumerate("CDFPBHXLK"):
        for option, n in sorted(Counter(nine(law)[at] for law in done).items()):
            of = [law for law in done if nine(law)[at] == option]
            if n < len(done):
                share = lambda test: sum(map(test, of)) / n
                print(f"  {name} {option}: {share(lambda l: l in lively):5.0%} {share(lambda l: rises(done[l])):5.0%} {share(lambda l: l in lively and rises(done[l])):6.1%}")
    first = good(seen, every, (1,), asked)
    second = None if first is None else good(seen, first, (1, 2, 3), asked)
    if second is None:
        return
    top = best(seen, second)
    print(f"\nstill good with three seeds: {len(second)} of {len(first)}: {' '.join(second)}\n\nthe best {len(top)}, new seeds, {LONG} steps")
    print("law         from the ring              from 32 founders           links/agent   largest hub   births   age   agents at half time")
    won, long = [], []
    far = lambda worlds: middle(worlds, "distance")
    ruler = lambda worlds: statistics.median((r.get("clump_far") or 0) / (r.get("twin.clump_far") or 1e9) for _, r in worlds)
    for law in top:
        both = rows(seen, law, forecast.SIZES, NEW, LONG)
        if both is None:
            print(f"{law}  not finished")
            continue
        last = both[0][-1] + both[1][-1]
        hub = max(middle(start[-1], "top_hub") for start in both)
        grows = rises(both) and hub < HUB
        stays = busy(both, LONG)
        if grows and stays:
            won.append(law)
        new = [[ruler(size) for size in start] for start in both]
        if all(forecast.rises(m) for m in new) and hub < HUB:
            long.append(law)
        rich = min(clump(start[-1]) for start in both) >= RICH
        print(f"{law}  " + "  ".join(f"{' '.join(f'{clump(size):7.1f}' for size in start):<25}" for start in both) + f"  {middle(last, 'links_per_agent'):10.2f}   {hub:11.3f}   {middle(last, 'births'):6.4f}  {middle(last, 'median_age'):5,.0f}"
              + ("   GROWS" if grows else "") + ("   busy" if stays else "") + ("   rich" if rich else ""))
        print("  with the long ruler  " + "  ".join(f"{' '.join(f'{m:7.1f}' for m in start):<25}" for start in new) + f"  food on the ground {middle(last, 'on_ground'):.2f}   distance {' '.join(f'{far(start[k]):.0f}' for start in both for k in range(3))}" + ("   GROWS" if law in long else ""))
    print(f"\nbusy and growing: {len(won)}: {' '.join(won)}\ngrow with the long ruler, busy or not: {len(long)}: {' '.join(long)}")


if __name__ == "__main__":
    read(atlas.connect(), "local" if "local" in sys.argv else "busy")
