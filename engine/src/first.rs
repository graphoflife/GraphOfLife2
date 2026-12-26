//! The algorithm of the first Graph of Life itself, not a likeness of it.
//!
//! The laws of `law.rs` cannot give it: there everybody acts once in a step and
//! chooses out of three answers. Here a step has two phases, birth and game,
//! and each agent asks a neural net with real numbers about itself and every
//! neighbour. Only the rules that its two baselines B1 and B2 use are built,
//! under the names that project gave them. Everything it left off is left out.
//!
//! `Luck` can be read from a tape: the old program writes down every number it
//! draws, and then this one must give the same world, link for link.
//! `lab/same.py` checks that.

use crate::rng::{below, mix};
use std::io::Read;
use std::sync::Arc;

const NONE: u32 = u32::MAX;

// ---------------------------------------------------------------- settings

#[derive(Clone, Debug)]
pub struct Rules {
    pub base: String,
    /// What was changed after the baseline, as written.
    pub changed: Vec<String>,
    pub tokens: u32,
    pub founders: usize,
    pub near: usize,
    pub moved: f64,
    pub hidden: Vec<usize>,
    pub messages: usize,
    pub noise: usize,
    pub prepass: bool,
    pub handover: bool,
    pub revolts: bool,
    pub copies_only: bool,
    pub incumbency: f64,
    pub birth_links: usize,
    pub mend: bool,
    pub prune_needs: usize,
    pub valence: usize,
    pub keep_home: f64,
    pub max_age: u32,
    pub min_child: u32,
    pub change: f64,
    pub change_size: f64,
    pub change_share: f64,
    pub extinct: usize,
    pub seed: u64,
}

impl Rules {
    /// `B1` or `B2`, then settings by the names of the first project: `B2 valence=0 seed=3`.
    pub fn parse(text: &str) -> Result<Rules, String> {
        let mut words = text.split([' ', ',']).filter(|w| !w.is_empty());
        let base = words.next().unwrap_or("");
        let b1 = Rules {
            base: base.into(), changed: vec![], tokens: 10_000, founders: 0, near: 0, moved: 0.2, hidden: vec![50, 45, 40, 35, 30], messages: 30, noise: 5,
            prepass: true, handover: true, revolts: true, copies_only: false, incumbency: 1.0, birth_links: 0, mend: false, prune_needs: 0,
            valence: 0, keep_home: 0.0, max_age: 0, min_child: 1, change: 0.2, change_size: 0.2, change_share: 0.1, extinct: 20, seed: 1,
        };
        let mut r = match base {
            "B1" => b1,
            "B2" => Rules {
                hidden: vec![16], messages: 8, prepass: false, handover: false, copies_only: true, incumbency: 1.5, birth_links: 2, mend: true,
                prune_needs: 2, valence: 8, keep_home: 0.3, max_age: 100, min_child: 10, ..b1
            },
            _ => return Err(format!("a world of the first Graph of Life begins with B1 or B2, not {base:?}")),
        };
        for word in words {
            let (name, value) = word.split_once('=').ok_or(format!("{word:?} is no setting=value"))?;
            r.set(name, value).ok_or(format!("{name:?} is no setting here, or {value:?} does not fit it"))?;
            if name != "seed" && name != "total_tokens" { r.changed.push(word.into()); }
        }
        if r.founders == 0 { r.founders = (r.tokens / 100) as usize; }
        if r.near == 0 { r.near = (r.founders / 100).max(5); }
        if r.founders <= r.near || r.hidden.is_empty() || r.hidden.contains(&0) { return Err("too few founders, or a brain without a layer".into()); }
        Ok(r)
    }

    fn set(&mut self, name: &str, v: &str) -> Option<()> {
        let yes = || match v { "on" | "true" | "1" => Some(true), "off" | "false" | "0" => Some(false), _ => None };
        match name {
            "total_tokens" => self.tokens = v.parse().ok()?,
            "n_nodes" => self.founders = v.parse().ok()?,
            "k_neighbors" => self.near = v.parse().ok()?,
            "rewire_p" => self.moved = v.parse().ok()?,
            "hidden_layers" => self.hidden = v.split('-').map(|x| x.parse().ok()).collect::<Option<_>>()?,
            "message_amount" => self.messages = v.parse().ok()?,
            "random_input_amount" => self.noise = v.parse().ok()?,
            "message_prepass" => self.prepass = yes()?,
            "allow_handover" => self.handover = yes()?,
            "allow_revolutions" => self.revolts = yes()?,
            "mutate_on_replication" => self.copies_only = yes()?,
            "incumbency" => self.incumbency = v.parse().ok()?,
            "birth_links" => self.birth_links = v.parse().ok()?,
            "mend_on_death" => self.mend = yes()?,
            "prune_needs" => self.prune_needs = v.parse().ok()?,
            "valence" => self.valence = v.parse().ok()?,
            "keep_home" => self.keep_home = v.parse().ok()?,
            "max_age" => self.max_age = v.parse().ok()?,
            "min_child" => self.min_child = v.parse().ok()?,
            "mutation_probability" => self.change = v.parse().ok()?,
            "mutation_noise_std" => self.change_size = v.parse().ok()?,
            "mutation_sparsity" => self.change_share = v.parse().ok()?,
            "extinction_threshold" => self.extinct = v.parse().ok()?,
            "seed" => self.seed = v.parse().ok()?,
            _ => return None,
        }
        Some(())
    }

    fn inputs(&self) -> usize { 29 + 4 * self.messages + self.noise }
}

