"""Chooses which worlds to play, and says why.

    python3.12 lab/design.py screen 400     branch A: laws spread evenly over all digits, two sizes each
    python3.12 lab/design.py again          branch A: the laws that passed the screen, new seeds and the next size
    python3.12 lab/design.py digits         branch A: the three laws with loops, B, H and X changed one at a time
    python3.12 lab/design.py original       branch B: the original's law, each digit changed alone
    python3.12 lab/design.py rates          branch A: the three laws with loops at two other mutation rates
    python3.12 lab/design.py local 34 16384 branch A: local rules (trials 3, 4) in the three laws, up to so many tokens
    python3.12 lab/design.py fresh          branch A: the best local rule (X 3) with six new seeds
    python3.12 lab/design.py x3             branch A: X 3 at two other mutation rates; branch B: the original with X 3
    python3.12 lab/design.py larger         branch A: X 3 at 262,144 tokens
    python3.12 lab/design.py small          branch A: X 1, 2 and 3 from 32 founders
    python3.12 lab/design.py ten            branch A: the ten laws of A2 from 32 founders
    python3.12 lab/design.py longer         branch A: seven of them for 4,096 steps, and new seeds for C2D1F0P3-B2H1-X1-L0K0
    python3.12 lab/design.py lasts          branch A: C3D2F1P3-B0H3-X2-L2K1 for 4,096 steps with six new seeds
    python3.12 lab/design.py minds          branch F: small and large minds in three laws, side by side
    python3.12 lab/design.py rivals         branch F: two kinds of mind in one world
    python3.12 lab/design.py pace           branch F: does the original die of large minds or of fast ones?
    python3.12 lab/design.py choice         branch C: links chosen by minds, by chance, and by minds that never change
    python3.12 lab/design.py choice-again   branch C: bought links with new seeds, and the original law with minds that never change
    python3.12 lab/design.py onward         branch A: the six laws that keep growing, at 262,144 tokens
    python3.12 lab/design.py games          branch D: all 51 games in one law; again: the best and worst three with new seeds and larger
    python3.12 lab/design.py forecast       branch E: twice forty laws nobody has played, at two sizes; again: the next size for those that rise; and again: three more seeds for those that grow
    python3.12 lab/design.py amount         branch E: eighty laws nobody has played, for a forecast of how much they clump
    python3.12 lab/design.py flow           branch I: forty laws in which food runs downhill, in the same three stages as forecast
    python3.12 lab/design.py flow-rates     branch I: the eight laws that grow, at four other rates and four times larger
    python3.12 lab/design.py flow-settled   branch I: the same eight laws played four times longer
    python3.12 lab/design.py flow-local     branch I: the flow world with local rules, in two stages
    python3.12 lab/design.py flow-apart     branch I: pieces that break off live on
    python3.12 lab/design.py critical       branch K: the zoom without an end, and the pieces that break off
    python3.12 lab/design.py meet           branch K: pieces that live on and meet again, at seven rates
    python3.12 lab/design.py meet-states    branch K: the critical rate from the ring alone, and both starts four times longer
    python3.12 lab/design.py flow-followed  branch I: the laws of the flow world that agents can follow, in two more stages
    python3.12 lab/design.py flow-crowd     branch I: the two living local laws at four other rates and four times larger
    python3.12 lab/design.py flow-busy      branch I: all laws of the flow world, in three stages
    python3.12 lab/design.py variety        branch M: which laws are healthy, and which hold the most kinds of lives?
    python3.12 lab/design.py variety-near   branch M: one digit away from the three laws that miss a single line
    python3.12 lab/design.py variety-lasts  branch M: the twelve best, larger and longer
    python3.12 lab/design.py variety-fair   branch M: the four laws that came closest to healthy, new seeds, two sizes
    python3.12 lab/design.py variety-stands branch M: the two healthy flow laws from other starts, longer and larger
    python3.12 lab/design.py trades         branch H: two trades that feed each other, in four laws of the flow world
    python3.12 lab/design.py first          branch N: six experiments of the first Graph of Life, played again
    python3.12 lab/design.py organic        branch O: worlds with wide loops, long ways and no hubs. Called again after the first stage
    python3.12 lab/design.py start-again    branch S: the laws that the ring may have hidden, with new seeds
    python3.12 lab/design.py start          branch S: the start of the first Graph of Life, in the growing laws, the original and the first screen
    python3.12 lab/design.py missing        branches P, Q, R: the missing rules of the older projects, minds that grow, springs and veins
    python3.12 lab/design.py beauty         branch O: small worlds for the page Compare
    python3.12 lab/design.py trials 16384   branch A: why the largest piece matters, the two trials up to so many tokens
"""
import itertools, random, subprocess, sys
import amount, apart, atlas, beauty, busy, choice, critical, crowd, first, flow, forecast, games, growth, local, meet, minds, missing, organic, start, states, taste, trades, variety
from number import QUESTIONS, change, digit, name as numbered, nine


