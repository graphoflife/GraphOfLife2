//! The shape of any network in some forty numbers, quick enough to compare
//! thousands of networks, and a distance between two such shapes.
//!
//! `structure.rs` looks deeper but takes seconds. Here every part takes a time
//! in proportion to the number of links, or a fixed amount of work.
//!
//! All luck comes from hashes. Only plain arithmetic and square roots are used,
//! which every computer rounds alike, so the laptop and the browser agree to the
//! last bit. At the end every number is rounded to 9 digits, because the order
//! in which nodes are added up depends on how they are numbered.
//!
//! Counted for a sample of nodes, and so a little different when the nodes get
//! other numbers: the ways, both dimensions, the waist and the communities, and
//! loops of five links in large or dense networks. All the rest is exact.
//!
//! Computing time on the laptop: 18 to 49 ms for 5,000 nodes, 0.25 to 1.0 s for
//! 100,000, 3 to 11 s for 1,000,000, and there 280 MB with two links for each
//! node. While the laptop is busy it takes up to three times as long
//! (`cargo test --release show_speed -- --ignored --nocapture`).

use crate::rng::{below, ln, mix, mix2};
use crate::structure::{slope, weakest, Net, Reading};

/// How two values of one number are compared.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    /// By how many times one is larger. So much is added first, so that 0 has a place.
    Times(f64),
    /// By their difference.
    Plain,
    /// Not compared: it only says more about another number.
    Told,
}

pub struct Name {
    pub name: &'static str,
    pub says: &'static str,
    pub scale: Scale,
    /// The difference that counts as one: found by `lab/shape_scales.py` in measured networks.
    pub unit: f64,
    /// How much this number counts beside the others.
    pub weight: f64,
}

const fn row(name: &'static str, scale: Scale, unit: f64, weight: f64, says: &'static str) -> Name { Name { name, says, scale, unit, weight } }

use Scale::{Plain, Times, Told};
/// Every number of a shape, in the order in which `quick` gives them.
/// Numbers that say nearly the same share their weight.
pub const TABLE: [Name; 28] = [
    row("nodes", Times(0.0), 1.2, 0.5, "How many nodes the whole network has."),
    row("alone", Plain, 0.14, 0.5, "The share of all nodes that have no link."),
    row("pieces", Times(0.0), 4.1, 0.5, "How many pieces the network has that do not hang together. A node without links is a piece."),
    row("largest", Plain, 0.88, 0.5, "The share of all nodes in the largest piece. All numbers below are about this piece alone."),
    row("links", Times(0.0), 0.78, 1.0, "Links for each node: every link is counted once."),
    row("leaves", Plain, 0.42, 1.0, "The share of nodes with a single link."),
    row("uneven", Times(0.1), 3.3, 0.5, "How unevenly links are spread: the variance of their number divided by its mean. 0 if all have as many, 1 for pure chance."),
    row("tail", Times(0.0), 1.7, 0.5, "The share of all link ends held by the hundredth of the nodes with the most links."),
    row("hub", Plain, 0.16, 0.5, "The share of the other nodes that the node with the most links is linked to."),
    row("spread", Plain, 1.3, 1.0, "How many nodes have about 1, 2, 4, 8 ... links, as shares (`spread_1`, `spread_2` ...). A node between two marks counts for both, more for the nearer."),
    row("alike", Plain, 0.38, 1.0, "Are linked nodes alike in their number of links? 1 fully, 0 not at all, below 0: many links go with few. Also 0 if all have as many."),
    row("clustering", Plain, 0.26, 0.5, "The share of all pairs of neighbours that are linked themselves."),
    row("clustering_node", Plain, 0.3, 0.5, "The same share for each node with two links or more, then the mean of these."),
    row("loops_4", Times(0.1), 3.1, 0.5, "Loops of four links, for each node."),
    row("loops_5", Times(0.1), 4.2, 0.5, "Loops of five links, for each node. Counted fully if that is quick, else from a sample of corners."),
    row("core_2", Plain, 0.68, 1.0, "The share of nodes left when all with fewer than 2 links are taken off, again and again: who stands on a loop or between loops."),
    row("core_3", Plain, 0.48, 0.5, "The same with fewer than 3 links: the woven part."),
    row("core_deepest", Times(0.0), 0.95, 0.5, "The largest number for which such a core is left."),
    row("way", Times(0.0), 1.9, 1.0, "The mean number of links on the shortest way between two nodes, from a sample of nodes to all others."),
    row("way_spread", Plain, 0.23, 0.5, "How much these ways differ: their standard deviation divided by their mean."),
    row("longest", Times(0.0), 2.0, 0.5, "The longest of all shortest ways. Where `longest_exact` is 0, it is at least this long."),
    row("longest_most", Told, 1.0, 0.0, "The longest way is at most this long. This is proven."),
    row("longest_exact", Told, 1.0, 0.0, "1 if the longest way is known for certain, 0 if only its limits are."),
    row("dimension", Times(0.0), 0.98, 1.0, "The dimension by room: how fast the number of nodes grows with the distance. 1 a line, 2 a surface, 3 a space. High if there is no space at all."),
    row("dimension_walk", Times(0.0), 0.93, 1.0, "The dimension by a random walker: how seldom it is back where it began after up to 256 steps. A tree looks high by room and low here."),
    row("waist", Told, 1.0, 0.0, "The fewest links found that must be cut to split off a quarter of the nodes or more. There may be a narrower place."),
    row("waist_power", Plain, 0.65, 1.0, "The same as a power of the number of nodes, so that small and large networks can be compared: 0 for a tree, about a half for a surface, two thirds for a space, 1 for pure chance."),
    row("communities", Plain, 0.37, 1.0, "How well the network falls into groups with few links between them: the share of links inside groups, less what chance would give."),
];

/// The marks of `spread`: 1, 2, 4 ... links.
pub const MARKS: usize = 17;

/// The table as JSON, one number a line.
pub fn names() -> Vec<String> {
    TABLE.iter().map(|x| {
        let (how, floor) = match x.scale { Times(f) => ("times", f), Plain => ("plain", 0.0), Told => ("told", 0.0) };
        format!("{{\"name\":\"{}\",\"compared\":\"{how}\",\"added\":{floor},\"unit\":{},\"weight\":{},\"says\":{:?}}}", x.name, x.unit, x.weight, x.says)
    }).collect()
}

/// A shape as JSON.
pub fn json(r: &Reading) -> String {
    format!("{{{}}}", r.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect::<Vec<_>>().join(","))
}

/// Nine digits. Printing and reading numbers is exact in Rust and the same everywhere.
fn round(x: f64) -> f64 {
    if x.is_finite() { format!("{x:.8e}").parse().unwrap() } else { 0.0 }
}

/// The largest piece, with nodes numbered in the order in which a walk outwards
/// meets them, so that neighbours stand close together in memory. Also how many
/// pieces there are, and how many nodes without a link.
fn tidy(net: &Net) -> (Net, usize, usize) {
    let n = net.len();
    let mut name = vec![u32::MAX; n];
    let mut order: Vec<u32> = Vec::with_capacity(n);
    let (mut pieces, mut alone, mut best) = (0, 0, 0..0);
    for root in 0..n as u32 {
        if name[root as usize] != u32::MAX { continue; }
        let first = order.len();
        name[root as usize] = 0;
        order.push(root);
        let mut head = first;
        while head < order.len() {
            for &j in net.of(order[head]) {
                if name[j as usize] == u32::MAX {
                    name[j as usize] = (order.len() - first) as u32;
                    order.push(j);
                }
            }
            head += 1;
        }
        pieces += 1;
        alone += (order.len() - first == 1) as usize;
        if order.len() - first > best.len() { best = first..order.len(); }
    }
    let mut out = Net { at: Vec::with_capacity(best.len() + 1), to: Vec::with_capacity(net.to.len()) };
    out.at.push(0);
    let mut near = vec![];
    for (i, &old) in order[best].iter().enumerate() {
        near.clear();
        near.extend(net.of(old).iter().map(|&j| name[j as usize]).filter(|&j| j != i as u32));
        near.sort_unstable();
        near.dedup();
        out.to.extend_from_slice(&near);
        out.at.push(out.to.len() as u32);
    }
    (out, pieces, alone)
}

