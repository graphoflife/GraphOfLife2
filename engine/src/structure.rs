//! Measures of a network as one whole. They take a plain network, so they read
//! a world, its random twin, a test network or an old recorded world alike.

use crate::rng::{below, mix, mix2};
use std::collections::HashMap;

/// A plain network: the neighbours of `i` are `to[at[i]..at[i + 1]]`.
#[derive(Clone, Debug, Default)]
pub struct Net {
    pub at: Vec<u32>,
    pub to: Vec<u32>,
}

pub type Reading = Vec<(String, f64)>;

impl Net {
    pub fn from_edges(n: usize, edges: &[(u32, u32)]) -> Net {
        let mut at = vec![0u32; n + 1];
        for &(a, b) in edges {
            at[a as usize + 1] += 1;
            at[b as usize + 1] += 1;
        }
        for i in 0..n { at[i + 1] += at[i]; }
        let mut next = at.clone();
        let mut to = vec![0; edges.len() * 2];
        for &(a, b) in edges {
            to[next[a as usize] as usize] = b;
            next[a as usize] += 1;
            to[next[b as usize] as usize] = a;
            next[b as usize] += 1;
        }
        Net { at, to }
    }

    #[inline(always)]
    pub fn len(&self) -> usize { self.at.len() - 1 }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn links(&self) -> usize { self.to.len() / 2 }
    #[inline(always)]
    pub fn of(&self, i: u32) -> &[u32] { &self.to[self.at[i as usize] as usize..self.at[i as usize + 1] as usize] }
    #[inline(always)]
    pub fn degree(&self, i: u32) -> usize { (self.at[i as usize + 1] - self.at[i as usize]) as usize }

    pub fn edges(&self) -> Vec<(u32, u32)> {
        (0..self.len() as u32).flat_map(|i| self.of(i).iter().filter(move |&&j| i < j).map(move |&j| (i, j))).collect()
    }

    /// The largest piece alone, and how many pieces there are. Of two as large, the one found first.
    pub fn largest(&self) -> (Net, Vec<usize>) {
        let mut of = vec![u32::MAX; self.len()];
        let (mut sizes, mut best, mut most) = (vec![], 0, 0);
        let mut stack = vec![];
        for root in 0..self.len() as u32 {
            if of[root as usize] != u32::MAX { continue; }
            let (mut size, pieces) = (0, sizes.len() as u32);
            of[root as usize] = pieces;
            stack.push(root);
            while let Some(i) = stack.pop() {
                size += 1;
                for &j in self.of(i) {
                    if of[j as usize] == u32::MAX { of[j as usize] = pieces; stack.push(j); }
                }
            }
            if size > most { (best, most) = (pieces, size); }
            sizes.push(size);
        }
        let mut name = vec![0; self.len()];
        let mut n = 0;
        for i in 0..self.len() { if of[i] == best && most > 0 { name[i] = n; n += 1; } }
        let edges: Vec<_> = self.edges().into_iter().filter(|&(a, _)| of[a as usize] == best).map(|(a, b)| (name[a as usize], name[b as usize])).collect();
        (Net::from_edges(n as usize, &edges), sizes)
    }

    /// The random twin: as many links for every agent, and otherwise chance.
    pub fn twin(&self, seed: u64) -> Net {
        let mut edges = self.edges();
        let m = edges.len();
        if m < 2 { return self.clone(); }
        let key = |a: u32, b: u32| (a.min(b) as u64) << 32 | a.max(b) as u64;
        let mut have: std::collections::HashSet<u64> = edges.iter().map(|&(a, b)| key(a, b)).collect();
        for k in 0..10 * m as u64 {
            let h = mix2(seed, k);
            let (x, y) = (below(h, m as u32) as usize, below(mix(h), m as u32) as usize);
            let ((a, b), (mut c, mut d)) = (edges[x], edges[y]);
            if h & 1 == 1 { std::mem::swap(&mut c, &mut d); }
            if x == y || a == c || b == d || a == d || b == c { continue; }
            if have.contains(&key(a, d)) || have.contains(&key(c, b)) { continue; }
            have.remove(&key(a, b));
            have.remove(&key(c, d));
            have.insert(key(a, d));
            have.insert(key(c, b));
            edges[x] = (a, d);
            edges[y] = (c, b);
        }
        Net::from_edges(self.len(), &edges)
    }

    /// Triangles at every agent. Each is found once, from its two lesser corners.
    pub fn triangles(&self) -> Vec<u32> {
        let n = self.len();
        let rank = |i: u32| (self.degree(i), i);
        let mut out = vec![0u32; n];
        let mut stamp = vec![u32::MAX; n];
        for i in 0..n as u32 {
            for &j in self.of(i) { if rank(j) > rank(i) { stamp[j as usize] = i; } }
            for &j in self.of(i) {
                if rank(j) <= rank(i) { continue; }
                for &k in self.of(j) {
                    if rank(k) > rank(j) && stamp[k as usize] == i {
                        out[i as usize] += 1;
                        out[j as usize] += 1;
                        out[k as usize] += 1;
                    }
                }
            }
        }
        out
    }

