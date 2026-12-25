"""Branch T: is a network a space, of how many dimensions, and does it hold when links are cut?

    python3.12 lab/space.py known            does the measure know the answer where we know it?

Four readings, none of which is told what to look for:

- room      how the number of agents grows with the distance: in d dimensions like distance^d. Hubs and trees can fool it.
- walk      how a random walker comes home: after t steps with a chance like t^(-d/2). A tree that looks like
            three or four dimensions to `room` has less than 2 here.
- waist     the fewest links (nearly) that must be cut to split off a quarter or more of the agents, as a power of size:
            in d dimensions agents^((d-1)/d). A tree has a waist of 1.
- torn      the share of agents still in one piece when 3 of 10 links are cut by chance.

A network is a **space of three dimensions** if room and walk both lie between 2.5 and 3.5,
and it **holds** if at least 9 of 10 agents are still in one piece after that cut.
"""
import sys
import numpy as np


class Net:
    def __init__(self, links):
        links = np.unique(np.sort(np.asarray(links, dtype=np.int64), axis=1), axis=0)
        links = links[links[:, 0] != links[:, 1]]
        names, flat = np.unique(links, return_inverse=True)
        self.links, self.n = flat.reshape(-1, 2), len(names)
        ends = np.concatenate([self.links, self.links[:, ::-1]])
        ends = ends[np.argsort(ends[:, 0], kind="stable")]
        self.of, self.to = ends[:, 0], ends[:, 1]
        self.degree = np.bincount(self.of, minlength=self.n)
        self.at = np.concatenate([[0], np.cumsum(self.degree)])

    def spread(self, x):
        """Every agent gives what it has to its neighbours in equal shares."""
        return np.bincount(self.to, weights=(x / np.maximum(self.degree, 1))[self.of], minlength=self.n)

    def shells(self, root):
        """How many agents live at each distance, and how far everybody is."""
        far = np.full(self.n, -1)
        far[root], edge, count, d = 0, np.zeros(self.n, bool), [1], 0
        edge[root] = True
        while True:
            near = np.unique(self.to[edge[self.of]])
            near = near[far[near] < 0]
            if not len(near):
                return count, far
            d += 1
            far[near] = d
            edge[:] = False
            edge[near] = True
            count.append(len(near))


def pieces(n, links):
    """The size of the largest piece."""
    name = np.arange(n)
    while True:
        a, b = name[links[:, 0]], name[links[:, 1]]
        low = np.minimum(a, b)
        new = name.copy()
        np.minimum.at(new, a, low)
        np.minimum.at(new, b, low)
        new = new[new]
        if (new == name).all():
            return np.bincount(name).max()
        name = new


def slope(x, y):
    return float(np.polyfit(np.log(x), np.log(y), 1)[0])


def room(net, luck, roots=24):
    """The steepest part is taken between two steps and half the way to a typical agent, before the world ends."""
    balls, typical = [], []
    for root in luck.choice(net.n, min(roots, net.n), replace=False):
        count, far = net.shells(root)
        balls.append(np.cumsum(count))
        typical.append(far.mean())
    reach = max(int(np.mean(typical) * 0.75), 3)
    r = np.arange(1, reach + 1)
    mean = np.array([np.mean([b[min(k, len(b) - 1)] for b in balls]) for k in r])
    # Half a step is added, since an agent itself takes up room.
    return slope(r[len(r) > 4:] + 0.5, mean[len(r) > 4:]), float(np.mean(typical))


def walk(net, luck, roots=24, end=512):
    """The walker stays where it is every second time, so that it can come home after any number of steps."""
    home = np.zeros(end + 1)
    for root in luck.choice(net.n, min(roots, net.n), replace=False):
        x = np.zeros(net.n)
        x[root] = 1
        rest = net.degree[root] / net.degree.sum()
        for t in range(1, end + 1):
            x = (x + net.spread(x)) / 2
            home[t] += (x[root] - rest) / roots
    # From 8 steps on, and only as long as the walker has not seen the whole world.
    rest = 1 / net.n
    good = [t for t in range(8, end + 1) if home[t] > 8 * rest]
    if len(good) < 8:
        return float("inf")
    return -2 * slope(np.array(good), home[good])


