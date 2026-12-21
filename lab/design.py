"""Chooses which worlds to play, and says why.

    python3.12 lab/design.py screen 400     branch A: laws spread evenly over all digits, two sizes each
"""
import itertools, random, subprocess, sys
import atlas


def laws():
    return subprocess.run([atlas.GOL2, "laws"], capture_output=True, text=True, check=True).stdout.split()


def spread(pool, n, luck):
    """Laws in which every pair of digits shows its options about equally often."""
    rng = random.Random(luck)
    seen, chosen, pool = {}, [], list(pool)
    pairs = list(itertools.combinations(range(9), 2))
    for _ in range(n):
        best = min(rng.sample(pool, 60), key=lambda law: sum(seen.get((a, b, law[a], law[b]), 0) for a, b in pairs))
        for a, b in pairs:
            key = (a, b, best[a], best[b])
            seen[key] = seen.get(key, 0) + 1
        chosen.append(best)
        pool.remove(best)
    return chosen


def screen(db, n):
    """The game is rock-paper-scissors where moves are contested; minds remember and listen."""
    for k, law in enumerate(spread(laws(), n, 1)):
        game = 8 if law[0] == "1" else 0
        for tokens in (4096, 16384):
            atlas.ask(db, f"{law}-g{game}-m3-u4-t{tokens}-s1", 1024, "A",
                      "first screen: does clumping grow with the world?", k + (0.5 if tokens > 4096 else 0))


if __name__ == "__main__":
    db = atlas.connect()
    if sys.argv[1] == "screen":
        screen(db, int(sys.argv[2]))
    print(db.execute("select count(*) from runs where state='waiting'").fetchone()[0], "worlds waiting")
