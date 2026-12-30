//! Where to draw each agent: linked agents pull on each other, all agents push
//! each other apart. Far crowds push as one (an octree), so a frame costs
//! about n log n. In two dimensions the third coordinate is held at zero.
//!
//! This is only a picture. Nothing in a world depends on it.

use crate::life::world::World as Life;
use crate::rng::mix2;
use crate::structure::Net;
use crate::world::World;

/// What a layout must know of a network.
pub trait Near {
    fn everyone(&self) -> Vec<u32>;
    fn degree(&self, i: u32) -> usize;
    fn each(&self, i: u32, f: impl FnMut(u32));
}

/// What is born and dies while it is drawn. A place may go to somebody else, a name never.
pub trait Alive: Near {
    fn places(&self) -> usize;
    fn name(&self, i: u32) -> u64;
}

impl Alive for World {
    fn places(&self) -> usize { self.id.len() }
    fn name(&self, i: u32) -> u64 { self.id[i as usize] }
}

impl Near for World {
    fn everyone(&self) -> Vec<u32> { self.live.clone() }
    fn degree(&self, i: u32) -> usize { World::degree(self, i) }
    fn each(&self, i: u32, mut f: impl FnMut(u32)) { for l in &self.links[i as usize] { f(l.to); } }
}

impl Alive for Life {
    fn places(&self) -> usize { self.id.len() }
    fn name(&self, i: u32) -> u64 { self.id[i as usize] }
}

impl Near for Life {
    fn everyone(&self) -> Vec<u32> { self.live.clone() }
    fn degree(&self, i: u32) -> usize { Life::degree(self, i) }
    fn each(&self, i: u32, mut f: impl FnMut(u32)) { for l in &self.links[i as usize] { f(l.to); } }
}

impl Near for Net {
    fn everyone(&self) -> Vec<u32> { (0..self.len() as u32).collect() }
    fn degree(&self, i: u32) -> usize { Net::degree(self, i) }
    fn each(&self, i: u32, mut f: impl FnMut(u32)) { for &j in self.of(i) { f(j); } }
}

#[derive(Default)]
pub struct Layout {
    pub at: Vec<[f32; 3]>,
    speed: Vec<[f32; 3]>,
    id: Vec<u64>,
    cells: Vec<Cell>,
    pub flat: bool,
    pub heat: f32,
}

#[derive(Clone, Copy)]
struct Cell {
    centre: [f32; 3],
    mass: f32,
    /// First of eight cells below, or 0.
    below: u32,
}

const EMPTY: Cell = Cell { centre: [0.0; 3], mass: 0.0, below: 0 };

fn scatter(h: u64, by: f32) -> [f32; 3] {
    let part = |k: u32| ((h >> k & 0xFFFF) as f32 / 65535.0 - 0.5) * by;
    [part(0), part(16), part(32)]
}

impl Layout {
    pub fn new(flat: bool) -> Layout { Layout { flat, ..Layout::default() } }

    /// Newcomers start beside a neighbour that already has its place.
    pub fn follow(&mut self, w: &impl Alive) {
        let (n, live) = (w.places(), w.everyone());
        self.at.resize(n, [0.0; 3]);
        self.speed.resize(n, [0.0; 3]);
        self.id.resize(n, 0);
        let first = self.heat == 0.0;
        if first {
            // The founders' ring, drawn as one. In space it swings up and down like the seam of a
            // tennis ball: as wide in all three directions, and neighbours stay beside each other.
            let m = live.len() as f32;
            let r = m * if self.flat { 0.16 } else { 0.093 } + 1.0;
            for (k, &i) in live.iter().enumerate() {
                let a = k as f32 / m * std::f32::consts::TAU;
                let s = scatter(w.name(i), 1.0);
                let p = if self.flat { [a.cos(), a.sin(), 0.0] } else {
                    [0.7 * a.cos() + 0.3 * (3.0 * a).cos(), 0.7 * a.sin() - 0.3 * (3.0 * a).sin(), 0.917 * (2.0 * a).sin()]
                };
                self.at[i as usize] = [r * p[0] + s[0], r * p[1] + s[1], if self.flat { 0.0 } else { r * p[2] + s[2] }];
                self.id[i as usize] = w.name(i);
            }
            self.heat = 1.0;
            return;
        }
        for &i in &live {
            let u = i as usize;
            if self.id[u] == w.name(i) { continue; }
            let mut near = None;
            w.each(i, |j| if near.is_none() && self.id[j as usize] == w.name(j) { near = Some(j as usize); });
            let s = scatter(mix2(w.name(i), 3), 1.5);
            let p = near.map_or([0.0; 3], |j| self.at[j]);
            self.at[u] = [p[0] + s[0], p[1] + s[1], if self.flat { 0.0 } else { p[2] + s[2] }];
            self.speed[u] = [0.0; 3];
            self.id[u] = w.name(i);
        }
        self.heat = self.heat.max(0.35);
    }

