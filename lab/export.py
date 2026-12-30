"""Writes what the website shows: site/data/*.json. The database itself stays here.

    python3.12 lab/export.py
"""
import glob, json, os, re, time
import atlas, worlds as lives

DATA = f"{atlas.ROOT}/site/data"
# What the archive of the old engine can show. site/js/page-old-atlas.js says each in words; "ratio" is worked out below.
KEEP = ("agents", "links", "agents_per_token", "links_per_agent", "top_hub", "degree_tail", "degree_spread", "loops_per_agent", "in_core", "clustering",
        "distance", "width", "dimension", "ratio", "order", "centres_64", "levels", "kinds_2", "shared",
        "births", "conquests", "links_made", "links_cut", "moved", "culled", "median_age", "gini", "richest",
        "life_kinds", "wealth_kinds", "links_kinds", "age_kinds", "agent_cut", "link_cut", "trade_rarer", "trade_mixed",
        "strategies", "strategy_bits", "kept_changes", "median_mind_age")

# What the Atlas shows of a world of the new engine: of its lives and minds, and of its shape. site/js/page-atlas.js says each in words.
LIVES = ("all_agents", "agents_per_token", "ratio", "kinds_2", "agent_cut", "link_cut", "births", "deaths", "conquests", "links_made", "links_cut", "moved", "median_age", "gini", "richest",
         "life_kinds", "wealth_kinds", "links_kinds", "age_kinds", "strategies", "strategy_bits", "minds_changed", "median_mind_age")
SHAPE = ("pieces", "largest", "alone", "links", "leaves", "hub", "uneven", "tail", "core_2", "core_3", "clustering", "loops_4", "loops_5", "way", "longest", "dimension", "dimension_walk", "waist_power", "communities")
BESIDE = ("lines", "ms", "settled", "cousin", "chance")


def ratio(readings):
    a, b = readings.get("clump_links"), readings.get("twin.clump_links")
    return a / b if a and b else None


def head(text):
    """The lines between --- and ---, and the rest."""
    _, top, rest = text.split("---\n", 2)
    return dict(line.split(": ", 1) for line in top.strip().splitlines()), rest.strip()


def ledger(db):
    """Worlds and minutes of each branch, on both engines."""
    spent = {}
    for one in (atlas.connect(), db):
        for branch, count, seconds in one.execute("select branch, count(*), sum(seconds) from runs where state='done' group by branch"):
            was = spent.get(branch, (0, 0))
            spent[branch] = (was[0] + count, was[1] + (seconds or 0))
    return [{"branch": b, "worlds": n, "minutes": round(s / 60, 1)} for b, (n, s) in sorted(spent.items())]


