//! Who is linked with whom. All rules but "the closest" are a chance that hangs
//! on the distance alone, `Rule::chance`. From it and from how many points lie
//! at each distance follows how far links must reach for the wished number.

use super::{number::Recipe, plain::{exp, lost, next, part, pow, unit}, tree::{Node, Spot, Tree}};
use crate::rng::{below, ln, mix, mix2};

/// Distances are sorted into drawers by their square: so many for each doubling of it.
const FINE: u32 = 6;
const DRAWERS: usize = 74 << FINE;
const LOWEST: u64 = (1023 - 72) << FINE;
#[inline(always)]
fn drawer(d2: f64) -> usize { ((d2.to_bits() >> (52 - FINE)).saturating_sub(LOWEST) as usize).min(DRAWERS - 1) }
/// The least square of a distance in a drawer.
fn bottom(k: usize) -> f64 { f64::from_bits((k as u64 + LOWEST) << (52 - FINE)) }

/// How many other points lie at each distance from a point, on average.
pub struct Around { pub many: Vec<f64> }

impl Around {
    /// Asks at most `asked` points, spread evenly over the box. Far crowds are only guessed from one of them.
    pub fn new(t: &Tree, asked: usize, seed: u64) -> Around {
        let (n, asked) = (t.len(), asked.min(t.len()));
        let mut many = vec![0.0; DRAWERS];
        for a in 0..asked {
            let i = (a * n + n / 2) / asked;
            let mut h = mix2(seed, i as u64);
            t.look_around(i as u32, || next(&mut h), |d2, w| many[drawer(d2)] += w);
        }
        for v in &mut many { *v /= asked.max(1) as f64; }
        Around { many }
    }

    /// The radius inside which `wish` others lie on average. Where the points of a pattern all have their
    /// neighbours at the same few distances, it goes to one side of these: whatever comes closer to the wish.
    fn radius(&self, wish: f64, pattern: bool) -> f64 {
        let mut sum = 0.0;
        for k in 0..DRAWERS {
            let v = self.many[k];
            if sum + v < wish || v == 0.0 { sum += v; continue; }
            if pattern {
                // One such distance may lie on the border of two drawers.
                let (mut a, mut b) = (k, k);
                while a > 0 && self.many[a - 1] > 0.0 { a -= 1; }
                while b + 2 < DRAWERS && self.many[b + 1] > 0.0 { b += 1; }
                let (less, more) = (self.many[..a].iter().sum::<f64>(), self.many[..=b].iter().sum::<f64>());
                if b - a < 4 {
                    // In the middle of the empty room on that side of them.
                    let (low, high) = if less == 0.0 || more - wish < wish - less { (b + 1, (b + 1..DRAWERS).find(|&j| self.many[j] > 0.0).unwrap_or(b + 1)) }
                        else { ((0..a).rev().find(|&j| self.many[j] > 0.0).map_or(a, |j| j + 1), a) };
                    return (bottom(low) * bottom(high)).sqrt().sqrt();
                }
            }
            let part = (wish - sum) / v;
            return (bottom(k) + part * (bottom(k + 1) - bottom(k))).sqrt();
        }
        2.0
    }
}

/// How a link hangs on the distance. All lengths are measured in the reach, a single number that makes the graph denser or thinner.
pub enum Rule {
    Radius,
    Radii { low: f64, volume: bool, tail: Option<f64>, both: bool, n: f64 },
    Falls { most: f64, fall: Fall },
}
pub enum Fall { Exponential, Bell, Power(f64) }

impl Rule {
    pub fn of(r: &Recipe, n: usize) -> Option<Rule> {
        Some(match r.word("links") {
            "radius" => Rule::Radius,
            "radii" => Rule::Radii { low: r.get("narrow"), volume: r.word("spread") == "volume", tail: (r.word("spread") == "tail").then(|| -1.0 / 3.0 / (r.get("tail") - 1.0)), both: r.word("agree") == "both", n: n as f64 },
            "falls" => Rule::Falls { most: r.get("chance"), fall: match r.word("fall") { "exponential" => Fall::Exponential, "bell" => Fall::Bell, _ => Fall::Power(-r.get("power")) } },
            _ => return None,
        })
    }

