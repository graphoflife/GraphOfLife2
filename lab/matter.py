"""Branch T: does matter form in a grown space when it cools? Tried outside the engine first.

    python3.12 lab/matter.py look [workers]    T4: a first look at one world of each kind
    python3.12 lab/matter.py play [workers]    T4: plays the worlds that are still missing, and reads them
    python3.12 lab/matter.py gentle [workers]  T11: the same with a gentle way of dying, and T4 once more with the space below read too
    python3.12 lab/matter.py careful [workers] T13: the same with careful dying and careful dividing
    python3.12 lab/matter.py strict [workers]  T16: the same with paid links and strict borders
    python3.12 lab/matter.py push [workers]    T17: packets two steps apart push each other away. Plays what is missing and reads it
    python3.12 lab/matter.py crystal [workers] T18: do lumps stand in a regular pattern? Plays what is missing and reads it
    python3.12 lab/matter.py                   T4: reads them, from notebook/data/matter.jsonl

Tokens of three colours wander from agent to agent. Nothing is ever made or lost.
- Two tokens of one colour never share a place. Different colours at one place hold together, each pair with strength 1.
  So a place with all three is **full**: a packet.
- Two full places that are linked hold together with strength WEAK.
- T17: two full places that are two steps apart push each other away with strength `push`.
- A token wanders alone, or all that stand at one place move together. A move that breaks bonds happens the more seldom
  the colder the world is: with chance exp(-loss / heat).
- In a living space agents die and divide, as in lab/tissue.py. What stood on the dead goes to its heir, or as near to it as there is room.
"""
import json, math, os, random, statistics, sys
from concurrent.futures import ProcessPoolExecutor, as_completed
import space, tissue

WEAK = 0.25
HEATS = (1.0, 0.5, 0.4, 0.33, 0.27, 0.2, 0.14, 0.1)


