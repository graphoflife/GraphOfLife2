"""Writes what the website shows: site/data/*.json. The database itself stays here.

    python3.12 lab/export.py
"""
import glob, json, os, re, time
import atlas

DATA = f"{atlas.ROOT}/site/data"
# What the Atlas can show. site/js/page-atlas.js says each in words; "ratio" is worked out below.
KEEP = ("agents", "links", "agents_per_token", "links_per_agent", "top_hub", "degree_tail", "degree_spread", "loops_per_agent", "in_core", "clustering",
        "distance", "width", "dimension", "ratio", "order", "centres_64", "levels", "kinds_2", "shared",
        "births", "conquests", "links_made", "links_cut", "moved", "culled", "median_age", "gini", "richest",
        "life_kinds", "wealth_kinds", "links_kinds", "age_kinds", "agent_cut", "link_cut", "trade_rarer", "trade_mixed",
        "strategies", "strategy_bits", "kept_changes", "median_mind_age")


def ratio(readings):
    a, b = readings.get("clump_links"), readings.get("twin.clump_links")
    return a / b if a and b else None


def head(text):
    """The lines between --- and ---, and the rest."""
    _, top, rest = text.split("---\n", 2)
    return dict(line.split(": ", 1) for line in top.strip().splitlines()), rest.strip()


def ledger(db):
    return [{"branch": r[0], "worlds": r[1], "minutes": round((r[2] or 0) / 60, 1)} for r in
            db.execute("select branch, count(*), sum(seconds) from runs where state='done' group by branch order by branch")]


def lab(db):
    def rows(where, note, limit=12):
        return [{"address": r["address"], "branch": r["branch"], "why": r["why"], "note": note(r)} for r in db.execute(f"select * from runs where {where} limit {limit}")]
    ends = {"asked": "lives", "dead": "died", "still": "stood still"}
    count = lambda state: db.execute("select count(*) from runs where state=?", (state,)).fetchone()[0]
    return {"made": time.strftime("%-d %B %Y, %H:%M"), "paused": atlas.switch(db, "paused") == "1", "waiting": count("waiting"), "done": count("done"),
            "playing": rows("state='playing'", lambda r: f"{time.time() - r['started']:.0f} s"),
            "next": rows("state='waiting' order by rank, id", lambda r: f"{r['steps']:,}", 6),
            "last": rows("state='done' order by ended desc", lambda r: f"{ends.get(r['ending'], r['ending'])}, step {r['step']:,}, {r['seconds']:.1f} s", 10),
            "ledger": ledger(db)}


def compare(db):
    """The worlds of the tournament, and what was preferred. The choices stay on this computer."""
    return {"worlds": json.load(open(f"{atlas.ROOT}/notebook/data/beauty.json"))["worlds"]}


def tree(db):
    spent = {l["branch"]: l for l in ledger(db)}
    out = []
    for path in sorted(glob.glob(f"{atlas.ROOT}/tree/*.md")):
        top, text = head(open(path).read())
        summary, text = re.fullmatch(r"## Summary\n(.*?)\n\n(?=## )(.*)", text.strip(), re.S).groups()
        out.append({**top, "summary": summary, "choice": atlas.switch(db, "choice " + top["id"], top["choice"]), "text": text,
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
    db = atlas.connect()
    for name, what in (("atlas", worlds(db)), ("tree", grown := tree(db)), ("meta", meta(grown["branches"])), ("notebook", notebook()), ("lab", lab(db)), ("compare", compare(db))):
        with open(f"{DATA}/{name}.json", "w") as f:
            json.dump(what, f, separators=(",", ":"))
        print(name, os.path.getsize(f"{DATA}/{name}.json"), "bytes")