    /// Of radii that differ: the one at a place in the row from the smallest (0) to the largest (1).
    fn radius(&self, u: f64) -> f64 {
        let Rule::Radii { low, volume, tail, .. } = self else { return 1.0 };
        match tail {
            Some(power) => pow(1.0 - u, *power),
            None if *volume => pow(low * low * low + (1.0 - low * low * low) * u, 1.0 / 3.0),
            None => low + (1.0 - low) * u,
        }
    }

    /// The chance that two points at this distance are linked.
    pub fn chance(&self, x: f64) -> f64 {
        match self {
            Rule::Radius => (x < 1.0) as u32 as f64,
            Rule::Radii { low, volume, tail, both, n } => {
                let share = match tail {
                    Some(power) => if x <= 1.0 { 0.0 } else { 1.0 - pow(x, 1.0 / power) },
                    None if *volume => { let l = low * low * low; ((x * x * x - l) / (1.0 - l)).clamp(0.0, 1.0) }
                    None => ((x - low) / (1.0 - low)).clamp(0.0, 1.0),
                };
                // Radii are dealt out evenly, not drawn. So one knows how many are too short.
                let short = ((n * share + 0.5) as u64 as f64).min(*n);
                let pairs = |m: f64| m * (m - 1.0).max(0.0) / (n * (n - 1.0));
                if *both { pairs(n - short) } else { 1.0 - pairs(short) }
            }
            Rule::Falls { most, fall } => most * match fall { Fall::Exponential => exp(-x), Fall::Bell => exp(-x * x), Fall::Power(p) => if x <= 1.0 { 1.0 } else { pow(x, *p) } },
        }
    }

    /// The reach with which a point has `wish` links on average.
    fn reach(&self, around: &Around, wish: f64, pattern: bool) -> f64 {
        if let Rule::Radius = self { return around.radius(wish, pattern); }
        let there: Vec<(f64, f64)> = (0..DRAWERS).filter(|&k| around.many[k] > 0.0).map(|k| (((bottom(k) + bottom(k + 1)) / 2.0).sqrt(), around.many[k])).collect();
        let links = |reach: f64| there.iter().map(|&(d, many)| many * self.chance(d / reach)).sum::<f64>();
        let (mut low, mut high) = (1e-7f64, 1e4f64);
        for _ in 0..44 { let middle = (low * high).sqrt(); if links(middle) < wish { low = middle; } else { high = middle; } }
        high
    }
}

/// The links, the reach of the rule, and how far each point reaches by itself, if the rule says so.
pub struct Made { pub links: Vec<(u32, u32)>, pub reach: f64, pub own: Vec<f32> }

pub fn links(r: &Recipe, t: &Tree, around: &Around) -> Made {
    let seed = mix2(r.seed(), 0x6c69_6e6b);
    let pattern = matches!(r.word("points"), "cubic" | "body" | "face");
    let Some(rule) = Rule::of(r, t.len()) else { return closest(r, t, seed) };
    let reach = rule.reach(around, r.get("mean"), pattern);
    match rule {
        Rule::Radii { both, .. } => radii(t, &rule, reach, both, seed),
        _ => { let mut w = Walk::new(t, &rule, reach, seed); let root = t.root(); w.visit(root, root, true); Made { links: w.links, reach, own: vec![] } }
    }
}

