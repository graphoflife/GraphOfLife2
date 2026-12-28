"""Branch C: does the network differ when minds choose who is linked?

    python3.12 lab/choice.py           C1: every kind side by side, what differs, and whom minds say yes to
    python3.12 lab/choice.py again     C2: bought links with new seeds, and the original law with minds that never change
"""
import statistics
import sys
import atlas
from export import ratio
from number import beside, change, digit, name as numbered, read

LAWS = {"C1F1P1-B0H3-X2-L0K1": "M2", "C2D1F2P3-B0H3-X2-L0K0": "M3", "C3D2F1P2-B1H3-X2-L2K2": "M4"}
SIZES, SEEDS = (4096, 16384), range(11, 23)
# The law as it is; a child's links and bought links: chosen, by chance, and chosen by minds that never change.
KINDS = ("old", "child", "child-chance", "child-still", "buy", "buy-chance", "buy-still")
COMPARED = (("child", "child-chance"), ("buy", "buy-chance"), ("child", "child-still"), ("buy", "buy-still"), ("old", "child"), ("old", "buy"))
READINGS = {"agents": lambda r: r["agents"], "links per agent": lambda r: r.get("links_per_agent", 0),
            "clustering": lambda r: r.get("clustering", 0), "clumping": lambda r: ratio(r) or 0}


def address(law, kind, tokens, seed):
    rule, _, other = kind.partition("-")
    asked = change(law, H=4) if rule == "child" else change(law, L=int(digit(law, "L")) + 4) if rule == "buy" else law
    return numbered(f"{asked}-{LAWS[law]}-T{tokens}-S{seed}" + {"still": "-Mu63", "chance": "-Xt8"}.get(other, ""))


def differ(a, b):
    """Medians a fifth apart, and at most 27 of 144 pairs the other way (ties are half)."""
    x, y = statistics.median(a), statistics.median(b)
    if max(x, y) < 1.2 * min(x, y) or x == y:
        return False
    low, high = (a, b) if x < y else (b, a)
    return sum((p > q) + (p == q) / 2 for p in low for q in high) * 144 <= 27 * len(a) * len(b)


def played(db):
    return {r["address"]: r["readings"] for branch in "ABCF" for r in atlas.finished(db, branch) if r["steps"] == 4096}


AGAIN = [address(law, kind, 16384, seed) for law in ("C1F1P1-B0H3-X2-L0K1", "C2D1F2P3-B0H3-X2-L0K0") for seed in range(31, 55) for kind in ("buy", "buy-chance")]
STILL = [address("C3D2F1P2-B1H3-X2-L2K2", "old-still", tokens, seed) for tokens in SIZES for seed in SEEDS]


def again(db):
    runs = played(db)
    print(sum(a in runs for a in AGAIN + STILL), "of", len(AGAIN + STILL), "played")
    for law in ("C1F1P1-B0H3-X2-L0K1", "C2D1F2P3-B0H3-X2-L0K0"):
        chosen, chance = ([runs[a] for a in AGAIN if digit(a, "C") == digit(law, "C") and bool(beside(a, "Xt")) == twin and a in runs] for twin in (False, True))
        print(f"\n{law}, 16,384 tokens, bought links      chosen   by chance   pairs with more by choice")
        for name, f in READINGS.items():
            a, b = list(map(f, chosen)), list(map(f, chance))
            print(f"  {name:<32}{statistics.median(a):>11,.3f}{statistics.median(b):>12,.3f}{sum((p > q) + (p == q) / 2 for p in a for q in b):>9} of {len(a) * len(b)}" + ("   differs" if differ(a, b) else ""))
        for name, row in (("chosen", chosen), ("by chance", chance)):
            more, less = (sum(s * r["buy_would_richer"] > s * r["buy_would_poorer"] for r in row) for s in (1, -1))
            print(f"  yes more often to the richer, {name}: {more} of {len(row)}, less often {less}")
    for tokens in SIZES:
        row = [runs[a] for a in STILL if read(a)["T"] == str(tokens) and a in runs]
        print(f"\nC3D2F1P2-B1H3-X2-L2K2 with minds that never change, {tokens:,} tokens: {sum(r['agents'] < 8 for r in row)} of {len(row)} died")


def main(db):
    runs = played(db)
    rows, found = {}, {}
    for law in LAWS:
        for tokens in SIZES:
            print(f"\n{law}, {tokens:>6,} tokens" + "".join(f"{name:>17}" for name in READINGS) + "    died    says yes: median, to poorer / as rich / richer    more to richer")
            for kind in KINDS:
                row = [r for s in SEEDS if (r := runs.get(address(law, kind, tokens, s)))]
                rows[law, tokens, kind] = row
                if len(row) < len(SEEDS):
                    print(f"  {kind:<10} {len(row)} of {len(SEEDS)} played")
                    continue
                line = f"  {kind:<22}" + "".join(f"{statistics.median(map(f, row)):>17,.3f}" for f in READINGS.values()) + f"{sum(r['agents'] < 8 for r in row):>5}/{len(row)}"
                which = kind.partition("-")[0]
                if which != "old":
                    would = [[r[f"{which}_would_{who}"] for who in ("poorer", "equal", "richer")] for r in row]
                    more, less = sum(w[2] > w[0] for w in would), sum(w[2] < w[0] for w in would)
                    line += f"    {statistics.median(sum(w) / 3 for w in would):.2f}  " + " / ".join(f"{statistics.median(w[k] for w in would):.2f}" for k in range(3)) + f"    {more} more, {less} less"
                print(line)
            for one, other in COMPARED:
                a, b = rows[law, tokens, one], rows[law, tokens, other]
                if len(a) == len(b) == len(SEEDS):
                    for name, f in READINGS.items():
                        if differ(list(map(f, a)), list(map(f, b))):
                            found.setdefault((one, other, name), []).append((law, tokens))
    print("\ndifferences")
    for (one, other, name), where in found.items():
        counts = len({law for law, _ in where}) >= 2 or len(where) >= 2
        print(f"  {one} and {other}, {name}: " + ", ".join(f"{law} at {t:,}" for law, t in where) + ("   counts" if counts else ""))


if __name__ == "__main__":
    (again if sys.argv[1:] == ["again"] else main)(atlas.connect())