/// The shape of a network. See `TABLE` for what the numbers say.
pub fn quick(net: &Net, seed: u64) -> Reading {
    let everybody = net.len();
    let (net, pieces, alone) = tidy(net);
    let n = net.len();
    let nf = n as f64;
    let whole = everybody.max(1) as f64;
    let mut out: Reading = Vec::with_capacity(TABLE.len() + MARKS);
    let mut put = |name: &str, v: f64| out.push((name.to_string(), round(v)));
    put("nodes", everybody as f64);
    put("alone", alone as f64 / whole);
    put("pieces", pieces as f64);
    put("largest", nf / whole);

    let degree: Vec<u32> = (0..n as u32).map(|i| net.degree(i) as u32).collect();
    let l = links(&net, &degree);
    put("links", net.links() as f64 / nf.max(1.0));
    put("leaves", l.leaves);
    put("uneven", l.uneven);
    put("tail", l.tail);
    put("hub", l.hub);
    for (k, v) in l.spread.iter().enumerate() { put(&format!("spread_{}", 1u32 << k), *v); }
    put("alike", l.alike);

    let c = loops(&net, &degree, mix2(seed, 1));
    put("clustering", c.clustering);
    put("clustering_node", c.by_node);
    put("loops_4", c.four / nf.max(1.0));
    put("loops_5", c.five / nf.max(1.0));

    let depth = cores(&net, &degree);
    put("core_2", depth.iter().filter(|&&k| k >= 2).count() as f64 / nf.max(1.0));
    put("core_3", depth.iter().filter(|&&k| k >= 3).count() as f64 / nf.max(1.0));
    put("core_deepest", depth.iter().copied().max().unwrap_or(0) as f64);

    let w = ways(&net, &degree, mix2(seed, 2));
    put("way", w.mean);
    put("way_spread", w.spread);
    put("longest", w.longest as f64);
    put("longest_most", w.most as f64);
    put("longest_exact", (w.longest == w.most) as u32 as f64);
    put("dimension", w.dimension);
    put("dimension_walk", walkers(&net, &degree, mix2(seed, 3)));

    let g = Groups::of(&net, mix2(seed, 4));
    let cut = waist(&net, &g, mix2(seed, 5)) as f64;
    put("waist", cut);
    put("waist_power", if cut > 1.0 { ln(cut) / ln(nf) } else { 0.0 });
    put("communities", g.strength);
    out
}

struct Links { leaves: f64, uneven: f64, tail: f64, hub: f64, spread: [f64; MARKS], alike: f64 }

fn links(net: &Net, degree: &[u32]) -> Links {
    let (n, ends) = (degree.len() as f64, net.to.len() as f64);
    let mut out = Links { leaves: 0.0, uneven: 0.0, tail: 0.0, hub: 0.0, spread: [0.0; MARKS], alike: 0.0 };
    if net.to.is_empty() { return out; }
    let most = *degree.iter().max().unwrap() as usize;
    // How many nodes have each number of links. All sums below go over this list, so they do not depend on the numbering.
    let mut many = vec![0u32; most + 1];
    for &d in degree { many[d as usize] += 1; }
    out.leaves = many[1] as f64 / n;
    out.hub = most as f64 / (n - 1.0);
    let power = |p: usize| many.iter().enumerate().map(|(d, &c)| c as f64 * (0..p).fold(1.0, |x, _| x * d as f64)).sum::<f64>();
    let (two, three) = (power(2), power(3));
    let mean = ends / n;
    out.uneven = ((two / n - mean * mean) / mean).max(0.0);
    // The hundredth with most links may end within a node: then a part of it counts.
    let mut room = n / 100.0;
    for d in (1..=most).rev() {
        let take = room.min(many[d] as f64);
        out.tail += take * d as f64 / ends;
        room -= take;
        if room <= 0.0 { break; }
    }
    for (d, &c) in many.iter().enumerate().skip(1).filter(|x| *x.1 > 0) {
        let low = (d.ilog2() as usize).min(MARKS - 1);
        let part = if low == MARKS - 1 { 0.0 } else { ln(d as f64 / (1u64 << low) as f64) / ln(2.0) };
        out.spread[low] += (1.0 - part) * c as f64 / n;
        if part > 0.0 { out.spread[low + 1] += part * c as f64 / n; }
    }
    let both: f64 = (0..degree.len()).map(|i| degree[i] as f64 * net.of(i as u32).iter().map(|&j| degree[j as usize] as u64).sum::<u64>() as f64).sum();
    let middle = two / ends;
    let differ = three / ends - middle * middle;
    if differ > 1e-9 * middle * middle { out.alike = (both / ends - middle * middle) / differ; }
    out
}

struct Loops { clustering: f64, by_node: f64, four: f64, five: f64 }

/// Every loop of three and four links is found once, from the one of its nodes
/// with the most links. So a hub costs little.
fn loops(net: &Net, degree: &[u32], seed: u64) -> Loops {
    let n = degree.len();
    let rank = |i: u32| (degree[i as usize] as u64) << 32 | i as u64;
    let mut three = vec![0u32; n];
    let (mut count, mut near) = (vec![0u32; n], vec![u32::MAX; n]);
    let mut met: Vec<u32> = vec![];
    let mut four = 0u64;
    for i in 0..n as u32 {
        let mine = rank(i);
        for &j in net.of(i) { near[j as usize] = i; }
        for &j in net.of(i) {
            let other = rank(j);
            if other > mine { continue; }
            for &k in net.of(j) {
                let third = rank(k);
                if third >= mine { continue; }
                if count[k as usize] == 0 { met.push(k); }
                count[k as usize] += 1;
                if third < other && near[k as usize] == i {
                    for x in [i, j, k] { three[x as usize] += 1; }
                }
            }
        }
        for k in met.drain(..) {
            let c = std::mem::take(&mut count[k as usize]) as u64;
            four += c * (c - 1) / 2;
        }
    }
    let corners = |i: usize| { let d = degree[i] as u64; d * d.saturating_sub(1) / 2 };
    let all: u64 = (0..n).map(corners).sum();
    let (mut parts, mut with) = (0.0, 0u32);
    for i in (0..n).filter(|&i| degree[i] > 1) {
        parts += three[i] as f64 / corners(i) as f64;
        with += 1;
    }
    Loops {
        clustering: three.iter().map(|&t| t as u64).sum::<u64>() as f64 / all.max(1) as f64,
        by_node: parts / with.max(1) as f64,
        four: four as f64,
        five: fives(net, degree, &three, all, WORK + WORK_PER_END * net.to.len() as u64, seed),
    }
}

/// How much work the loops of five links may take: so many looks at a link, and so many more for each end of a link.
const WORK: u64 = 4_000_000;
const WORK_PER_END: u64 = 60;

fn fives(net: &Net, degree: &[u32], three: &[u32], corners: u64, may: u64, seed: u64) -> f64 {
    let n = degree.len();
    let around: Vec<u64> = (0..n as u32).map(|i| net.of(i).iter().map(|&j| degree[j as usize] as u64).sum()).collect();
    let work: u64 = (0..n).map(|i| degree[i] as u64 * around[i]).sum();
    if work <= may {
        // From node u outwards: `ways[v]` ways of two links lead to v. A loop is two such ways whose ends are linked,
        // less those that use a node twice. These can be told from the triangles.
        let (mut ways, mut met, mut twice) = (vec![0u32; n], vec![], 0i64);
        for u in 0..n as u32 {
            for &a in net.of(u) { for &v in net.of(a) {
                if v == u { continue; }
                if ways[v as usize] == 0 { met.push(v); }
                ways[v as usize] += 1;
            } }
            twice += met.iter().map(|&v| ways[v as usize] as u64 * net.of(v).iter().map(|&w| ways[w as usize] as u64).sum::<u64>()).sum::<u64>() as i64;
            let same: i64 = net.of(u).iter().map(|&v| ways[v as usize] as i64 * (degree[v as usize] as i64 - 1) + three[v as usize] as i64).sum();
            twice -= 2 * (same - 3 * three[u as usize] as i64);
            for v in met.drain(..) { ways[v as usize] = 0; }
        }
        return (twice / 10) as f64;
    }
    // A sample of corners a-u-b: how many ways of three links lead from a to b and not through u?
    let mut upto = Vec::with_capacity(n);
    let mut sum = 0u64;
    for &d in degree { sum += d as u64 * (d as u64 - 1) / 2; upto.push(sum); }
    let cost: f64 = (0..n as u32).map(|u| (degree[u as usize] as f64 - 1.0) / 2.0 * net.of(u).iter().map(|&a| around[a as usize] as f64).sum::<f64>()).sum::<f64>() / corners as f64;
    let sample = ((may as f64 / cost.max(1.0)) as u64).clamp(2_000, 400_000);
    let mut near = vec![u64::MAX; n];
    let mut found = 0u64;
    for k in 0..sample {
        let h = mix2(seed, k);
        let pick = ((h as u128 * corners as u128) >> 64) as u64;
        let u = upto.partition_point(|&x| x <= pick) as u32;
        let (h, d) = (mix(h), degree[u as usize]);
        let (x, mut y) = (below(h, d), below(mix(h), d - 1));
        if y >= x { y += 1; }
        let (mut a, mut b) = (net.of(u)[x as usize], net.of(u)[y as usize]);
        if around[a as usize] > around[b as usize] { std::mem::swap(&mut a, &mut b); }
        for &w in net.of(b) { near[w as usize] = k; }
        near[u as usize] = u64::MAX;
        near[a as usize] = u64::MAX;
        for &v in net.of(a) {
            if v != u && v != b { found += net.of(v).iter().filter(|&&w| near[w as usize] == k).count() as u64; }
        }
    }
    found as f64 / sample as f64 * corners as f64 / 5.0
}

