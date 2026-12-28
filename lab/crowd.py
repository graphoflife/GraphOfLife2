"""Branch I, experiment I9: do the two local laws of the flow world stand the tests that the others had to stand?

    python3.12 lab/design.py flow-crowd     asks for the worlds: four other rates, and four times larger
    python3.12 lab/deal.py play 4 crowd     destroys the structure and lets the worlds play on
    python3.12 lab/crowd.py                 reads the rates and the larger worlds
    python3.12 lab/crowd.py centres         counts the crowded centres in the largest worlds
    python3.12 lab/deal.py read crowd       reads what came back
"""
import random, statistics, sys
import atlas, flow, forecast

LAWS, SEEDS, STEPS, LARGEST, ON, HUB = ("C4F3P0-B0H2-X3-L4K0", "C4F3P0-B0H2-X3-L6K0"), range(13, 19), 16384, 262144, 1.2, 0.1


def wanted():
    """First the other rates. Then the usual ones, with seeds that nobody has seen."""
    for tokens in forecast.SIZES:
        for change, wear in flow.RATES.values():
            for law in LAWS:
                for start in forecast.STARTS:
                    for seed in SEEDS:
                        yield tokens, flow.other(law, tokens, seed, start, change, wear), STEPS
    for tokens in (65536, LARGEST):
        for law in LAWS:
            for start in forecast.STARTS:
                for seed in SEEDS:
                    yield tokens, forecast.address(law, tokens, seed, start), STEPS


def ruler(r):
    return (r.get("clump_far") or 0) / (r.get("twin.clump_far") or 1e9)


def read(db):
    seen = {r["address"]: {} if r["ending"] == "dead" else r["readings"] for r in atlas.finished(db, "I") if r["steps"] == STEPS}
    mid, luck = statistics.median, random.Random(1)
    again = lambda v: mid(luck.choices(v, k=len(v)))
    def rows(law, start, sizes, *rate):
        out = [[seen.get(flow.other(law, t, s, start, *rate)) for s in SEEDS] for t in sizes]
        return None if any(r is None for row in out for r in row) else out
    print("Clumping over the twin with the long ruler, middle of seeds 13 to 18, at 4,096, 16,384 and 65,536 tokens. The other columns: the largest size, both starts together.")
    for law in LAWS:
        print(f"\n{law}\nrate                            from the ring           from 32 founders      largest hub   births     age   food on the ground")
        for name, rate in flow.RATES.items():
            both = [rows(law, start, forecast.SIZES, *rate) for start in forecast.STARTS]
            if None in both:
                print(f"{name:<30}  not finished")
                continue
            v = [[list(map(ruler, row)) for row in start] for start in both]
            hub = max(mid(r.get("top_hub", 1) for r in start[-1]) for start in both)
            last = both[0][-1] + both[1][-1]
            of = lambda key: mid(r.get(key, 0) for r in last)
            grows = all(forecast.rises([mid(row) for row in start]) for start in v) and hub < HUB
            firm = sum(all(forecast.rises([again(row) for row in start]) for start in v) for _ in range(4000)) / 40
            print(f"{name:<30}  " + "  ".join(f"{' '.join(f'{mid(row):6.1f}' for row in start):<22}" for start in v)
                  + f"   {hub:11.3f}   {of('births'):.4f}  {of('median_age'):6,.0f}   {of('on_ground'):.2f}   {'GROWS' if grows else '     '}   ({firm:.0f} of 100 when drawn again)")
    print(f"\nfour times larger, usual rates: 65,536 and {LARGEST:,} tokens")
    for law in LAWS:
        both = [rows(law, start, (65536, LARGEST), "Mu4", "") for start in forecast.STARTS]
        if None in both:
            print(f"{law}  not finished")
            continue
        v = [[list(map(ruler, row)) for row in start] for start in both]
        firm = sum(all(again(b) >= ON * again(a) for a, b in v) for _ in range(4000)) / 40
        print(f"{law}  " + "  ".join(f"{mid(a):6.1f} {mid(b):6.1f}  x{mid(b) / mid(a):.2f}   " for a, b in v)
              + ("GOES ON" if all(mid(b) >= ON * mid(a) for a, b in v) else "does not go on") + f"   ({firm:.0f} of 100 when drawn again)")
        for start, name in zip(both, ("ring", "32 founders")):
            for row, t in zip(start, (65536, LARGEST)):
                print(f"           {name:<11} {t:7,}: " + "  ".join(f"{key} {mid(r.get(key, 0) for r in row):.4g}" for key in ("agents", "links_per_agent", "births", "median_age", "distance", "top_hub", "far_steps")) + f"   each: {' '.join(f'{ruler(r):.1f}' for r in row)}")


def centres(tokens=LARGEST):
    """In the largest worlds, after 4,096 steps as everywhere else. Three seeds."""
    import knots
    from concurrent.futures import ProcessPoolExecutor
    jobs = [(law, tokens, seed, start) for law in LAWS for start in forecast.STARTS for seed in (13, 14, 15)]
    with ProcessPoolExecutor(3) as pool:
        for job, (n, count, size, k, chance) in zip(jobs, pool.map(knots.look, jobs)):
            print(f"{job[0]}  {job[3] or 'ring':<5} seed {job[2]}: {n:7,} agents, crowded centres {count}, agents in the largest {size:,}, dealt out again {chance}")


if __name__ == "__main__":
    centres() if "centres" in sys.argv else read(atlas.connect())