/// Where each answer stands in the output of a net.
#[derive(Clone, Copy)]
struct Heads { revolt: usize, hand: usize, says: usize, all: usize }
const GIVE: usize = 0;
const LINK: usize = 2;
const LINK_MODE: usize = 4;
const STAKE: usize = 6;
const STAKE_MODE: usize = 7;

impl Heads {
    fn of(r: &Rules) -> Heads {
        let revolt = 9;
        let hand = revolt + if r.revolts { 2 } else { 0 };
        let says = hand + if r.handover { 4 } else { 0 };
        Heads { revolt, hand, says, all: says + r.messages }
    }
}

// -------------------------------------------------------------------- luck

/// Every kind of draw has a number, so that a tape that does not fit is noticed at once.
#[derive(Clone, Copy, Debug)]
enum Draw { Unit = 1, Noise, Normal, Pick, Order, Deal }

pub enum Luck {
    Own(u64),
    Tape(Box<dyn Read>),
}

impl Luck {
    #[inline(always)]
    fn next(at: &mut u64) -> u64 {
        *at = at.wrapping_add(1);
        mix(*at)
    }

    #[inline(always)]
    fn fresh(at: &mut u64) -> f64 { (Self::next(at) >> 11) as f64 / (1u64 << 53) as f64 }

    fn bell(at: &mut u64) -> f64 { (-2.0 * (1.0 - Self::fresh(at)).ln()).sqrt() * (std::f64::consts::TAU * Self::fresh(at)).cos() }

    fn read(tape: &mut dyn Read, kind: Draw, n: usize) -> Vec<f64> {
        let mut bytes = vec![0; 16 + 8 * n];
        tape.read_exact(&mut bytes).unwrap_or_else(|_| panic!("the tape ends where {n} draws of {kind:?} are due"));
        let mut all = bytes.chunks_exact(8).map(|b| f64::from_le_bytes(b.try_into().unwrap()));
        let (was, many) = (all.next().unwrap(), all.next().unwrap());
        assert!(was == kind as u32 as f64 && many == n as f64, "the tape has {many} draws of kind {was}, and {n} of {kind:?} are due");
        all.collect()
    }

    fn unit(&mut self) -> f64 {
        match self { Luck::Own(at) => Self::fresh(at), Luck::Tape(t) => Self::read(t, Draw::Unit, 1)[0] }
    }

    fn noise(&mut self, out: &mut Vec<f64>, n: usize) {
        match self {
            Luck::Own(at) => { out.clear(); out.extend((0..n).map(|_| 4.0 * Self::fresh(at) - 2.0)); }
            Luck::Tape(t) => *out = Self::read(t, Draw::Noise, n),
        }
    }

    /// `n` numbers around 0, not yet as wide as they should be.
    fn normals(&mut self, n: usize, width: f64) -> Vec<f64> {
        match self { Luck::Own(at) => (0..n).map(|_| width * Self::bell(at)).collect(), Luck::Tape(t) => Self::read(t, Draw::Normal, n) }
    }

    /// Out of `n` places each with this chance, and a number around 0 for it.
    fn some(&mut self, n: usize, chance: f64, width: f64) -> Vec<(usize, f64)> {
        match self {
            Luck::Own(at) => (0..n).filter_map(|k| (Self::fresh(at) < chance).then(|| (k, width * Self::bell(at)))).collect(),
            Luck::Tape(t) => {
                let hit = Self::read(t, Draw::Unit, n);
                let by = Self::read(t, Draw::Normal, n);
                (0..n).filter(|&k| hit[k] < chance).map(|k| (k, by[k])).collect()
            }
        }
    }

    /// The same, but the old program draws the numbers only if there is a place for them.
    fn redrawn(&mut self, n: usize, chance: f64, width: f64) -> Vec<(usize, f64)> {
        match self {
            Luck::Own(_) => self.some(n, chance, width),
            Luck::Tape(t) => {
                let hit = Self::read(t, Draw::Unit, n);
                if !hit.iter().any(|&h| h < chance) { return vec![]; }
                let by = Self::read(t, Draw::Normal, n);
                (0..n).filter(|&k| hit[k] < chance).map(|k| (k, by[k])).collect()
            }
        }
    }

    fn pick(&mut self, n: usize) -> usize {
        match self { Luck::Own(at) => below(Self::next(at), n as u32) as usize, Luck::Tape(t) => Self::read(t, Draw::Pick, n)[0] as usize }
    }

    fn order(&mut self, n: usize) -> Vec<usize> {
        match self {
            Luck::Own(at) => {
                let mut all: Vec<usize> = (0..n).collect();
                for k in (1..n).rev() { all.swap(k, below(Self::next(at), k as u32 + 1) as usize); }
                all
            }
            Luck::Tape(t) => Self::read(t, Draw::Order, n).into_iter().map(|x| x as usize).collect(),
        }
    }

    /// Deals tokens to `n` agents, each token by itself.
    fn deal(&mut self, tokens: u32, n: usize) -> Vec<u32> {
        match self {
            Luck::Own(at) => {
                let mut got = vec![0; n];
                for _ in 0..tokens { got[below(Self::next(at), n as u32) as usize] += 1; }
                got
            }
            Luck::Tape(t) => Self::read(t, Draw::Deal, n).into_iter().map(|x| x as u32).collect(),
        }
    }
}

// ------------------------------------------------------------------ brains