/// For every node the largest k so that it stays when all with fewer than k links are taken off, again and again.
pub fn cores(net: &Net, degree: &[u32]) -> Vec<u32> {
    let n = degree.len();
    let most = degree.iter().copied().max().unwrap_or(0) as usize;
    // All nodes in the order of the links they have left; `first[d]` is where those with d begin.
    let mut first = vec![0usize; most + 2];
    for &d in degree { first[d as usize + 1] += 1; }
    for d in 0..=most { first[d + 1] += first[d]; }
    let (mut order, mut place, mut next) = (vec![0u32; n], vec![0usize; n], first.clone());
    for i in 0..n {
        place[i] = next[degree[i] as usize];
        order[place[i]] = i as u32;
        next[degree[i] as usize] += 1;
    }
    let mut left = degree.to_vec();
    for k in 0..n {
        let i = order[k];
        for &j in net.of(i) {
            let j = j as usize;
            if left[j] <= left[i as usize] { continue; }
            // It changes places with the first of its row, and the row begins one later.
            let d = left[j] as usize;
            let (from, to) = (place[j], first[d].max(k + 1));
            let other = order[to];
            order.swap(from, to);
            place[other as usize] = from;
            place[j] = to;
            first[d] = to + 1;
            left[j] -= 1;
        }
    }
    left
}

struct Ways { mean: f64, spread: f64, longest: u32, most: u32, dimension: f64 }

/// How far everybody is from `root`; `queue` holds them in that order. Returns how many stand at each distance.
fn outwards(net: &Net, root: u32, far: &mut [u32], queue: &mut Vec<u32>) -> Vec<u32> {
    far.fill(u32::MAX);
    queue.clear();
    queue.push(root);
    far[root as usize] = 0;
    let (mut shells, mut from) = (vec![], 0);
    while from < queue.len() {
        let end = queue.len();
        shells.push((end - from) as u32);
        for k in from..end {
            for &j in net.of(queue[k]) {
                if far[j as usize] == u32::MAX {
                    far[j as usize] = shells.len() as u32;
                    queue.push(j);
                }
            }
        }
        from = end;
    }
    shells
}

fn ways(net: &Net, degree: &[u32], seed: u64) -> Ways {
    let n = net.len();
    if n < 2 { return Ways { mean: 0.0, spread: 0.0, longest: 0, most: 0, dimension: 0.0 }; }
    let ends = net.to.len();
    let sample = (3_000_000 / ends).clamp(16, 64).min(n);
    let (mut far, mut queue) = (vec![0u32; n], Vec::with_capacity(n));
    // Nobody's farthest way is longer than `most` or shorter than `least`: each walk narrows this for everybody.
    let (mut most, mut least) = (vec![u32::MAX; n], vec![0u32; n]);
    let mut longest = 0;
    let mut narrow = |far: &[u32], end: u32| {
        longest = longest.max(end);
        // Everybody is at most `end` plus their own way to this root away from anyone.
        for ((m, l), &d) in most.iter_mut().zip(&mut least).zip(far) {
            *m = (*m).min(end + d);
            *l = (*l).max(d).max(end - d);
        }
        // Whoever cannot be farther than what was found is of no more use. The next to ask: who may be farthest, and who is in the middle.
        let (mut top, mut wide, mut central) = (0, None, None);
        for i in 0..n {
            top = top.max(most[i]);
            if most[i] <= longest || most[i] == least[i] { continue; }
            let few = std::cmp::Reverse(degree[i]);
            if wide.is_none_or(|(m, f, _)| (std::cmp::Reverse(most[i]), few) < (m, f)) { wide = Some((std::cmp::Reverse(most[i]), few, i as u32)); }
            if central.is_none_or(|(l, f, _)| (least[i], few) < (l, f)) { central = Some((least[i], few, i as u32)); }
        }
        (longest, top.max(longest), wide.map(|x| x.2), central.map(|x| x.2))
    };
    // A sample without anybody twice: a few steps of dealing cards.
    let mut cards = std::collections::BTreeMap::new();
    let (mut sum, mut squares) = (0u64, 0u64);
    let mut room: Vec<u64> = vec![];
    let mut state = (0, 0, None, None);
    for k in 0..sample as u32 {
        let pick = k + below(mix2(seed, k as u64), n as u32 - k);
        let root = *cards.get(&pick).unwrap_or(&pick);
        let top = *cards.get(&k).unwrap_or(&k);
        cards.insert(pick, top);
        let shells = outwards(net, root, &mut far, &mut queue);
        if room.len() < shells.len() { room.resize(shells.len(), 0); }
        for (d, &c) in shells.iter().enumerate() {
            let (d, c) = (d as u64, c as u64);
            sum += d * c;
            squares += d * d * c;
            room[d as usize] += c;
        }
        state = narrow(&far, shells.len() as u32 - 1);
    }
    let pairs = sample as f64 * (n - 1) as f64;
    let mean = sum as f64 / pairs;
    let spread = (squares as f64 / pairs - mean * mean).max(0.0).sqrt() / mean;
    // More walks, as many as are quick, until the longest way is certain.
    let mut gap = (state.1.saturating_sub(state.0), 0);
    for k in 0..(2_500_000 / ends).clamp(24, 256) {
        let (found, top, wide, central) = state;
        // In a closed grid nobody is in the middle, and the limits hardly come closer: then it is given up.
        if top - found < gap.0 { gap = (top - found, k); }
        if found == top || k >= gap.1 + 32 { break; }
        let Some(root) = (if k % 2 == 0 { wide } else { central }) else { break };
        let shells = outwards(net, root, &mut far, &mut queue);
        state = narrow(&far, shells.len() as u32 - 1);
    }
    let shells: Vec<f64> = room.iter().map(|&r| r as f64 / sample as f64).collect();
    Ways { mean, spread, longest: state.0, most: state.1.max(state.0), dimension: room_dimension(&shells, n as f64) }
}

/// The dimension from the mean number of nodes at each distance.
///
/// In d dimensions a ball of radius r holds about (r + 1/2)^d nodes, since a node
/// itself takes up room. The dimension at r is how fast that grows, and in a grid
/// it reads d (d - 1) / 4 / (r + 1/2)^2 too low, which is put right. Balls are
/// used while they hold at most a sixth of all nodes: up to there a closed grid
/// of three dimensions does not meet itself. Of these the larger half counts.
fn room_dimension(shells: &[f64], n: f64) -> f64 {
    let mut ball = vec![];
    let mut sum = 0.0;
    for s in shells { sum += s; ball.push(sum); }
    let end = (1..shells.len().saturating_sub(1)).take_while(|&r| ball[r] <= n / 6.0).last().unwrap_or(0);
    if end < 2 {
        // No room to look at: from a node alone to the first ball that holds a sixth of everybody.
        let r = (1..ball.len()).find(|&r| ball[r] > n / 6.0).unwrap_or(1);
        return (ln(ball[r]) / ln(2.0 * r as f64 + 1.0)).max(0.1);
    }
    let from = end.div_ceil(2).max(2);
    let mut out = 0.0;
    for r in from..=end {
        let x = r as f64 + 0.5;
        let d = x * (shells[r] + shells[r + 1]) / 2.0 / ball[r];
        out += d + d * (d - 1.0).max(0.0) / 4.0 / (x * x);
    }
    (out / (end - from + 1) as f64).max(0.1)
}