def laws():
    return subprocess.run([atlas.GOL2, "laws"], capture_output=True, text=True, check=True).stdout.split()


def spread(pool, n, luck):
    """Laws in which every pair of digits shows its options about equally often."""
    rng = random.Random(luck)
    seen, chosen, pool = {}, [], list(pool)
    pairs = list(itertools.combinations(range(9), 2))
    for _ in range(n):
        best = min(rng.sample(pool, min(60, len(pool))), key=lambda law: sum(seen.get((a, b, nine(law)[a], nine(law)[b]), 0) for a, b in pairs))
        for a, b in pairs:
            key = (a, b, nine(best)[a], nine(best)[b])
            seen[key] = seen.get(key, 0) + 1
        chosen.append(best)
        pool.remove(best)
    return chosen


def screen(db, n):
    """Drawn when X had three options. The game is rock-paper-scissors where moves are contested; minds remember and listen."""
    for k, law in enumerate(spread([law for law in laws() if digit(law, "C") < "4" and digit(law, "H") < "4" and digit(law, "X") < "3" and digit(law, "L") < "4"], n, 1)):
        for tokens in (4096, 16384):
            atlas.ask(db, numbered(f"{law}-M3-T{tokens}-S1"), 1024, "A",
                      "first screen: does clumping grow with the world?", k + (0.5 if tokens > 4096 else 0))


def again(db):
    laws = [law for law, r in growth.by_law(db, "A").items() if (16384, 1) in r and growth.passes(r[4096, 1], r[16384, 1])]
    for law in laws:
        for seed in (2, 3, 4):
            for tokens in (4096, 16384, 65536):
                atlas.ask(db, numbered(f"{law}-M3-T{tokens}-S{seed}"), 1024, "A",
                          "second look: does growth hold with new seeds and at the next size?", 1000 + tokens / 1000 + seed / 10)


def forecasts(db, laws, branch, why, rank):
    """Each call asks for what is still needed. A law that does not rise from 4,096 to 16,384 tokens cannot pass, so it is not played larger."""
    seen = forecast.cells(db, branch)
    def ask(law, sizes, seeds):
        for tokens in sizes:
            for seed in seeds:
                for start in forecast.STARTS:
                    atlas.ask(db, forecast.address(law, tokens, seed, start), 4096, branch, why, rank + tokens / 1000)
    for law in laws:
        both = [forecast.medians(seen, law, start, (1, 2, 3)) for start in forecast.STARTS]
        if any(len(m) < 2 for m in both):
            ask(law, (4096, 16384), (1, 2, 3))
        elif all(map(forecast.rises, both)):
            if any(len(m) < 3 for m in both):
                ask(law, (65536,), (1, 2, 3))
            else:
                ask(law, forecast.SIZES, (4, 5, 6))


def changed(law, places):
    """The law, and every meaningful law that differs from it in one of these digits."""
    known, options = set(laws()), (4, 3, 4, 4, 3, 4, 3, 4, 3)
    # An answer that has no meaning in the new law, or takes the meaning from another, gives no neighbour.
    one = lambda k, v: nine(law)[:k] + str(v) + nine(law)[k + 1:]
    other = [x for k in places for v in range(options[k]) if one(k, v) != nine(law) and nine(x := change(law, **{QUESTIONS[k]: v})) == one(k, v)]
    return [law] + [x for x in other if x in known]