class World:
    order = staticmethod(lambda places: places)  # tests/matter.mjs puts places in order here, so that JavaScript can follow step for step

    def __init__(self, start, agents, share, seed, weak=WEAK, way="as in T3", push=0.0):
        self.luck, self.weak, self.way, self.push = random.Random(seed), weak, way, push
        self.free, self.agents = [], agents  # the free tokens for links, if links are paid for
        if way in ("careful", "strict"):
            self.near = next(tissue.careful(tissue.STARTS[start], agents, seed, 0, way == "strict"))[1]
        else:
            self.near = tissue.grow(tissue.STARTS[start], agents, "even", "crowded", seed, whole=True)
        self.lists = {i: sorted(v) for i, v in self.near.items()}
        self.all, self.name = list(self.near), agents
        self.has = {i: [None] * 3 for i in self.near}  # at each place one token of each colour, or none
        self.at, self.colour = [], []
        for k in range(int(agents * share) * 3):
            free = None
            while free is None or self.has[free][k % 3] is not None:
                free = self.luck.choice(self.all)
            self.has[free][k % 3] = k
            self.at.append(free)
            self.colour.append(k % 3)

    def full(self, i):
        return None not in self.has[i]

    def friends(self, i, but=None):
        return sum(j != but and None not in self.has[j] for j in self.lists[i])

    def pull(self, i, but=None):
        """How strongly a full place at i is held by the full places near by. Those one step away pull, those two steps away push."""
        pull = self.weak * self.friends(i, but)
        if self.push:
            near = self.near[i]
            pull -= self.push * sum(j != but and None not in self.has[j] for j in set().union(*(self.near[j] for j in near)) - near - {i})
        return pull

    def step(self, heat):
        """One token, or the whole place it stands on, tries to go to a neighbouring place."""
        luck = self.luck
        k = luck.randrange(len(self.at))
        i, c = self.at[k], self.colour[k]
        j = luck.choice(self.lists[i])
        here, there = self.has[i], self.has[j]
        together = 3 - here.count(None)
        if together > 1 and luck.random() < 0.5:
            # All go together, into an empty place.
            if there != [None] * 3:
                return
            loss = self.pull(i) - self.pull(j, i) if together == 3 else 0
            if loss <= 0 or luck.random() < math.exp(-loss / heat):
                self.has[i], self.has[j] = there, here
                for x in here:
                    if x is not None:
                        self.at[x] = j
            return
        if there[c] is not None:
            return
        guests = 3 - there.count(None)
        loss = together - 1 - guests
        if together == 3:
            loss += self.pull(i)
        if guests == 2:
            loss -= self.pull(j, i)
        if loss <= 0 or luck.random() < math.exp(-loss / heat):
            here[c], there[c], self.at[k] = None, k, j

    def turn(self):
        """One agent dies and one divides. If links are paid for, it may also be none or several that divide."""
        luck, near = self.luck, self.near
        if self.way == "strict":
            gone, mine, heir, self.free, births = tissue.paid_turn(near, self.all, self.free, self.agents, luck, self.name, True)
            self.lists.pop(gone)
            for j in mine.union(*({i, child} | near[i] | near[child] for i, child in births)):
                self.lists[j] = sorted(near[j])
            for _, child in births:
                self.has[child] = [None] * 3
            self.name += len(births)
            return self.settle(self.has.pop(gone), heir)
        k = luck.randrange(len(self.all))
        if self.way == "careful":
            k = self.all.index(tissue.who_dies(near, self.all, luck))
        elif self.way == "gentle":
            # As `tissue.gentle`: the turn to die walks to fewer links, and nobody dies where it would leave a trace.
            while True:
                gone = luck.choice(self.all)
                while less := [j for j in sorted(near[gone]) if len(near[j]) < len(near[gone])]:
                    gone = luck.choice(less)
                if not tissue.trace(near, gone):
                    break
            k = self.all.index(gone)
        gone, self.all[k] = self.all[k], self.all[-1]
        self.all.pop()
        mine, left = set(near[gone]), self.has.pop(gone)
        tissue.die(near, gone, "smooth", luck)
        # The heir is the one who now knows all the others.
        heir = next(j for j in mine if mine - {j} <= near[j])
        if self.way == "careful":
            i = tissue.careful_birth(near, self.all, luck, self.name)
        else:
            i = luck.choice(self.all)
            while more := [j for j in sorted(near[i]) if len(near[j]) > len(near[i])]:
                i = luck.choice(more)
            tissue.divide(near, i, "even", luck, self.name)
            self.all.append(self.name)
        self.has[self.name] = [None] * 3
        self.lists.pop(gone)
        for j in mine | {i, self.name} | near[i] | near[self.name]:
            self.lists[j] = sorted(near[j])
        self.name += 1
        self.settle(left, heir)

    def settle(self, left, heir):
        """What stood on the dead goes to the heir or near to it. A packet stays whole if there is an empty place near by. Else each token looks for the next free place."""
        luck = self.luck
        things = [x for x in left if x is not None]
        if things:
            for group in ([things[:]] if len(things) > 1 else []) + [[x] for x in things]:
                if not things:
                    break
                seen, wave = {heir}, [heir]
                while wave:
                    luck.shuffle(wave)
                    room = next((j for j in wave if all(self.has[j][self.colour[x]] is None for x in group) and (len(group) == 1 or self.has[j] == [None] * 3)), None)
                    if room is not None or len(seen) > 40 and len(group) > 1:
                        break
                    wave = [j for j in self.order({j for a in wave for j in self.lists[a]}) if j not in seen]
                    seen.update(wave)
                if room is None:
                    continue
                for x in group:
                    self.has[room][self.colour[x]], self.at[x] = x, room
                    things.remove(x)

    def packets(self):
        return {tuple(v): i for i, v in self.has.items() if None not in v}

    def lumps(self, chance=False):
        """The sizes of the groups of full places that hang together. `chance`: as many places drawn by chance instead."""
        full = {i for i in self.has if self.full(i)}
        if chance:
            full = set(random.Random(len(full)).sample(sorted(self.has), len(full)))
        out = []
        while full:
            wave, size = [full.pop()], 1
            while wave:
                more = [j for a in wave for j in self.lists[a] if j in full]
                more = list(dict.fromkeys(more))
                full.difference_update(more)
                size += len(more)
                wave = more
            out.append(size)
        return sorted(out, reverse=True)


    def around(self, roots=200, end=13):
        """Places and packets at each distance from a packet, added up over `roots` packets taken by chance. It does not touch the luck of the world."""
        full = sorted(i for i in self.has if self.full(i))
        places, packets = [0] * end, [0] * end
        for root in random.Random(len(full)).sample(full, min(roots, len(full))):
            seen, wave = {root}, [root]
            for d in range(1, end):
                wave = {j for a in wave for j in self.near[a]} - seen
                seen |= wave
                places[d] += len(wave)
                packets[d] += sum(map(self.full, wave))
        return places[1:], packets[1:], len(full)

    def groups(self):
        """Which packets hang together: for each packet, given by its three tokens, the number of its lump."""
        rest, out = {i: tuple(v) for i, v in self.has.items() if None not in v}, {}
        while rest:
            first, packet = rest.popitem()
            wave, out[packet] = [first], first
            while wave:
                for j in self.lists[wave.pop()]:
                    if j in rest:
                        out[rest.pop(j)] = first
                        wave.append(j)
        return out


