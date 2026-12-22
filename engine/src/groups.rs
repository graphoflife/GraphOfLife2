//! Dense groups, and what becomes of them while their members are replaced.
//!
//! A **group** is a set of links. Each of them lies in at least two triangles
//! made of links of the group, and from each one gets to any other by going
//! from triangle to triangle. Its members are the agents at the ends. Groups
//! that only touch in one agent stay two.
//!
//! Two groups at two looks are **the same** if more than half of the members
//! of each are in the other. So a group may change all its members, but not at
//! once. When not one member of an earlier look is left, it was **renewed**,
//! and is compared with this look from then on. At every renewal three things
//! are asked. Did those who are gone die, or do they live on outside? Do the
//! agents that stood beside it, and still live, touch it still? Is it still
//! about as large? So a group that only slides along the network is told apart
//! from one that keeps its place and form.

use crate::rng::{below, mix2};
use crate::structure::{Net, Reading};
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

/// How many looks in a row a group may be out of sight.
const HIDDEN: u64 = 16;
/// Fewer members are no group.
const LEAST: usize = 5;
/// A group with a larger share of all agents is the core of the world.
const CORE: f64 = 0.1;

/// Names are hashes already.
#[derive(Clone, Copy, Default)]
pub struct Plain(u64);
impl Hasher for Plain {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, bytes: &[u8]) { for &b in bytes { self.0 = self.0.rotate_left(8) ^ b as u64; } }
    fn write_u64(&mut self, x: u64) { self.0 = x; }
}
type Names = HashSet<u64, BuildHasherDefault<Plain>>;
type ByName<T> = HashMap<u64, T, BuildHasherDefault<Plain>>;

/// The groups of a network, each as a sorted list of its members. Every link
/// must be in `strong` triangles of its group: two, unless said otherwise.
pub fn groups(net: &Net, strong: u32) -> Vec<Vec<u32>> {
    let n = net.len();
    // Neighbours in order, each with the number of the link.
    let mut at = vec![(0u32, 0u32); net.to.len()];
    let mut ends = Vec::with_capacity(net.links());
    for i in 0..n as u32 {
        let (from, to) = (net.at[i as usize] as usize, net.at[i as usize + 1] as usize);
        for (slot, &j) in at[from..to].iter_mut().zip(net.of(i)) { *slot = (j, 0); }
        at[from..to].sort_unstable();
    }
    let around = |at: &[(u32, u32)], i: u32| net.at[i as usize] as usize..(net.at[i as usize + 1] as usize).min(at.len());
    for i in 0..n as u32 {
        for k in around(&at, i) {
            let j = at[k].0;
            if i > j { continue; }
            let name = ends.len() as u32;
            ends.push((i, j));
            at[k].1 = name;
            let there = around(&at, j);
            let back = there.start + at[there].partition_point(|x| x.0 < i);
            at[back].1 = name;
        }
    }
    let mut on = vec![true; ends.len()];
    // The two other links of every triangle that link `e` is in.
    let triangles = |on: &[bool], e: u32, out: &mut Vec<(u32, u32)>| {
        out.clear();
        let (mut a, mut b) = ends[e as usize];
        if net.degree(a) > net.degree(b) { std::mem::swap(&mut a, &mut b); }
        let other = &at[around(&at, b)];
        for &(c, x) in &at[around(&at, a)] {
            if !on[x as usize] || c == b { continue; }
            if let Ok(k) = other.binary_search_by_key(&c, |y| y.0) {
                if on[other[k].1 as usize] { out.push((x, other[k].1)); }
            }
        }
    };
    let mut found = vec![];
    let mut count: Vec<u32> = (0..ends.len() as u32).map(|e| { triangles(&on, e, &mut found); found.len() as u32 }).collect();
    let mut weak: Vec<u32> = (0..ends.len() as u32).filter(|&e| count[e as usize] < strong).collect();
    while let Some(e) = weak.pop() {
        if !on[e as usize] { continue; }
        triangles(&on, e, &mut found);
        on[e as usize] = false;
        for x in found.iter().flat_map(|t| [t.0, t.1]) {
            count[x as usize] -= 1;
            if count[x as usize] == strong - 1 { weak.push(x); }
        }
    }
    let mut seen = vec![false; ends.len()];
    let mut out = vec![];
    for root in 0..ends.len() as u32 {
        if !on[root as usize] || seen[root as usize] { continue; }
        seen[root as usize] = true;
        let mut stack = vec![root];
        let mut members = vec![];
        while let Some(e) = stack.pop() {
            members.extend([ends[e as usize].0, ends[e as usize].1]);
            triangles(&on, e, &mut found);
            for x in found.iter().flat_map(|t| [t.0, t.1]) {
                if !std::mem::replace(&mut seen[x as usize], true) { stack.push(x); }
            }
        }
        members.sort_unstable();
        members.dedup();
        if members.len() >= LEAST { out.push(members); }
    }
    out
}