def beside():
    """Worlds of the first project's own algorithm are played beside the atlas: how many of each question are done."""
    import again, bigger, cuts, fate, fresh, grown, healthy, later, memory, pairs, remaining, same, shared, singles, small, stays
    # While they run they stand in the folder of the branch that plays them.
    def lines(name):
        found = glob.glob(f"{atlas.ROOT}/notebook/data/{name}.jsonl") + glob.glob(f"{atlas.ROOT}/.claude/worktrees/*/notebook/data/{name}.jsonl")
        return max(([json.loads(l) for l in open(p) if l.endswith("\n")] for p in found), key=len, default=[])
    why = {"poor": ("N7g", "who holds a single token?"), "whole": ("N7f", "a network that cannot break"), "bidder": ("N7c", "the highest bidder, or a raffle?"), "minds": ("N7b", "do minds matter?"),
           "lives": ("N7e", "do larger worlds live longer?"), "apart": ("N7d", "what if pieces that break off live on?"), "sizes": ("N7a", "how do size and shape follow the tokens?"), "rules": ("B5", "which rule gives structure to larger worlds?")}
    done, asked = [r["part"] for r in lines("again")], [j[0] for j in again.jobs()]
    return [{"branch": "S11", "why": "B1 and B2 in the first program and here", "done": len(lines("same")), "all": 2 * sum(map(len, same.SEEDS.values()))},
            *({"branch": b, "why": w, "done": done.count(k), "all": asked.count(k)} for k, (b, w) in why.items()),
            {"branch": "N8", "why": "does memory win?", "done": len(lines("memory")), "all": len(memory.WORLDS) * len(memory.SEEDS)},
            {"branch": "M6", "why": "healthy worlds among all settings?", "done": len(lines("healthy")), "all": len(healthy.jobs())},
            {"branch": "U1", "why": "do large brains make other worlds?", "done": len(lines("fresh-brains")), "all": fresh.asked()},
            {"branch": "U2", "why": "how small and how short may a world be?", "done": len(lines("fresh-sizes")), "all": len(small.jobs())},
            {"branch": "U3", "why": "which settings decide what a world becomes?", "done": len(lines("fresh-shared")), "all": len(shared.jobs())},
            {"branch": "M7", "why": "are the healthy worlds healthy as laws, or by luck?", "done": len(lines("healthy-again")), "all": len(stays.jobs())},
            {"branch": "U4", "why": "which worlds get more structure when they are larger?", "done": len(lines("fresh-bigger")), "all": len(bigger.jobs())},
            {"branch": "U5", "why": "does it matter whether unused links are cut?", "done": len(lines("fresh-pairs")), "all": len(pairs.jobs())},
            {"branch": "U6", "why": "the single rules of seven branches, asked again together", "done": len(lines("fresh-singles")), "all": len({j[1] for j in singles.jobs()})},
            {"branch": "U7", "why": "groups, left over or made, seen from afar, space: four looks at each world", "done": len(lines("fresh-remaining")), "all": len(remaining.jobs())},
            {"branch": "U9", "why": "cut every unused link, only the safe ones, or none?", "done": len(lines("fresh-cuts")), "all": len(cuts.jobs())},
            {"branch": "U12", "why": "can we tell from the rules alone what becomes of a world?", "done": len(lines("fresh-fate")), "all": len(fate.jobs())},
            *({"branch": q, "why": why, "done": len(lines(f"fresh-{q}")), "all": len(later.jobs(q))} for q, why in (
                ("U13", "springs with veins, moves that never lose, a net in place of a list"), ("U14", "do minds that change make worlds alike?"),
                ("U11", "what is lost without the rule that sees the whole network?"), ("U10", "do worlds hold more kinds of lives when larger, again?"))),
            {"branch": "U15", "why": "does variety go on growing, larger and older?", "done": len(lines("fresh-U15")), "all": len(later.jobs("U15"))},
            {"branch": "new engine", "why": "what 60 worlds did with the old engine, so that the new one can be held against it", "done": len(lines("targets")), "all": 360},
            {"branch": "U8", "why": "do worlds that grew twice go on when larger and older?", "done": len(lines("fresh-grown")), "all": len(grown.jobs())},
            {"branch": "M8", "why": "do the healthy worlds stay healthy when larger?", "done": len(lines("healthy-larger")), "all": len(stays.larger())}]


def lab(db):
    def rows(where, note, limit=12):
        return [{"address": r["world"], "branch": r["branch"], "why": r["why"], "note": note(r)} for r in db.execute(f"select * from runs where {where} limit {limit}")]
    ends = {"asked": "lives", "dead": "died", "still": "stood still", "too many links": "too many links"}
    count = lambda state: db.execute("select count(*) from runs where state=?", (state,)).fetchone()[0]
    return {"made": time.strftime("%-d %B %Y, %H:%M"), "paused": lives.switch(db, "paused") == "1", "waiting": count("waiting"), "done": count("done"),
            "playing": rows("state='playing'", lambda r: f"{time.time() - r['started']:.0f} s"),
            "next": rows("state='waiting' order by rank, id", lambda r: f"{r['steps']:,}", 6),
            "last": rows("state='done' order by ended desc", lambda r: f"{ends.get(r['ending'], r['ending'])}, step {r['step']:,}, {r['seconds']:.1f} s", 10),
            "ledger": ledger(db), "beside": [b for b in beside() if b["done"] < b["all"]]}


def compare(db):
    """The worlds of the tournament, and what was preferred. The choices stay on this computer."""
    return {"worlds": json.load(open(f"{atlas.ROOT}/notebook/data/beauty.json"))["worlds"]}


