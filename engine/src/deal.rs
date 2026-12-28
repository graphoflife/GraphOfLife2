//! Deals the links of a living world out again by chance. Every agent keeps
//! its tokens, its mind and its number of links, and the network stays one
//! piece, or falls into as many pieces as before. So whatever structure comes back was made after that.

use crate::rng::{below, mix, mix2};
use crate::structure::Net;
use crate::world::World;

/// Swaps ends of links until each has moved many times. After every batch the
/// network must lie in as many pieces as at first, mostly one, or the batch is taken back. Batches grow
/// while that goes well and shrink when it does not.
pub fn whole_twin(net: &Net, seed: u64) -> Vec<(u32, u32)> {
    let mut edges = net.edges();
    let whole = pieces(net.len(), &edges);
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
        if pieces(net.len(), &edges) == whole {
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

    /// 24 living worlds of the shared draw (tree U, U3), whatever mixture of rules they follow.
    #[test]
    fn worlds_of_all_mixtures_can_be_dealt_out() {
        let all = [
            "C5D2w2P0-B0c5H3-X4c1m1-L7K2-M1c0-R0l4-T4096-S7831",
            "C5i2D1P2-B2c10H3-X0a7-L8n2K0-M1u2-R1f1:100l4p20-T4096-S7295",
            "C5D0P0-B3c5m1p1-X2a7-L1K0-M6c0u2-R1f1:100l4p20-T4096-S7369",
            "C5D2P0-B3c10m3p1-X0-L6v6K2-M1c0u2-R1f1:100l4p20-T4096-S7226",
            "C5i2k0.5D1p1w2P2-B2c10H0-X4b1c1o100-L8n1K1-M8a1d0.4f1g1i1k0p0.5w5-T4096-S7281",
            "C5D0P0-B1c10H3-X4c1h2m1-L8p1v8K0-M2c0-R1f50l4-T4096-S7215",
            "C4F2P0-B0H3-X2-L2K0-M4u63-R1f1000l10p100-T4096-S7857",
            "C5i2k0.1D2p1w3P0-B2c5H3-X1a7-L8n2K0-M8c0e0g1i1m1p0.5s0.01w5-R0f32-T4096-S7974",
            "C4w4F2P0-B0c5m1H3-X4h4-L8p3v4K0-M0l8u6-R1f1:100l10p20-T4096-S7114",
            "C5k0.3D2P2-B1c5H0-X2-L0v4K0-M8f1k0p1z0-R1f1:100l10p100-T4096-S7338",
            "C4y63F2P0-B1c5m2H3-X0-L0K0-M8d0.4f1k0m1p0.5w5-R0f256-T4096-S7526",
            "C5D2r1w2P0-B3g1-X4c1o20-L3K2-M8c0e0k0m1p0.5q1w5-R1f1:100l10p20-T4096-S7981",
            "C4e8y6F2P0-B3-X1a7-L7K0-M4c0-T4096-S7602",
            "C5D2P0-B0m2H3-X4-L8n1p3v8w1K0-M6c0u6-R1f1:100l4p20-T4096-S7658",
            "C5i1.5D0w3P3-B2m2H3-X1-L2K2-M1c0l8u6-R1f1000l10p100-T4096-S7278",
            "C2D0F2P1-B2H4-X1a7-L4K0-M8f1k2l8p1s0.01-T4096-S7156",
            "C1c3F1P0-B1m2H3-X0-L8n1p2K0-M8d0.05k0l8m1p0.5t1w2-T4096-S7600",
            "C5D0w3P0-B1c10H3-X0a7-L8n2K0-M5c0-R1f1:100l4p20-T4096-S7674",
            "C5i1.5D1P2-B2c5H3-X4c1m1-L8K0-M2c0-R1f50l4p100-T4096-S7697",
            "C3D2F3P0-B0m1H3-X4b1c1h6o100-L2K1-M5l8-R1f1:100l4p20-T4096-S7557",
            "C5D2p2t0.05P2-B3-X0-L8n1p1r1s2v6K0-M8d0.05e0g1l8p1t1w5-R0f256-T4096-S7005",
            "C3D2w1F1P1-B3c20-X2a7-L8n1w1K0-M2c0l8u6-R0f32-T4096-S7883",
            "C4w7F2P1-B0c5H1-X2a7-L8n1v8K0-M8f1g1p0.5s0.3t1w5-T4096-S7329",
            "C0P0-B3k1m3p1-X4b1c1o100-L8n1v16K0-M1c0-T4096-S7032",
        ];
        let one = |a: &str| {
            let mut w = World::of(crate::rules::Rules::parse(a).unwrap());
            for _ in 0..150 { if !w.over() { w.step(); } }
            let state = |w: &World| -> Vec<(u64, u32, usize)> { w.live.iter().map(|&i| (w.id[i as usize], w.tokens[i as usize], w.links[i as usize].len())).collect() };
            w.check().unwrap();
            let (before, whole) = (state(&w), w.pieces());
            w.deal_links(1);
            assert_eq!(before, state(&w), "{a}");
            assert_eq!(whole, w.pieces(), "{a}");
            w.check().unwrap_or_else(|why| panic!("{a}: {why}"));
            for _ in 0..30 { if !w.over() { w.step(); w.check().unwrap_or_else(|why| panic!("{a}: {why}")); } }
        };
        std::thread::scope(|s| for k in 0..4 { let one = &one; s.spawn(move || all.iter().skip(k).step_by(4).for_each(|a| one(a))); });
    }
}