/// One step of a random walker that rests half the time, for `W` crowds at once. `half[i]` is 1 / sqrt(links of i).
fn stride<const W: usize>(net: &Net, half: &[f32], now: &[[f32; W]], paid: &mut [[f32; W]], next: &mut [[f32; W]]) {
    for ((p, x), h) in paid.iter_mut().zip(now).zip(half) { for w in 0..W { p[w] = x[w] * h; } }
    for (i, out) in next.iter_mut().enumerate() {
        let mut sum = [0f32; W];
        for &j in net.of(i as u32) { let p = &paid[j as usize]; for w in 0..W { sum[w] += p[w]; } }
        for w in 0..W { out[w] = 0.5 * now[i][w] + 0.5 * half[i] * sum[w]; }
    }
}

/// Large networks need fewer crowds: each already starts everywhere at once.
fn walkers(net: &Net, degree: &[u32], seed: u64) -> f64 {
    match degree.len() {
        0..=2_000 => walk::<32>(net, degree, seed),
        0..=20_000 => walk::<8>(net, degree, seed),
        0..=200_000 => walk::<4>(net, degree, seed),
        _ => walk::<2>(net, degree, seed),
    }
}

/// The dimension by a random walker: after t steps it is back with a chance like t^(-d/2).
///
/// The mean of this chance over all nodes is found without following anybody:
/// give every node +1 or -1 by chance, let that spread for t/2 steps, and add up
/// the squares. The window ends at 256 steps, or earlier where the chance has
/// fallen to 4 / n: there the walker begins to know the whole network. It begins
/// at an eighth of that, because the first steps only see how rough the network is.
fn walk<const W: usize>(net: &Net, degree: &[u32], seed: u64) -> f64 {
    const HALF: usize = 128;
    let n = net.len();
    if n < 2 { return 0.1; }
    let half: Vec<f32> = degree.iter().map(|&d| 1.0 / (d as f32).sqrt()).collect();
    let mut now: Vec<[f32; W]> = (0..n).map(|i| { let h = mix2(seed, i as u64); std::array::from_fn(|w| if h >> w & 1 == 1 { 1.0 } else { -1.0 }) }).collect();
    let (mut next, mut paid) = (now.clone(), now.clone());
    let product = |a: &[[f32; W]], b: &[[f32; W]]| -> f64 {
        // Added up in short rows, which is quicker and as exact.
        let rows = a.chunks(64).zip(b.chunks(64)).map(|(a, b)| {
            let mut s = [0f32; W];
            for (x, y) in a.iter().zip(b) { for w in 0..W { s[w] += x[w] * y[w]; } }
            s.iter().map(|&x| x as f64).sum::<f64>()
        });
        rows.sum::<f64>() / (W * n) as f64
    };
    let floor = 4.0 / n as f64;
    let mut home = vec![1.0];
    for _ in 0..HALF {
        stride(net, &half, &now, &mut paid, &mut next);
        home.push(product(&now, &next));
        std::mem::swap(&mut now, &mut next);
        home.push(product(&now, &now));
        if home[home.len() - 1] < floor { break; }
    }
    let end = (1..home.len()).take_while(|&t| home[t] >= floor).last().unwrap_or(1).max(2);
    let from = (end / 8).max(1);
    // Each doubling of time counts as much as the next.
    let mut points: Vec<(f64, f64)> = vec![];
    let (mut t, mut last) = (from as f64, 0);
    while t < end as f64 + 0.5 {
        let k = (t + 0.5) as usize;
        if k != last && k <= end { points.push((ln(k as f64), ln(home[k].max(1e-12)))); last = k; }
        t *= 1.09;
    }
    if last != end { points.push((ln(end as f64), ln(home[end].max(1e-12)))); }
    (-2.0 * slope(&points)).max(0.1)
}

/// A network whose links have a weight: groups of nodes and the links between them.
struct Heavy { net: Net, weight: Vec<u32>, inside: Vec<u64> }

/// Groups within groups: every node joins the neighbours it has most links with,
/// then every group does the same, until nobody gains by moving (the way of Louvain).
struct Groups { levels: Vec<Heavy>, group: Vec<Vec<u32>>, strength: f64 }

impl Groups {
    fn of(net: &Net, seed: u64) -> Groups {
        let mut out = Groups { levels: vec![], group: vec![], strength: 0.0 };
        let ends = net.to.len() as i64;
        if ends == 0 { return out; }
        let mut h = Heavy { net: net.clone(), weight: vec![1; net.to.len()], inside: vec![0; net.len()] };
        loop {
            let (group, count) = h.join(ends, mix2(seed, out.levels.len() as u64));
            if count == h.net.len() || out.levels.len() == 20 { break; }
            let next = h.merged(&group, count);
            out.levels.push(std::mem::replace(&mut h, next));
            out.group.push(group);
        }
        // `inside` counts both ends of a link.
        out.strength = (0..h.net.len()).map(|i| {
            let all = h.ends(i) as f64 / ends as f64;
            h.inside[i] as f64 / ends as f64 - all * all
        }).sum();
        out.levels.push(h);
        out
    }
}

impl Heavy {
    fn row(&self, i: usize) -> std::ops::Range<usize> { self.net.at[i] as usize..self.net.at[i + 1] as usize }
    fn ends(&self, i: usize) -> u64 { self.inside[i] + self.weight[self.row(i)].iter().map(|&w| w as u64).sum::<u64>() }

    /// Everybody in the order of chance moves to the group where it gains most, some rounds long.
    fn join(&self, ends: i64, seed: u64) -> (Vec<u32>, usize) {
        let n = self.net.len();
        // Chance only within rows of a thousand: nodes with near numbers stand near in the network, and that is much quicker.
        let mut order: Vec<u32> = (0..n as u32).collect();
        for (row, x) in order.chunks_mut(1024).enumerate() {
            for i in (1..x.len()).rev() { x.swap(i, below(mix2(seed, (row * 1024 + i) as u64), i as u32 + 1) as usize); }
        }
        let mine: Vec<i64> = (0..n).map(|i| self.ends(i) as i64).collect();
        let (mut group, mut held) = ((0..n as u32).collect::<Vec<_>>(), mine.clone());
        let (mut to, mut met) = (vec![0i64; n], vec![]);
        for _ in 0..12 {
            let mut moved = 0;
            for &i in &order {
                let u = i as usize;
                let from = group[u];
                for e in self.row(u) {
                    let g = group[self.net.to[e] as usize];
                    if to[g as usize] == 0 { met.push(g); }
                    to[g as usize] += self.weight[e] as i64;
                }
                held[from as usize] -= mine[u];
                let gain = |g: u32| to[g as usize] * ends - mine[u] * held[g as usize];
                let (mut best, mut most) = (from, gain(from));
                for &g in &met { let x = gain(g); if x > most { (best, most) = (g, x); } }
                held[best as usize] += mine[u];
                for g in met.drain(..) { to[g as usize] = 0; }
                if best != from { group[u] = best; moved += 1; }
            }
            if moved * 100 <= n { break; }
        }
        let mut name = vec![u32::MAX; n];
        let mut count = 0;
        for g in &mut group {
            let x = &mut name[*g as usize];
            if *x == u32::MAX { *x = count; count += 1; }
            *g = *x;
        }
        (group, count as usize)
    }

    fn merged(&self, group: &[u32], count: usize) -> Heavy {
        // Who is in each group, one group after another.
        let mut first = vec![0usize; count + 1];
        for &g in group { first[g as usize + 1] += 1; }
        for g in 0..count { first[g + 1] += first[g]; }
        let (mut who, mut next) = (vec![0u32; group.len()], first.clone());
        for (i, &g) in group.iter().enumerate() { who[next[g as usize]] = i as u32; next[g as usize] += 1; }
        let mut out = Heavy { net: Net { at: vec![0], to: vec![] }, weight: vec![], inside: vec![0; count] };
        let mut sum = vec![0u32; count];
        for g in 0..count {
            let from = out.net.to.len();
            for &i in &who[first[g]..first[g + 1]] {
                out.inside[g] += self.inside[i as usize];
                for e in self.row(i as usize) {
                    let to = group[self.net.to[e] as usize];
                    if to as usize == g { out.inside[g] += self.weight[e] as u64; continue; }
                    if sum[to as usize] == 0 { out.net.to.push(to); }
                    sum[to as usize] += self.weight[e];
                }
            }
            for &to in &out.net.to[from..] { out.weight.push(std::mem::take(&mut sum[to as usize])); }
            out.net.at.push(out.net.to.len() as u32);
        }
        out
    }