/// Every point has a radius of its own. All that are needed are dealt out by chance, so two seeds have the same radii.
fn radii(t: &Tree, rule: &Rule, reach: f64, both: bool, seed: u64) -> Made {
    let n = t.len();
    let mut order: Vec<(u64, u32)> = (0..n).map(|i| (mix2(seed, i as u64), i as u32)).collect();
    order.sort_unstable();
    let mut own = vec![0f64; n];
    for (k, &(_, i)) in order.iter().enumerate() { own[i as usize] = reach * rule.radius((k as f64 + 0.5) / n as f64); }
    let mut links = vec![];
    for i in 0..n as u32 {
        let mine = own[i as usize];
        // Each link is found once: by the larger of the two if one is enough, else by the smaller.
        t.within(t.spots[i as usize], mine * mine, |j, _| { let larger = (own[j as usize], j) > (mine, i); if j != i && larger == both { links.push((i.min(j), i.max(j))); } });
    }
    Made { links, reach, own: own.iter().map(|&r| r as f32).collect() }
}

fn closest(r: &Recipe, t: &Tree, seed: u64) -> Made {
    let n = t.len();
    let (few, many) = if r.word("links") == "closest" { (r.count("closest"), r.count("closest")) } else { (r.count("fewest"), r.count("most")) };
    let (mut at, mut to, mut own, mut best) = (Vec::with_capacity(n + 1), Vec::with_capacity(n * (few + many) / 2), Vec::with_capacity(n), vec![]);
    at.push(0);
    for i in 0..n as u32 {
        let k = few + below(mix2(seed, i as u64), (many - few + 1) as u32) as usize;
        t.closest(i, k.min(n - 1), &mut best);
        to.extend(best.iter().map(|b| b.1));
        own.push(best.last().map_or(0.0, |b| b.0.sqrt()) as f32);
        at.push(to.len());
    }
    let wants = |i: u32, j: u32| to[at[i as usize]..at[i as usize + 1]].contains(&j);
    let both = r.word("agree") == "both";
    let mut links = vec![];
    for i in 0..n as u32 { for &j in &to[at[i as usize]..at[i as usize + 1]] {
        let back = wants(j, i);
        if if both { back && i < j } else { !back || i < j } { links.push((i.min(j), i.max(j))); }
    } }
    Made { links, reach: 0.0, own }
}

/// Goes through all pairs of cells, large ones where they are far apart. Between two cells no chance is higher than at
/// their nearest corners. So one can jump from one possible link to the next and leave out all pairs between them.
struct Walk<'a> {
    t: &'a Tree,
    seed: u64,
    /// For each level and each way in which two cells can lie apart: the highest chance, and what a jump is divided by.
    top: Vec<[(f64, f64); 64]>,
    /// For each drawer of distances the highest and the lowest chance in it. The exact one is seldom needed.
    range: Vec<(f64, f64)>,
    rule: &'a Rule,
    reach: f64,
    links: Vec<(u32, u32)>,
}