def company(before, after):
    """Of all pairs of packets that hung together before: the share that still does. None if there was no such pair."""
    lumps = {}
    for packet, lump in before.items():
        lumps.setdefault(lump, []).append(packet)
    pairs = [(a, b) for v in lumps.values() for k, a in enumerate(v) for b in v[:k]]
    return sum(a in after and after[a] == after.get(b) for a, b in pairs) / len(pairs) if pairs else None


def push_life(job):
    """T17. Cools a world whose packets push each other away from two steps off. If `late`, it cools without the push first,
    and then once more, from a middle heat on, with the push."""
    start, agents, share, weak, alive, rounds, push, late, seed = job
    w = World(start, agents, share, seed, weak, "strict", 0.0 if late else push)
    out, debt = [], 0.0
    for heat, on in [(h, False) for h in HEATS] + [(h, True) for h in HEATS if late and h <= 0.27]:
        if on:
            w.push = push
        for r in range(rounds):
            if r == rounds // 2:
                before, young = w.groups(), set(w.all)
            for _ in w.at:
                w.step(heat)
            debt += alive * agents
            while debt >= 1:
                w.turn()
                debt -= 1
        after = w.groups()
        assert all(w.has[i][c] == k for k, (i, c) in enumerate(zip(w.at, w.colour))), "a token was lost"
        out.append({"heat": heat, "late push": on, "packets": len(after), "of": len(w.at) // 3, "sizes": w.lumps(), "packets that last": len(set(after) & set(before)) / max(len(before), 1),
                    "pairs that last": company(before, after), "agents that last": len(young & set(w.all)) / agents, "in a clean space": space.inside([(i, j) for i in w.near for j in w.near[i] if i < j])[1]})
    return job, out


def crystal_life(job):
    """T18. Cools a world as in T17. At the coldest heat it is read ten times: how full of packets is the space at each distance from a packet?"""
    start, agents, share, weak, alive, rounds, push, seed = job
    w = World(start, agents, share, seed, weak, "strict", push)
    debt, reads = 0.0, []
    for heat in HEATS[:-1]:
        for r in range(rounds):
            for _ in w.at:
                w.step(heat)
            debt += alive * agents
            while debt >= 1:
                w.turn()
                debt -= 1
            if heat == HEATS[-2] and r >= rounds // 2 and (r + 1) % (rounds // 20 or 1) == 0:
                reads.append(w.around())
    places, packets = ([sum(r[k][d] for r in reads) for d in range(len(reads[0][k]))] for k in (0, 1))
    usual = statistics.mean(r[2] for r in reads) / agents
    return job, {"sizes": w.lumps(), "packets": len(w.packets()), "of": len(w.at) // 3, "places": places, "full": [b / a / usual if a else None for a, b in zip(places, packets)],
                 "in a clean space": space.inside([(i, j) for i in w.near for j in w.near[i] if i < j])[1]}


