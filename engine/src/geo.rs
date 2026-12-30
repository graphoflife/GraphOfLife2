//! Graphs grown from points in a box without an edge: first the points, then
//! the links between those that are near each other, then what is done
//! afterwards. No world is played here, and nothing here is a law.
//!
//! `number` holds all settings, `points` puts the points into the box, `tree`
//! finds who is near, `links` makes the links. Chance comes from hashes and
//! mathematics from plain arithmetic, so the lab and the browser grow the same
//! graph to the last bit.

pub mod links;
pub mod number;
pub mod plain;
pub mod points;
pub mod tree;
#[cfg(test)]
mod check;

use crate::{rng::{below, mix, mix2}, structure::Net};
use links::{both_ends, came_out, luck, some, Around, Rule};
pub use number::{table, Recipe, Setting, SETTINGS};
use points::Density;
use std::f64::consts::PI;
use tree::{Spot, Tree};

/// So many points are asked how many others lie around them. That fixes the reach to about one part in a hundred.
const ASKED: usize = 4096;
/// Bars of the small picture that shows how the chance of a link falls.
const BARS: usize = 36;

/// The points and what is known of them. It hangs on a part of the number only, so other links can be tried on the same points.
pub struct Ground { name: String, pub tree: Tree, pub map: Option<Density>, around: Around }

impl Ground {
    fn new(r: &Recipe) -> Ground {
        let (spots, depth, map) = points::points(r);
        let tree = Tree::new(spots, depth);
        let around = Around::new(&tree, ASKED, mix2(r.seed(), 0x6172_6f75));
        Ground { name: r.ground(), tree, map, around }
    }
}

pub struct Grown {
    pub recipe: Recipe,
    pub ground: Ground,
    /// Which points of the ground are left, and how far each reaches by itself where the rule says so.
    pub left: Vec<u32>,
    pub own: Vec<f32>,
    pub net: Net,
    pub facts: Vec<(&'static str, f64)>,
    /// The chance of a link at evenly spaced distances up to `far`: by the rule, and as it came out (below 0: nobody is so far apart).
    pub far: f64,
    pub rule: Vec<f64>,
    pub came: Vec<f64>,
}

impl Grown {
    pub fn new(r: Recipe) -> Grown { Grown::again(r, None) }

    /// Grows a graph. The ground of an earlier one is used again if it is the same.
    pub fn again(r: Recipe, old: Option<Grown>) -> Grown {
        let ground = old.map(|g| g.ground).filter(|g| g.name == r.ground()).unwrap_or_else(|| Ground::new(&r));
        let (t, n) = (&ground.tree, ground.tree.len());
        let made = links::links(&r, t, &ground.around);
        let (left, links) = afterwards(&r, t, made.links);
        let net = Net::from_edges(left.len(), &links);
        let own: Vec<f32> = if made.own.is_empty() { vec![] } else { left.iter().map(|&i| made.own[i as usize]).collect() };

        let lengths: Vec<f64> = links.iter().map(|&(a, b)| t.between(t.spots[left[a as usize] as usize], t.spots[left[b as usize] as usize]).sqrt()).collect();
        let (many, m) = (left.len(), links.len() as f64);
        let mean = 2.0 * m / (many as f64).max(1.0);
        let equal = equal_radius(mean, n as f64 / t.depth, t.depth);
        let of = pieces(&net);
        let largest = of.iter().map(|p| p.len()).max().unwrap_or(0);
        let mut facts = vec![
            ("nodes", many as f64), ("links", m), ("links_per_node", mean), ("placed", n as f64), ("depth", t.depth),
            ("equal_radius", equal), ("mean_length", lengths.iter().sum::<f64>() / m.max(1.0)), ("longest", lengths.iter().fold(0.0, |a, &b| a.max(b))),
            ("most_links", (0..many as u32).map(|i| net.degree(i)).max().unwrap_or(0) as f64), ("lone", of.iter().filter(|p| p.len() == 1).count() as f64),
            ("pieces", of.len() as f64), ("largest", largest as f64 / (many as f64).max(1.0)), ("clustering", net.clustering()), ("in_loops", in_loops(&net)),
        ];
        match r.word("links") {
            "radius" => facts.push(("radius", made.reach)),
            "falls" => facts.push(("reach", made.reach)),
            _ => { let ends = made.own.iter().fold((f32::MAX, 0f32), |a, &b| (a.0.min(b), a.1.max(b))); facts.push(("smallest_radius", ends.0 as f64)); facts.push(("largest_radius", ends.1 as f64)); }
        }
        // Three times as far as an even graph would reach shows nearly all, and never more than there is.
        let far = (3.0 * if mean > 0.0 { equal } else { 0.1 }).min((0.5 + t.depth * t.depth / 4.0).sqrt());
        let rule = Rule::of(&r, n).map_or(vec![], |rule| (0..=4 * BARS).map(|k| rule.chance(far * k as f64 / (4 * BARS) as f64 / made.reach)).collect());
        let came = came_out(&ground.around, n, &lengths, far, BARS);
        Grown { recipe: r, left, own, net, facts, far, rule, came, ground }
    }

