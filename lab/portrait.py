"""S11: networks of the old program and of ours after 1,000 steps, drawn by the same method.

    python3.12 lab/portrait.py out.svg "title=links file" ...      two pictures a row

A links file holds one link a line, "a b", or a JSON list of pairs. The places come from the steps between agents, then agents push each other away and links pull.
"""
import json, sys
import numpy as np


def load(path):
    text = open(path).read()
    pairs = json.loads(text) if text.startswith("[[") else [l.split() for l in text.splitlines()]
    names = {n: i for i, n in enumerate(sorted({int(x) for p in pairs for x in p}))}
    return len(names), np.array([[names[int(a)], names[int(b)]] for a, b in pairs])


def steps_from(start, near):
    far, edge, d = np.full(len(near), -1), [start], 0
    far[start] = 0
    while edge:
        d += 1
        edge = [v for u in edge for v in near[u] if far[v] < 0 and not far.__setitem__(v, d)]
    return far


def places(n, links, rounds=100):
    near = [[] for _ in range(n)]
    for a, b in links:
        near[a].append(b); near[b].append(a)
    rng, far = np.random.default_rng(1), []
    start = 0
    for _ in range(40):
        far.append(steps_from(start, near))
        start = int(np.argmax(np.min(far, axis=0)))
    d = np.array(far, float).T ** 2
    d = -(d - d.mean(0) - d.mean(1, keepdims=True) + d.mean()) / 2
    u, s, _ = np.linalg.svd(d, full_matrices=False)
    x = u[:, :2] * s[:2] ** 0.5
    x = (x / x.std() * n ** 0.5 / 2 + rng.normal(0, 0.3, (n, 2))).astype(np.float32)
    for k in range(rounds):
        push = np.zeros_like(x)
        for at in range(0, n, 500):  # everybody pushes everybody
            gap = x[at:at + 500, None] - x[None]
            push[at:at + 500] = (gap / ((gap ** 2).sum(2, keepdims=True) + 0.05)).sum(1)
        pull = x[links[:, 1]] - x[links[:, 0]]
        pull *= np.sqrt((pull ** 2).sum(1, keepdims=True)) * 0.35
        np.add.at(push, links[:, 0], pull); np.add.at(push, links[:, 1], -pull)
        push -= x * 0.02
        size = np.sqrt((push ** 2).sum(1, keepdims=True)) + 1e-9
        x += push / size * np.minimum(size, 2.5 * (1 - k / rounds) + 0.02)
    return x


if __name__ == "__main__":
    out, *worlds = sys.argv[1:]
    size, body = 700, []
    for k, world in enumerate(worlds):
        title, path = world.split("=", 1)
        n, links = load(path)
        x, many = places(n, links), np.bincount(links.ravel(), minlength=n)
        low, high = np.percentile(x, [0.5, 99.5], axis=0)
        x = (x - (low + high) / 2) / (high - low).max() * size * 0.88 + size / 2
        x[:, 1] += 24
        lines = "".join(f"M{x[a, 0]:.0f} {x[a, 1]:.0f}L{x[b, 0]:.0f} {x[b, 1]:.0f}" for a, b in links)
        warm = np.log(many) / np.log(many).max()
        dots = "".join(f'<circle cx="{x[i, 0]:.1f}" cy="{x[i, 1]:.1f}" r="{1.1 + 0.55 * many[i] ** 0.5:.1f}" fill="rgb({int(40 + 215 * warm[i])},{int(170 + 60 * warm[i])},{int(130 - 20 * warm[i])})"/>' for i in np.argsort(many))
        body.append(f'<svg x="{k % 2 * size}" y="{k // 2 * (size + 30)}" width="{size}" height="{size + 30}"><path d="{lines}" stroke="#7fd6b0" stroke-width=".5" stroke-opacity=".4" fill="none"/>{dots}'
                    f'<text x="{size / 2}" y="24" fill="#e8f5ee" font-family="sans-serif" font-size="19" text-anchor="middle">{title}: {n:,} agents, {len(links):,} links</text></svg>')
    high = (len(worlds) + 1) // 2 * (size + 30)
    with open(out, "w") as f:
        f.write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {2 * size} {high}" width="{2 * size}" height="{high}"><rect width="100%" height="100%" fill="#0b1210"/>{"".join(body)}</svg>')