CRYSTAL = {"push": ("4 pairs", 6000, 0.1, 0.5, 0.01, 150, 0.12), "push, nobody dies": ("4 pairs", 6000, 0.1, 0.5, 0.0, 150, 0.12),
           "push, twice the tokens": ("4 pairs", 6000, 0.2, 0.5, 0.01, 150, 0.12), "no push": ("4 pairs", 6000, 0.1, 0.5, 0.01, 150, 0.0)}


def report_crystal():
    have = kept()
    print("How full of packets is the space at each distance from a packet, against its average? Heat 0.14, middle of the worlds")
    for kind, world in CRYSTAL.items():
        v = [have[k] for s in range(61, 67) if (k := ("crystal", *world, s)) in have]
        if not v:
            continue
        mid = lambda f: statistics.median(map(f, v))
        # A distance counts if at least one place of 200 lies there. In each world: the first gap, the ring after it, and what comes after the next gap.
        far = min(sum(p >= sum(r["places"]) / 200 for p in r["places"]) for r in v)
        print(f"\n{kind}, {len(v)} worlds: {mid(lambda r: r['packets']):.0f} packets, {mid(lambda r: sum(s >= 4 for s in r['sizes'])):.1f} lumps of 4 or more, usual lump {mid(lambda r: sum(s * s for s in r['sizes']) / sum(r['sizes'])):.1f}, largest {mid(lambda r: r['sizes'][0]):.0f}, clean {min(r['in a clean space'] for r in v):.3f}")
        print("  distance " + "".join(f"{d + 1:6}" for d in range(far)))
        print("  middle   " + "".join(f"{mid(lambda r: r['full'][d]):6.2f}" for d in range(far)))
        for name, a, b, best in (("lowest at 2 to 4", 2, 4, min), ("highest at 4 to 6", 4, 6, max), ("lowest at 6 to 8", 6, 8, min), ("highest from 8 on", 8, far, max)):
            each = [best(r["full"][a - 1:b]) for r in v]
            print(f"  {name:<18}{statistics.median(each):.2f} (" + " ".join(f"{x:.2f}" for x in each) + ")")


PUSH = {"no push": ("4 pairs", 1500, 0.05, 0.5, 0.01, 150, 0.0, False), "push": ("4 pairs", 1500, 0.05, 0.5, 0.01, 150, 0.12, False),
        "no push, 4 times larger": ("4 pairs", 6000, 0.05, 0.5, 0.01, 150, 0.0, False), "push, 4 times larger": ("4 pairs", 6000, 0.05, 0.5, 0.01, 150, 0.12, False),
        "push, 4 times slower": ("4 pairs", 1500, 0.05, 0.5, 0.01, 600, 0.12, False), "push comes late": ("4 pairs", 1500, 0.05, 0.5, 0.01, 150, 0.12, True)}