/// As many agents that hang together, grown from one drawn by chance.
fn drawn(net: &Net, size: usize, luck: u64) -> Vec<u32> {
    let mut out = vec![below(luck, net.len() as u32)];
    let mut have: HashSet<u32> = out.iter().copied().collect();
    let mut head = 0;
    while head < out.len() && out.len() < size {
        for &j in net.of(out[head]) { if out.len() < size && have.insert(j) { out.push(j); } }
        head += 1;
    }
    out
}

/// A network at one look: who stands at each place, and whose child it is.
pub struct Look<'a> {
    pub step: u64,
    pub net: &'a Net,
    pub name: &'a [u64],
    pub parent: &'a [u64],
}

/// One group from its first look to its last.
#[derive(Clone, Debug, Default)]
pub struct Life {
    pub first: u64,
    pub last: u64,
    pub looks: u64,
    /// How many members it had at its first look, and who they are now.
    pub start: usize,
    pub members: Vec<u64>,
    /// The largest share of all agents it ever had.
    pub share: f64,
    pub renewed: u32,
    /// Added up over all renewals: members that are gone, and of these the dead.
    pub gone: u32,
    pub dead: u32,
    /// The same for the members then: all, and those whose parent was a member.
    pub new: u32,
    pub heirs: u32,
    /// Agents that stood beside it and still live, and of these those it still touches.
    pub beside: u32,
    pub touched: u32,
    /// The look (not the step) at which it was last seen.
    seen: u64,
    compared: Vec<u64>,
    around: Vec<u64>,
    ever: Names,
}

/// What became of a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// At some look it held more than a tenth of all agents.
    Core,
    /// There to the end, and some of its first members too.
    Kept,
    /// Gone before all its first members were.
    Ended,
    /// Renewed, but most of those who are gone live on outside.
    Slid,
    /// Renewed, but it left most of those who stood beside it.
    Moved,
    /// Renewed, but now more than twice or less than half as large.
    Reshaped,
    /// Renewed in its place, and still of its size.
    Outlived,
}
pub const KINDS: [(Kind, &str); 7] = [(Kind::Core, "core"), (Kind::Kept, "kept"), (Kind::Ended, "ended"), (Kind::Slid, "slid"),
                                      (Kind::Moved, "moved"), (Kind::Reshaped, "reshaped"), (Kind::Outlived, "outlived")];

impl Life {
    pub fn kind(&self, open: bool) -> Kind {
        let size = self.members.len();
        if self.share > CORE { Kind::Core }
        else if self.renewed == 0 { if open { Kind::Kept } else { Kind::Ended } }
        else if self.dead * 2 < self.gone { Kind::Slid }
        else if self.touched * 2 < self.beside { Kind::Moved }
        else if size > 2 * self.start || size * 2 < self.start { Kind::Reshaped }
        else { Kind::Outlived }
    }
}

/// Some agents of the first look, and when half of them were dead.
struct Cohort {
    names: Vec<u64>,
    by_chance: bool,
    half: Option<u64>,
}

/// How many are in both of two sorted lists.
fn both(a: &[u64], b: &[u64]) -> usize {
    let (mut i, mut j, mut out) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            _ => { out += 1; i += 1; j += 1; }
        }
    }
    out
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_unstable_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