    /// Who is left when hanging branches are plucked off, again and again.
    pub fn core(&self) -> Vec<bool> {
        let mut left: Vec<u32> = (0..self.len() as u32).map(|i| self.degree(i) as u32).collect();
        let mut on = vec![true; self.len()];
        let mut stack: Vec<u32> = (0..self.len() as u32).filter(|&i| left[i as usize] < 2).collect();
        while let Some(i) = stack.pop() {
            if !std::mem::replace(&mut on[i as usize], false) { continue; }
            for &j in self.of(i) {
                left[j as usize] = left[j as usize].saturating_sub(1);
                if on[j as usize] && left[j as usize] == 1 { stack.push(j); }
            }
        }
        on
    }

    /// How many agents stand at each distance from `root`.
    fn shells(&self, root: u32, far: &mut [u32], queue: &mut Vec<u32>) -> Vec<u32> {
        far.fill(u32::MAX);
        queue.clear();
        queue.push(root);
        far[root as usize] = 0;
        let mut shells = vec![1u32];
        let mut head = 0;
        while head < queue.len() {
            let i = queue[head];
            head += 1;
            let d = far[i as usize] + 1;
            for &j in self.of(i) {
                if far[j as usize] == u32::MAX {
                    far[j as usize] = d;
                    if shells.len() <= d as usize { shells.push(0); }
                    shells[d as usize] += 1;
                    queue.push(j);
                }
            }
        }
        shells
    }

    /// The kinds of neighbourhood within `reach` steps: agents get the same
    /// name if everything around them looks the same (up to what counting
    /// neighbours' names can tell apart).
    pub fn kinds(&self, reach: usize) -> Vec<Vec<u64>> {
        let mut names: Vec<u64> = vec![1; self.len()];
        (0..reach).map(|_| {
            names = (0..self.len() as u32).map(|i| {
                let sum = self.of(i).iter().fold(0u64, |s, &j| s.wrapping_add(mix(names[j as usize])));
                mix2(names[i as usize], sum)
            }).collect();
            names.clone()
        }).collect()
    }

    /// Merges every agent with its neighbours: agents are asked in the order of
    /// chance, and each that is still free takes in its free neighbours. Who is
    /// alone then joins the group of a neighbour. Without that a star stays a
    /// star for ever, and even a grid turns into stars (tree L).
    pub fn coarse(&self, seed: u64) -> Net { self.merged(seed).0 }

    /// The same, and who is in which group.
    pub fn merged(&self, seed: u64) -> (Net, Vec<u32>) {
        let n = self.len();
        let mut order: Vec<u32> = (0..n as u32).collect();
        order.sort_unstable_by_key(|&i| mix2(seed, i as u64));
        let mut block = vec![u32::MAX; n];
        let mut size: Vec<u32> = vec![];
        for &i in &order {
            if block[i as usize] != u32::MAX { continue; }
            let new = size.len() as u32;
            block[i as usize] = new;
            size.push(1);
            for &j in self.of(i) { if block[j as usize] == u32::MAX { block[j as usize] = new; size[new as usize] += 1; } }
        }
        // All neighbours of who is alone were taken in by others, so they stay where they are.
        for &i in &order {
            let (alone, near) = (block[i as usize], self.of(i));
            if size[alone as usize] > 1 || near.is_empty() { continue; }
            block[i as usize] = block[near[below(mix2(seed ^ 0xA1, i as u64), near.len() as u32) as usize] as usize];
            size[alone as usize] = 0;
        }
        // The groups that are left, counted without gaps.
        let mut blocks = 0;
        let name: Vec<u32> = size.iter().map(|&s| if s > 0 { blocks += 1; blocks - 1 } else { u32::MAX }).collect();
        for b in &mut block { *b = name[*b as usize]; }
        let mut edges: Vec<(u32, u32)> = self.edges().iter()
            .map(|&(a, b)| (block[a as usize], block[b as usize]))
            .filter(|(a, b)| a != b).map(|(a, b)| (a.min(b), a.max(b))).collect();
        edges.sort_unstable();
        edges.dedup();
        (Net::from_edges(blocks as usize, &edges), block)
    }

    /// Closed corners among all corners.
    pub fn clustering(&self) -> f64 {
        let closed: f64 = self.triangles().iter().map(|&t| t as f64).sum();
        let corners: f64 = (0..self.len() as u32).map(|i| { let d = self.degree(i) as f64; d * (d - 1.0) / 2.0 }).sum();
        if corners > 0.0 { closed / corners } else { 0.0 }
    }
}

