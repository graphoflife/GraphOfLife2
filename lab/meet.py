"""Branch K, experiment K2: pieces that break off live on and meet again. Is there a critical rate, and does structure grow above it?

    python3.12 lab/design.py meet   asks for the worlds
    python3.12 lab/meet.py          reads them

The address part -jN: in each step every agent meets one other out of all with a chance of N in 65,536. The two are linked if both have room.
"""
import statistics
import atlas, forecast, local

RATES = (16384, 24576, 32768, 40960, 49152, 57344, 65536)
SEEDS, SIZES, STEPS = (1, 2, 3), (4096, 16384), 4096
HOLDS, WIDER, HUB = 0.5, 1.3, 0.1


def address(law, rate, tokens, seed, start):
    return forecast.address(law, tokens, seed, f"-Xt9{start}-Xj{rate}")


def wanted():
    for tokens in SIZES:
        for law in local.LAWS:
            for rate in RATES:
                for start in forecast.STARTS:
                    for seed in SEEDS:
                        yield tokens, address(law, rate, tokens, seed, start), STEPS


def ruler(r):
    return (r.get("clump_far") or 0) / (r.get("twin.clump_far") or 1e9)


def read(db):
    seen = {r["address"]: r["readings"] for r in atlas.finished(db, "K") if r["steps"] == STEPS}
    mid = statistics.median
    held, critical, grown = {}, [], []
    for law in local.LAWS:
        print(f"\n{law}\nmeet, of 100   share of the largest piece         others: an agent's piece has        clumping of the largest piece       links/agent  births  on the ground")
        print("in a step      4,096  16,384  least of all    4,096  16,384  times          ring           32 founders                (16,384)")
        peak = {}
        for rate in RATES:
            rows = {(t, start): [seen.get(address(law, rate, t, s, start)) for s in SEEDS] for t in SIZES for start in forecast.STARTS}
            if any(r is None for row in rows.values() for r in row):
                print(f"{rate / 655.36:10.1f}   not finished")
                continue
            both = {t: rows[t, ""] + rows[t, "-Rf32"] for t in SIZES}
            share = [mid(r["largest_piece"] for r in both[t]) for t in SIZES]
            least = min(r["largest_piece"] for t in SIZES for r in both[t])
            typical = [mid(r.get("others_typical", 0) for r in both[t]) for t in SIZES]
            clump = [[mid(map(ruler, rows[t, start])) for t in SIZES] for start in forecast.STARTS]
            last = lambda key: mid(r.get(key, 0) for r in both[SIZES[-1]])
            peak[rate] = typical
            holds = least >= HOLDS
            grows = holds and all(forecast.rises(c) and c[-1] >= 2 for c in clump) and last("top_hub") < HUB
            if holds:
                held.setdefault(law, []).append(rate)
            if grows:
                grown.append((law, rate))
            print(f"{rate / 655.36:10.1f}     {share[0]:5.3f}   {share[1]:5.3f}   {least:5.3f}        {typical[0]:6.1f}  {typical[1]:6.1f}   {typical[1] / max(typical[0], 1e-9):5.2f}     " + "      ".join(f"{a:5.1f} {b:5.1f}" for a, b in clump)
                  + f"         {last('links_per_agent'):5.2f}      {last('births'):.4f}  {last('on_ground'):.2f}" + ("   HOLDS" if holds else "") + ("   RISES" if grows else ""))
        if len(peak) == len(RATES):
            top = max(RATES, key=lambda rate: peak[rate][1])
            times = lambda rate: peak[rate][1] / max(peak[rate][0], 1e-9)
            inside = top not in (RATES[0], RATES[-1]) and times(top) >= WIDER and times(RATES[0]) < WIDER and times(RATES[-1]) < WIDER
            if inside:
                critical.append(law)
            print(f"the other pieces are largest at {top / 655.36:.1f} of 100, {times(top):.2f} times larger in the larger world" + ("   A CRITICAL RATE" if inside else ""))
    print(f"\nhold together at some rate: {len(held)} of {len(local.LAWS)}: {' '.join(held)}\na critical rate shows: {len(critical)}: {' '.join(critical)}\nhold and rise: {len(grown)}: {' '.join(f'{law} at {rate / 655.36:.0f}' for law, rate in grown)}")


if __name__ == "__main__":
    read(atlas.connect())
