"""Branch I, experiment I5: does the flow world still grow when every rule is one that agents can follow?

    python3.12 lab/local.py            both stages: first look, then the verdict
    python3.12 lab/design.py flow-local   asks for what is still needed; call it again after the first stage

In the seven laws that grow, "only the largest piece lives on" (X 2) is replaced by each local rule there is.
"""
import statistics
import atlas, flow, forecast
from number import change

LAWS = tuple(law for law in flow.GROW if law != "C4F3P1-B0H4-X2-L0K0")
# The digit X, and the trial behind the address.
RULES = {"neighbours join hands": ("0", ""), "one heir": ("1", ""), "no passages": ("3", ""),
    "one link does not hold": ("1", "-Xt4"), "no triangle: taken in": ("1", "-Xt5"), "no triangle: shared out": ("0", "-Xt6")}
FIRST, STEPS, SMALL = (1, 2, 3), 4096, (4096, 16384)
NEW, LONG = range(7, 13), 16384  # Seeds nobody has seen, and worlds that are played until they are finished.
HUB = 0.1


def address(law, rule, tokens, seed, start):
    x, trial = RULES[rule]
    return forecast.address(change(law, X=x), tokens, seed, trial + start)


def cells(db):
    from export import ratio
    return {(r["address"], r["steps"]): (0 if r["ending"] == "dead" else ratio(r["readings"]) or 0, r["readings"]) for r in atlas.finished(db, "I")}


def row(seen, law, rule, start, sizes, seeds, steps):
    """One median for every size that is complete."""
    out = []
    for t in sizes:
        v = [seen.get((address(law, rule, t, s, start), steps)) for s in seeds]
        if None in v:
            break
        out.append((statistics.median(x[0] for x in v), [x[1] for x in v]))
    return out


def rose(seen, law, rule):
    """The first look: from both starts more at 16,384 tokens than at 4,096, and at least 2. None: not played yet."""
    both = [row(seen, law, rule, start, SMALL, FIRST, STEPS) for start in forecast.STARTS]
    return None if min(map(len, both)) < 2 else all(b[0][0] < b[1][0] >= 2 for b in both)


def wanted(db):
    seen = cells(db)
    for rule in RULES:
        for law in LAWS:
            look = rose(seen, law, rule)
            for start in forecast.STARTS:
                for tokens in SMALL if look is None else forecast.SIZES if look else ():
                    for seed in FIRST if look is None else NEW:
                        yield tokens, address(law, rule, tokens, seed, start), STEPS if look is None else LONG


def read(db):
    seen, passed = cells(db), []
    mid = lambda rows, key: statistics.median(r.get(key, 0) or 0 for r in rows)
    print("first look: 4,096 and 16,384 tokens, 4,096 steps, seeds 1 to 3")
    for rule in RULES:
        print(f"\n{rule}\nlaw         from the ring     from 32 founders   links/agent   largest hub   births   age")
        for law in LAWS:
            both = [row(seen, law, rule, start, SMALL, FIRST, STEPS) for start in forecast.STARTS]
            if min(map(len, both)) < 2:
                print(f"{law}  not finished")
                continue
            last = both[0][1][1] + both[1][1][1]
            print(f"{law}  " + "   ".join(f"{b[0][0]:7.1f} {b[1][0]:7.1f}" for b in both) + f"    {mid(last, 'links_per_agent'):10.2f}   {mid(last, 'top_hub'):11.3f}   {mid(last, 'births'):6.4f}  {mid(last, 'median_age'):5,.0f}" + ("   rises" if rose(seen, law, rule) else ""))
    print("\nthe verdict: 4,096, 16,384 and 65,536 tokens, 16,384 steps, seeds 7 to 12")
    print("rule                      law         from the ring              from 32 founders           links/agent   largest hub   births   age")
    for rule in RULES:
        for law in LAWS:
            if not rose(seen, law, rule):
                continue
            both = [row(seen, law, rule, start, forecast.SIZES, NEW, LONG) for start in forecast.STARTS]
            if min(map(len, both)) < 3:
                print(f"{rule:<24}  {law}  not finished")
                continue
            last = both[0][2][1] + both[1][2][1]
            hub = max(mid(b[2][1], "top_hub") for b in both)
            if all(forecast.rises([m for m, _ in b]) for b in both) and hub < HUB:
                passed.append((rule, law))
            print(f"{rule:<24}  {law}  " + "  ".join(f"{' '.join(f'{m:7.1f}' for m, _ in b):<25}" for b in both) + f"  {mid(last, 'links_per_agent'):10.2f}   {hub:11.3f}   {mid(last, 'births'):6.4f}  {mid(last, 'median_age'):5,.0f}" + ("   GROWS" if (rule, law) in passed else ""))
    print(f"\ngrow with a local rule: {len(passed)} cases, " + "; ".join(f"{law} with '{rule}'" for rule, law in passed))


if __name__ == "__main__":
    read(atlas.connect())