    pub fn spot(&self, i: u32) -> Spot { self.ground.tree.spots[self.left[i as usize] as usize] }
    /// Where a point is: 0 to 1 along the wide sides, and 0 to the depth of the box along the short one.
    pub fn place(&self, i: u32) -> [f32; 3] { let p = self.spot(i).map(|v| v as f64 / 4_294_967_296.0); [p[0] as f32, p[1] as f32, (p[2] * self.ground.tree.depth) as f32] }

    /// How crowded it is around each point, against the mean of the box: the points in a ball that would hold 16 others if all were spread evenly.
    pub fn crowds(&self) -> Vec<f32> {
        let t = &self.ground.tree;
        let r = equal_radius(16.0, t.len() as f64 / t.depth, t.depth);
        self.left.iter().map(|&i| ((t.crowd(t.spots[i as usize], r * r) as f64 - 1.0) / 16.0) as f32).collect()
    }

    /// How dense the box is on a flat cut through it, against the mean: `side` rows of `side` places. `z` goes from 0 to 1. None if every place is as likely.
    pub fn slice(&self, z: f64, side: usize) -> Option<Vec<f32>> {
        let map = self.ground.map.as_ref()?;
        let at = |k: usize| (k as f64 + 0.5) / side as f64;
        Some((0..side * side).map(|k| map.read([at(k % side), at(k / side), z]) as f32).collect())
    }

    /// Places and links in one number.
    pub fn fingerprint(&self) -> u64 {
        let mut h = mix(self.left.len() as u64);
        for i in 0..self.left.len() as u32 { let p = self.spot(i); h = mix2(mix2(h, (p[0] as u64) << 32 | p[1] as u64), p[2] as u64); }
        for (a, b) in self.net.edges() { h = mix2(h, both_ends(a, b)); }
        h
    }