    /// Every value moves to the mean of its neighbours, `rounds` times, by half. What is left are the slowest waves.
    fn smooth(&self, x: &mut Vec<[f32; WAVES]>, rounds: usize) {
        let n = self.net.len();
        let ends: Vec<f32> = (0..n).map(|i| self.ends(i) as f32).collect();
        let mut next = x.clone();
        for round in 0..rounds {
            for i in 0..n {
                let mut sum = [0f32; WAVES];
                for e in self.row(i) { let (y, v) = (&x[self.net.to[e] as usize], self.weight[e] as f32); for w in 0..WAVES { sum[w] += v * y[w]; } }
                for w in 0..WAVES { next[i][w] = 0.5 * x[i][w] + 0.5 * (sum[w] + self.inside[i] as f32 * x[i][w]) / ends[i]; }
            }
            std::mem::swap(x, &mut next);
            if round % 16 == 15 || round + 1 == rounds { self.level(x, &ends); }
        }
    }

    /// Takes away what is the same for everybody, and makes the values as large as before.
    fn level(&self, x: &mut [[f32; WAVES]], ends: &[f32]) {
        for w in 0..WAVES {
            let (mut sum, mut all) = (0f64, 0f64);
            for (v, &e) in x.iter().zip(ends) { sum += v[w] as f64 * e as f64; all += e as f64; }
            let mean = (sum / all) as f32;
            let top = x.iter().fold(0f32, |m, v| m.max((v[w] - mean).abs())).max(1e-20);
            for v in x.iter_mut() { v[w] = (v[w] - mean) / top; }
        }
    }
}

/// So many slow waves are tried for the waist.
const WAVES: usize = 4;

/// The fewest links found between two parts of which none is smaller than a quarter.
///
/// The slowest waves of the network swing from one far end to the other. They
/// are found among the groups of groups first and then made finer, level by
/// level. Everybody is put in the order of such a wave, or of the distance from
/// one far end, and each place in this order is a cut. At last single nodes change sides where that saves links.
fn waist(net: &Net, g: &Groups, seed: u64) -> u64 {
    let n = net.len();
    if n < 2 { return 0; }
    if n >= 4 && weakest(net).1 >= 0.25 { return 1; }
    let start = g.levels.iter().rposition(|l| l.net.len() >= 12).unwrap_or(0);
    let mut x: Vec<[f32; WAVES]> = (0..g.levels[start].net.len() as u64).map(|i| std::array::from_fn(|w| (mix2(mix2(seed, w as u64), i) >> 40) as f32 / (1u64 << 24) as f32 - 0.5)).collect();
    g.levels[start].smooth(&mut x, if start > 0 { (4_000_000 / g.levels[start].net.to.len().max(1)).clamp(32, 400) } else { 64 });
    for k in (0..start).rev() {
        x = g.group[k].iter().map(|&b| x[b as usize]).collect();
        g.levels[k].smooth(&mut x, if k > 0 { 24 } else { 12 });
    }
    let (low, high) = (n.div_ceil(4), n - n.div_ceil(4));
    let mut best = (u64::MAX, vec![]);
    let (mut order, mut place) = ((0..n as u32).collect::<Vec<_>>(), vec![0u32; n]);
    for w in 0..=WAVES {
        if w < WAVES {
            order.sort_unstable_by(|&a, &b| x[a as usize][w].total_cmp(&x[b as usize][w]).then(a.cmp(&b)));
        } else {
            // Nodes are numbered from node 0 outwards, so the last one is a far end.
            outwards(net, n as u32 - 1, &mut place, &mut order);
        }
        for (k, &i) in order.iter().enumerate() { place[i as usize] = k as u32; }
        let (mut over, mut least, mut at) = (0i64, i64::MAX, 0);
        for (k, &i) in order.iter().enumerate() {
            let before = net.of(i).iter().filter(|&&j| place[j as usize] < k as u32).count() as i64;
            over += net.degree(i) as i64 - 2 * before;
            if (low..=high).contains(&(k + 1)) && over < least { (least, at) = (over, k as u32); }
        }
        let mut side: Vec<bool> = place.iter().map(|&p| p <= at).collect();
        let mut size = at as usize + 1;
        for _ in 0..8 {
            let mut saved = 0;
            for i in 0..n {
                let (here, d) = (side[i], net.degree(i as u32) as i64);
                let gain = 2 * net.of(i as u32).iter().filter(|&&j| side[j as usize] != here).count() as i64 - d;
                let after = if here { size - 1 } else { size + 1 };
                if gain > 0 && (low..=high).contains(&after) { side[i] = !here; size = after; saved += gain; }
            }
            least -= saved;
            if saved == 0 { break; }
        }
        if (least as u64) < best.0 { best = (least as u64, side); }
    }
    best.0
}

/// How far two shapes are apart, and what each number adds to it: the parts add up to the whole.
///
/// Each number is put on its scale, and the difference is divided by its `unit`,
/// the difference that is usual between networks of different kinds, and larger
/// for a number that also differs between seeds. In the networks of
/// `lab/shape_scales.py` two kinds lie about 0.5 apart, two networks of one kind
/// 0.02, two worlds 0.3 and two seeds of one world 0.09.
pub fn apart(a: &Reading, b: &Reading) -> (f64, Vec<(String, f64)>) {
    let at = |r: &Reading, name: &str| r.iter().find(|x| x.0 == name).map_or(0.0, |x| x.1);
    let all: f64 = TABLE.iter().filter(|x| x.scale != Told).map(|x| x.weight).sum();
    let parts: Vec<(String, f64)> = TABLE.iter().filter(|x| x.scale != Told).map(|x| {
        let gap = if x.name == "spread" {
            // How far links must be carried along the marks to turn one spread into the other, in doublings.
            let mut carried = 0.0;
            (0..MARKS).map(|k| { let mark = format!("spread_{}", 1u32 << k); carried += at(a, &mark) - at(b, &mark); carried.abs() }).sum()
        } else { on_scale(x, at(a, x.name)) - on_scale(x, at(b, x.name)) };
        (x.name.to_string(), gap.abs() / x.unit * x.weight / all)
    }).collect();
    (parts.iter().map(|p| p.1).sum(), parts)
}

/// One moment of a network that lives: its shape, and how far that is from the moment before. The number of nodes is left out of the
/// distance, so that it says how much a shape changes and not how much a world grows. As the inside of a JSON object, for `moments` in both programs.
pub fn moment(net: &Net, before: &mut Option<Reading>) -> String {
    let now = quick(net, 1);
    let changed = before.as_ref().map_or("null".into(), |b| round(apart(b, &now).1.iter().filter(|p| p.0 != "nodes").map(|p| p.1).sum()).to_string());
    let out = format!("\"changed\":{changed},\"shape\":{}", json(&now));
    *before = Some(now);
    out
}

/// A shape as a place: the sum of all differences between two places is how far `apart` two shapes are.
/// A search compares places, which is quicker, and can take means and differences of them.
/// First every number of the table that is compared, then what `spread` adds, mark by mark.
pub fn place(r: &Reading) -> Vec<f64> {
    let at = |name: &str| r.iter().find(|x| x.0 == name).map_or(0.0, |x| x.1);
    let all: f64 = TABLE.iter().filter(|x| x.scale != Told).map(|x| x.weight).sum();
    let spread = TABLE.iter().find(|x| x.name == "spread").unwrap();
    let mut carried = 0.0;
    TABLE.iter().filter(|x| x.scale != Told && x.name != "spread").map(|x| on_scale(x, at(x.name)) / x.unit * x.weight / all)
        .chain((0..MARKS).map(|k| { carried += at(&format!("spread_{}", 1u32 << k)); carried / spread.unit * spread.weight / all })).collect()
}

fn on_scale(x: &Name, v: f64) -> f64 {
    match x.scale { Times(add) => ln((v + add).max(1e-9)), _ => v }
}

/// The six numbers that must stand still, and how much each may always move: a tenth of nearly nothing is nothing.
pub const STEADY: [(&str, f64); 6] = [("nodes", 1.0), ("links", 0.02), ("core_2", 0.02), ("way", 0.05), ("dimension", 0.05), ("clustering", 0.01)];