def tree(db):
    spent = {l["branch"]: l for l in ledger(db)}
    out = []
    for path in sorted(glob.glob(f"{atlas.ROOT}/tree/*.md")):
        top, text = head(open(path).read())
        summary, text = re.fullmatch(r"## Summary\n(.*?)\n\n(?=## )(.*)", text.strip(), re.S).groups()
        out.append({**top, "summary": summary, "choice": lives.switch(db, "choice " + top["id"], top["choice"]), "text": text,
                    "played": spent.get(top["id"], {}).get("worlds", 0), "minutes": spent.get(top["id"], {}).get("minutes", 0)})
    return {"branches": out}


def notebook():
    notes = []
    for path in sorted(glob.glob(f"{atlas.ROOT}/notebook/*.md")):
        text = open(path).read().strip()
        blocks = text.split("\n\n")
        notes.append({"name": re.sub(r"^\d+-", "", os.path.basename(path)[:-3]), "title": blocks[0].lstrip("# "), "lead": blocks[1].replace("**", ""), "text": text})
    return {"notes": notes}


VERDICT = r"(half right|half wrong|right|wrong|held|refuted|failed|just missed)\b"


def verdict(line):
    """What a line of a result says about its prediction: right after its opening words, or in them if they are bold."""
    m = re.match(r"(?:\d+\.|-) (?:(\*\*?)(.+?)\1[ :,.]*)?(.*)", line)
    if not m:
        return None
    mark, opening, rest = m.groups()
    found = re.match(VERDICT, rest, re.I)
    if not found and mark:
        found = re.match(r"(?:[A-Z]\d+\. )?" + VERDICT, opening, re.I) or re.search(r"[:,] " + VERDICT, opening, re.I)
    return found and found[1].lower()


def meta(branches):
    """The page that sums up all branches. Its numbers are counted here."""
    judged = [v for b in branches for v in map(verdict, b["text"].split("\n")) if v]
    fill = {"branches": len(branches), "worlds": f"{sum(b['played'] for b in branches):,}",
            "judged": len(judged), "held": sum(v in ("right", "held") for v in judged)}
    text = open(f"{atlas.ROOT}/META.md").read()
    for key, value in fill.items():
        text = text.replace("{" + key + "}", str(value))
    return {"text": text}


def worlds(db):
    """What the Atlas shows, and the large questions with their answers."""
    out = []
    for r in db.execute("select runs.*, cousins.distance, cousins.chance from runs left join cousins on run=id where state='done' order by id"):
        read, shape = json.loads(r["readings"]), json.loads(r["shape"])
        read["ratio"] = ratio(read)
        out.append([r["world"], r["tokens"], r["ending"], r["step"], r["large"], *(shorter(v) for v in (*(read.get(k) for k in LIVES), *(shape.get(k) for k in SHAPE), r["lines"], r["ms"], r["settled"], r["distance"], r["chance"]))])
    page = json.loads("".join(lives.life("page")))
    by, missing = {s["name"]: s for s in page["settings"]}, {p.get("large"): p["missing"] for p in page["phases"]}
    questions = [[by[q]["ask"], [[a["code"], a["text"]] for a in by[q]["answers"]] + ([["-", missing[q]]] if missing.get(q) else [])] for q in page["large"]]
    return {"made": time.strftime("%-d %B %Y"), "readings": (*LIVES, *SHAPE, *BESIDE), "questions": questions, "runs": out}


def old_worlds(db):
    out = []
    for r in db.execute("select address, tokens, ending, step, readings from runs where state='done' order by id"):
        x = json.loads(r["readings"])
        x["ratio"] = ratio(x)
        out.append([r["address"], r["tokens"], r["ending"], r["step"], *(shorter(x.get(k)) for k in KEEP)])
    return {"made": time.strftime("%-d %B %Y"), "readings": KEEP, "runs": out}


def shorter(value):
    """Four digits are enough for a picture."""
    if value is None:
        return None
    value = float(f"{value:.4g}")
    return int(value) if value == int(value) else value


if __name__ == "__main__":
    os.makedirs(DATA, exist_ok=True)
    db = lives.connect()
    for name, what in (("worlds", worlds(db)), ("atlas", old_worlds(atlas.connect())), ("tree", grown := tree(db)), ("meta", meta(grown["branches"])), ("notebook", notebook()), ("lab", lab(db)), ("compare", compare(db))):
        with open(f"{DATA}/{name}.json", "w") as f:
            json.dump(what, f, separators=(",", ":"))
        print(name, os.path.getsize(f"{DATA}/{name}.json"), "bytes")