/// The largest share of a network in one piece that the loss of one agent cuts
/// off, and that the loss of one link does. What is cut off is all but the
/// largest piece that is left; the lost agent itself does not count.
pub fn weakest(net: &Net) -> (f64, f64) {
    let n = net.len();
    if n < 3 { return (0.0, 0.0); }
    // One walk through the network: when an agent was met, the earliest agent
    // its branch still reaches, and how many agents its branch has.
    let (mut met, mut low, mut size, mut from) = (vec![0u32; n], vec![0u32; n], vec![1u32; n], vec![u32::MAX; n]);
    let mut next: Vec<u32> = net.at[..n].to_vec();
    let (mut hang, mut most) = (vec![0u32; n], vec![0u32; n]);
    let (mut clock, mut path, mut link) = (1u32, vec![0u32], 0u32);
    met[0] = 1;
    low[0] = 1;
    while let Some(&v) = path.last() {
        let i = v as usize;
        if next[i] < net.at[i + 1] {
            let j = net.to[next[i] as usize] as usize;
            next[i] += 1;
            if met[j] == 0 {
                clock += 1;
                met[j] = clock;
                low[j] = clock;
                from[j] = v;
                path.push(j as u32);
            } else if j as u32 != from[i] {
                low[i] = low[i].min(met[j]);
            }
        } else {
            path.pop();
            let Some(&up) = path.last() else { break };
            let u = up as usize;
            size[u] += size[i];
            low[u] = low[u].min(low[i]);
            if low[i] > met[u] { link = link.max(size[i].min(n as u32 - size[i])); }
            if low[i] >= met[u] {
                hang[u] += size[i];
                most[u] = most[u].max(size[i]);
            }
        }
    }
    let n32 = n as u32;
    let agent = (0..n).map(|i| n32 - 1 - most[i].max(n32 - 1 - hang[i])).max().unwrap_or(0);
    (agent as f64 / n as f64, link as f64 / n as f64)
}

/// Bits in the answer to "which kind?", and how many kinds there are.
pub fn kinds_and_bits(names: &[u64]) -> (usize, f64) {
    let mut count: HashMap<u64, u32> = HashMap::new();
    for &n in names { *count.entry(n).or_default() += 1; }
    let total = names.len() as f64;
    let mut all: Vec<u32> = count.values().copied().collect();
    all.sort_unstable();
    (all.len(), all.iter().map(|&c| { let p = c as f64 / total; -p * p.log2() }).sum())
}

/// Shared structure: what one region tells about the region beside it.
///
/// The network is cut into two halves that touch as little as a simple growth
/// from two far ends allows, each half again, and so on. For all pairs of
/// halves of one size the summaries of the two are compared: links, triangles
/// and place in the core of the agents that do not touch the other half. The
/// answer is in bits a pair, for every size of region. Regions that know
/// nothing of each other give 0; order that reaches across the world does not
/// fade as regions grow.
///
/// Returns (agents in a region, bits, share of agents away from the border).
pub fn shared(net: &Net, features: &[Vec<f64>], seed: u64) -> Vec<(f64, f64, f64)> {
    let n = net.len();
    let mut region = vec![0u32; n];
    let mut regions: Vec<Vec<u32>> = vec![(0..n as u32).collect()];
    let mut next_name = 1u32;
    let mut out = vec![];
    let mut mark = vec![u32::MAX; n];
    while regions.first().is_some_and(|r| r.len() >= 16) {
        let mut halves = Vec::with_capacity(regions.len() * 2);
        let mut left: Vec<Vec<f64>> = vec![vec![]; features.len()];
        let mut right = left.clone();
        let (mut inner, mut size) = (0usize, 0usize);
        for part in &regions {
            let name = region[part[0] as usize];
            let (a, b) = halve(net, part, &region, name, &mut mark, mix2(seed, name as u64));
            for &i in &b { region[i as usize] = next_name; }
            next_name += 1;
            let other = [region[b[0] as usize], region[a[0] as usize]];
            for (half, (side, far)) in [&a, &b].into_iter().zip([&mut left, &mut right].into_iter().zip(other)) {
                let quiet: Vec<u32> = half.iter().copied()
                    .filter(|&i| net.of(i).iter().all(|&j| region[j as usize] != far)).collect();
                inner += quiet.len();
                size += half.len();
                let who = if quiet.is_empty() { half } else { &quiet };
                for (f, feature) in features.iter().enumerate() {
                    side[f].push(who.iter().map(|&i| feature[i as usize]).sum::<f64>() / who.len() as f64);
                }
            }
            halves.push(a);
            halves.push(b);
        }
        // With fewer than eight pairs a correlation says nothing.
        if left[0].len() >= 8 {
            let bits = (0..features.len()).map(|f| link_bits(&left[f], &right[f])).sum();
            out.push((halves[0].len() as f64, bits, inner as f64 / size as f64));
        }
        regions = halves;
    }
    out.reverse();
    out
}

/// Bits that one of two linked numbers tells about the other, less what as
/// many unlinked pairs would seem to tell by chance.
fn link_bits(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    // Which half comes first is chance, so both orders count.
    let mean = (a.iter().sum::<f64>() + b.iter().sum::<f64>()) / (2.0 * n);
    let var: f64 = a.iter().chain(b).map(|x| (x - mean).powi(2)).sum::<f64>() / (2.0 * n);
    if var < 1e-18 { return 0.0; }
    let cov: f64 = a.iter().zip(b).map(|(x, y)| (x - mean) * (y - mean)).sum::<f64>() / n;
    let r = (cov / var).clamp(-0.9999, 0.9999);
    // Unlinked pairs give r a mean of about -1/2n and a variance of about 1/n.
    // Left as it falls, below zero too: cut off at zero, chance alone would add up.
    let r2 = (r * r - 1.0 / n) / (1.0 - 1.0 / n);
    -0.5 * (1.0 - r2).log2()
}