/// Since which age a network keeps its shape: the age itself, and the same for each of the six numbers alone.
#[derive(Clone, Debug, PartialEq)]
pub struct Settled { pub since: Option<u64>, pub each: Vec<(&'static str, Option<u64>)> }

/// `history` holds the shape at growing ages, each twice the one before. A number
/// is settled since the first age from which on, to the end, no two of its values
/// differ by more than a tenth of the larger. The end must be at least two
/// doublings later. A slow drift over many doublings so counts as not settled.
pub fn settled(history: &[(u64, Reading)]) -> Settled {
    let each: Vec<_> = STEADY.iter().map(|&(name, little)| {
        let (mut low, mut high, mut first) = (f64::INFINITY, f64::NEG_INFINITY, None);
        for (age, r) in history.iter().rev() {
            let Some(v) = r.iter().find(|x| x.0 == name).map(|x| x.1) else { break };
            (low, high) = (low.min(v), high.max(v));
            if high - low > (0.1 * high.abs().max(low.abs())).max(little) + 1e-12 { break; }
            first = Some(*age);
        }
        let end = history.last().map_or(0, |x| x.0);
        (name, first.filter(|&age| end >= 4 * age.max(1)))
    }).collect();
    // All are settled since the last of them is.
    let since = each.iter().map(|x| x.1).collect::<Option<Vec<u64>>>().and_then(|v| v.into_iter().max());
    Settled { since, each }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::known;

    fn at(r: &Reading, name: &str) -> f64 { r.iter().find(|x| x.0 == name).unwrap_or_else(|| panic!("{name}")).1 }

    /// A closed grid of any dimension.
    fn grid(side: u32, d: u32) -> Net {
        let n = side.pow(d);
        let mut e = vec![];
        for i in 0..n { for axis in 0..d {
            let one = side.pow(axis);
            let here = i / one % side;
            e.push((i, i - here * one + (here + 1) % side * one));
        } }
        Net::from_edges(n as usize, &e)
    }

    /// Everybody has as many links, and otherwise chance: each time two links of a ring of near ones change partners.
    fn regular(n: u32, d: u32, seed: u64) -> Net {
        let e: Vec<_> = (0..n).flat_map(|i| (1..=d / 2).map(move |k| (i, (i + k) % n))).collect();
        Net::from_edges(n as usize, &e).twin(seed)
    }

    fn tree(n: u32, seed: u64) -> Net { Net::from_edges(n as usize, &(1..n).map(|i| (below(mix2(seed, i as u64), i), i)).collect::<Vec<_>>()) }

    fn clique(n: u32) -> Net { Net::from_edges(n as usize, &(0..n).flat_map(|a| (a + 1..n).map(move |b| (a, b))).collect::<Vec<_>>()) }

    /// Points by chance in a closed box, linked with all that are near, `links` for each on average.
    fn scattered(n: u32, d: usize, links: f64, seed: u64) -> Net {
        let ball = [2.0, 3.14159265, 4.18879020][d - 1];
        let near = (2.0 * links / n as f64 / ball).powf(1.0 / d as f64);
        let cells = ((1.0 / near) as usize).max(1);
        let x: Vec<Vec<f64>> = (0..n as u64).map(|i| (0..d as u64).map(|k| (mix2(mix2(seed, k), i) >> 11) as f64 / (1u64 << 53) as f64).collect()).collect();
        let cell = |p: &[f64]| p.iter().map(|&v| (v * cells as f64) as usize).collect::<Vec<_>>();
        let mut held = std::collections::HashMap::<Vec<usize>, Vec<u32>>::new();
        for i in 0..n { held.entry(cell(&x[i as usize])).or_default().push(i); }
        let mut e = vec![];
        for i in 0..n {
            let home = cell(&x[i as usize]);
            for k in 0..3usize.pow(d as u32) {
                let there: Vec<usize> = (0..d).map(|a| (home[a] + cells + k / 3usize.pow(a as u32) % 3 - 1) % cells).collect();
                for &j in held.get(&there).into_iter().flatten() {
                    let far: f64 = (0..d).map(|a| { let g = (x[i as usize][a] - x[j as usize][a]).abs(); g.min(1.0 - g).powi(2) }).sum();
                    if i < j && far < near * near { e.push((i, j)); }
                }
            }
        }
        e.sort_unstable();
        e.dedup();
        Net::from_edges(n as usize, &e)
    }

    fn renamed(net: &Net, seed: u64) -> Net {
        let n = net.len();
        let mut order: Vec<u32> = (0..n as u32).collect();
        order.sort_unstable_by_key(|&i| mix2(seed, i as u64));
        let mut name = vec![0; n];
        for (k, &i) in order.iter().enumerate() { name[i as usize] = k as u32; }
        let mut e: Vec<_> = net.edges().iter().map(|&(a, b)| (name[a as usize], name[b as usize])).collect();
        e.sort_unstable_by_key(|&(a, b)| mix2(seed ^ 1, (a as u64) << 32 | b as u64));
        Net::from_edges(n, &e)
    }

    /// Every kind of network that the tests compare, with some thousand nodes.
    fn kinds(seed: u64) -> Vec<(&'static str, Net)> {
        vec![("line", grid(4000, 1)), ("grid 2", grid(63, 2)), ("grid 3", grid(16, 3)), ("regular 4", regular(4000, 4, seed)), ("regular 6", regular(4000, 6, seed)),
             ("random", known::random(4096, 8192, seed)), ("hubs", known::hubs(4096, seed)), ("holes", known::holes(6, false, seed)), ("regions", known::holes(6, true, seed)),
             ("nested", known::nested(6)), ("torn", known::torn(6, 600, seed)), ("tree", tree(4000, seed)),
             ("scattered 2", scattered(4000, 2, 4.0, seed)), ("scattered 3", scattered(4000, 3, 5.0, seed))]
    }

    #[test]
    #[ignore = "only shows numbers: cargo test --release show_shapes -- --ignored --nocapture"]
    fn show_shapes() {
        let mut all = vec![];
        for (n, d) in [(1000, 1), (100_000, 1), (32, 2), (100, 2), (316, 2), (10, 3), (22, 3), (46, 3), (6, 4), (10, 4)] { all.push((format!("grid {d}, side {n}"), grid(n, d))); }
        for n in [1000, 10_000, 100_000] { for d in 1..4 { all.push((format!("scattered {d}, {n}"), scattered(n, d, [6.0, 4.0, 5.0][d - 1], 1))); } }
        for n in [1000, 10_000, 100_000] { all.push((format!("regular 4, {n}"), regular(n, 4, 1))); all.push((format!("tree {n}"), tree(n, 1))); }
        for (name, net) in kinds(1) { all.push((name.into(), net)); }
        all.push(("clique".into(), clique(50)));
        for (name, net) in all {
            let r = quick(&net, 1);
            println!("{name:<22}{}", ["clustering", "loops_4", "loops_5", "core_3", "way", "longest", "longest_most", "dimension", "dimension_walk", "waist", "communities"].iter().map(|k| format!(" {k} {:.3}", at(&r, k))).collect::<String>());
        }
    }

    #[test]
    #[ignore = "only shows times: cargo test --release show_speed -- --ignored --nocapture"]
    fn show_speed() {
        // The time this thread was really at work, whatever else the laptop does (Linux only).
        let clock = || std::fs::read_to_string("/proc/thread-self/schedstat").unwrap().split(' ').next().unwrap().parse::<f64>().unwrap() / 1e6;
        for n in [5_000u32, 100_000, 1_000_000] {
            let side = |d: f64| (n as f64).powf(1.0 / d).round() as u32;
            for (name, net) in [("grid 2", grid(side(2.0), 2)), ("grid 3", grid(side(3.0), 3)), ("scattered 3", scattered(n, 3, 5.0, 1)), ("random", known::random(n, 2 * n as usize, 1)), ("hubs", known::hubs(n, 1)), ("tree", tree(n, 1))] {
                let net = renamed(&net, 5);
                let start = clock();
                let (piece, ..) = tidy(&net);
                let degree: Vec<u32> = (0..piece.len() as u32).map(|i| piece.degree(i) as u32).collect();
                let mut took = vec![clock() - start];
                links(&piece, &degree); took.push(clock() - start);
                loops(&piece, &degree, 1); took.push(clock() - start);
                cores(&piece, &degree); took.push(clock() - start);
                ways(&piece, &degree, 1); took.push(clock() - start);
                walkers(&piece, &degree, 1); took.push(clock() - start);
                let g = Groups::of(&piece, 1); took.push(clock() - start);
                waist(&piece, &g, 1); took.push(clock() - start);
                let ms = took;
                println!("{n:>8} {name:<12} {:>8.1} ms: tidy {:.1}{}", ms[7], ms[0], ["links", "loops", "cores", "ways", "walk", "groups", "waist"].iter().enumerate().map(|(k, x)| format!(", {x} {:.1}", ms[k + 1] - ms[k])).collect::<String>());
            }
        }
    }

    fn close(a: f64, b: f64, by: f64, what: &str) { assert!((a - b).abs() <= by, "{what}: {a} is not {b} within {by}"); }

    #[test]
    fn grids_read_right_at_every_size() {
        for (d, sides) in [(1, vec![1000, 10_000, 100_000]), (2, vec![32, 100, 316]), (3, vec![10, 22, 46])] {
            for side in sides {
                let (r, name) = (quick(&renamed(&grid(side, d), 3), 1), format!("{d} dimensions, side {side}"));
                close(at(&r, "links"), d as f64, 1e-9, &name);
                close(at(&r, "dimension"), d as f64, 0.03, &name);
                close(at(&r, "dimension_walk"), d as f64, 0.25, &name);
                // The mean way to all others, itself left out.
                let n = (side as f64).powi(d as i32);
                let one = if side % 2 == 0 { side as f64 / 4.0 } else { (side as f64 - 1.0 / side as f64) / 4.0 };
                close(at(&r, "way"), one * d as f64 * n / (n - 1.0), 1e-6 * n, &name);
                close(at(&r, "longest"), (side / 2 * d) as f64, 0.0, &name);
                assert!(at(&r, "longest_most") >= at(&r, "longest"));
                close(at(&r, "loops_4"), [0.0, 1.0, 3.0][d as usize - 1], 1e-9, &name);
                assert_eq!((at(&r, "loops_5"), at(&r, "clustering"), at(&r, "uneven"), at(&r, "alike")), (0.0, 0.0, 0.0, 0.0));
                // The narrowest cut goes straight across, twice, since the grid is closed. What is found may be somewhat wider.
                let narrow = 2.0 * (side as f64).powi(d as i32 - 1);
                assert!((narrow..=1.5 * narrow).contains(&at(&r, "waist")), "{name}: {}", at(&r, "waist"));
            }
        }
    }

    #[test]
    fn regular_networks_trees_and_cliques() {
        for d in [4, 6] {
            let r = quick(&regular(10_000, d, 2), 1);
            assert_eq!((at(&r, "links"), at(&r, "core_deepest"), at(&r, "uneven"), at(&r, "alike")), (d as f64 / 2.0, d as f64, 0.0, 0.0));
            // By chance there are (d - 1)^k / 2k loops of k links in the whole network.
            let few = |k: i32| (d as f64 - 1.0).powi(k) / 2.0 / k as f64;
            close(at(&r, "loops_4") * 1e4, few(4), 4.0 * few(4).sqrt() + 1.0, "loops of four");
            close(at(&r, "loops_5") * 1e4, few(5), 4.0 * few(5).sqrt() + 1.0, "loops of five");
            assert!(at(&r, "dimension") > 5.0 && at(&r, "dimension_walk") > 4.0 && at(&r, "waist_power") > 0.8);
        }
        let r = quick(&tree(10_000, 2), 1);
        assert_eq!((at(&r, "core_2"), at(&r, "core_deepest"), at(&r, "loops_4"), at(&r, "loops_5"), at(&r, "waist")), (0.0, 1.0, 0.0, 0.0, 1.0));
        assert!(at(&r, "dimension") > 3.0 && at(&r, "dimension_walk") < 2.0);
        let r = quick(&clique(12), 1);
        assert_eq!((at(&r, "clustering"), at(&r, "clustering_node"), at(&r, "way"), at(&r, "longest"), at(&r, "longest_exact"), at(&r, "core_deepest")), (1.0, 1.0, 1.0, 1.0, 1.0, 11.0));
        // Any 4 of 12 make 3 loops, any 5 make 12. Cut off: 3 of 12, each with 9 links across.
        assert_eq!((at(&r, "loops_4"), at(&r, "loops_5"), at(&r, "waist")), (495.0 * 3.0 / 12.0, 792.0 * 12.0 / 12.0, 27.0));
        // Two cliques that hang on one link.
        let mut e = clique(20).edges();
        e.extend(clique(20).edges().iter().map(|&(a, b)| (a + 20, b + 20)));
        e.push((0, 20));
        let r = quick(&Net::from_edges(40, &e), 1);
        assert_eq!(at(&r, "waist"), 1.0);
        close(at(&r, "communities"), 380.0 / 381.0 - 0.5, 1e-8, "two groups");
    }

    /// Networks too small for most questions get an answer all the same, always the same numbers, and never one that is no number.
    #[test]
    fn tiny_and_broken_networks() {
        let names: Vec<String> = quick(&grid(5, 2), 1).into_iter().map(|x| x.0).collect();
        assert_eq!(names.len(), TABLE.len() - 1 + MARKS);
        for (n, e) in [(0, vec![]), (1, vec![]), (2, vec![(0, 1)]), (3, vec![]), (3, vec![(0, 1), (1, 2)]), (4, vec![(0, 1), (0, 2), (0, 3)]), (9, vec![(0, 1), (1, 2), (2, 0), (4, 5)])] {
            let r = quick(&Net::from_edges(n, &e), 1);
            assert_eq!(r.iter().map(|x| x.0.clone()).collect::<Vec<_>>(), names);
            assert!(r.iter().all(|x| x.1.is_finite()), "{n} {e:?} {r:?}");
        }
        let r = quick(&Net::from_edges(9, &[(0, 1), (1, 2), (2, 0), (4, 5)]), 1);
        assert_eq!((at(&r, "nodes"), at(&r, "pieces"), at(&r, "core_2"), at(&r, "clustering")), (9.0, 6.0, 1.0, 1.0));
        close(at(&r, "alone"), 4.0 / 9.0, 1e-8, "alone");
        close(at(&r, "largest"), 3.0 / 9.0, 1e-8, "largest");
        // A link given twice, or from a node to itself, does not count.
        assert_eq!(quick(&Net::from_edges(3, &[(0, 1), (1, 0), (1, 2), (2, 2)]), 1), quick(&Net::from_edges(3, &[(0, 1), (1, 2)]), 1));
    }

    /// Loops, cores and ways of small networks, counted in the plainest way.
    #[test]
    fn small_networks_by_brute_force() {
        for seed in 0..60u64 {
            let n = 14 + below(mix2(seed, 1), 8) as usize;
            let chance = 100 + below(mix2(seed, 2), 400) as u64;
            let mut e: Vec<(u32, u32)> = (1..n as u32).map(|i| (below(mix2(seed, 100 + i as u64), i), i)).collect();
            for a in 0..n as u32 { for b in a + 1..n as u32 {
                if mix2(mix2(seed, 3), (a as u64) << 8 | b as u64) % 1000 < chance && !e.contains(&(a, b)) { e.push((a, b)); }
            } }
            let net = Net::from_edges(n, &e);
            let r = quick(&net, seed);
            let near = |a: usize, b: usize| net.of(a as u32).contains(&(b as u32));
            // Every loop is met from each of its nodes, in both directions.
            fn walk(near: &dyn Fn(usize, usize) -> bool, n: usize, path: &mut Vec<usize>, long: usize) -> u64 {
                let last = *path.last().unwrap();
                if path.len() == long { return near(last, path[0]) as u64; }
                (0..n).map(|x| if near(last, x) && !path.contains(&x) { path.push(x); let c = walk(near, n, path, long); path.pop(); c } else { 0 }).sum()
            }
            let loops = |k: usize| (0..n).map(|x| walk(&near, n, &mut vec![x], k)).sum::<u64>() as f64 / (2 * k) as f64;
            close(at(&r, "loops_4") * n as f64, loops(4), 1e-5, "loops of four");
            close(at(&r, "loops_5") * n as f64, loops(5), 1e-5, "loops of five");
            let corners: f64 = (0..n as u32).map(|i| { let d = net.degree(i) as f64; d * (d - 1.0) / 2.0 }).sum();
            close(at(&r, "clustering") * corners, 3.0 * loops(3), 1e-5, "triangles");
            let mut far = vec![vec![99usize; n]; n];
            for a in 0..n { for b in 0..n { if a == b { far[a][b] = 0 } else if near(a, b) { far[a][b] = 1 } } }
            for k in 0..n { for a in 0..n { for b in 0..n { far[a][b] = far[a][b].min(far[a][k] + far[k][b]); } } }
            assert_eq!((at(&r, "longest"), at(&r, "longest_exact")), (*far.iter().flatten().max().unwrap() as f64, 1.0));
            close(at(&r, "way"), far.iter().flatten().sum::<usize>() as f64 / (n * (n - 1)) as f64, 1e-7, "way");
            let core = |k: usize| {
                let mut on = vec![true; n];
                while let Some(x) = (0..n).find(|&i| on[i] && (0..n).filter(|&j| on[j] && near(i, j)).count() < k) { on[x] = false; }
                on.iter().filter(|&&x| x).count()
            };
            close(at(&r, "core_2") * n as f64, core(2) as f64, 1e-6, "core of 2");
            close(at(&r, "core_3") * n as f64, core(3) as f64, 1e-6, "core of 3");
            assert_eq!(at(&r, "core_deepest") as usize, (1..n).filter(|&k| core(k) > 0).max().unwrap());
            // The narrowest cut of all, by trying each.
            if n <= 16 {
                let least = (0u32..1 << n).filter(|s| (n.div_ceil(4)..=n - n.div_ceil(4)).contains(&(s.count_ones() as usize)))
                    .map(|s| e.iter().filter(|&&(a, b)| (s >> a ^ s >> b) & 1 == 1).count()).min().unwrap() as f64;
                assert!(at(&r, "waist") >= least && at(&r, "waist") <= 1.5 * least + 1.0, "waist {} and {least}", at(&r, "waist"));
            }
        }
    }

    /// Where the longest way is said to be certain, it is so. A sample of corners finds nearly as many loops of five as counting all.
    #[test]
    fn certain_ways_and_sampled_loops() {
        let mut certain = 0;
        for (name, net) in kinds(4) {
            let r = quick(&net, 1);
            let (piece, ..) = tidy(&net);
            let (mut far, mut queue) = (vec![0; piece.len()], vec![]);
            let longest = (0..piece.len() as u32).map(|i| outwards(&piece, i, &mut far, &mut queue).len() - 1).max().unwrap() as f64;
            assert!(at(&r, "longest") <= longest && longest <= at(&r, "longest_most"), "{name}");
            certain += at(&r, "longest_exact") as u32;
            close(at(&r, "longest"), longest, 0.1 * longest, name);
            let degree: Vec<u32> = (0..piece.len() as u32).map(|i| piece.degree(i) as u32).collect();
            let all: u64 = degree.iter().map(|&d| d as u64 * (d as u64 - 1) / 2).sum();
            let three = piece.triangles();
            let (exact, sampled) = (fives(&piece, &degree, &three, all, u64::MAX, 1), fives(&piece, &degree, &three, all, 1, 1));
            if exact > 10_000.0 { close(sampled, exact, 0.25 * exact, name); }
        }
        assert!(certain >= 3, "{certain}");
    }

    /// How far each number may move when the nodes get other numbers: those that are counted fully not at all.
    #[test]
    fn numbering_changes_only_what_is_sampled() {
        const SAMPLED: [(&str, f64); 11] = [("way", 0.03), ("way_spread", 0.06), ("longest", 0.1), ("longest_most", 0.2), ("longest_exact", 1.0), ("dimension", 0.16), ("dimension_walk", 0.1),
                                           ("waist", 0.3), ("waist_power", 0.05), ("communities", 0.02), ("loops_5", 0.05)];
        let mut most = [0f64; SAMPLED.len()];
        for (name, net) in kinds(7) {
            // Two pieces of one size would be told apart by their numbers alone, so only the largest is taken.
            let net = net.largest().0;
            let one = quick(&net, 1);
            for luck in 0..3 {
                // Where there is no space at all the dimension is mostly luck. Where there is one, it holds.
                let other = quick(&renamed(&net, luck), 1);
                if at(&one, "dimension") < 3.5 { close(at(&other, "dimension"), at(&one, "dimension"), 0.12, name); }
                for (a, b) in one.iter().zip(&other) {
                    match SAMPLED.iter().position(|x| x.0 == a.0) {
                        None => close(a.1, b.1, 1e-8 * a.1.abs(), &format!("{name} {}", a.0)),
                        Some(k) => most[k] = most[k].max((a.1 - b.1).abs() / if a.0 == "waist_power" || a.0 == "longest_exact" { 1.0 } else { a.1.max(b.1).max(1e-9) }),
                    }
                }
            }
        }
        for ((name, _), moved) in SAMPLED.iter().zip(most) { println!("{name} moves by at most {moved:.4}"); }
        for ((name, may), moved) in SAMPLED.iter().zip(most) {
            assert!(moved <= *may, "{name} moves by {moved}");
        }
    }

    #[test]
    fn one_kind_lies_closer_than_two() {
        let all: Vec<_> = (1..4).flat_map(kinds).map(|(name, net)| (name, quick(&renamed(&net, 9), 1))).collect();
        let (mut same, mut other) = (0f64, (f64::INFINITY, "", ""));
        for (i, a) in all.iter().enumerate() {
            let mut near = (f64::INFINITY, "");
            for (j, b) in all.iter().enumerate() {
                if i == j { continue; }
                let (d, parts) = apart(&a.1, &b.1);
                close(parts.iter().map(|p| p.1).sum(), d, 1e-12, "the parts");
                close(apart(&b.1, &a.1).0, d, 1e-12, "both ways");
                if d < near.0 { near = (d, b.0); }
                if a.0 == b.0 { same = same.max(d); } else if d < other.0 { other = (d, a.0, b.0); }
            }
            assert_eq!(near.1, a.0, "the nearest to {} is {} at {}", a.0, near.1, near.0);
        }
        println!("one kind at most {same:.3}, two kinds at least {:.3} ({} and {})", other.0, other.1, other.2);
        assert_eq!(apart(&all[0].1, &all[0].1).0, 0.0);
    }

    #[test]
    fn places_lie_as_far_apart_as_shapes() {
        let all: Vec<Reading> = kinds(1).iter().map(|(_, net)| quick(net, 1)).collect();
        for a in &all { for b in &all {
            let gap: f64 = place(a).iter().zip(place(b)).map(|(x, y)| (x - y).abs()).sum();
            close(gap, apart(a, b).0, 1e-9, "a place");
        } }
    }

    #[test]
    fn settled_or_still_moving() {
        let shape = |v: [f64; 6]| -> Reading { STEADY.iter().zip(v).map(|(x, v)| (x.0.to_string(), v)).collect() };
        let still = [1000.0, 2.0, 0.9, 12.0, 2.0, 0.1];
        let with = |k: usize, v: f64| { let mut x = still; x[k] = v; shape(x) };
        let ages = |rs: Vec<Reading>| -> Vec<(u64, Reading)> { rs.into_iter().enumerate().map(|(i, r)| (64 << i, r)).collect() };
        // It grows until step 256 and then stands.
        let h = ages(vec![with(0, 100.0), with(0, 400.0), with(0, 960.0), shape(still), with(0, 1040.0)]);
        assert_eq!(settled(&h).since, Some(256));
        assert_eq!(settled(&h).each[1], ("links", Some(64)));
        // Two doublings are needed.
        assert_eq!(settled(&h[2..4]).since, None);
        assert_eq!(settled(&h[2..]).since, Some(256));
        // A slow drift of 6 in 100 at each look: any two looks agree, the ends of two doublings do not.
        assert_eq!(settled(&ages((0..8).map(|k| with(3, 12.0 * 1.06f64.powi(k))).collect())).since, None);
        // One number that jumps at the end unsettles the whole, and only itself.
        let s = settled(&ages(vec![shape(still), shape(still), shape(still), with(4, 2.6)]));
        assert_eq!((s.since, s.each[4].1, s.each[0].1), (None, None, Some(64)));
        // A tenth of nearly nothing is nothing.
        assert_eq!(settled(&ages(vec![with(5, 0.001), with(5, 0.004), with(5, 0.0)])).since, Some(64));
        assert_eq!(settled(&[]).since, None);
    }
}
