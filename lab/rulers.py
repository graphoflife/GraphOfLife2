"""Branch S, S6: does growth hang on the ruler? Reads the growing laws, as they are recorded, with other rulers. Plays nothing.

    python3.12 lab/rulers.py
"""
import collections, json, statistics
import atlas, forecast, start
from number import bare, beside, law as law_of

SIZES = start.SIZES
over = lambda key: lambda r: r[key] / r[f"twin.{key}"] if r.get(key) and r.get(f"twin.{key}") else 0
RULERS = {
    "links, near and far (ours)": over("clump_links"),
    "who sits in loops": over("clump_core"),
    "triangles": lambda r: r.get("clump_triangles", 0),
    "ways, against the twin": over("distance"),
    "one half tells of the other": lambda r: r.get("shared", 0) - r.get("twin.shared", 0),
    "links, without the twin": lambda r: r.get("clump_links", 0),
}


def read(db):
    seen = collections.defaultdict(list)
    for r in db.execute("select address, law, tokens, steps, readings from runs where state='done' and ending!='dead'"):
        if beside(r["address"], "Mu"): continue
        law, name = bare(r["address"]), r["law"]
        if start.LAWS.get(law) == r["steps"] and name in (law, law_of(f"{law}-Rf32")) and r["tokens"] in SIZES:
            seen[law, name != law, r["tokens"]].append(json.loads(r["readings"]))
    print("Middle at 4,096, 16,384 and 65,536 tokens. + : rises at both steps\n")
    count = collections.Counter()
    for name, of in RULERS.items():
        print(name)
        for law in start.LAWS:
            both = [[statistics.median(map(of, seen[law, small, t])) if seen[law, small, t] else 0 for t in SIZES] for small in (False, True)]
            up = [a < b < c for a, b, c in both]
            count[name] += all(up)
            print(f"  {law}   " + "   ".join(f"{'32 founders' if k else 'ring'}: " + " ".join(f"{v:7.2f}" for v in m) + (" +" if up[k] else "  ") for k, m in enumerate(both)))
    print("\nlaws that rise from both starts, of 14:", dict(count))


if __name__ == "__main__":
    read(atlas.connect())
