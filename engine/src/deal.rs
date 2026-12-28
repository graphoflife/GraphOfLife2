//! Deals the links of a living world out again by chance. Every agent keeps
//! its tokens, its mind and its number of links, and the network stays one
//! piece. So whatever structure comes back was made after that.

use crate::rng::{below, mix, mix2};
use crate::structure::Net;
use crate::world::World;

/// Swaps ends of links until each has moved many times. After every batch the
/// network must still hang together, or the batch is taken back. Batches grow
/// while that goes well and shrink when it does not.
pub fn whole_twin(net: &Net, seed: u64) -> Vec<(u32, u32)> {
    let mut edges = net.edges();
    let m = edges.len();
    if m < 2 { return edges; }
    let key = |a: u32, b: u32| (a.min(b) as u64) << 32 | a.max(b) as u64;
    let mut have: std::collections::HashSet<u64> = edges.iter().map(|&(a, b)| key(a, b)).collect();
    let (mut tried, mut batch) = (0u64, 16.0f64);
    while tried < 20 * m as u64 {
        let mut undo = vec![];
        for _ in 0..batch as usize {
            tried += 1;
            let h = mix2(seed, tried);
            let (x, y) = (below(h, m as u32) as usize, below(mix(h), m as u32) as usize);
            let ((a, b), (mut c, mut d)) = (edges[x], edges[y]);
            if h & 1 == 1 { std::mem::swap(&mut c, &mut d); }
            if x == y || a == c || b == d || a == d || b == c { continue; }
            if have.contains(&key(a, d)) || have.contains(&key(c, b)) { continue; }
            undo.push((x, y, edges[x], edges[y]));
            have.remove(&key(a, b));
            have.remove(&key(c, d));
            have.insert(key(a, d));
            have.insert(key(c, b));
            edges[x] = (a, d);
            edges[y] = (c, b);
        }
        if pieces(net.len(), &edges) == 1 {
            batch = (batch * 1.1).min(m as f64);
            continue;
        }
        for (x, y, one, other) in undo.into_iter().rev() {
            for e in [edges[x], edges[y]] { have.remove(&key(e.0, e.1)); }
            for e in [one, other] { have.insert(key(e.0, e.1)); }
            edges[x] = one;
            edges[y] = other;
        }
        batch = (batch * 0.5).max(1.0);
    }
    edges
}

fn pieces(n: usize, edges: &[(u32, u32)]) -> usize {
    let mut up: Vec<u32> = (0..n as u32).collect();
    let mut left = n;
    fn root(up: &mut [u32], mut i: u32) -> u32 {
        while up[i as usize] != i {
            up[i as usize] = up[up[i as usize] as usize];
            i = up[i as usize];
        }
        i
    }
    for &(a, b) in edges {
        let (a, b) = (root(&mut up, a), root(&mut up, b));
        if a != b {
            up[a as usize] = b;
            left -= 1;
        }
    }
    left
}

impl World {
    pub fn deal_links(&mut self, seed: u64) {
        let edges = whole_twin(&self.net(), seed);
        let live = self.live.clone();
        for &i in &live { while !self.links[i as usize].is_empty() { self.part(i, 0); } }
        for (a, b) in edges { self.join(live[a as usize], live[b as usize]); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::law::Spec;

    #[test]
    fn dealing_keeps_everything_but_who_is_linked_with_whom() {
        for a in ["C2D1F2P3-B0H3-X2-L0K0-M3-T4096-S9", "C1F1P1-B0H3-X2-L0K1-M2-R0f32-T4096-S9", "C2D1F3P2-B0H3-X2-L0K0-M2-T4096-S9", "C3D2F1P2-B1H3-X2-L2K2-M2-T4096-S9"] {
            let mut w = World::new(Spec::parse(a).unwrap());
            for _ in 0..300 { w.step(); }
            let state = |w: &World| -> Vec<(u64, u32, usize)> { w.live.iter().map(|&i| (w.id[i as usize], w.tokens[i as usize], w.links[i as usize].len())).collect() };
            let (before, links, old) = (state(&w), w.link_count, w.net());
            w.deal_links(1);
            assert_eq!(before, state(&w), "{a}");
            assert_eq!(links, w.link_count);
            w.check().unwrap();
            assert_eq!(pieces(w.agents(), &w.net().edges()), 1);
            if old.clustering() > 0.2 { assert!(w.net().clustering() < old.clustering() / 2.0, "{a}: {} {}", old.clustering(), w.net().clustering()); }
            for _ in 0..50 { w.step(); w.check().unwrap(); }
        }
    }
}