/// Follows all groups from look to look.
pub struct Follower {
    strong: u32,
    looks: u64,
    steps: (u64, u64),
    open: Vec<Life>,
    /// Those that are gone. Of most only the length is kept, by how it ended.
    renewed: Vec<Life>,
    short: Vec<(Kind, u64)>,
    /// How groups ended, in looks they had lived: members dead, in another group, or come apart.
    ends: [u64; 3],
    cohorts: Vec<Cohort>,
    /// At the last look, and added up over all: groups, agents in them, agents.
    now: [u64; 3],
    sum: [u64; 3],
    twins: Vec<f64>,
}

impl Follower {
    pub fn new(strong: u32) -> Follower {
        Follower { strong, looks: 0, steps: (0, 0), open: vec![], renewed: vec![], short: vec![], ends: [0; 3],
                   cohorts: vec![], now: [0; 3], sum: [0; 3], twins: vec![] }
    }

    fn count(&mut self, step: u64) {
        if self.looks == 0 { self.steps.0 = step; }
        self.steps.1 = step;
        self.looks += 1;
        for k in 0..3 { self.sum[k] += self.now[k]; }
    }

    /// A look at a network that did not change since the last one. Says
    /// whether that was enough; if not, a full look is needed.
    pub fn again(&mut self, step: u64) -> bool {
        if self.looks == 0 || self.open.iter().any(|l| l.seen < self.looks) { return false; }
        self.count(step);
        for l in &mut self.open {
            l.last = step;
            l.looks += 1;
            l.seen = self.looks;
        }
        true
    }

    /// Counts the groups after the links were dealt out by chance.
    pub fn twin(&mut self, net: &Net, luck: u64) { self.twins.push(groups(&net.twin(luck), self.strong).len() as f64); }

