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
# For what a world was played, as the Atlas calls it.
EXPERIMENTS = {"U": "U17: examples, marked worlds, and 1,000 by chance", "U18": "U18: 10,000 by chance", "U19": "U19: larger and larger", "U20": "U20: made or left over?", "V": "V1: huge worlds",
               "O6": "O6: marked worlds, other seeds", "O7": "O7: marked worlds made simpler", "T19": "T19: a space that lasts?", "T20": "T20: search for other spaces", "T21": "T21: spaces for longer",
               "T22": "T22: spaces without threads", "T23": "T23: how large spaces pinch", "T24": "T24: spaces, all at once"}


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
    """What still runs on the old engine, outside the queue: how many worlds of each question are done."""
    import grown, later
    def lines(name):
        # While they run they stand in the folder of the branch that plays them.
        found = glob.glob(f"{atlas.ROOT}/notebook/data/{name}.jsonl") + glob.glob(f"{atlas.ROOT}/.claude/worktrees/*/notebook/data/{name}.jsonl")
        return max((sum(l.endswith("\n") for l in open(p)) for p in found), default=0)
    all_ = [{"branch": "U15", "why": "does variety go on growing, larger and older?", "done": lines("fresh-U15"), "all": len(later.jobs("U15"))},
            {"branch": "U8", "why": "do worlds that grew twice go on when larger and older?", "done": lines("fresh-grown"), "all": len(grown.jobs())},
            {"branch": "U", "why": "what 60 worlds did with the old engine, so that the new one can be held against it", "done": lines("targets"), "all": 360},
            {"branch": "O6", "why": "do the marked worlds avoid extremes in the new engine too?", "done": lines("middle"), "all": 1098},
            {"branch": "O7", "why": "how simple can the marked worlds be made?", "done": lines("simpler"), "all": 17}]
    return [b for b in all_ if b["done"] < b["all"]]


def lab(db):
    def rows(where, note, limit=12):
        return [{"address": r["world"], "branch": r["branch"], "why": r["why"], "note": note(r)} for r in db.execute(f"select * from runs where {where} limit {limit}")]
    ends = {"asked": "lives", "dead": "died", "still": "stood still", "too many links": "too many links"}
    count = lambda state: db.execute("select count(*) from runs where state=?", (state,)).fetchone()[0]
    return {"made": time.strftime("%-d %B %Y, %H:%M"), "paused": lives.switch(db, "paused") == "1", "waiting": count("waiting"), "done": count("done"),
            "playing": rows("state='playing'", lambda r: f"{time.time() - r['started']:.0f} s"),
            "next": rows("state='waiting' order by rank, id", lambda r: f"{r['steps']:,}", 6),
            "last": rows("state='done' order by ended desc", lambda r: f"{ends.get(r['ending'], r['ending'])}, step {r['step']:,}, {r['seconds']:.1f} s", 10),
            "ledger": ledger(db), "beside": beside()}


def compare(db):
    """The worlds of the tournament, and what was preferred. The choices stay on this computer."""
    return {"worlds": json.load(open(f"{atlas.ROOT}/notebook/data/beauty.json"))["worlds"]}


def tree(db):
    # The new engine's runs stand under the name of their experiment, such as U18.
    spent = {}
    for l in ledger(db):
        had = spent.setdefault(re.match("[A-Z]*", l["branch"])[0], {"worlds": 0, "minutes": 0})
        had["worlds"] += l["worlds"]; had["minutes"] = round(had["minutes"] + l["minutes"], 1)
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


def simpler():
    """The marked worlds beside what is left of them (lab/simpler.py): what went, and what could not go."""
    import simpler as search
    page = json.loads("".join(lives.life("page")))
    title = {p["letter"]: p["title"] for p in page["phases"]}
    by = {s["name"]: s for s in page["settings"]}
    told = lambda world: json.loads("".join(lives.life("settings", world)))
    out = []
    for r in sorted((r for r in search.rows() if "simple" in r), key=lambda r: r["law"]):
        was, now = told(r["world"]), told(r["simple"])
        orders = was["order"]["word"], now["order"]["word"]
        phases = [title[p] for p in dict.fromkeys(orders[0]) if orders[0].count(p) > orders[1].count(p)]
        # What a phase needs goes with it, and is not told again.
        changed = [[by[k]["ask"], was[k]["says"], now[k]["says"]] for k in was if k not in search.KEEP and was[k]["is"] != now[k]["is"] and not was[k]["idle"] and not now[k]["idle"]]
        needed = []
        for s in {s["what"]: s for s in r["steps"]}.values():
            if s["stays"]: continue
            if s["what"].startswith("without"): needed.append([s["far"], title[s["what"][-1]], "", ""])
            else:
                name, answers = s["what"].split(": ", 1)
                if not now[name]["idle"]: needed.append([s["far"], by[name]["ask"], now[name]["says"], told(f"{r['simple']};{name}={answers.split(' -> ')[1]}")[name]["says"]])
        out.append({"said": r["said"], "world": r["world"], "simple": r["simple"], "lines": [r["lines"], r["simple_lines"]], "far": r["fresh_far"], "lives": r["fresh_lives"],
                    "phases": phases, "changed": changed, "needed": sorted(needed, key=lambda n: -n[0])})
    return {"worlds": out}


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
    """What the Atlas shows, and the large questions with their answers. Of a living world these are its means over the second half of its steps, as far as it has them."""
    out, seen = [], set()
    for r in db.execute("select runs.*, cousins.distance, cousins.chance from runs left join cousins on run=id where state='done' order by id"):
        means = len(r["mean"] or "") > 2
        read, shape = (json.loads(r[k]) for k in (("mean", "mean_shape") if means else ("readings", "shape")))
        read["ratio"] = ratio(read)
        seen.add(r["branch"])
        out.append([r["world"], r["tokens"], r["ending"], r["step"], r["large"], r["branch"], int(means), *(shorter(v) for v in (*(read.get(k) for k in LIVES), *(shape.get(k) for k in SHAPE), r["lines"], r["ms"], r["settled"], r["distance"], r["chance"]))])
    page = json.loads("".join(lives.life("page")))
    by, missing = {s["name"]: s for s in page["settings"]}, {p.get("large"): p["missing"] for p in page["phases"]}
    questions = [[by[q]["ask"], [[a["code"], a["text"]] for a in by[q]["answers"]] + ([["-", missing[q]]] if missing.get(q) else [])] for q in page["large"]]
    return {"made": time.strftime("%-d %B %Y"), "readings": (*LIVES, *SHAPE, *BESIDE), "questions": questions, "experiments": [[k, v] for k, v in EXPERIMENTS.items() if k in seen] + [[k, k] for k in sorted(seen - EXPERIMENTS.keys())], "runs": out}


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
    for name, what in (("worlds", worlds(db)), ("atlas", old_worlds(atlas.connect())), ("tree", grown := tree(db)), ("meta", meta(grown["branches"])), ("notebook", notebook()), ("lab", lab(db)), ("compare", compare(db)), ("simpler", simpler())):
        with open(f"{DATA}/{name}.json", "w") as f:
            json.dump(what, f, separators=(",", ":"))
        print(name, os.path.getsize(f"{DATA}/{name}.json"), "bytes")
