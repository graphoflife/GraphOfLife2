//! Readings of a world: its network (see `structure`), and the lives, wealth
//! and minds in it. A reading keeps its name for ever, so that worlds of
//! different times can be compared.

use super::world::{Counts, World};
use crate::rng::mix2;
use crate::structure::{self, kinds_and_bits, Net, Reading};

/// What happened since the last look, added up.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    pub steps: u64,
    agent_steps: u64,
    births: u64,
    deaths: u64,
    conquests: u64,
    linked: u64,
    cut: u64,
    moved: u64,
    changed: u64,
    /// Steps in a row in which nothing happened at all.
    pub still: u64,
}

impl Tally {
    pub fn add(&mut self, c: &Counts, agents: usize) {
        self.steps += 1;
        self.agent_steps += agents as u64;
        for (sum, one) in [(&mut self.births, c.births), (&mut self.deaths, c.deaths), (&mut self.conquests, c.conquests), (&mut self.linked, c.linked), (&mut self.cut, c.cut), (&mut self.changed, c.changed)] { *sum += one as u64; }
        self.moved += c.moved;
        self.still = if *c == Counts::default() { self.still + 1 } else { 0 };
    }
    pub fn restart(&mut self) { *self = Tally { still: self.still, ..Tally::default() }; }
}

fn gini(sorted: &[u32]) -> f64 {
    let n = sorted.len() as f64;
    let total: f64 = sorted.iter().map(|&x| x as f64).sum();
    let ranked: f64 = sorted.iter().enumerate().map(|(i, &x)| (i as f64 + 1.0) * x as f64).sum();
    (2.0 * ranked / (n * total) - (n + 1.0) / n).max(0.0)
}

fn double(x: u64) -> u64 { (x + 1).ilog2() as u64 }

/// Tokens, links and age of every agent.
pub fn facts(w: &World) -> Vec<[u64; 3]> { w.live.iter().map(|&i| [w.tokens[i as usize] as u64, w.degree(i) as u64, w.step - w.born[i as usize] as u64]).collect() }

/// Agents lead the same kind of life when their tokens, links and age lie in the same doubling: 1, 2 to 3, 4 to 7 and so on.
fn life(f: &[u64; 3]) -> u64 { double(f[0]) << 16 | double(f[1]) << 8 | double(f[2]) }

/// How many agents lead each kind of life, the commonest first. `life_kinds` is made of these numbers.
pub fn life_counts(w: &World) -> Vec<usize> {
    let mut all: Vec<u64> = facts(w).iter().map(life).collect();
    all.sort_unstable();
    let mut out: Vec<usize> = all.chunk_by(|a, b| a == b).map(<[u64]>::len).collect();
    out.sort_unstable_by(|a, b| b.cmp(a));
    out
}

pub fn lives(w: &World, tally: &Tally) -> Reading {
    let mut out: Reading = vec![];
    let mut put = |name: &str, v: f64| out.push((name.to_string(), if v.is_finite() { v } else { 0.0 }));
    let (n, total) = (w.live.len() as f64, w.total().max(1) as f64);
    let of = |v: &[u32]| -> Vec<u32> { let mut v: Vec<u32> = w.live.iter().map(|&i| v[i as usize]).collect(); v.sort_unstable(); v };
    let middle = |v: Vec<u32>| v.get(v.len() / 2).map_or(0.0, |&x| (w.step - x as u64) as f64);
    put("agents_per_token", n / total);
    let each = tally.agent_steps.max(1) as f64;
    for (name, x) in [("births", tally.births), ("deaths", tally.deaths), ("conquests", tally.conquests), ("links_made", tally.linked), ("links_cut", tally.cut), ("minds_changed", tally.changed)] { put(name, x as f64 / each); }
    put("moved", tally.moved as f64 / (total * tally.steps.max(1) as f64));
    let wealth = of(&w.tokens);
    put("gini", gini(&wealth));
    put("richest", *wealth.last().unwrap_or(&0) as f64 / total);
    put("poor", wealth.partition_point(|&t| t < 2) as f64 / n);
    put("on_ground", of(&w.ground).iter().map(|&g| g as f64).sum::<f64>() / total);
    put("in_links", w.live.iter().flat_map(|&i| &w.links[i as usize]).map(|l| l.held as f64).sum::<f64>() / total);
    put("in_reserve", w.reserve as f64 / total);
    put("median_age", middle(of(&w.born)));
    put("median_mind_age", middle(of(&w.since)));
    // A number of kinds is counted as if all were equally common, so rare kinds add little.
    // Beside it stands the share of agents with the commonest value.
    let facts = facts(w);
    for (k, name) in ["wealth", "links", "age"].iter().enumerate() {
        put(&format!("{name}_kinds"), kinds_and_bits(&facts.iter().map(|f| double(f[k])).collect::<Vec<_>>()).1.exp2());
        let mut exact: Vec<u64> = facts.iter().map(|f| f[k]).collect();
        exact.sort_unstable();
        put(&format!("{name}_alike"), exact.chunk_by(|a, b| a == b).map(<[u64]>::len).max().unwrap_or(0) as f64 / n);
    }
    put("life_kinds", kinds_and_bits(&facts.iter().map(life).collect::<Vec<u64>>()).1.exp2());
    let (kinds, bits) = kinds_and_bits(&w.live.iter().map(|&i| w.mind[i as usize].name).collect::<Vec<_>>());
    put("strategies", kinds as f64);
    put("strategy_bits", bits);
    // How far the second kind of mind has spread, where two kinds began.
    if let Some(rival) = w.law.rival.kind() {
        let theirs = || w.live.iter().map(|&i| i as usize).filter(|&i| w.mind[i].kind == rival);
        put("rival_agents", theirs().count() as f64 / n);
        put("rival_tokens", theirs().map(|i| w.tokens[i] as f64).sum::<f64>() / wealth.iter().map(|&t| t as f64).sum::<f64>().max(1.0));
    }
    // How wide links are, where they widen with use; and the share of all width in the widest tenth.
    if w.law.has(super::order::Phase::Flow) && w.law.veins {
        let mut width: Vec<u32> = w.live.iter().flat_map(|&i| w.links[i as usize].iter().filter(move |l| i < l.to).map(|l| l.width as u32)).collect();
        width.sort_unstable_by(|a, b| b.cmp(a));
        let sum = width.iter().sum::<u32>().max(1) as f64;
        put("vein_mean", sum / width.len().max(1) as f64);
        put("vein_top", width[..width.len().div_ceil(10)].iter().sum::<u32>() as f64 / sum);
    }
    out
}