impl<'a> Walk<'a> {
    fn new(t: &'a Tree, rule: &'a Rule, reach: f64, seed: u64) -> Walk<'a> {
        let at = |d2: f64| rule.chance(d2.sqrt() / reach);
        let top = (0..t.levels()).map(|level| {
            let mut out = [(0.0, 0.0); 64];
            // A hair less than the true gap, so that rounding never puts a pair nearer than its cells.
            for (k, v) in out.iter_mut().enumerate() { let p = at(t.gap(level, [k as u32 & 3, k as u32 >> 2 & 3, k as u32 >> 4]) * 0.999_999); *v = (p, lost(p.min(0.999_999))); }
            out
        }).collect();
        let edges: Vec<f64> = (0..=DRAWERS).map(|k| if k == 0 { at(0.0) } else { at(bottom(k)) }).collect();
        Walk { t, seed, top, range: edges.windows(2).map(|w| (w[0], w[1])).collect(), rule, reach, links: vec![] }
    }

    fn visit(&mut self, a: Node, b: Node, same: bool) {
        let apart = if same { [0; 3] } else { self.t.apart(&a, &b) };
        let (top, jump) = self.top[a.level as usize][(apart[0] | apart[1] << 2 | apart[2] << 4) as usize];
        if top <= 0.0 { return; }
        let pairs = a.len() as f64 * b.len() as f64;
        let touch = apart[0] <= 1 && apart[1] <= 1 && apart[2] <= 1;
        if touch && (a.kids > 0 || b.kids > 0) && pairs * top > 6.0 {
            let mut one = [a; 8];
            let many = self.t.inside(a, &mut one);
            if same { for x in 0..many { for y in x..many { self.visit(one[x], one[y], x == y); } } return; }
            let mut other = [b; 8];
            let others = self.t.inside(b, &mut other);
            for x in &one[..many] { for y in &other[..others] { self.visit(*x, *y, false); } }
            return;
        }
        // The first two points say which pair of cells this is: no other pair has the same two.
        let mut h = mix2(self.seed, (a.lo as u64) << 32 | b.lo as u64);
        if top > 0.25 {
            for i in a.lo..a.hi {
                let p = self.t.spots[i as usize];
                for j in if same { i + 1 } else { b.lo }..b.hi { self.ask(i, j, p, 1.0, &mut h); }
            }
            return;
        }
        // Most pairs of cells are done here, without a logarithm.
        let first = next(&mut h);
        if 1.0 - part(first) >= pairs * top { return; }
        let mut k = -ln(part(first)) / jump;
        while k < pairs {
            let (i, j) = (a.lo + (k as u64 / b.len() as u64) as u32, b.lo + (k as u64 % b.len() as u64) as u32);
            if !same || i < j { self.ask(i, j, self.t.spots[i as usize], top, &mut h); }
            k = (k as u64) as f64 + 1.0 + (-ln(part(next(&mut h))) / jump).min(1e18);
        }
    }

    /// Links two points with their chance, if they were already let through with a chance of `passed`.
    #[inline(always)]
    fn ask(&mut self, i: u32, j: u32, p: Spot, passed: f64, h: &mut u64) {
        let d2 = self.t.between(p, self.t.spots[j as usize]);
        let (high, low) = self.range[drawer(d2)];
        if high <= 0.0 { return; }
        let u = if low >= 1.0 { 0.0 } else { unit(next(h)) * passed };
        if u < low || u < high && u < self.rule.chance(d2.sqrt() / self.reach) { self.links.push((i.min(j), i.max(j))); }
    }
}

/// A name for a link, the same from both ends.
pub fn both_ends(a: u32, b: u32) -> u64 { (a.min(b) as u64) << 32 | a.max(b) as u64 }

/// The chance of a link at evenly spaced distances up to `far`, as it came out: links among all pairs so far apart.
pub fn came_out(around: &Around, n: usize, lengths: &[f64], far: f64, bars: usize) -> Vec<f64> {
    let (mut pairs, mut links) = (vec![0.0; bars], vec![0.0; bars]);
    let place = |d2: f64| (d2.sqrt() / far * bars as f64) as usize;
    for (k, v) in around.many.iter().enumerate() {
        if *v == 0.0 { continue; }
        // A drawer that lies across the border of two bars is shared out.
        for s in 0..8 { let d2 = bottom(k) + (bottom(k + 1) - bottom(k)) * (s as f64 + 0.5) / 8.0; if let Some(p) = pairs.get_mut(place(d2)) { *p += v / 8.0 * n as f64 / 2.0; } }
    }
    for l in lengths { if let Some(p) = links.get_mut(place(l * l)) { *p += 1.0; } }
    pairs.iter().zip(&links).map(|(p, l)| if *p < 0.5 { -1.0 } else { (l / p).min(1.0) }).collect()
}

/// `share` percent of `n` things: those with the lowest keys, or by chance if the keys are hashes.
pub fn some<K: Ord + Copy>(n: usize, percent: f64, key: impl Fn(usize) -> K) -> Vec<bool> {
    let many = ((n as f64 * percent / 100.0 + 0.5) as usize).min(n);
    let mut out = vec![false; n];
    if many == 0 { return out; }
    let mut all: Vec<(K, usize)> = (0..n).map(|i| (key(i), i)).collect();
    if many < n { all.select_nth_unstable(many - 1); }
    for x in &all[..many] { out[x.1] = true; }
    out
}
pub fn luck(seed: u64) -> impl Fn(usize) -> u64 { move |i| mix(seed ^ mix(i as u64)) }