/// Two halves of a region, grown towards each other from two far ends.
fn halve(net: &Net, part: &[u32], region: &[u32], name: u32, mark: &mut [u32], luck: u64) -> (Vec<u32>, Vec<u32>) {
    let start = part[below(luck, part.len() as u32) as usize];
    let farthest = |from: u32, mark: &mut [u32]| {
        let mut queue = vec![from];
        mark[from as usize] = 9;
        let mut head = 0;
        while head < queue.len() {
            for &j in net.of(queue[head]) {
                if region[j as usize] == name && mark[j as usize] != 9 {
                    mark[j as usize] = 9;
                    queue.push(j);
                }
            }
            head += 1;
        }
        for &i in &queue { mark[i as usize] = u32::MAX; }
        *queue.last().unwrap()
    };
    let one = farthest(start, mark);
    let mut two = farthest(one, mark);
    if two == one { two = *part.iter().find(|&&i| i != one).unwrap(); }
    let half = [part.len().div_ceil(2), part.len() / 2];
    let mut sides = [vec![one], vec![two]];
    mark[one as usize] = 0;
    mark[two as usize] = 1;
    let mut head = [(0usize, 0usize); 2];
    let mut rest = 0;
    while sides[0].len() + sides[1].len() < part.len() {
        let s = if sides[0].len() * half[1] <= sides[1].len() * half[0] && sides[0].len() < half[0] { 0 }
                else if sides[1].len() < half[1] { 1 } else { 0 };
        let mut found = None;
        while head[s].0 < sides[s].len() {
            let around = net.of(sides[s][head[s].0]);
            if head[s].1 >= around.len() {
                head[s] = (head[s].0 + 1, 0);
                continue;
            }
            let j = around[head[s].1];
            head[s].1 += 1;
            if region[j as usize] == name && mark[j as usize] == u32::MAX {
                found = Some(j);
                break;
            }
        }
        // A side that is walled in goes on from any agent that is still free.
        let j = found.unwrap_or_else(|| {
            while mark[part[rest] as usize] != u32::MAX { rest += 1; }
            part[rest]
        });
        mark[j as usize] = s as u32;
        sides[s].push(j);
    }
    for &i in part { mark[i as usize] = u32::MAX; }
    let [a, b] = sides;
    (a, b)
}

/// The summaries that `shared` compares.
pub fn features(net: &Net) -> Vec<Vec<f64>> {
    let triangles = net.triangles();
    let core = net.core();
    let n = net.len() as u32;
    vec![
        (0..n).map(|i| (net.degree(i) as f64 + 1.0).log2()).collect(),
        (0..n as usize).map(|i| (triangles[i] as f64 + 1.0).log2()).collect(),
        core.iter().map(|&c| c as u8 as f64).collect(),
    ]
}

/// Clumping: how far beyond chance alike agents stand together.
///
/// Every agent averages a value over its surroundings, which grow step by step
/// (a random walk that waits half the time). The spread of these averages is
/// divided by the spread that the same values give when they are dealt out
/// again at random. 1 is chance. If likeness ends at some distance, the number
/// levels off as the surroundings grow; if there is order at every scale, it
/// grows as a power of their size, without limit.
///
/// Triangles and place in the core are dealt out among agents with as many
/// links, so that they say nothing that the links have said already.
///
/// Returns (steps, agents in the surroundings, clumping of each value).
pub fn clumping(net: &Net, features: &[Vec<f64>], seed: u64, steps: u32) -> Vec<(u32, f64, Vec<f64>)> {
    const DEALS: usize = 4;
    let n = net.len();
    let width = features.len() * (1 + DEALS);
    let weight: Vec<f64> = (0..n as u32).map(|i| net.degree(i) as f64).collect();
    let total: f64 = weight.iter().sum();
    let mut now = vec![0f32; n * width];
    for (f, feature) in features.iter().enumerate() {
        for deal in 0..=DEALS {
            let column = f * (1 + DEALS) + deal;
            let mut from: Vec<u32> = (0..n as u32).collect();
            if deal > 0 {
                // Ordered by links (or not), and by chance within that: the two orders pair agents up.
                let links = |i: u32| if f == 0 { 0 } else { net.degree(i) };
                let mut to = from.clone();
                to.sort_unstable_by_key(|&i| (links(i), mix2(seed ^ 1, i as u64)));
                from.sort_unstable_by_key(|&i| (links(i), mix2(seed ^ (2 + column as u64), i as u64)));
                let mut deck = vec![0; n];
                for (a, b) in to.iter().zip(&from) { deck[*a as usize] = *b; }
                from = deck;
            }
            for i in 0..n { now[i * width + column] = feature[from[i] as usize] as f32; }
        }
    }
    let spread = |now: &[f32]| -> Vec<f64> {
        let mut mean = vec![0f64; width];
        for i in 0..n { for c in 0..width { mean[c] += weight[i] * now[i * width + c] as f64; } }
        for m in &mut mean { *m /= total; }
        let mut var = vec![0f64; width];
        for i in 0..n { for c in 0..width { var[c] += weight[i] * (now[i * width + c] as f64 - mean[c]).powi(2); } }
        var.iter().map(|v| v / total).collect()
    };
    let dealt = |v: &[f64], f: usize| v[f * (1 + DEALS) + 1..(f + 1) * (1 + DEALS)].iter().sum::<f64>() / DEALS as f64;
    let first = spread(&now);
    let mut next = now.clone();
    let mut out = vec![];
    let mut look = 1;
    for step in 1..=steps {
        for i in 0..n {
            let row = &mut next[i * width..(i + 1) * width];
            row.fill(0.0);
            for &j in net.of(i as u32) {
                for (x, y) in row.iter_mut().zip(&now[j as usize * width..(j as usize + 1) * width]) { *x += y; }
            }
            let share = 0.5 / (weight[i] as f32).max(1.0);
            for (x, y) in row.iter_mut().zip(&now[i * width..(i + 1) * width]) { *x = *x * share + 0.5 * y; }
        }
        std::mem::swap(&mut now, &mut next);
        if step != look { continue; }
        look *= 2;
        let v = spread(&now);
        let size = dealt(&first, 0) / dealt(&v, 0).max(1e-30);
        // With fewer than some thirty surroundings side by side, spread is luck.
        if !size.is_finite() || size > n as f64 / 32.0 { break; }
        let clumps = (0..features.len()).map(|f| {
            let by_chance = dealt(&v, f);
            if by_chance > 1e-12 { v[f * (1 + DEALS)] / by_chance } else { 1.0 }
        }).collect();
        out.push((step, size, clumps));
    }
    out
}