def report_push():
    have = kept()
    for kind, world in PUSH.items():
        v = [have[("push", *world, s)] for s in range(51, 57) if ("push", *world, s) in have]
        print(f"\n{kind}, {len(v)} worlds, middle values. Usual lump: the size of the lump in which a packet stands on average\n  heat  packets  usual lump (each world)            largest  lumps of 4 or more  packets that last  pairs that last  agents that last  clean")
        for rows in zip(*v):
            mid = lambda f: statistics.median(map(f, rows))
            usual = lambda r: sum(s * s for s in r["sizes"]) / max(sum(r["sizes"]), 1)
            print(f"{rows[0]['heat']:6.2f}{mid(lambda r: r['packets']):9.0f}{mid(usual):8.1f} ({' '.join(f'{usual(r):.0f}' for r in rows)}){mid(lambda r: max(r['sizes'], default=0)):12.0f}{mid(lambda r: sum(s >= 4 for s in r['sizes'])):12.1f}{mid(lambda r: r['packets that last']):19.2f}{mid(lambda r: r['pairs that last'] or 0):17.2f}{mid(lambda r: r['agents that last']):17.2f}{min(r['in a clean space'] for r in rows):10.3f}" + ("   push" if rows[0]["late push"] else ""))
        if v:
            sizes = sorted(s for w in v for r in w if r["heat"] == 0.14 and r["late push"] == world[7] for s in r["sizes"] if s >= 4)
            print(f"  heat 0.14, all worlds: {len(sizes)} lumps of 4 or more, the middle half of them have {sizes[len(sizes) // 4]} to {sizes[3 * len(sizes) // 4]} packets, the largest {sizes[-1]}")


def cool(job):
    """At each heat: `rounds` rounds, in which every token is asked once and `alive` of all agents are replaced. Read in the second half."""
    start, agents, share, weak, alive, rounds, *dying, seed = job
    w = World(start, agents, share, seed, weak, *dying)
    out, debt = [], 0.0
    for heat in HEATS:
        first, young = {}, set()
        for r in range(rounds):
            if r == rounds // 2:
                first, young = w.packets(), set(w.all)
            for _ in w.at:
                w.step(heat)
            debt += alive * agents
            while debt >= 1:
                w.turn()
                debt -= 1
        now, lumps = w.packets(), w.lumps()
        links = [(i, j) for i in w.near for j in w.near[i] if i < j] if dying else []
        assert all(w.has[i][c] == k for k, (i, c) in enumerate(zip(w.at, w.colour))), "a token was lost"
        out.append({"heat": heat, "in packets": 3 * len(now) / len(w.at), "packets that last": len(set(now) & set(first)) / max(len(first), 1),
                    "agents that last": len(young & set(w.all)) / agents, "in lumps": sum(s for s in lumps if s > 1) / max(sum(lumps), 1), "largest": lumps[0] if lumps else 0, "lumps": sum(s > 1 for s in lumps), "largest by chance": (w.lumps(chance=True) or [0])[0], **({"in a clean space": space.inside(links)[1], "room": space.read(links)["room"], "walk": space.read(links)["walk"]} if dying else {})})
    return job, out


KINDS = {"agents die, weak bond": ("4 pairs", 1500, 0.03, WEAK, 0.01, 150), "agents die, no weak bond": ("4 pairs", 1500, 0.03, 0.0, 0.01, 150),
         "nobody dies, weak bond": ("4 pairs", 1500, 0.03, WEAK, 0.0, 150)}
# T11. "as in T3" plays the first kind again, step for step, and reads the space below too.
SOFT = {f"agents die {how}, weak bond": ("4 pairs", 1500, 0.03, WEAK, 0.01, 150, how) for how in ("as in T3", "gentle", "careful", "strict")}
SEEDS = range(41, 47)
STORE = tissue.STORE.replace("tissue", "matter")


def kept():
    return {tuple(r["world"]): r["readings"] for r in map(json.loads, open(STORE))} if os.path.exists(STORE) else {}