/// Everything at once; with `twin`, the same network readings of its random twin.
/// A network in pieces is read by its largest piece alone. The lives are those of all.
pub fn all(w: &World, tally: &Tally, twin: bool) -> Reading {
    let net = w.net();
    let luck = mix2(w.law.seed, 0x5EE);
    let all = net.len().max(1) as f64;
    let (net, mut sizes) = net.largest();
    let mut out: Reading = vec![("pieces".into(), sizes.len() as f64), ("largest_piece".into(), net.len() as f64 / all), ("alone".into(), w.live.iter().filter(|&&i| w.degree(i) == 0).count() as f64 / all), ("all_agents".into(), w.live.len() as f64)];
    // The others: how many agents the largest of them has, and in how large a piece one of their agents is on average.
    sizes.sort_unstable();
    sizes.pop();
    let square = sizes.iter().map(|&s| (s * s) as f64).sum::<f64>();
    out.extend([("others_most".into(), sizes.last().map_or(0.0, |&s| s as f64)), ("others_typical".into(), square / sizes.iter().sum::<usize>().max(1) as f64)]);
    out.extend(structure::read(&net, luck));
    let (agent, link) = structure::weakest(&net);
    out.extend([("agent_cut".into(), agent), ("link_cut".into(), link)]);
    out.extend(lives(w, tally));
    if twin && net.len() >= 8 {
        let by_chance = net.twin(luck);
        out.extend(structure::far(&net, luck));
        // A sparse twin falls into pieces, which clump by being apart. So its largest piece is read alone as well.
        out.extend(structure::far(&by_chance.largest().0, luck).into_iter().filter(|(k, _)| k == "clump_far").map(|(k, v)| (format!("twin_piece.{k}"), v)));
        out.extend(structure::read(&by_chance, luck).into_iter().chain(structure::far(&by_chance, luck)).map(|(k, v)| (format!("twin.{k}"), v)));
    }
    out
}

/// So many looks go into the mean of a world.
pub const LOOKS: u64 = 16;

/// What a world is like over a long time, and not at one moment: the mean of sixteen looks, spread evenly over the second half of its steps.
/// What is counted for each step, such as births, is counted in all of these steps.
pub struct Means { from: u64, every: u64, tally: Tally, pub looks: u32, readings: Vec<(String, f64, u32)>, shape: Vec<(String, f64, u32)> }

impl Means {
    pub fn new(steps: u64) -> Means { Means { from: steps / 2, every: (steps.div_ceil(2) / LOOKS).max(1), tally: Tally::default(), looks: 0, readings: vec![], shape: vec![] } }
    /// To be called after every step.
    pub fn see(&mut self, w: &World, c: &Counts) {
        if w.step <= self.from || self.looks as u64 == LOOKS { return; }
        self.tally.add(c, w.live.len());
        if (w.step - self.from) % self.every != 0 { return; }
        add(&mut self.readings, all(w, &self.tally, true));
        add(&mut self.shape, crate::shape::quick(&w.net(), 1));
        self.tally.restart();
        self.looks += 1;
    }
    /// The readings, as `all` names them, and the shape.
    pub fn told(&self) -> (Reading, Reading) {
        let mean = |sums: &[(String, f64, u32)]| sums.iter().map(|(k, v, n)| (k.clone(), v / *n as f64)).collect();
        (mean(&self.readings), mean(&self.shape))
    }
}

/// A number that a look does not have, since the network was too small for it, does not count in that look.
fn add(sums: &mut Vec<(String, f64, u32)>, look: Reading) {
    for (k, v) in look {
        match sums.iter_mut().find(|s| s.0 == k) { Some(s) => { s.1 += v; s.2 += 1; } None => sums.push((k, v, 1)) }
    }
}

impl World {
    /// The network alone, with agents numbered by their names, so that the numbers do not hang on places in memory.
    pub fn net(&self) -> Net {
        let order = self.in_order();
        let mut place = vec![0u32; self.id.len()];
        for (k, &i) in order.iter().enumerate() { place[i as usize] = k as u32; }
        let mut net = Net { at: vec![0], to: Vec::with_capacity(2 * self.link_count) };
        for &i in &order {
            let from = net.to.len();
            net.to.extend(self.neighbours(i).map(|j| place[j as usize]));
            net.to[from..].sort_unstable();
            net.at.push(net.to.len() as u32);
        }
        net
    }
}