    /// Where the living move up to fill the gaps of the dead: everybody keeps its spot, by name.
    pub fn move_up(&mut self, w: &impl Alive) {
        let was: std::collections::HashMap<u64, usize> = self.id.iter().enumerate().map(|(k, &id)| (id, k)).collect();
        let from: Vec<Option<usize>> = (0..w.places() as u32).map(|i| was.get(&w.name(i)).copied()).collect();
        let pick = |v: &[[f32; 3]]| from.iter().map(|k| k.map_or([0.0; 3], |k| v[k])).collect();
        (self.at, self.speed) = (pick(&self.at), pick(&self.speed));
        self.id = from.iter().map(|k| k.map_or(u64::MAX, |k| self.id[k])).collect();
    }

    /// A still network, laid out from a flat disc in one go.
    pub fn still(net: &Net, rounds: u32) -> Layout {
        let n = net.len();
        let at = (0..n).map(|i| {
            let (a, r) = (i as f32 * 2.399_963, (i as f32 + 0.5).sqrt() * 1.5);
            [r * a.cos(), r * a.sin(), 0.0]
        }).collect();
        let mut l = Layout { at, speed: vec![[0.0; 3]; n], flat: true, heat: 1.0, ..Layout::default() };
        for _ in 0..rounds { l.relax(net); }
        l
    }

    /// A still network in space, from its links alone. Neighbours are merged again and again until few are left. These
    /// find their places first, and then each group makes room for its members. So a large network does not begin as a tangle.
    pub fn loose(net: &Net, seed: u64) -> Layout {
        let n = net.len();
        let (few, group) = if n > 40 { net.merged(seed) } else { Default::default() };
        let from = |i: usize, by: f32| scatter(mix2(seed, i as u64), by);
        let at = if n > 40 && few.len() * 10 < n * 9 {
            let mut first = Layout::loose(&few, mix2(seed, u64::MAX));
            for _ in 0..(400_000 / few.len()).clamp(12, 100) { first.relax(&few); }
            let wider = (n as f32 / few.len() as f32).cbrt();
            (0..n).map(|i| { let (p, s) = (first.at[group[i] as usize], from(i, 1.5)); std::array::from_fn(|k| p[k] * wider + s[k]) }).collect()
        } else { (0..n).map(|i| from(i, 3.0 * (n as f32).cbrt())).collect() };
        Layout { at, speed: vec![[0.0; 3]; n], heat: 0.6, ..Layout::default() }
    }

    pub fn relax(&mut self, w: &impl Near) {
        let live = w.everyone();
        if live.is_empty() { return; }
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for &i in &live {
            for k in 0..3 {
                low[k] = low[k].min(self.at[i as usize][k]);
                high[k] = high[k].max(self.at[i as usize][k]);
            }
        }
        let width = (0..3).map(|k| high[k] - low[k]).fold(1e-3, f32::max) * 1.001;
        self.cells.clear();
        self.cells.push(EMPTY);
        for &i in &live { self.put(self.at[i as usize], low, width); }
        for c in &mut self.cells { if c.mass > 0.0 { for k in 0..3 { c.centre[k] /= c.mass; } } }
        let mut stack: Vec<(u32, f32)> = vec![];
        for &i in &live {
            let u = i as usize;
            let p = self.at[u];
            let mut f = [0f32; 3];
            stack.push((0, width));
            while let Some((c, size)) = stack.pop() {
                let cell = self.cells[c as usize];
                if cell.mass == 0.0 { continue; }
                let d = [p[0] - cell.centre[0], p[1] - cell.centre[1], p[2] - cell.centre[2]];
                let r2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
                if cell.below == 0 || size * size < 0.8 * r2 {
                    let push = cell.mass / (r2 + 0.3);
                    for k in 0..3 { f[k] += d[k] * push; }
                } else {
                    for k in 0..8 { stack.push((cell.below + k, size * 0.5)); }
                }
            }
            let at = &self.at;
            w.each(i, |j| {
                let q = at[j as usize];
                // Hubs are pulled by many, so each of their links pulls them less.
                let pull = 1.0 / (w.degree(i).min(w.degree(j)) as f32).max(1.0).sqrt();
                for k in 0..3 { f[k] -= (p[k] - q[k]) * pull; }
            });
            let v = &mut self.speed[u];
            for k in 0..3 { v[k] = (v[k] + f[k] * 0.09 * self.heat) * 0.72; }
            let fast = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            if fast > 6.0 { for x in v.iter_mut() { *x *= 6.0 / fast; } }
        }
        for &i in &live {
            let u = i as usize;
            for k in 0..if self.flat { 2 } else { 3 } { self.at[u][k] += self.speed[u][k]; }
            if self.flat { self.at[u][2] = 0.0; }
        }
        self.heat = (self.heat * 0.992).max(0.03);
    }