def report():
    have = kept()
    for kind, world in {**KINDS, **SOFT}.items():
        v = [have[(*world, s)] for s in SEEDS if (*world, s) in have]
        print(f"\n{kind}, {len(v)} worlds, middle values. Lumps are given as a share of all packets\n  heat  in packets  packets that last  agents that last  largest lump (each world)  largest by chance  lumps")
        for k, heat in enumerate(HEATS if v else ()):
            rows, mid = [w[k] for w in v], lambda f: statistics.median(map(f, rows))
            all_of = lambda r: max(round(r["in packets"] * world[1] * world[2]), 1)
            each = " ".join(f"{r['largest'] / all_of(r):.2f}" for r in rows)
            print(f"{heat:6.2f}{mid(lambda r: r['in packets']):12.2f}{mid(lambda r: r['packets that last']):19.2f}{mid(lambda r: r['agents that last']):18.2f}{mid(lambda r: r['largest'] / all_of(r)):8.2f} ({each}){mid(lambda r: r['largest by chance'] / all_of(r)):10.2f}{mid(lambda r: r['lumps']):9.1f}" + (f"   space below: clean {mid(lambda r: r['in a clean space']):.2f}, room {mid(lambda r: r['room']):.2f}, walk {mid(lambda r: r['walk']):.2f}" if "room" in rows[0] else ""))


if __name__ == "__main__":
    if "look" in sys.argv:
        # Nobody dies; agents die; the same without the weak bond; the same with a weaker one.
        jobs = [("4 pairs", 1500, 0.03, weak, alive, 150, 1) for weak, alive in ((WEAK, 0.0), (WEAK, 0.01), (0.0, 0.01), (0.1, 0.01))]
        with ProcessPoolExecutor(int(sys.argv[2]) if len(sys.argv) > 2 else 2) as pool:
            for job, out in pool.map(cool, jobs):
                print(f"\n{job[0]}, {job[1]} agents, {int(job[1] * job[2])} tokens of each colour, weak bond {job[3]}, {job[4]:.1%} of the agents replaced in each round\n  heat  in packets  packets that last  agents that last  in lumps  largest  lumps  largest by chance")
                for r in out:
                    print(f"{r['heat']:6.2f}{r['in packets']:12.2f}{r['packets that last']:19.2f}{r['agents that last']:18.2f}{r['in lumps']:10.2f}{r['largest']:9}{r['lumps']:7}{r['largest by chance']:19}", flush=True)
    elif "crystal" in sys.argv:
        have = kept()
        jobs = [(*world, s) for s in range(61, 67) for world in CRYSTAL.values() if ("crystal", *world, s) not in have]
        with ProcessPoolExecutor(int(sys.argv[2]) if len(sys.argv) > 2 else 2) as pool, open(STORE, "a") as f:
            for done in as_completed([pool.submit(crystal_life, j) for j in jobs]):
                job, out = done.result()
                f.write(json.dumps({"world": ("crystal", *job), "readings": out}) + "\n")
                f.flush()
        report_crystal()
    elif "push" in sys.argv:
        have = kept()
        jobs = [(*world, s) for world in PUSH.values() for s in range(51, 57)]
        jobs = sorted((j for j in jobs if ("push", *j) not in have), key=lambda j: -j[1] * j[5])
        with ProcessPoolExecutor(int(sys.argv[2]) if len(sys.argv) > 2 else 2) as pool, open(STORE, "a") as f:
            for done in as_completed([pool.submit(push_life, j) for j in jobs]):
                job, out = done.result()
                f.write(json.dumps({"world": ("push", *job), "readings": out}) + "\n")
                f.flush()
        report_push()
    else:
        if {"play", "gentle", "careful", "strict"} & set(sys.argv):
            have = kept()
            jobs = [(*world, s) for s in SEEDS for world in ({k: v for k, v in SOFT.items() if v[-1] in sys.argv or v[-1] == "as in T3" and "gentle" in sys.argv} if "play" not in sys.argv else KINDS).values() if (*world, s) not in have]
            with ProcessPoolExecutor(int(sys.argv[2]) if len(sys.argv) > 2 else 2) as pool, open(STORE, "a") as f:
                for done in as_completed([pool.submit(cool, j) for j in jobs]):
                    job, out = done.result()
                    f.write(json.dumps({"world": job, "readings": out}) + "\n")
                    f.flush()
        report()