/// Rounds to a number of half the usual size, as the first project keeps its weights.
fn half(x: f64) -> f32 {
    if x == 0.0 { return 0.0; }
    let e = ((x.to_bits() >> 52) & 0x7ff) as i32 - 1023;
    let unit = 2f64.powi(e.max(-14) - 10);
    ((x / unit).round_ties_even() * unit) as f32
}

#[derive(Clone)]
struct Layer {
    from: usize,
    to: usize,
    /// The weights out of the first input, then those out of the second, and so on.
    w: Vec<f32>,
    b: Vec<f32>,
}

#[derive(Clone)]
pub struct Brain { name: u32, layers: Vec<Layer> }

/// Adds what every input sends to the units of a layer.
#[inline(always)]
fn send(layer: &Layer, x: &[f64], z: &mut [f64]) {
    for (z, &b) in z.iter_mut().zip(&layer.b) { *z = b as f64; }
    let n = layer.to;
    let mut rows = layer.w.chunks_exact(4 * n);
    let mut xs = x.chunks_exact(4);
    for (w, x) in (&mut rows).zip(&mut xs) {
        let (a, rest) = w.split_at(n);
        let (b, rest) = rest.split_at(n);
        let (c, d) = rest.split_at(n);
        for k in 0..n { z[k] += a[k] as f64 * x[0] + b[k] as f64 * x[1] + c[k] as f64 * x[2] + d[k] as f64 * x[3]; }
    }
    for (w, &x) in rows.remainder().chunks_exact(n).zip(xs.remainder()) {
        for k in 0..n { z[k] += w[k] as f64 * x; }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn send_wide(layer: &Layer, x: &[f64], z: &mut [f64]) { send(layer, x, z) }

impl Brain {
    fn founder(name: u32, sizes: &[usize], luck: &mut Luck) -> Brain {
        let layers = sizes.windows(2).map(|s| {
            let drawn = luck.normals(s[0] * s[1], 1.0 / (s[0] as f64).sqrt());
            let mut w = vec![0.0; drawn.len()];
            for (k, x) in drawn.into_iter().enumerate() { w[(k % s[0]) * s[1] + k / s[0]] = half(x); }
            Layer { from: s[0], to: s[1], w, b: vec![0.0; s[1]] }
        }).collect();
        Brain { name, layers }
    }

    /// Small changes to a share of all numbers, and now and then some of a layer are drawn anew.
    fn change(&mut self, name: u32, r: &Rules, luck: &mut Luck) {
        self.name = name;
        if r.change_share <= 0.0 { return; }
        for l in &mut self.layers {
            let wide = 1.0 / (l.from as f64).sqrt();
            let small = r.change_size * wide;
            for part in 0..2 {
                let (n, anew) = if part == 0 { (l.w.len(), wide) } else { (l.b.len(), if small > 0.0 { small } else { 0.01 }) };
                let (from, to) = (l.from, l.to);
                let at = |k: usize| if part == 0 { (k % from) * to + k / from } else { k };
                let values = if part == 0 { &mut l.w } else { &mut l.b };
                let nudged = if small > 0.0 { luck.some(n, r.change_share, small) } else { vec![] };
                let redrawn = if luck.unit() < r.change_share { luck.redrawn(n, r.change_share, anew) } else { vec![] };
                for (k, by) in nudged { values[at(k)] = half(values[at(k)] as f64 + by); }
                for (k, x) in redrawn { values[at(k)] = half(x); }
            }
        }
    }

    /// The answers about one candidate are left in `x`.
    fn think(&self, x: &mut Vec<f64>, z: &mut Vec<f64>) {
        for (k, layer) in self.layers.iter().enumerate() {
            z.clear();
            z.resize(layer.to, 0.0);
            #[cfg(target_arch = "x86_64")]
            if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") { unsafe { send_wide(layer, x, z) } } else { send(layer, x, z) }
            #[cfg(not(target_arch = "x86_64"))]
            send(layer, x, z);
            if k + 1 < self.layers.len() {
                for v in z.iter_mut() {
                    let e = (-v.abs()).exp();
                    *v = if *v >= 0.0 { 1.0 / (1.0 + e) } else { e / (1.0 + e) };
                }
            }
            std::mem::swap(x, z);
        }
    }
}

fn share_of_first(a: f64, b: f64) -> f64 {
    let (a, b) = (a.max(0.0), b.max(0.0));
    if a + b > 0.0 { a / (a + b) } else { 0.5 }
}

/// Yes or no. The brain says too whether its answer is a chance or a plain "more".
fn says_yes(yes: f64, no: f64, chance: f64, plain: f64, luck: &mut Luck) -> bool {
    if chance > plain { return luck.unit() < share_of_first(yes, no); }
    if yes == no { return luck.unit() < 0.5; }
    yes > no
}

/// Splits tokens by weights: the whole parts first, then one each to the largest rests.
fn apportion(weights: &[f64], total: u32) -> Vec<u32> {
    let sum: f64 = weights.iter().map(|w| w.max(0.0)).sum();
    let raw: Vec<f64> = weights.iter().map(|w| if sum > 0.0 { w.max(0.0) / sum } else { 1.0 / weights.len() as f64 } * total as f64).collect();
    let mut got: Vec<u32> = raw.iter().map(|x| x.floor() as u32).collect();
    let left = total.saturating_sub(got.iter().sum()) as usize;
    let mut order: Vec<usize> = (0..raw.len()).collect();
    order.sort_by(|&a, &b| (raw[b] - raw[b].floor()).total_cmp(&(raw[a] - raw[a].floor())));
    for &k in order.iter().take(left) { got[k] += 1; }
    got
}

/// Six numbers for a sorted list: the least, the greatest, and four between.
fn six(v: &[f64]) -> [f64; 6] {
    if v.is_empty() { return [0.0; 6]; }
    [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|q| {
        let x = (v.len() - 1) as f64 * q;
        let (a, b) = (x.floor() as usize, x.ceil() as usize);
        let w = x - a as f64;
        if a == b { v[a] } else { (1.0 - w) * v[a] + w * v[b] }
    })
}

// ------------------------------------------------------------------- world

struct Agent {
    id: u32,
    tokens: u32,
    born: u32,
    brain: Arc<Brain>,
    /// Neighbours by name, in order.
    links: Vec<u32>,
    /// To whom it wrote last: itself, then its neighbours of then, in order; and what.
    told: Vec<u32>,
    words: Vec<f64>,
}

impl Agent {
    fn wrote(&self, to: u32, m: usize) -> Option<&[f64]> {
        let k = if self.told.first() == Some(&to) { 0 } else { 1 + self.told.get(1..)?.binary_search(&to).ok()? };
        Some(&self.words[k * m..(k + 1) * m])
    }
}

/// What everybody can see of an agent, as it was when the phase began.
struct Seen { tokens: f64, links: f64, around: [f64; 12] }

/// What happened since the counts were last taken. Everything is a sum.
#[derive(Clone, Copy, Debug, Default)]
pub struct Counts {
    pub steps: u64,
    /// Agents at the start of a step, and at the start of its game.
    pub agents: u64,
    pub players: u64,
    pub births: u64,
    pub given: f64,
    pub child_links: u64,
    pub handed: u64,
    pub starved: u64,
    pub aged: u64,
    pub cut_off: u64,
    pub won: u64,
    pub revolts: u64,
    pub spreads: u64,
    pub home: u64,
    pub staked: u64,
    pub links_cut: u64,
}

pub struct First {
    pub r: Rules,
    pub luck: Luck,
    pub iteration: u32,
    agents: Vec<Agent>,
    /// Where the agent of this name stands in `agents`.
    at: Vec<u32>,
    next_brain: u32,
    pub counts: Counts,
    heads: Heads,
}

/// One look of one agent: its candidates by name, itself first, and the answers about each.
#[derive(Default)]
struct Look { who: Vec<u32>, said: Vec<f64>, noise: Vec<f64>, x: Vec<f64>, z: Vec<f64> }

impl First {
    /// The start is a small world of Watts and Strogatz.
    pub fn new(r: Rules) -> First {
        let mut at = mix(r.seed ^ 0x57A7);
        let n = r.founders;
        let mut near: Vec<std::collections::BTreeSet<u32>> = vec![Default::default(); n];
        let join = |near: &mut Vec<std::collections::BTreeSet<u32>>, a: usize, b: usize| { near[a].insert(b as u32); near[b].insert(a as u32); };
        for far in 1..=r.near / 2 { for a in 0..n { join(&mut near, a, (a + far) % n); } }
        for far in 1..=r.near / 2 {
            for a in 0..n {
                let b = (a + far) % n;
                if Luck::fresh(&mut at) >= r.moved || near[a].len() >= n - 1 { continue; }
                let to = loop {
                    let to = below(Luck::next(&mut at), n as u32) as usize;
                    if to != a && !near[a].contains(&(to as u32)) { break to; }
                };
                near[a].remove(&(b as u32));
                near[b].remove(&(a as u32));
                join(&mut near, a, to);
            }
        }
        let links: Vec<(u32, u32)> = near.iter().enumerate().flat_map(|(a, s)| s.iter().map(move |&b| (a as u32, b))).filter(|(a, b)| a < b).collect();
        let luck = Luck::Own(mix(r.seed));
        First::with(r, &links, luck)
    }

    /// The founders stand in this network, and draw their brains from this luck.
    pub fn with(r: Rules, links: &[(u32, u32)], luck: Luck) -> First {
        let heads = Heads::of(&r);
        let mut w = First { luck, iteration: 0, agents: vec![], at: vec![], next_brain: 1, counts: Counts::default(), heads, r };
        let share = w.r.tokens / w.r.founders as u32;
        for _ in 0..w.r.founders {
            let brain = w.new_brain();
            w.register(share, brain);
        }
        for &(a, b) in links { w.join(a, b); }
        let rest = w.r.tokens - share * w.r.founders as u32;
        w.share_out(rest);
        w
    }

    fn new_brain(&mut self) -> Arc<Brain> {
        let mut sizes = vec![self.r.inputs()];
        sizes.extend(&self.r.hidden);
        sizes.push(self.heads.all);
        let brain = Brain::founder(self.next_brain, &sizes, &mut self.luck);
        self.next_brain += 1;
        Arc::new(brain)
    }

    fn register(&mut self, tokens: u32, brain: Arc<Brain>) -> u32 {
        let id = self.at.len() as u32;
        self.at.push(self.agents.len() as u32);
        self.agents.push(Agent { id, tokens, born: self.iteration, brain, links: vec![], told: vec![], words: vec![] });
        id
    }

    #[inline(always)]
    fn of(&self, id: u32) -> &Agent { &self.agents[self.at[id as usize] as usize] }
    #[inline(always)]
    fn of_mut(&mut self, id: u32) -> &mut Agent { &mut self.agents[self.at[id as usize] as usize] }

    fn join(&mut self, a: u32, b: u32) {
        for (a, b) in [(a, b), (b, a)] {
            let links = &mut self.of_mut(a).links;
            if let Err(k) = links.binary_search(&b) { links.insert(k, b); }
        }
    }

    fn part(&mut self, a: u32, b: u32) {
        for (a, b) in [(a, b), (b, a)] {
            let links = &mut self.of_mut(a).links;
            if let Ok(k) = links.binary_search(&b) { links.remove(k); }
        }
    }

    fn copied(&mut self, from: &Arc<Brain>) -> Arc<Brain> {
        if self.luck.unit() > self.r.change { return from.clone(); }
        let mut brain = (**from).clone();
        brain.change(self.next_brain, &self.r, &mut self.luck);
        self.next_brain += 1;
        Arc::new(brain)
    }

    // ------------------------------------------------------------- looking

    fn seen(&self) -> Vec<Seen> {
        let mut all: Vec<Seen> = self.agents.iter()
            .map(|a| Seen { tokens: (a.tokens as f64).ln_1p(), links: (a.links.len() as f64).ln_1p(), around: [0.0; 12] }).collect();
        let mut v = vec![];
        for i in 0..self.agents.len() {
            for part in 0..2 {
                v.clear();
                v.extend(self.agents[i].links.iter().map(|&n| { let s = &all[self.at[n as usize] as usize]; if part == 0 { s.tokens } else { s.links } }));
                v.sort_by(f64::total_cmp);
                all[i].around[6 * part..6 * part + 6].copy_from_slice(&six(&v));
            }
        }
        all
    }

    fn look(&mut self, i: usize, seen: &[Seen], l: &mut Look) {
        let m = self.r.messages;
        self.luck.noise(&mut l.noise, l.who.len() * self.r.noise);
        l.said.clear();
        let me = &self.agents[i];
        let (own, silent) = (&seen[i], vec![0.0; m]);
        for (c, &v) in l.who.iter().enumerate() {
            let j = self.at[v as usize] as usize;
            let (it, its) = (&self.agents[j], &seen[j]);
            let x = &mut l.x;
            x.clear();
            x.extend([(c == 0) as u32 as f64, own.tokens, its.tokens, own.links, its.links]);
            x.extend_from_slice(&own.around[..6]);
            x.extend_from_slice(&its.around[..6]);
            x.extend_from_slice(&own.around[6..]);
            x.extend_from_slice(&its.around[6..]);
            for (from, to) in [(me, me.id), (me, v), (it, me.id), (it, v)] { x.extend_from_slice(from.wrote(to, m).unwrap_or(&silent)); }
            x.extend_from_slice(&l.noise[c * self.r.noise..(c + 1) * self.r.noise]);
            me.brain.think(x, &mut l.z);
            l.said.extend_from_slice(x);
        }
    }

    /// What the last look wrote to each candidate.
    fn words(&self, l: &Look) -> Vec<f64> {
        l.said.chunks_exact(self.heads.all).flat_map(|y| y[self.heads.says..].iter().map(|v| v.tanh())).collect()
    }

    fn candidates(&self, i: usize, l: &mut Look) {
        l.who.clear();
        l.who.push(self.agents[i].id);
        l.who.extend_from_slice(&self.agents[i].links);
    }

    /// Nobody reads what was written before everybody has written.
    fn deliver(&mut self, post: Vec<(Vec<u32>, Vec<f64>)>) {
        for (i, (to, words)) in post.into_iter().enumerate() { (self.agents[i].told, self.agents[i].words) = (to, words); }
    }

    /// A look in which everybody only writes.
    fn talk(&mut self, seen: &[Seen], l: &mut Look) {
        if !self.r.prepass || self.r.messages == 0 { return; }
        let post = (0..self.agents.len()).map(|i| {
            self.candidates(i, l);
            self.look(i, seen, l);
            (l.who.clone(), self.words(l))
        }).collect();
        self.deliver(post);
    }

    // ------------------------------------------------------ phase 1: births

    fn births(&mut self) {
        let l = &mut Look::default();
        let seen = self.seen();
        let n = self.agents.len();
        self.counts.agents += n as u64;
        self.talk(&seen, l);
        // Whom each saw when the phase began: births do not change it.
        let near: Vec<Vec<u32>> = self.agents.iter().map(|a| a.links.clone()).collect();
        let (mut post, mut hand_over) = (vec![], vec![]);
        for (i, near) in near.into_iter().enumerate() {
            let me = self.agents[i].id;
            l.who.clear();
            l.who.push(me);
            l.who.extend(near);
            self.look(i, &seen, l);
            post.push((l.who.clone(), self.words(l)));

            let answers = |k: usize| l.said.chunks_exact(self.heads.all).map(move |y| y[k]).sum::<f64>() / l.who.len() as f64;
            let tokens = self.agents[i].tokens;
            let wanted = (share_of_first(answers(GIVE), answers(GIVE + 1)) * tokens as f64).floor() as u32;
            let given = self.endowment(i, wanted.min(tokens));
            if given == 0 { continue; }

            let mother = self.agents[i].brain.clone();
            let brain = self.copied(&mother);
            let child = self.register(given, brain);
            self.agents[i].tokens -= given;
            self.counts.births += 1;
            self.counts.given += given as f64 / tokens as f64;
            let mut linked = vec![];
            if self.r.birth_links > 0 {
                self.join(child, me);
                linked.push(me);
                if l.who.len() > 1 {
                    let order = self.luck.order(l.who.len() - 1);
                    for &k in order.iter().take(self.r.birth_links) {
                        self.join(child, l.who[k + 1]);
                        linked.push(l.who[k + 1]);
                    }
                }
            }
            let full = |w: &First, a: u32| w.r.valence > 0 && w.of(a).links.len() >= w.r.valence;
            for (y, &v) in l.said.chunks_exact(self.heads.all).zip(&l.who) {
                if linked.contains(&v) || full(self, child) || full(self, v) { continue; }
                if says_yes(y[LINK], y[LINK + 1], y[LINK_MODE], y[LINK_MODE + 1], &mut self.luck) {
                    self.join(child, v);
                    linked.push(v);
                }
            }
            self.counts.child_links += linked.len() as u64;
            if self.r.handover {
                let h = self.heads.hand;
                for (y, &v) in l.said.chunks_exact(self.heads.all).zip(&l.who).skip(1) {
                    if says_yes(y[h], y[h + 1], y[h + 2], y[h + 3], &mut self.luck) { hand_over.push((me, v, child)); }
                }
            }
        }
        self.counts.handed += hand_over.len() as u64;
        for (mother, v, child) in hand_over {
            if self.of(mother).links.binary_search(&v).is_err() { continue; }
            self.join(child, v);
            self.part(mother, v);
        }
        self.deliver(post);
        self.clean_up();
    }

    /// What a birth may take from who wants to give this much. 0: no child.
    fn endowment(&self, i: usize, wanted: u32) -> u32 {
        let (r, a) = (&self.r, &self.agents[i]);
        let wanted = if r.keep_home > 0.0 { wanted.min(a.tokens - 1) } else { wanted };
        if wanted < r.min_child.max(1) || (r.valence > 0 && a.links.len() >= r.valence) { 0 } else { wanted }
    }

    // -------------------------------------------------------- phase 2: game

    fn game(&mut self) {
        let l = &mut Look::default();
        let seen = self.seen();
        let n = self.agents.len();
        self.counts.players += n as u64;
        self.talk(&seen, l);
        let mut post = vec![];
        // For each place: who staked, how much, and how much of it for a revolt.
        let mut offers: Vec<Vec<(usize, u32, u32)>> = vec![vec![]; n];
        let mut used: Vec<Vec<bool>> = self.agents.iter().map(|a| vec![false; a.links.len()]).collect();
        for i in 0..n {
            self.candidates(i, l);
            self.look(i, &seen, l);
            post.push((l.who.clone(), self.words(l)));
            let tokens = self.agents[i].tokens;
            if tokens == 0 { continue; }
            let kept = if self.r.keep_home > 0.0 { ((self.r.keep_home * tokens as f64).ceil() as u32).max(1) } else { 0 };
            let answers = |k: usize| l.said.chunks_exact(self.heads.all).map(move |y| y[k]);
            let scores: Vec<f64> = answers(STAKE).collect();
            let spread = answers(STAKE_MODE).sum::<f64>() > answers(STAKE_MODE + 1).sum::<f64>();
            let mut stakes = if spread { apportion(&scores, tokens - kept) } else {
                let mut best = 0;
                for k in 1..scores.len() { if scores[k] > scores[best] { best = k; } }
                let mut all = vec![0; scores.len()];
                all[best] = tokens - kept;
                all
            };
            stakes[0] += kept;
            self.counts.spreads += spread as u64;
            self.counts.home += stakes[0] as u64;
            self.counts.staked += tokens as u64;
            for (c, y) in l.said.chunks_exact(self.heads.all).enumerate() {
                if stakes[c] == 0 { continue; }
                let j = self.at[l.who[c] as usize] as usize;
                let flagged = if self.r.revolts { (share_of_first(y[self.heads.revolt], y[self.heads.revolt + 1]) * stakes[c] as f64).floor() as u32 } else { 0 };
                offers[j].push((i, stakes[c], flagged));
                if c > 0 {
                    used[i][c - 1] = true;
                    let back = self.agents[j].links.binary_search(&l.who[0]).unwrap();
                    used[j][back] = true;
                }
            }
        }
        let before: Vec<Arc<Brain>> = self.agents.iter().map(|a| a.brain.clone()).collect();
        for (i, offers) in offers.iter().enumerate() {
            self.agents[i].tokens = offers.iter().map(|o| o.1).sum();
            if offers.is_empty() { continue; }
            let (winner, by_revolt) = self.winner(i, offers);
            self.counts.won += (winner != i) as u64;
            self.counts.revolts += by_revolt as u64;
            if winner != i {
                self.agents[i].brain = if self.r.copies_only { self.copied(&before[winner]) } else { before[winner].clone() };
            }
        }
        self.cut_unused(used);
        self.deliver(post);
        self.clean_up();
        if !self.r.copies_only {
            for i in 0..self.agents.len() {
                let brain = self.agents[i].brain.clone();
                self.agents[i].brain = self.copied(&brain);
            }
        }
        // Words to who is no neighbour any more are forgotten.
        let m = self.r.messages;
        for a in &mut self.agents {
            let mut to = 0;
            for k in 0..a.told.len() {
                if k > 0 && a.links.binary_search(&a.told[k]).is_err() { continue; }
                a.told[to] = a.told[k];
                a.words.copy_within(k * m..(k + 1) * m, to * m);
                to += 1;
            }
            a.told.truncate(to);
            a.words.truncate(to * m);
        }
    }

    /// The largest stake takes the place, unless the small ones together flagged more for a revolt.
    fn winner(&mut self, place: usize, offers: &[(usize, u32, u32)]) -> (usize, bool) {
        let weight = |o: &(usize, u32, u32)| if o.0 == place { o.1 as f64 * self.r.incumbency } else { o.1 as f64 };
        let most = offers.iter().map(weight).fold(0.0, f64::max);
        let top: Vec<usize> = offers.iter().filter(|o| weight(o) == most).map(|o| o.0).collect();
        let hegemon = top[self.luck.pick(top.len())];
        let mut mob: Vec<(usize, u32)> = offers.iter().filter(|o| o.2 > 0 && o.0 != hegemon).map(|o| (o.0, o.2)).collect();
        mob.sort_by_key(|m| m.1);
        let all: u32 = mob.iter().map(|m| m.1).sum();
        let (mut lower, mut k) = (0, 0);
        while k < mob.len() {
            let from = k;
            while k < mob.len() && mob[k].1 == mob[from].1 { lower += mob[k].1; k += 1; }
            if lower as f64 > (all - lower) as f64 + most { return (mob[from + self.luck.pick(k - from)].0, true); }
        }
        (hegemon, false)
    }

    /// Links no token went over are cut. With `prune_needs` only if both ends share so many neighbours, over links that stay.
    fn cut_unused(&mut self, mut used: Vec<Vec<bool>>) {
        let need = self.r.prune_needs;
        let mut cut = vec![];
        // `used` becomes "stays": a link that may not be cut is as good as used.
        let stale: Vec<Vec<bool>> = used.iter().map(|u| u.iter().map(|x| !x).collect()).collect();
        if need > 0 { for u in &mut used { u.fill(true); } }
        for i in 0..self.agents.len() {
            let a = &self.agents[i];
            for (k, &b) in a.links.iter().enumerate() {
                if b < a.id || !stale[i][k] { continue; }
                let j = self.at[b as usize] as usize;
                let other = &self.agents[j].links;
                if need > 0 {
                    let (mut x, mut y, mut shared) = (0, 0, 0);
                    while x < a.links.len() && y < other.len() {
                        match a.links[x].cmp(&other[y]) {
                            std::cmp::Ordering::Less => x += 1,
                            std::cmp::Ordering::Greater => y += 1,
                            std::cmp::Ordering::Equal => { shared += (used[i][x] && used[j][y]) as usize; x += 1; y += 1; }
                        }
                    }
                    if shared < need { continue; }
                    used[i][k] = false;
                    let back = other.binary_search(&a.id).unwrap();
                    used[j][back] = false;
                }
                cut.push((a.id, b));
            }
        }
        self.counts.links_cut += cut.len() as u64;
        for (a, b) in cut { self.part(a, b); }
    }

    // ------------------------------------------------------------ clean-up

    /// The poor and the old die, only the largest piece lives on, and what the dead held is dealt to everybody.
    fn clean_up(&mut self) {
        let limit = self.r.max_age;
        let old = |a: &Agent, now: u32| a.tokens > 0 && limit > 0 && now - a.born >= limit;
        let dying: Vec<u32> = self.agents.iter().filter(|a| a.tokens == 0 || old(a, self.iteration)).map(|a| a.id).collect();
        let starved = self.agents.iter().filter(|a| a.tokens == 0).count() as u64;
        self.counts.starved += starved;
        self.counts.aged += dying.len() as u64 - starved;
        let mut dead = vec![false; self.agents.len()];
        for u in dying {
            dead[self.at[u as usize] as usize] = true;
            let near = std::mem::take(&mut self.of_mut(u).links);
            for &v in &near {
                let links = &mut self.of_mut(v).links;
                let k = links.binary_search(&u).unwrap();
                links.remove(k);
            }
            if self.r.mend { self.close(near); }
        }
        // The first of the largest pieces.
        let mut piece = vec![NONE; self.agents.len()];
        let (mut best, mut pieces, mut todo) = ((0, NONE), 0, vec![]);
        for i in 0..self.agents.len() {
            if dead[i] || piece[i] != NONE { continue; }
            let mut size = 0;
            piece[i] = pieces;
            todo.push(i);
            while let Some(a) = todo.pop() {
                size += 1;
                for &v in &self.agents[a].links {
                    let j = self.at[v as usize] as usize;
                    if piece[j] == NONE { piece[j] = pieces; todo.push(j); }
                }
            }
            if size > best.0 { best = (size, pieces); }
            pieces += 1;
        }
        let (mut pool, mut k) = (0, 0);
        let (at, counts) = (&mut self.at, &mut self.counts);
        self.agents.retain(|a| {
            let stays = !dead[k] && piece[k] == best.1;
            if !stays {
                pool += a.tokens;
                at[a.id as usize] = NONE;
                counts.cut_off += !dead[k] as u64;
            }
            k += 1;
            stays
        });
        for (k, a) in self.agents.iter().enumerate() { self.at[a.id as usize] = k as u32; }
        if self.agents.is_empty() {
            let brain = self.new_brain();
            self.register(self.r.tokens, brain);
        } else {
            self.share_out(pool);
        }
    }

    fn share_out(&mut self, pool: u32) {
        if pool == 0 { return; }
        let got = self.luck.deal(pool, self.agents.len());
        for (a, extra) in self.agents.iter_mut().zip(got) { a.tokens += extra; }
    }

    /// The neighbours of a dead agent close in a ring round the gap: each group of
    /// them that is linked already gets a link to the next, at the one with the fewest links.
    fn close(&mut self, near: Vec<u32>) {
        let mut groups: Vec<Vec<u32>> = vec![];
        for x in near {
            let links = &self.of(x).links;
            let mut touched: Vec<usize> = (0..groups.len()).filter(|&g| groups[g].iter().any(|y| links.binary_search(y).is_ok())).collect();
            if touched.is_empty() { groups.push(vec![x]); continue; }
            let keep = touched.remove(0);
            groups[keep].push(x);
            for g in touched { let more = std::mem::take(&mut groups[g]); groups[keep].extend(more); }
        }
        groups.retain(|g| !g.is_empty());
        let n = groups.len();
        for k in 0..if n >= 3 { n } else { n.saturating_sub(1) } {
            let least = |g: &[u32]| *g.iter().min_by_key(|&&z| (self.of(z).links.len(), z)).unwrap();
            let (a, b) = (least(&groups[k]), least(&groups[(k + 1) % n]));
            self.join(a, b);
        }
    }

    // ------------------------------------------------------------- outside

    pub fn step(&mut self) {
        self.births();
        self.game();
        self.iteration += 1;
        self.counts.steps += 1;
    }

    pub fn size(&self) -> usize { self.agents.len() }
    pub fn extinct(&self) -> bool { self.agents.len() <= self.r.extinct }

    /// Name and tokens of everybody.
    pub fn holdings(&self) -> impl Iterator<Item = (u32, u32)> + '_ { self.agents.iter().map(|a| (a.id, a.tokens)) }

    /// Links by name, each once.
    pub fn links(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.agents.iter().flat_map(|a| a.links.iter().filter(move |&&b| a.id < b).map(move |&b| (a.id, b)))
    }

    /// Links by place, for `structure.rs`.
    pub fn places(&self) -> Vec<(u32, u32)> { self.links().map(|(a, b)| (self.at[a as usize], self.at[b as usize])).collect() }

    /// How the agents live: shares over the steps since the counts were last taken, and the state now.
    pub fn readings(&mut self) -> Vec<(String, f64)> {
        let c = std::mem::take(&mut self.counts);
        let n = self.agents.len().max(1) as f64;
        let part = |a: f64, b: u64| a / b.max(1) as f64;
        let mut held: Vec<u32> = self.agents.iter().map(|a| a.tokens).collect();
        held.sort_unstable();
        let total: f64 = held.iter().map(|&t| t as f64).sum();
        let uneven: f64 = held.iter().enumerate().map(|(i, &t)| (2.0 * i as f64 - n + 1.0) * t as f64).sum();
        let mut ages: Vec<u32> = self.agents.iter().map(|a| self.iteration - a.born).collect();
        ages.sort_unstable();
        let mut kinds: Vec<u32> = self.agents.iter().map(|a| a.brain.name).collect();
        kinds.sort_unstable();
        let common = kinds.chunk_by(|a, b| a == b).map(<[u32]>::len).max().unwrap_or(0);
        kinds.dedup();
        [
            ("births", part(c.births as f64, c.agents)), ("given", part(c.given, c.births)), ("child_links", part(c.child_links as f64, c.births)),
            ("handed", part(c.handed as f64, c.births)), ("starved", part(c.starved as f64, c.agents)), ("aged", part(c.aged as f64, c.agents)),
            ("cut_off", part(c.cut_off as f64, c.agents)), ("won", part(c.won as f64, c.players)), ("revolts", part(c.revolts as f64, c.players)),
            ("spreads", part(c.spreads as f64, c.players)), ("home", part(c.home as f64, c.staked)), ("links_cut", part(c.links_cut as f64, c.players)),
            ("gini", uneven / (n * total)), ("richest", *held.last().unwrap_or(&0) as f64 / total), ("age", ages[ages.len() / 2] as f64),
            ("kinds", kinds.len() as f64 / n), ("commonest", common as f64 / n),
            ("most_links", self.agents.iter().map(|a| a.links.len()).max().unwrap_or(0) as f64),
        ].map(|(k, v)| (k.to_string(), v)).to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_of_half_size() {
        for (x, y) in [(1.0, 1.0), (0.1, 0.09997558593750), (1.0 + 1.0 / 2048.0, 1.0), (1.0 + 3.0 / 2048.0, 1.0 + 2.0 / 1024.0), (-0.3, -0.300048828125), (3e-8, 5.960464477539063e-8), (2e-8, 0.0)] {
            assert_eq!(half(x) as f64, y, "{x}");
        }
    }

    #[test]
    fn tokens_are_kept_and_nobody_breaks_the_rules() {
        for text in ["B1 total_tokens=1500 n_nodes=40", "B2 total_tokens=3000", "B2 total_tokens=3000 valence=0 prune_needs=0", "B1 total_tokens=2000 n_nodes=40 max_age=9 mend_on_death=on"] {
            let mut w = First::new(Rules::parse(text).unwrap());
            for _ in 0..40 {
                w.step();
                assert_eq!(w.holdings().map(|h| h.1).sum::<u32>(), w.r.tokens, "{text}");
                assert!(w.links().all(|(a, b)| w.of(b).links.contains(&a)));
                if w.r.max_age > 0 { assert!(w.agents.iter().all(|a| w.iteration - a.born <= w.r.max_age)); }
            }
        }
    }

    #[test]
    fn unknown_settings_are_refused() {
        for text in ["B3", "B1 islands=on", "B2 valence=many", ""] { assert!(Rules::parse(text).is_err(), "{text}"); }
    }
}