/// Centres: agents whose surroundings are richer in links than those of every
/// neighbour. Looked at through larger and larger surroundings, one great core
/// soon has a single centre, while regions within regions keep many.
///
/// Returns (steps, centres), for steps 4, 8, 16 ... 256.
pub fn centres(net: &Net) -> Vec<(u32, usize)> {
    let n = net.len();
    let mut now: Vec<f64> = (0..n as u32).map(|i| (net.degree(i) as f64 + 1.0).log2()).collect();
    let mut out = vec![];
    let mut look = 4;
    for step in 1..=256u32 {
        now = (0..n as u32).map(|i| {
            let around: f64 = net.of(i).iter().map(|&j| now[j as usize]).sum();
            0.5 * now[i as usize] + 0.5 * around / net.degree(i).max(1) as f64
        }).collect();
        if step != look { continue; }
        look *= 2;
        let count = (0..n as u32).filter(|&i| net.degree(i) > 0 && net.of(i).iter().all(|&j| now[j as usize] < now[i as usize] - 1e-12)).count();
        out.push((step, count));
    }
    out
}

/// So far the surroundings grow in `read`. In networks of more than some ten
/// thousand agents they could grow further: see `far`.
const STEPS: u32 = 512;
const FAR: u32 = 16384;

/// Clumping of links again, but the surroundings grow until only some thirty
/// stand side by side, whatever the size of the network. At most `FAR` steps:
/// in a network like a thread they grow too slowly to get there.
pub fn far(net: &Net, seed: u64) -> Reading {
    if net.len() < 8 { return vec![]; }
    let clumps = clumping(net, &features(net)[..1], mix2(seed, 300), FAR);
    let mut out: Reading = clumps.iter().filter(|c| c.0 > STEPS)
        .flat_map(|(step, size, c)| [(format!("around_{step}"), *size), (format!("clump_links_{step}"), c[0])]).collect();
    if let Some((step, size, c)) = clumps.last() {
        out.extend([("far_steps".into(), *step as f64), ("around_far".into(), *size), ("clump_far".into(), c[0])]);
    }
    let points: Vec<(f64, f64)> = clumps.iter().map(|(_, size, c)| (size.ln(), c[0].max(1e-6).ln())).collect();
    if points.len() >= 4 { out.push(("order_far".into(), slope(&points[points.len() / 2 - 1..]))); }
    out
}

