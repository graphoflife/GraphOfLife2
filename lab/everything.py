"""Brings every world of the new engine into the queue of lab/worlds.py that an experiment played by itself, so that the Atlas shows all of them.

    python3.12 lab/everything.py [quick]   `quick`: without the large worlds of branch T, which take hours

The store of each experiment names its worlds, and the same number gives the same world. What stands in the Atlas already is left alone.
Not brought in are the trials of O7, which ran for 120 steps only to see whether a law still looks the same, and the worlds of the old engine: these have an
Atlas of their own.
"""
import json, sys
import climb, middle, necks, remade, simpler, spaces, worlds

HOURS = 6 * 3600


def spaces_of(rows):
    """Each world of T19, T21 and T22 once, for as long as it was ever played."""
    longest = {}
    for r in rows:
        kind = "T22" if r["kind"].startswith("even") else "T21" if r["kind"].startswith("later") else "T19"
        longest[kind, r["world"]] = max(r["step"], longest.get((kind, r["world"]), 0))
    return longest


def everything(db, quick):
    worlds.ask(db, [r["world"] for r in middle.rows() if r["kind"] == "marked"], 1024, "O6", "another seed of a world that the author marked", 60)
    for r in simpler.rows():
        worlds.ask(db, [r["world"]], 1024, "O7", "a world that the author marked", 60)
        if "simple" in r: worlds.ask(db, [r["simple"]], 1024, "O7", "what is left of a marked world", 60)
    for r in climb.rows():
        worlds.ask(db, climb.tried(r), climb.STEPS, "T20", climb.TRIED, 61)
        worlds.ask(db, climb.checked(r), 1024, "T20", "the end of a search for three dimensions, 16 times larger", 62, HOURS)
    worlds.ask(db, [r["world"] for r in remade.rows()], remade.STEPS, "U20", "left alone, beside the same world with its links dealt out again", 63)
    if quick: return
    for (kind, world), step in spaces_of(spaces.rows()).items(): worlds.ask(db, [world], step, kind, "does a space of three dimensions last?", 900, HOURS)
    for r in necks.rows(): worlds.ask(db, [r["world"]], r["until"], "T23", f"how a large space pinches, {r['kind']}", 901, HOURS)


if __name__ == "__main__":
    db = worlds.connect()
    count = lambda: db.execute("select count(*) from runs").fetchone()[0]
    before = count()
    everything(db, sys.argv[1:] == ["quick"])
    print(f"{count() - before} worlds are new in the queue")