def one_at_a_time(db, bases, places, branch, why, rank):
    for tokens in (4096, 16384, 65536):
        for seed in (2, 3, 4):
            for base in bases:
                for law in changed(base, places):
                    atlas.ask(db, numbered(f"{law}-M3-T{tokens}-S{seed}"), 1024, branch, why, rank + tokens / 1000 + seed / 10)


LOOPS = growth.LOOPS


def ask_laws(db, laws, sizes, why, rank, seeds=(2, 3, 4), u=4, branch="A", steps=1024):
    """A trial or another start stands behind its law: C1F1P1-B0H3-X1t4-L0K1, C1F1P1-B0H3-X1-L0K1-R0f32."""
    for tokens in sizes:
        for law in laws:
            for seed in seeds:
                atlas.ask(db, numbered(f"{law}-M3-Mu{u}-T{tokens}-S{seed}"), steps, branch, why, rank + tokens / 1000)


if __name__ == "__main__":
    db = atlas.connect()
    if sys.argv[1] == "screen":
        screen(db, int(sys.argv[2]))
    if sys.argv[1] == "again":
        again(db)
    if sys.argv[1] == "digits":
        one_at_a_time(db, LOOPS, (4, 5, 6), "A", "which of the three shared digits makes it grow?", 2000)
    if sys.argv[1] == "original":
        one_at_a_time(db, ("C3D2F1P2-B1H3-X2-L2K2",), range(9), "B", "which rule of the original makes it grow?", 2000.05)
    if sys.argv[1] == "rates":
        for tokens in (4096, 16384, 65536):
            for law in ("C1F1P1-B0H3-X2-L0K1", "C2D1F2P3-B0H3-X2-L0K0", "C3D2F1P3-B0H3-X2-L2K1"):
                for u in (2, 6):
                    for seed in (2, 3, 4):
                        atlas.ask(db, numbered(f"{law}-M3-Mu{u}-T{tokens}-S{seed}"), 1024, "A", "does growth depend on the mutation rate?", 3000 + tokens / 1000)
    if sys.argv[1] == "local":
        for d in sys.argv[2]:
            ask_laws(db, [growth.put(law, d) for law in LOOPS], [t for t in (4096, 16384, 65536) if t <= int(sys.argv[3])],
                     "does a local rule do what the largest piece does?", 5000)
    if sys.argv[1] == "fresh":
        ask_laws(db, [growth.put(law, "7") for law in LOOPS], (4096, 16384, 65536), "does the best local rule hold with new seeds?", 6000, range(5, 11))
    if sys.argv[1] == "x3":
        for u in (2, 6):
            ask_laws(db, [growth.put(law, "7") for law in LOOPS], (4096, 16384, 65536), "does growth under X 3 depend on the mutation rate?", 7000, u=u)
        ask_laws(db, ["C3D2F1P2-B1H3-X3-L2K2"], (4096, 16384, 65536), "does the original grow with the local rule X 3?", 7000, branch="B")
    if sys.argv[1] == "larger":
        ask_laws(db, [growth.put(law, "7") for law in LOOPS], (262144,), "does growth under X 3 go on at the next size?", 8000, (5, 6, 7))
    if sys.argv[1] == "small":
        ask_laws(db, [change(law, X=x) + "-Rf32" for law in LOOPS for x in "123"], (4096, 16384, 65536), "is it the rule, or the large ring at the start?", 9000)
    if sys.argv[1] == "ten":
        why = "do the ten laws grow from a small start as well?"
        ask_laws(db, [law + "-Rf32" for law in growth.TREES], (4096, 16384, 65536), why, 10000)
        ask_laws(db, [law + "-Rf32" for law in LOOPS], (4096, 16384, 65536), why, 10000, range(5, 11))
    if sys.argv[1] == "longer":
        why = "does the growth last when the worlds are played longer?"
        ask_laws(db, ["C2D1F0P3-B2H1-X1-L0K0-R0f32"], (4096, 16384, 65536), why, 11000, range(5, 11))
        ask_laws(db, [law + start for law in growth.LOOPS + growth.UNSETTLED for start in ("", "-Rf32")], (4096, 16384, 65536), why, 11000, steps=4096)
    if sys.argv[1] == "lasts":
        ask_laws(db, ["C3D2F1P3-B0H3-X2-L2K1", "C3D2F1P3-B0H3-X2-L2K1-R0f32"], (4096, 16384, 65536), "does the growth of C3D2F1P3-B0H3-X2-L2K1 last?", 12000, range(5, 11), steps=4096)
    if sys.argv[1] == "minds":
        for tokens in (4096, 16384):
            for law, game in minds.LAWS:
                for mind, rate in minds.KINDS:
                    for seed in range(1, 7):
                        atlas.ask(db, numbered(f"{law}-{mind}-{rate}-T{tokens}-S{seed}"), 4096, "F", "does a larger mind make another world?", 13000 + tokens / 1000)
    if sys.argv[1] == "rivals":
        for law, game in minds.LAWS:
            for one, other, rate in minds.PAIRS:
                for seed in minds.VOTES:
                    atlas.ask(db, minds.contest(law, game, one, other, rate, seed), 1024, "F", "which kind of mind spreads?", 12900)
    if sys.argv[1] == "pace":
        for tokens in minds.SIZES:
            for address in minds.paces(tokens):
                atlas.ask(db, address, 4096, "F", "do worlds die of small minds or of fast ones?", 14000 + tokens / 1000)
    if sys.argv[1] == "onward":
        for seed in range(1, 7):
            for law in growth.GROWING:
                for start in ("", "-Rf32"):
                    atlas.ask(db, growth.plain(law, 262144, seed, start), 4096, "A", "does growth go on at the next size?", 21000 + seed)
    if sys.argv[1] == "games":
        rank = games.ranked(games.readings(db))
        for tokens in games.LARGER if rank else games.SIZES:
            for game in rank[:3] + rank[-3:] if rank else range(len(games.games())):
                for seed in games.NEW_SEEDS if rank else games.SEEDS:
                    for start in games.STARTS if rank else ("",):
                        atlas.ask(db, games.address(game, tokens, seed, start), 4096, "D", "does the game on the links shape the network?", 20500 + tokens / 1000)
    if sys.argv[1] == "forecast":
        forecasts(db, forecast.WINNER + forecast.ELSE + forecast.MISSES + forecast.STAY + forecast.MOVE, "E", "does a law grow that was named from its digits alone?", 20000)
    if sys.argv[1] == "amount":
        for tokens, address in amount.addresses():
            atlas.ask(db, address, 4096, "E", "how much does a law clump whose number was said from its digits alone?", 21000 + tokens / 1000)
    if sys.argv[1] == "flow":
        forecasts(db, flow.LAWS, "I", "does a world without fights grow, where food runs downhill?", 22000)
    if sys.argv[1] == "flow-rates":
        for tokens, address in flow.rates_wanted():
            why = "do the laws of the flow world grow at other rates too?" if tokens < flow.LARGEST else "do the laws of the flow world go on growing?"
            atlas.ask(db, address, 4096, "I", why, 23000 + tokens / 1000)
    if sys.argv[1] == "flow-settled":
        for tokens, address in flow.settled_wanted():
            atlas.ask(db, address, flow.LONG, "I", "do the laws of the flow world still grow when their worlds are finished?", 24000 + tokens / 1000)
    if sys.argv[1] == "flow-local":
        for tokens, address, steps in local.wanted(db):
            atlas.ask(db, address, steps, "I", "does the flow world grow when agents can follow every rule?", 25000 + tokens / 1000)
    if sys.argv[1] == "flow-apart":
        for tokens, address, steps in apart.wanted():
            atlas.ask(db, address, steps, "I", "may pieces of the network break off and live on by themselves?", 25000 + tokens / 1000)
    if sys.argv[1] == "critical":
        for tokens, address, steps in critical.wanted():
            atlas.ask(db, address, steps, "K", "do worlds have a scale of their own?", 26000 + tokens / 1000)
    if sys.argv[1] == "meet":
        for tokens, address, steps in meet.wanted():
            atlas.ask(db, address, steps, "K", "at which rate do pieces that meet become one?", 25000 + tokens / 1000)
    if sys.argv[1] == "meet-states":
        for tokens, address, steps in states.wanted():
            atlas.ask(db, address, steps, "K", "is there a critical rate for pieces that meet, and are there two states?", 25000 + tokens / 1000)
    if sys.argv[1] == "variety":
        for tokens, address, steps in variety.wanted():
            atlas.ask(db, address, steps, "M", "which laws are healthy, and which hold the most kinds of lives?", 10)
    if sys.argv[1] == "variety-near":
        for tokens, address, steps in variety.near_wanted():
            atlas.ask(db, address, steps, "M", "is a healthy law next door to those that miss one line?", 11)
    if sys.argv[1] == "variety-lasts":
        for tokens, address, steps in variety.lasts_wanted():
            atlas.ask(db, address, steps, "M", "does a variety of lives last, and does it grow with the world?", 12 + tokens / 1e6 + steps / 1e6)
    if sys.argv[1] == "variety-fair":
        for tokens, address, steps in variety.fair_wanted():
            atlas.ask(db, address, steps, "M", "is one of the four closest laws healthy, and not by luck?", 11.5 + tokens / 1e6)
    if sys.argv[1] == "variety-stands":
        for tokens, address, steps in variety.stands_wanted():
            atlas.ask(db, address, steps, "M", "do the healthy flow laws stay healthy from other starts, longer and larger?", 11.7 + tokens / 1e7)
    if sys.argv[1] == "taste":
        for tokens, address, steps in taste.wanted():
            atlas.ask(db, address, steps, "O", "does a world with a few loops please again?", 7 + tokens / 1e6)
    if sys.argv[1] == "beauty":
        for tokens, address, steps in beauty.wanted():
            atlas.ask(db, address, steps, "O", "does this world live and stay busy, so that it can be shown on the page Compare?", 7)
    if sys.argv[1] == "trades":
        for tokens, address, steps in trades.wanted():
            atlas.ask(db, address, steps, "H", "what do two trades that feed each other do to a world?", 8 + tokens / 1e6)
    if sys.argv[1] == "first":
        for tokens, address, steps, why in first.wanted():
            atlas.ask(db, address, steps, "N", why, 9 + tokens / 1e6)
    if sys.argv[1] == "missing":
        for at, (branch, why, address, steps) in enumerate(missing.wanted()):
            atlas.ask(db, address, steps, branch, why, 6 + at / 1e4)
    if sys.argv[1] == "start":
        for at, (address, steps, why) in enumerate(start.wanted(db)):
            atlas.ask(db, address, steps, "S", why, 4 + at / 1e4)
    if sys.argv[1] == "start-again":
        for at, (address, why) in enumerate(start.again(db)):
            atlas.ask(db, address, 4096, "S", why, 4 + at / 1e5)
    if sys.argv[1] == "organic":
        for address, steps in organic.wanted(db):
            atlas.ask(db, address, steps, "O", "which worlds look organic and have no centre?", 5 if steps == organic.AGAIN else 6)
    if sys.argv[1] == "flow-followed":
        for tokens, address, steps in busy.wanted(db, "local"):
            atlas.ask(db, address, steps, "I", "which laws of the flow world grow with rules that agents can follow?", 26000 + tokens / 1000)
    if sys.argv[1] == "flow-crowd":
        for tokens, address, steps in crowd.wanted():
            atlas.ask(db, address, steps, "I", "do the two local laws of the flow world stand every test?", 27000 + tokens / 1000)
    if sys.argv[1] == "flow-busy":
        for tokens, address, steps in busy.wanted(db):
            atlas.ask(db, address, steps, "I", "which laws of the flow world are busy and grow as well?", 26000 + tokens / 1000)
    if sys.argv[1] == "choice":
        for tokens in choice.SIZES:
            for law in choice.LAWS:
                for kind in choice.KINDS:
                    for seed in choice.SEEDS:
                        atlas.ask(db, choice.address(law, kind, tokens, seed), 4096, "C", "does it matter who a mind chooses?", 15000 + tokens / 1000)
    if sys.argv[1] == "choice-again":
        for address in choice.AGAIN + choice.STILL:
            atlas.ask(db, address, 4096, "C", "do bought links differ by who is chosen, and do still minds live longer?", 15000)
    if sys.argv[1] == "trials":
        for trial in ("-Xt1", "-Xt2"):
            ask_laws(db, [law + trial for law in LOOPS], [t for t in (4096, 16384, 65536) if t <= int(sys.argv[2])], "why does the largest piece matter?", 4000)
    print(db.execute("select count(*) from runs where state='waiting'").fetchone()[0], "worlds waiting")