/// All readings of one network.
pub fn read(net: &Net, seed: u64) -> Reading {
    let n = net.len();
    let nf = n as f64;
    let mut out: Reading = vec![];
    let mut put = |name: &str, v: f64| out.push((name.to_string(), if v.is_finite() { v } else { 0.0 }));
    put("agents", nf);
    put("links", net.links() as f64);
    if n < 8 { return out; }
    put("links_per_agent", net.links() as f64 / nf);
    put("loops_per_agent", (net.links() as f64 - nf + 1.0) / nf);
    let mut degrees: Vec<f64> = (0..n as u32).map(|i| net.degree(i) as f64).collect();
    degrees.sort_unstable_by(f64::total_cmp);
    let mean = degrees.iter().sum::<f64>() / nf;
    put("top_hub", degrees[n - 1] / nf);
    put("degree_spread", degrees.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / nf / mean.max(1e-9));
    // Hill's reading of the tail over the tenth with most links.
    let tail = &degrees[n - (n / 10).max(4)..];
    let base = tail[0].max(1.0) - 0.5;
    put("degree_tail", 1.0 + tail.len() as f64 / tail.iter().map(|d| (d / base).ln()).sum::<f64>().max(1e-9));
    put("clustering", net.clustering());
    put("in_core", net.core().iter().filter(|&&c| c).count() as f64 / nf);

    // Distances and room, from a sample of agents.
    let (mut far, mut queue) = (vec![0u32; n], vec![]);
    let roots = 24.min(n);
    let mut room: Vec<f64> = vec![];
    let (mut dist, mut pairs, mut width) = (0.0, 0.0, 0usize);
    for k in 0..roots {
        let shells = net.shells(below(mix2(seed, k as u64), n as u32), &mut far, &mut queue);
        width = width.max(shells.len() - 1);
        if room.len() < shells.len() { room.resize(shells.len(), 0.0); }
        for (d, &c) in shells.iter().enumerate() {
            dist += d as f64 * c as f64;
            pairs += c as f64;
            room[d] += c as f64 / roots as f64;
        }
    }
    let distance = dist / (pairs - roots as f64).max(1.0);
    put("distance", distance);
    put("width", width as f64);
    // The dimension: how the room grows with the radius, up to the typical distance.
    let mut ball = vec![];
    let mut sum = 0.0;
    for r in &room { sum += r; ball.push(sum); }
    let reach = (distance.round() as usize).clamp(2, ball.len().max(3) - 1);
    let points: Vec<(f64, f64)> = (1..=reach.min(ball.len() - 1)).map(|r| ((r as f64).ln(), ball[r].ln())).collect();
    put("dimension", slope(&points));

    for (r, names) in net.kinds(3).iter().enumerate() {
        let (kinds, bits) = kinds_and_bits(names);
        put(&format!("kinds_{}", r + 1), kinds as f64);
        put(&format!("kind_bits_{}", r + 1), bits);
    }

    // Level by level: merge neighbours, look again.
    let mut level = net.clone();
    let mut k = 0;
    while k < 12 && level.len() >= 32 {
        put(&format!("level_{k}_agents"), level.len() as f64);
        put(&format!("level_{k}_clustering"), level.clustering());
        put(&format!("level_{k}_links"), level.links() as f64 / level.len() as f64);
        let next = level.coarse(mix2(seed, 100 + k as u64));
        if next.len() * 10 > level.len() * 9 { break; }
        level = next;
        k += 1;
    }
    put("levels", k as f64 + 1.0);

    let values = features(net);
    let clumps = clumping(net, &values, mix2(seed, 300), STEPS);
    for (step, size, c) in &clumps {
        put(&format!("around_{step}"), *size);
        for (name, v) in ["links", "triangles", "core"].iter().zip(c) { put(&format!("clump_{name}_{step}"), *v); }
    }
    // The power with which clumping of links grows (or falls) as the
    // surroundings grow, over the larger half of the scales. 0 is order that
    // ends somewhere.
    let points: Vec<(f64, f64)> = clumps.iter().map(|(_, size, c)| (size.ln(), c[0].max(1e-6).ln())).collect();
    if points.len() >= 4 { put("order", slope(&points[points.len() / 2 - 1..])); }
    if let Some((_, size, c)) = clumps.last() {
        put("around", *size);
        for (name, v) in ["links", "triangles", "core"].iter().zip(c) { put(&format!("clump_{name}"), *v); }
    }

    for (step, count) in centres(net) { put(&format!("centres_{step}"), count as f64); }

    let bits = shared(net, &values, mix2(seed, 200));
    for (size, b, inner) in &bits {
        let name = size.log2().round() as u32;
        put(&format!("shared_{name}"), *b);
        put(&format!("inner_{name}"), *inner);
    }
    // Added up over all sizes of region: it levels off when order fades with
    // distance, and goes on growing when there is order at every scale.
    put("shared", bits.iter().map(|b| b.1).sum());
    out
}

pub fn slope(points: &[(f64, f64)]) -> f64 {
    let n = points.len() as f64;
    if n < 2.0 { return 0.0; }
    let (mx, my) = (points.iter().map(|p| p.0).sum::<f64>() / n, points.iter().map(|p| p.1).sum::<f64>() / n);
    let var: f64 = points.iter().map(|p| (p.0 - mx).powi(2)).sum();
    points.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum::<f64>() / var.max(1e-12)
}

/// Networks whose answers are known, to check the measures on.
pub mod known {
    use super::*;

    /// Closed into a ring both ways: a border would be order across the whole world.
    pub fn grid(side: u32) -> Net {
        let mut e = vec![];
        for y in 0..side { for x in 0..side {
            let i = y * side + x;
            e.push((i, y * side + (x + 1) % side));
            e.push((i, (y + 1) % side * side + x));
        } }
        Net::from_edges((side * side) as usize, &e)
    }

    pub fn random(n: u32, links: usize, seed: u64) -> Net {
        let mut have = std::collections::HashSet::new();
        let mut e = vec![];
        // A chain first, so that it hangs together.
        for i in 1..n { have.insert((i - 1, i)); e.push((i - 1, i)); }
        let mut k = 0u64;
        while e.len() < links {
            let h = mix2(seed, k);
            k += 1;
            let (a, b) = (below(h, n), below(mix(h), n));
            let l = (a.min(b), a.max(b));
            if a != b && have.insert(l) { e.push(l); }
        }
        Net::from_edges(n as usize, &e)
    }