    pub fn look(&mut self, l: &Look) {
        let found = groups(l.net, self.strong);
        let alive: Names = l.name.iter().copied().collect();
        let names: Vec<Vec<u64>> = found.iter().map(|g| {
            let mut v: Vec<u64> = g.iter().map(|&i| l.name[i as usize]).collect();
            v.sort_unstable();
            v
        }).collect();
        let mut homes: ByName<Vec<u32>> = ByName::default();
        for (g, v) in names.iter().enumerate() { for &x in v { homes.entry(x).or_default().push(g as u32); } }
        self.now = [found.len() as u64, homes.len() as u64, l.net.len() as u64];
        if self.looks == 0 {
            for (g, v) in names.iter().enumerate() {
                let chance = drawn(l.net, v.len(), mix2(l.step, g as u64)).iter().map(|&i| l.name[i as usize]).collect();
                self.cohorts.push(Cohort { names: v.clone(), by_chance: false, half: None });
                self.cohorts.push(Cohort { names: chance, by_chance: true, half: None });
            }
        }
        self.count(l.step);
        for c in self.cohorts.iter_mut().filter(|c| c.half.is_none()) {
            if c.names.iter().filter(|x| alive.contains(x)).count() * 2 <= c.names.len() { c.half = Some(l.step - self.steps.0); }
        }

        // Which old group shares members with which new one? The most alike are joined first.
        let mut pairs = vec![];
        for (o, life) in self.open.iter().enumerate() {
            let mut near: Vec<u32> = life.members.iter().filter_map(|x| homes.get(x)).flatten().copied().collect();
            near.sort_unstable();
            near.dedup();
            for g in near {
                let shared = both(&life.members, &names[g as usize]);
                let larger = life.members.len().max(names[g as usize].len());
                if shared * 2 > larger { pairs.push((shared as f64 / larger as f64, o, g as usize)); }
            }
        }
        pairs.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| (a.1, &names[a.2]).cmp(&(b.1, &names[b.2]))));
        let mut next = vec![None; self.open.len()];
        let mut taken = vec![false; names.len()];
        for (_, o, g) in pairs {
            if next[o].is_none() && !taken[g] { (next[o], taken[g]) = (Some(g), true); }
        }

        let around = |g: usize| -> Vec<u64> {
            let mut v: Vec<u64> = found[g].iter().flat_map(|&i| l.net.of(i)).filter(|j| found[g].binary_search(j).is_err()).map(|&j| l.name[j as usize]).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        let mut open = vec![];
        for (o, mut life) in std::mem::take(&mut self.open).into_iter().enumerate() {
            let Some(g) = next[o] else {
                if self.looks - life.seen <= HIDDEN { open.push(life); continue; }
                let half = |n: usize| n * 2 >= life.members.len();
                let how = if half(life.members.iter().filter(|x| !alive.contains(x)).count()) { 0 }
                    else if names.iter().any(|v| half(both(v, &life.members))) { 1 } else { 2 };
                self.ends[how] += life.looks;
                if life.renewed > 0 { self.renewed.push(life); } else { self.short.push((life.kind(false), life.looks)); }
                continue;
            };
            let new = &names[g];
            life.last = l.step;
            life.looks += 1;
            life.seen = self.looks;
            life.share = life.share.max(new.len() as f64 / l.net.len() as f64);
            life.ever.extend(new);
            life.members.clone_from(new);
            if both(&life.compared, new) == 0 {
                let beside = around(g);
                let count = |v: &[u64], f: &dyn Fn(&u64) -> bool| v.iter().filter(|x| f(x)).count() as u32;
                life.renewed += 1;
                life.gone += life.compared.len() as u32;
                life.dead += count(&life.compared, &|x| !alive.contains(x));
                life.new += new.len() as u32;
                life.heirs += found[g].iter().filter(|&&i| life.ever.contains(&l.parent[i as usize])).count() as u32;
                life.beside += count(&life.around, &|x| alive.contains(x));
                life.touched += count(&life.around, &|x| beside.binary_search(x).is_ok() || new.binary_search(x).is_ok());
                life.compared.clone_from(new);
                life.around = beside;
            }
            open.push(life);
        }
        for g in (0..names.len()).filter(|&g| !taken[g]) {
            open.push(Life {
                first: l.step, last: l.step, looks: 1, start: names[g].len(), members: names[g].clone(), seen: self.looks,
                share: names[g].len() as f64 / l.net.len() as f64, compared: names[g].clone(), around: around(g),
                ever: names[g].iter().copied().collect(), ..Life::default()
            });
        }
        self.open = open;
    }

    /// Every group that was renewed, and what became of it.
    pub fn renewed(&self) -> Vec<(Kind, &Life)> {
        self.renewed.iter().map(|l| (l.kind(false), l)).chain(self.open.iter().filter(|l| l.renewed > 0).map(|l| (l.kind(true), l))).collect()
    }

    /// Shares are shares of all looks at all groups: pick a look and a group
    /// in it by chance, and this is how often it is of that kind.
    pub fn read(&self) -> Reading {
        let looks = self.looks.max(1) as f64;
        let mut lives: Vec<(Kind, u64)> = self.short.clone();
        lives.extend(self.open.iter().filter(|l| l.renewed == 0).map(|l| (l.kind(true), l.looks)));
        lives.extend(self.renewed().iter().map(|(k, l)| (*k, l.looks)));
        let all = lives.iter().map(|l| l.1).sum::<u64>().max(1) as f64;
        let mut out: Reading = vec![];
        let mut put = |name: &str, v: f64| out.push((name.to_string(), v));
        put("looks", self.looks as f64);
        put("groups", self.sum[0] as f64 / looks);
        put("twin_groups", self.twins.iter().fold(0.0, |a, b| a + b) / self.twins.len().max(1) as f64);
        put("group_size", self.sum[1] as f64 / self.sum[0].max(1) as f64);
        put("in_groups", self.sum[1] as f64 / self.sum[2].max(1) as f64);
        for (kind, name) in KINDS {
            put(name, lives.iter().filter(|l| l.0 == kind).map(|l| l.1).sum::<u64>() as f64 / all);
            put(&format!("{name}_lives"), lives.iter().filter(|l| l.0 == kind).count() as f64);
        }
        put("outlived_3", self.renewed().iter().filter(|(k, l)| *k == Kind::Outlived && l.renewed >= 3).map(|(_, l)| l.looks).sum::<u64>() as f64 / all);
        // How long the group lives that one meets at a look.
        lives.sort_unstable_by_key(|l| l.1);
        let mut sum = 0;
        put("life", lives.iter().find(|l| { sum += l.1; sum as f64 * 2.0 >= all }).map_or(0, |l| l.1) as f64);
        let ends = self.ends.iter().sum::<u64>().max(1) as f64;
        for (name, x) in ["ends_dead", "ends_in_another", "ends_apart"].iter().zip(self.ends) { put(name, x as f64 / ends); }
        // Steps until half of the agents in a group were dead, and in as many drawn by chance.
        // Where that never came, all steps are taken, and the share says how often it came.
        for (name, chance) in [("half_dead", false), ("drawn_half_dead", true)] {
            let of = || self.cohorts.iter().filter(move |c| c.by_chance == chance);
            put(name, median(of().map(|c| c.half.unwrap_or(self.steps.1 - self.steps.0) as f64).collect()));
            put(&format!("{name}_share"), of().filter(|c| c.half.is_some()).count() as f64 / of().count().max(1) as f64);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::known;
    use std::collections::BTreeSet;

    /// A small world whose groups are planted: agents by name, and links between names.
    struct Toy { luck: u64, last: u64, parent: std::collections::BTreeMap<u64, u64>, links: BTreeSet<(u64, u64)>, step: u64 }

    impl Toy {
        /// So many agents, linked by chance, three links for every two agents: no groups.
        fn new(agents: u64, luck: u64) -> Toy {
            let mut t = Toy { luck, last: 0, parent: Default::default(), links: BTreeSet::new(), step: 0 };
            for _ in 0..agents { t.born(0); }
            for (a, b) in known::random(agents as u32, agents as usize * 3 / 2, luck).edges() { t.link(a as u64 + 1, b as u64 + 1); }
            t
        }
        fn chance(&mut self, n: usize) -> usize { self.luck = mix2(self.luck, 1); below(self.luck, n as u32) as usize }
        fn born(&mut self, parent: u64) -> u64 { self.last += 1; self.parent.insert(self.last, parent); self.last }
        fn link(&mut self, a: u64, b: u64) { if a != b { self.links.insert((a.min(b), a.max(b))); } }
        fn cut(&mut self, a: u64, b: u64) { self.links.remove(&(a.min(b), a.max(b))); }
        fn around(&self, a: u64) -> Vec<u64> { self.links.iter().filter(|l| l.0 == a || l.1 == a).map(|l| l.0 + l.1 - a).collect() }
        fn dies(&mut self, a: u64) { self.links.retain(|l| l.0 != a && l.1 != a); self.parent.remove(&a); }
        /// A group: seven of ten possible links, and one link to somebody outside for each member.
        fn plant(&mut self, size: usize, outside: usize) -> Vec<u64> {
            let g: Vec<u64> = (0..size).map(|_| self.born(0)).collect();
            for (k, &a) in g.iter().enumerate() {
                for &b in &g[..k] { if self.chance(10) < 7 { self.link(a, b); } }
                let far = self.chance(outside) as u64 + 1;
                self.link(a, far);
            }
            g
        }
        /// One member dies. The child of another takes its place: its links to
        /// outside, and links to seven of ten members, whoever they are.
        fn replace(&mut self, g: &mut [u64]) {
            let k = self.chance(g.len());
            let (old, parent) = (g[k], g[(k + 1) % g.len()]);
            let around = self.around(old);
            self.dies(old);
            g[k] = self.born(parent);
            for x in around { if !g.contains(&x) { self.link(g[k], x); } }
            for &x in g.iter() { if x == parent || self.chance(10) < 7 { self.link(g[k], x); } }
        }
        fn seen(&mut self, f: &mut Follower) {
            self.step += 1;
            let name: Vec<u64> = self.parent.keys().copied().collect();
            let parent: Vec<u64> = self.parent.values().copied().collect();
            let at = |x: u64| name.binary_search(&x).unwrap() as u32;
            let edges: Vec<(u32, u32)> = self.links.iter().map(|l| (at(l.0), at(l.1))).collect();
            f.look(&Look { step: self.step, net: &Net::from_edges(name.len(), &edges), name: &name, parent: &parent });
        }
    }

    fn at(f: &Follower, name: &str) -> f64 { f.read().iter().find(|x| x.0 == name).unwrap().1 }

    #[test]
    fn groups_by_hand() {
        let full = |from: u32, n: u32| (0..n).flat_map(move |a| (0..a).map(move |b| (b + from, a + from))).collect::<Vec<_>>();
        // Two groups that touch in one agent stay two. A ring joins them too.
        let mut e = full(0, 5);
        e.extend(full(4, 6));
        e.extend([(9, 10), (10, 11), (11, 0)]);
        assert_eq!(groups(&Net::from_edges(12, &e), 2), vec![vec![0, 1, 2, 3, 4], vec![4, 5, 6, 7, 8, 9]]);
        // A strip of triangles hangs on single links only.
        let strip: Vec<(u32, u32)> = (0..20).flat_map(|i| [(i, i + 1), (i, i + 2)]).collect();
        assert!(groups(&Net::from_edges(22, &strip), 2).is_empty());
        assert_eq!(groups(&Net::from_edges(22, &strip), 1).len(), 1);
        assert!(groups(&known::grid(20), 1).is_empty());
    }

    /// The same found the slow way, from the words of the definition.
    #[test]
    fn groups_the_slow_way() {
        let mut some = 0;
        for seed in 0..300 {
            let n = 8 + below(mix2(seed, 1), 8);
            let net = known::random(n, (n * (n - 1) / 4) as usize, seed);
            let mut left = net.edges();
            let has = |v: &[(u32, u32)], a: u32, b: u32| v.contains(&(a.min(b), a.max(b)));
            loop {
                let strong: Vec<_> = left.iter().copied().filter(|&(a, b)| (0..n).filter(|&c| has(&left, a, c) && has(&left, b, c)).count() >= 2).collect();
                if strong.len() == left.len() { break; }
                left = strong;
            }
            let mut want = vec![];
            let mut free: BTreeSet<_> = left.iter().copied().collect();
            while let Some(&root) = free.iter().next() {
                free.remove(&root);
                let mut part = vec![root];
                let mut k = 0;
                while k < part.len() {
                    let (a, b) = part[k];
                    k += 1;
                    for c in 0..n {
                        if !has(&left, a, c) || !has(&left, b, c) { continue; }
                        for x in [(a.min(c), a.max(c)), (b.min(c), b.max(c))] { if free.remove(&x) { part.push(x); } }
                    }
                }
                let who: BTreeSet<u32> = part.iter().flat_map(|l| [l.0, l.1]).collect();
                if who.len() >= LEAST { want.push(who.into_iter().collect::<Vec<_>>()); }
            }
            let mut got = groups(&net, 2);
            want.sort();
            got.sort();
            some += want.len();
            assert_eq!(got, want, "seed {seed}");
        }
        assert!(some > 100, "{some}");
    }

    #[test]
    fn planted_groups_outlive_their_members() {
        for luck in 1..4 {
            let (mut t, mut f) = (Toy::new(600, luck), Follower::new(2));
            let mut g: Vec<Vec<u64>> = (0..20).map(|k| t.plant(8 + k % 9, 600)).collect();
            for step in 0..400 {
                for k in 0..20 { if (step + k) % 3 == 0 { t.replace(&mut g[k]); } }
                t.seen(&mut f);
            }
            assert!((at(&f, "groups") - 20.0).abs() < 1.5, "{}", at(&f, "groups"));
            assert!(at(&f, "outlived") > 0.95 && at(&f, "outlived_3") > 0.6, "{:?}", f.read());
            // Outside the groups nobody dies.
            assert!(at(&f, "half_dead_share") == 1.0 && at(&f, "half_dead") < 40.0 && at(&f, "drawn_half_dead") > 100.0, "{:?}", f.read());
            let all = |of: &dyn Fn(&Life) -> u32| f.renewed().iter().map(|(_, l)| of(l)).sum::<u32>();
            assert!(all(&|l| l.heirs) * 10 > 9 * all(&|l| l.new) && all(&|l| l.dead) * 10 > 9 * all(&|l| l.gone));
        }
    }

    /// Five of twelve members replaced between two looks are no trouble, seven are too many.
    #[test]
    fn fast_replacement_is_followed_up_to_a_limit() {
        for (each, least, most) in [(1, 0.95, 1.0), (3, 0.95, 1.0), (5, 0.8, 1.0), (7, 0.0, 0.3)] {
            let (mut t, mut f) = (Toy::new(600, 7), Follower::new(2));
            let mut g: Vec<Vec<u64>> = (0..10).map(|_| t.plant(12, 600)).collect();
            for _ in 0..100 {
                for v in &mut g { for _ in 0..each { t.replace(v); } }
                t.seen(&mut f);
            }
            assert!((least..=most).contains(&at(&f, "outlived")), "{each} of 12: {:?}", f.read());
        }
    }

    #[test]
    fn planted_groups_that_come_apart_end() {
        let (mut t, mut f) = (Toy::new(600, 1), Follower::new(2));
        let g: Vec<Vec<u64>> = (0..20).map(|_| t.plant(12, 600)).collect();
        for _ in 0..200 {
            for v in &g {
                // One link of the group goes to somebody outside.
                let inside: Vec<_> = t.links.iter().copied().filter(|l| v.contains(&l.0) && v.contains(&l.1)).collect();
                if inside.is_empty() { continue; }
                let (a, b) = inside[t.chance(inside.len())];
                let far = t.chance(600) as u64 + 1;
                t.cut(a, b);
                t.link(a, far);
            }
            t.seen(&mut f);
        }
        assert!(at(&f, "ended") > 0.99 && at(&f, "outlived_lives") == 0.0, "{:?}", f.read());
        assert!(at(&f, "life") < 60.0 && at(&f, "ends_apart") > 0.9, "{:?}", f.read());
    }

    #[test]
    fn where_nothing_is_planted_nothing_is_found() {
        let (mut t, mut f) = (Toy::new(800, 1), Follower::new(2));
        for _ in 0..200 {
            for _ in 0..10 {
                let all: Vec<u64> = t.parent.keys().copied().collect();
                let (old, parent) = (all[t.chance(all.len())], all[t.chance(all.len())]);
                if old == parent { continue; }
                let around = t.around(old);
                t.dies(old);
                let child = t.born(parent);
                t.link(child, parent);
                for _ in 1..around.len() { let x = all[t.chance(all.len())]; if x != old { t.link(child, x); } }
            }
            t.seen(&mut f);
        }
        assert!(at(&f, "groups") < 0.1, "{:?}", f.read());
    }

    #[test]
    fn a_group_that_slides_or_moves_does_not_stay() {
        // Everybody stands in a long row. Five in a row are linked to each other, and the five are others at every look.
        let (mut t, mut f) = (Toy::new(400, 1), Follower::new(2));
        t.links.clear();
        for i in 1..400 { t.link(i, i + 1); }
        for from in 1..100 {
            for a in from..from + 6 { for b in a + 2..from + 6 { t.link(a, b); } }
            t.seen(&mut f);
            for b in from + 2..from + 6 { t.cut(from, b); }
        }
        assert_eq!(at(&f, "slid"), 1.0, "{:?}", f.read());
        // A road that stays. The group is born ahead and dies behind.
        let (mut t, mut f) = (Toy::new(400, 1), Follower::new(2));
        t.links.clear();
        for i in 1..400 { t.link(i, i + 1); }
        let mut g: Vec<u64> = vec![];
        for road in 1..100 {
            if g.len() == 6 { let old = g.remove(0); t.dies(old); }
            let child = t.born(g.last().copied().unwrap_or(0));
            for &x in &g { t.link(child, x); }
            t.link(child, road);
            g.push(child);
            if g.len() == 6 { t.seen(&mut f); }
        }
        assert_eq!(at(&f, "moved"), 1.0, "{:?}", f.read());
    }

    #[test]
    fn a_core_and_a_world_that_rests_are_no_finding() {
        let (mut t, mut f) = (Toy::new(100, 1), Follower::new(2));
        let mut g = t.plant(30, 100);
        for _ in 0..400 { t.replace(&mut g); t.seen(&mut f); }
        assert!(at(&f, "core") > 0.99, "{:?}", f.read());

        let (mut t, mut f) = (Toy::new(600, 1), Follower::new(2));
        for _ in 0..10 { t.plant(12, 600); }
        t.seen(&mut f);
        for step in 2..100 { assert!(f.again(step)); }
        assert_eq!((at(&f, "kept"), at(&f, "kept_lives"), at(&f, "life")), (1.0, 10.0, 99.0));
        // And after the links are dealt out by chance there is no group.
        let net = known::random(600, 900, 1);
        f.twin(&net, 1);
        assert_eq!(at(&f, "twin_groups"), 0.0);
    }
}