    fn put(&mut self, p: [f32; 3], mut low: [f32; 3], mut size: f32) {
        let mut c = 0usize;
        for _ in 0..18 {
            let cell = &mut self.cells[c];
            let was = *cell;
            for k in 0..3 { cell.centre[k] += p[k]; }
            cell.mass += 1.0;
            if was.mass == 0.0 { return; }
            size *= 0.5;
            let which = |q: [f32; 3]| (0..3).fold(0, |o, k| o | ((q[k] >= low[k] + size) as usize) << k);
            if was.below == 0 {
                let below = self.cells.len() as u32;
                self.cells[c].below = below;
                self.cells.extend([EMPTY; 8]);
                // Whoever was alone here moves down a floor.
                let q = [was.centre[0] / was.mass, was.centre[1] / was.mass, was.centre[2] / was.mass];
                self.cells[below as usize + which(q)] = Cell { centre: was.centre, mass: was.mass, below: 0 };
            }
            let o = which(p);
            for k in 0..3 { if o >> k & 1 == 1 { low[k] += size; } }
            c = self.cells[c].below as usize + o;
        }
        for k in 0..3 { self.cells[c].centre[k] += p[k]; }
        self.cells[c].mass += 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::law::Spec;

    #[test]
    fn a_world_starts_as_deep_as_it_is_wide() {
        for law in ["C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1", "C1F1P1-B0H3-X0-L0K1-M2-R0f32l4p100-T4096-S1", "B2,founders=1000"] {
            let w = World::of(crate::rules::Rules::fitted(law).unwrap());
            for flat in [false, true] {
                let mut l = Layout::new(flat);
                l.follow(&w);
                for rounds in 0..=60 {
                    let size: Vec<f32> = (0..3).map(|k| {
                        let along = || w.live.iter().map(|&i| l.at[i as usize][k]);
                        along().fold(f32::MIN, f32::max) - along().fold(f32::MAX, f32::min)
                    }).collect();
                    if flat { assert_eq!(size[2], 0.0); }
                    else { assert!(size[2] > 0.5 * size[0].max(size[1]), "{law} after {rounds} rounds: {size:?}"); }
                    l.relax(&w);
                }
            }
        }
    }

    #[test]
    fn a_grid_unfolds_from_its_links_alone() {
        // A sheet of 30 by 30, its agents numbered by chance: far apart on the sheet must be far apart in the picture.
        let (side, mut name): (u32, Vec<u32>) = (30, (0..900).collect());
        name.sort_by_key(|&i| mix2(7, i as u64));
        let edges: Vec<(u32, u32)> = (0..900).flat_map(|i| [(i % side + 1 < side).then_some((i, i + 1)), (i + side < 900).then_some((i, i + side))]).flatten()
            .map(|(a, b)| (name[a as usize], name[b as usize])).map(|(a, b)| (a.min(b), a.max(b))).collect();
        let net = Net::from_edges(900, &edges);
        let mut l = Layout::loose(&net, 1);
        for _ in 0..200 { l.relax(&net); }
        let far = |a: u32, b: u32| (0..3).map(|k| (l.at[name[a as usize] as usize][k] - l.at[name[b as usize] as usize][k]).powi(2)).sum::<f32>().sqrt();
        let (corners, near) = (far(0, 899).min(far(29, 870)), edges.len() as f32);
        let mean = (0..870).map(|i| far(i, i + side)).sum::<f32>() / 870.0;
        assert!(near > 0.0 && corners > 12.0 * mean, "corners {corners}, neighbours {mean}");
    }

    #[test]
    fn a_picture_stays_finite_and_brings_links_together() {
        let mut w = World::new(Spec::parse("C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1").unwrap());
        let mut l = Layout::default();
        l.follow(&w);
        for _ in 0..60 { w.step(); l.follow(&w); l.relax(&w); }
        for _ in 0..200 { l.relax(&w); }
        let far = |a: u32, b: u32| (0..3).map(|k| (l.at[a as usize][k] - l.at[b as usize][k]).powi(2)).sum::<f32>().sqrt();
        let mut linked = (0.0, 0.0);
        let mut any = (0.0, 0.0);
        for (k, &i) in w.live.iter().enumerate() {
            for x in &w.links[i as usize] { linked.0 += far(i, x.to); linked.1 += 1.0; }
            any.0 += far(i, w.live[(k * 7 + 3) % w.live.len()]);
            any.1 += 1.0;
        }
        let (linked, any) = (linked.0 / linked.1, any.0 / any.1);
        assert!(linked.is_finite() && linked * 1.5 < any, "{linked} {any}");
    }
}