def waist(net, luck, tries=6):
    """Sweeps through the network in the order of slow waves, and of distance from some agents, and keeps the narrowest place."""
    orders = []
    for _ in range(2):
        x = luck.normal(size=net.n)
        for k in range(1500):
            x = (x + np.bincount(net.of, weights=x[net.to], minlength=net.n) / net.degree) / 2
            if k % 25 == 0:
                x -= (x * net.degree).sum() / net.degree.sum()
                x /= np.abs(x).max()
        orders.append(x)
    for root in luck.choice(net.n, min(tries, net.n), replace=False):
        orders.append(net.shells(root)[1] + luck.random(net.n) * 0.01)
    best = len(net.links)
    for x in orders:
        place = np.empty(net.n, int)
        place[np.argsort(x)] = np.arange(net.n)
        ends = np.sort(place[net.links], axis=1)
        over = np.cumsum(np.bincount(ends[:, 0], minlength=net.n) - np.bincount(ends[:, 1], minlength=net.n))
        best = min(best, over[net.n // 4: 3 * net.n // 4].min())
    return int(best)


def torn(net, luck, share=0.3):
    return pieces(net.n, net.links[luck.random(len(net.links)) >= share]) / net.n


def read(links, seed=1):
    luck, net = np.random.default_rng(seed), Net(links)
    r, far = room(net, luck)
    return {"agents": net.n, "links_per_agent": len(net.links) / net.n, "hub": int(net.degree.max()), "distance": far,
            "room": r, "walk": walk(net, luck), "waist": waist(net, luck), "torn": torn(net, luck)}


def grid(side, d, closed=True):
    at = np.arange(side ** d).reshape([side] * d)
    links = []
    for axis in range(d):
        a, b = at, np.roll(at, -1, axis)
        if not closed:
            a, b = (np.take(x, range(side - 1), axis) for x in (a, b))
        links.append(np.stack([a.ravel(), b.ravel()], 1))
    return np.concatenate(links)


def scattered(n, d, near, seed=1):
    """Points by chance in a box, each linked with all that are close: a space without any order."""
    x = np.random.default_rng(seed).random((n, d))
    out = []
    for i in range(n - 1):
        gap = np.abs(x[i + 1:] - x[i])
        gap = np.minimum(gap, 1 - gap)
        out += [(i, i + 1 + j) for j in np.flatnonzero((gap ** 2).sum(1) < near ** 2)]
    return out


def known():
    luck = np.random.default_rng(3)
    n = 8000
    yield "a line closed to a ring", grid(4000, 1)
    yield "a grid of 2 dimensions", grid(90, 2)
    yield "a grid of 3 dimensions", grid(20, 3)
    yield "the same with a border", grid(20, 3, closed=False)
    yield "a larger grid of 3", grid(27, 3)
    yield "a grid of 4 dimensions", grid(10, 4)
    yield "scattered points in 3", scattered(n, 3, (9 / n / 4.19) ** (1 / 3) * 1.0)
    yield "a random network", luck.integers(0, n, (3 * n, 2))
    yield "a tree grown by chance", [(i, int(luck.integers(0, i))) for i in range(1, n)]
    # A tree whose branches are long: from one agent it looks like more than one dimension.
    g = grid(20, 3)
    name, tree = np.arange(n), []
    for a, b in g[luck.permutation(len(g))]:
        while name[a] != a: a = name[a]
        while name[b] != b: b = name[b]
        if a != b:
            name[a] = b
            tree.append((a, b))
    kept = []
    name = np.arange(n)
    for a, b in g[luck.permutation(len(g))]:
        p, q = a, b
        while name[p] != p: p = name[p]
        while name[q] != q: q = name[q]
        if p != q:
            name[p] = q
            kept.append((a, b))
    yield "a tree laid through 3", kept
    yield "3, and 2 of 100 shortcuts", np.concatenate([g, luck.integers(0, n, (3 * n // 50, 2))])


HEAD = f"{'':<34}{'agents':>7}{'links':>7}{'hub':>5}{'far':>7}{'room':>7}{'walk':>7}{'waist':>7}{'torn':>7}"


def line(name, r):
    return f"{name:<34}{r['agents']:>7}{r['links_per_agent']:>7.2f}{r['hub']:>5}{r['distance']:>7.1f}{r['room']:>7.2f}{r['walk']:>7.2f}{r['waist']:>7}{r['torn']:>7.2f}"


if __name__ == "__main__":
    if "known" in sys.argv:
        print(HEAD)
        from concurrent.futures import ProcessPoolExecutor
        names, nets = zip(*known())
        with ProcessPoolExecutor(3) as pool:
            for name, r in zip(names, pool.map(read, nets)):
                print(line(name, r), flush=True)