    /// Newcomers choose agents by how many links they have: hubs, and
    /// otherwise chance once the twin is taken.
    pub fn hubs(n: u32, seed: u64) -> Net {
        let mut ends = vec![0u32, 1, 1, 2, 2, 0];
        let mut e = vec![(0, 1), (1, 2), (2, 0)];
        for i in 3..n {
            let a = ends[below(mix2(seed, i as u64), ends.len() as u32) as usize];
            let b = ends[below(mix2(seed ^ 5, i as u64), ends.len() as u32) as usize];
            for j in if a == b { vec![a] } else { vec![a, b] } {
                e.push((j, i));
                ends.extend([i, j]);
            }
        }
        Net::from_edges(n as usize, &e).twin(seed)
    }

    /// A grid with some links missing. Whether they are missing is chance at
    /// each place (`nested` false), or is settled by regions within regions,
    /// so that places far apart are alike (`nested` true).
    pub fn holes(depth: u32, nested: bool, seed: u64) -> Net {
        let side = 1u32 << depth;
        let mut e = vec![];
        let dense = |x: u32, y: u32| {
            if !nested { return 0.5; }
            let mut lean = 0.0;
            for level in 0..depth {
                let s = depth - level;
                lean += if mix2(seed, (level as u64) << 48 | ((x >> s) as u64) << 24 | (y >> s) as u64) & 1 == 1 { 1.0 } else { -1.0 };
            }
            0.5 + 0.5 * lean / (depth as f64).sqrt() / 2.0
        };
        for y in 0..side { for x in 0..side {
            let i = y * side + x;
            let (right, down) = ((x + 1) % side, (y + 1) % side * side);
            e.push((i, y * side + right));
            e.push((i, down + x));
            let u = (mix2(seed ^ 9, i as u64) >> 11) as f64 / (1u64 << 53) as f64;
            if u < dense(x, y) { e.push((i, down + right)); }
        } }
        Net::from_edges((side * side) as usize, &e)
    }

    /// A grid that keeps each link with a chance of `keep` in 1000, and of that
    /// the largest piece. At 500 it is just about to fall apart: its critical
    /// point, known exactly. Pieces of every size, and holes of every size.
    pub fn torn(depth: u32, keep: u64, seed: u64) -> Net {
        let whole = grid(1 << depth);
        let left: Vec<_> = whole.edges().into_iter().filter(|&(a, b)| mix2(seed, (a as u64) << 32 | b as u64) % 1000 < keep).collect();
        Net::from_edges(whole.len(), &left).largest().0
    }

    /// Four copies of a network joined at a corner, again and again.
    pub fn nested(depth: u32) -> Net {
        let mut n = 4u32;
        let mut e = vec![(0, 1), (1, 2), (2, 3), (3, 0), (0, 2)];
        for _ in 1..depth {
            let one = e.clone();
            for k in 1..4 { e.extend(one.iter().map(|&(a, b)| (a + k * n, b + k * n))); }
            for k in 1..4 { e.push((0, k * n)); }
            e.push((n, 2 * n));
            n *= 4;
        }
        Net::from_edges(n as usize, &e)
    }