    /// The facts as JSON. Every digit is written, so that two computers can be compared.
    pub fn told(&self) -> String {
        let row = |v: &[f64]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
        format!("{{\"address\":\"{}\",\"state\":\"{:016x}\",\"facts\":{{{}}},\"far\":{},\"rule\":[{}],\"came\":[{}]}}", self.recipe.text(), self.fingerprint(),
            self.facts.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect::<Vec<_>>().join(","), self.far, row(&self.rule), row(&self.came))
    }
}

/// The radius of a ball that holds `many` points, if they are spread evenly. In a slab the ball sticks out above and below, and that part is empty.
pub fn equal_radius(many: f64, density: f64, depth: f64) -> f64 {
    let (room, half) = (many / density, depth / 2.0);
    let whole = plain::pow(room * 3.0 / (4.0 * PI), 1.0 / 3.0);
    if whole <= half { whole } else { (room / (2.0 * PI * half) + half * half / 3.0).sqrt() }
}

/// What is done when all links are made, in the order of the table. Gives the points that are left, and the links between them by their new names.
fn afterwards(r: &Recipe, t: &Tree, mut links: Vec<(u32, u32)>) -> (Vec<u32>, Vec<(u32, u32)>) {
    let (n, seed) = (t.len(), mix2(r.seed(), 0x6166_7465));
    let key = |what: u64| mix2(seed, what);
    let length = |&(a, b): &(u32, u32)| t.between(t.spots[a as usize], t.spots[b as usize]).to_bits();
    let keep = |links: &mut Vec<(u32, u32)>, gone: &[bool]| { let mut k = 0; links.retain(|_| { k += 1; !gone[k - 1] }); };
    if r.get("moved") > 0.0 && n > 2 {
        let moves = some(links.len(), r.get("moved"), luck(key(1)));
        let (net, mut new) = (Net::from_edges(n, &links), std::collections::HashSet::new());
        for k in 0..links.len() {
            if !moves[k] { continue; }
            // It stays where it is if it finds nobody new in a few tries.
            for turn in 0..16 {
                let h = mix2(key(2), (k as u64) << 4 | turn);
                let (stays, to) = (if h & 1 == 0 { links[k].0 } else { links[k].1 }, below(h, n as u32));
                if to == stays || net.of(stays).contains(&to) || !new.insert(both_ends(stays, to)) { continue; }
                links[k] = (stays.min(to), stays.max(to));
                break;
            }
        }
    }
    if r.get("cut") > 0.0 {
        let gone = if r.word("which") == "longest" { some(links.len(), r.get("cut"), |k| u64::MAX - length(&links[k])) } else { some(links.len(), r.get("cut"), luck(key(3))) };
        keep(&mut links, &gone);
    }
    let mut here = vec![true; n];
    if r.word("leaves") != "stay" {
        let net = Net::from_edges(n, &links);
        let leaves: Vec<u32> = (0..n as u32).filter(|&i| net.degree(i) == 1).collect();
        if r.word("leaves") == "once" {
            let gone = some(leaves.len(), r.get("plucked"), luck(key(4)));
            for (&i, gone) in leaves.iter().zip(gone) { if gone { here[i as usize] = false; } }
        } else {
            let mut many: Vec<usize> = (0..n as u32).map(|i| net.degree(i)).collect();
            let mut next = leaves;
            while let Some(i) = next.pop() {
                if many[i as usize] != 1 { continue; }
                here[i as usize] = false;
                for &j in net.of(i) { if here[j as usize] { many[j as usize] -= 1; if many[j as usize] == 1 { next.push(j); } } }
            }
        }
        links.retain(|l| here[l.0 as usize] && here[l.1 as usize]);
    }
    if r.count("limit") > 0 {
        let mut order: Vec<(u64, u32)> = links.iter().enumerate().map(|(k, l)| (length(l), k as u32)).collect();
        order.sort_unstable();
        let (mut room, mut gone) = (vec![r.count("limit"); n], vec![true; links.len()]);
        for (_, k) in order {
            let (a, b) = links[k as usize];
            if room[a as usize] > 0 && room[b as usize] > 0 { room[a as usize] -= 1; room[b as usize] -= 1; gone[k as usize] = false; }
        }
        keep(&mut links, &gone);
    }
    let whole = r.word("pieces") == "all";
    if !whole || r.count("lone") + r.count("small_pieces") > 0 {
        let all = pieces(&Net::from_edges(n, &links));
        let all: Vec<_> = all.into_iter().filter(|p| here[p[0] as usize]).collect();
        let most = all.iter().map(|p| p.len()).max().unwrap_or(0);
        let largest = all.iter().position(|p| p.len() == most).unwrap_or(0);
        let (lone, small): (Vec<usize>, Vec<usize>) = (0..all.len()).filter(|&k| whole || k != largest).partition(|&k| all[k].len() == 1);
        let small: Vec<usize> = small.into_iter().filter(|&k| k != largest).collect();
        for (list, share, what) in [(lone, "lone", 5), (small, "small_pieces", 6)] {
            let gone = some(list.len(), if whole { r.get(share) } else { 100.0 }, luck(key(what)));
            for (k, gone) in list.into_iter().zip(gone) { if gone { for &i in &all[k] { here[i as usize] = false; } } }
        }
        links.retain(|l| here[l.0 as usize]);
    }
    let left: Vec<u32> = (0..n as u32).filter(|&i| here[i as usize]).collect();
    let mut name = vec![0; n];
    for (k, &i) in left.iter().enumerate() { name[i as usize] = k as u32; }
    for l in &mut links { *l = (name[l.0 as usize], name[l.1 as usize]); }
    (left, links)
}

/// The points of each piece.
pub fn pieces(net: &Net) -> Vec<Vec<u32>> {
    let (mut seen, mut out) = (vec![false; net.len()], vec![]);
    for root in 0..net.len() as u32 {
        if seen[root as usize] { continue; }
        seen[root as usize] = true;
        let (mut piece, mut k) = (vec![root], 0);
        while k < piece.len() { for &j in net.of(piece[k]) { if !seen[j as usize] { seen[j as usize] = true; piece.push(j); } } k += 1; }
        out.push(piece);
    }
    out
}

/// The share of links that lie in a loop: cut one of them, and its ends still find each other another way.
pub fn in_loops(net: &Net) -> f64 {
    let n = net.len();
    if net.links() == 0 { return 0.0; }
    // `back`: the earliest point that can be reached without the link one came by.
    let (mut when, mut back, mut turn, mut from) = (vec![0u32; n], vec![0u32; n], net.at.clone(), vec![u32::MAX; n]);
    let (mut clock, mut alone, mut path) = (0, 0, vec![]);
    for root in 0..n as u32 {
        if when[root as usize] > 0 { continue; }
        clock += 1;
        (when[root as usize], back[root as usize]) = (clock, clock);
        path.push(root);
        while let Some(&a) = path.last() {
            let i = a as usize;
            if turn[i] < net.at[i + 1] {
                let b = net.to[turn[i] as usize];
                turn[i] += 1;
                if b == from[i] { continue; }
                if when[b as usize] > 0 { back[i] = back[i].min(when[b as usize]); continue; }
                clock += 1;
                (when[b as usize], back[b as usize], from[b as usize]) = (clock, clock, a);
                path.push(b);
            } else {
                path.pop();
                if let Some(&up) = path.last() { back[up as usize] = back[up as usize].min(back[i]); if back[i] > when[up as usize] { alone += 1; } }
            }
        }
    }
    1.0 - alone as f64 / net.links() as f64
}