    pub fn twice(net: &Net) -> Net {
        let n = net.len() as u32;
        let mut e = net.edges();
        let one = e.clone();
        e.extend(one.iter().map(|&(a, b)| (a + n, b + n)));
        Net::from_edges(2 * n as usize, &e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid seen from afar is a grid, a tree is a tree, and a star is one agent.
    #[test]
    fn merging_keeps_the_shape() {
        let mut net = known::grid(128);
        for k in 0..3 {
            net = net.coarse(k);
            let links = net.links() as f64 / net.len() as f64;
            assert!((2.6..3.1).contains(&links), "level {}: {links}", k + 1);
        }
        assert!(net.len() < 300);
        let mut tree = Net::from_edges(4096, &(1..4096u32).map(|i| (i, below(mix2(5, i as u64), i))).collect::<Vec<_>>());
        while tree.len() > 1 {
            let next = tree.coarse(7);
            assert!(next.links() == next.len() - 1 && next.len() * 2 <= tree.len() + 1);
            tree = next;
        }
        for seed in 0..9 { assert_eq!(Net::from_edges(50, &(1..50).map(|i| (0, i)).collect::<Vec<_>>()).coarse(seed).len(), 1); }
    }

    /// The weakest agent and link are those that taking out each in turn finds.
    #[test]
    fn the_weakest_place_is_found() {
        let largest = |n: usize, links: &[(u32, u32)]| Net::from_edges(n, links).largest().0.len();
        for seed in 0..40u64 {
            // A tree with a few links more, so that loops and bridges mix.
            let n = 30;
            let mut links: Vec<(u32, u32)> = (1..n as u32).map(|i| (below(mix2(seed, i as u64), i), i)).collect();
            for k in 0..seed % 12 {
                let (a, b) = (below(mix2(seed, 100 + k), n as u32), below(mix2(seed, 200 + k), n as u32));
                if a != b && !links.contains(&(a.min(b), a.max(b))) { links.push((a.min(b), a.max(b))); }
            }
            let (agent, link) = weakest(&Net::from_edges(n, &links));
            // Who is taken out stays as a piece of one, which is never the largest here unless all are.
            let by_agent = (0..n as u32).map(|x| n - 1 - largest(n, &links.iter().copied().filter(|&(a, b)| a != x && b != x).collect::<Vec<_>>())).max().unwrap();
            let by_link = (0..links.len()).map(|x| n - largest(n, &links.iter().enumerate().filter(|&(k, _)| k != x).map(|(_, &l)| l).collect::<Vec<_>>())).max().unwrap();
            assert_eq!((agent, link), (by_agent as f64 / n as f64, by_link as f64 / n as f64), "seed {seed}");
        }
        let ring: Vec<(u32, u32)> = (0..50).map(|i| (i, (i + 1) % 50)).collect();
        assert_eq!(weakest(&Net::from_edges(50, &ring)), (0.0, 0.0));
    }

    /// The ruler without an end gives the same as the short one where that was long enough, and goes on where it was not.
    #[test]
    fn the_long_ruler_goes_on_where_the_short_one_ends() {
        let short = known::nested(6);
        assert_eq!(at(&far(&short, 1), "clump_far"), at(&read(&short, 1), "clump_links"));
        let long = known::torn(7, 520, 1);
        let (a, b) = (read(&long, 1), far(&long, 1));
        assert!(at(&b, "far_steps") > 512.0 && at(&b, "around_far") > at(&a, "around"));
    }

    #[test]
    fn the_largest_piece() {
        let (piece, sizes) = Net::from_edges(7, &[(0, 1), (2, 5), (5, 6), (6, 2)]).largest();
        assert_eq!((piece.len(), piece.links(), sizes), (3, 3, vec![2, 3, 1, 1]));
        let whole = known::grid(8);
        assert_eq!((whole.largest().0.edges(), whole.largest().1), (whole.edges(), vec![64]));
    }

    fn at(r: &Reading, name: &str) -> f64 { r.iter().find(|x| x.0 == name).map(|x| x.1).unwrap_or(f64::NAN) }

    #[test]
    fn show_known_networks() {
        for (name, net) in [("grid", known::grid(128)), ("random", known::random(16384, 32768, 1)),
                            ("holes by chance", known::holes(7, false, 1)), ("holes in regions", known::holes(7, true, 1)),
                            ("nested", known::nested(7))] {
            let r = read(&net, 1);
            println!("{name}: {}", r.iter().map(|(k, v)| format!("{k}={v:.3}")).collect::<Vec<_>>().join(" "));
        }
    }

    #[test]
    fn grids_are_flat_and_chance_is_not_structure() {
        let grid = read(&known::grid(100), 1);
        assert!((at(&grid, "dimension") - 1.9).abs() < 0.3, "{}", at(&grid, "dimension"));
        assert_eq!(at(&grid, "clustering"), 0.0);
    }

    /// The heart of the project: order at every scale must be told from
    /// likeness that ends somewhere, and from chance with or without hubs.
    #[test]
    fn order_at_every_scale_is_told_from_chance() {
        for seed in 1..4 {
            let order = |net: Net| at(&read(&net, seed), "order");
            for (name, net) in [("random", known::random(16384, 32768, seed)), ("hubs", known::hubs(16384, seed)),
                                ("holes", known::holes(7, false, seed))] {
                let o = order(net);
                assert!(o.abs() < 0.3, "{name} {o}");
            }
            let o = order(known::holes(7, true, seed));
            assert!(o > 0.4, "regions {o}");
        }
        assert!(at(&read(&known::nested(7), 1), "order") < -0.4);
    }

    #[test]
    fn one_core_has_one_centre_and_regions_have_many() {
        // A dense core with long arms.
        let mut e: Vec<(u32, u32)> = (0..60).flat_map(|a| (a + 1..60).map(move |b| (a, b))).collect();
        for arm in 0..60 { for k in 0..30 { e.push((if k == 0 { arm } else { 60 + arm * 30 + k - 1 }, 60 + arm * 30 + k)); } }
        let core = centres(&Net::from_edges(60 + 1800, &e));
        assert!(core[4].1 <= 1, "{core:?}");
        let (small, large) = (centres(&known::holes(6, true, 1)), centres(&known::holes(8, true, 1)));
        assert!(small[4].1 > 3 && large[4].1 > 6 * small[4].1, "{small:?} {large:?}");
    }

    #[test]
    fn a_twin_keeps_every_degree() {
        let net = known::nested(5);
        let twin = net.twin(3);
        for i in 0..net.len() as u32 { assert_eq!(net.degree(i), twin.degree(i)); }
        assert!(twin.clustering() < net.clustering() / 2.0);
    }

    #[test]
    fn triangles_and_core_by_hand() {
        let net = Net::from_edges(5, &[(0, 1), (1, 2), (2, 0), (2, 3), (3, 4)]);
        assert_eq!(net.triangles(), vec![1, 1, 1, 0, 0]);
        assert_eq!(net.core(), vec![true, true, true, false, false]);
        assert_eq!(net.clustering(), 3.0 / 6.0);
    }
}
