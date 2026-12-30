//! Points in a box without an edge, sorted into cells within cells, so that who
//! is near is found without asking everybody.
//!
//! A place is three whole numbers that go once around the box and then begin
//! again. So the difference of two places is always the short way around, with
//! no special case at the edge.

/// One way across the box is 2^32.
pub type Spot = [u32; 3];
const STEP: f64 = 1.0 / 4_294_967_296.0;
/// A cell with at most so many points is not divided further.
const FEW: u32 = 6;
const DEEPEST: u8 = 21;

#[derive(Clone, Copy, Debug)]
pub struct Node {
    /// Its points are `lo..hi`.
    pub lo: u32,
    pub hi: u32,
    pub at: Spot,
    first: u32,
    pub kids: u8,
    pub level: u8,
}
impl Node { #[inline(always)] pub fn len(&self) -> u32 { self.hi - self.lo } }

pub struct Tree {
    pub spots: Vec<Spot>,
    pub depth: f64,
    nodes: Vec<Node>,
    /// A flat box is not cut across its short side at first, so that cells are about as high as wide.
    flat: u32,
    /// Half the size of a cell at each level, along the three sides.
    half: Vec<[f64; 3]>,
    /// The same as a part of the way around.
    middle: Vec<Spot>,
}

/// Puts two empty bits between the lowest 21 bits.
fn spread(v: u32) -> u64 {
    let mut x = v as u64 & 0x1f_ffff;
    x = (x | x << 32) & 0x1f_0000_0000_ffff;
    x = (x | x << 16) & 0x1f_0000_ff00_00ff;
    x = (x | x << 8) & 0x100f_00f0_0f00_f00f;
    x = (x | x << 4) & 0x10c3_0c30_c30c_30c3;
    (x | x << 2) & 0x1249_2492_4924_9249
}

/// The first bits of a place: the corner of its cell. `cuts` says how often this side has been cut.
#[inline(always)]
fn corner(v: u32, cuts: u32) -> u32 { if cuts == 0 { 0 } else { v & (u32::MAX << (32 - cuts)) } }

impl Tree {
    /// Sorts the points: afterwards those that are near each other mostly also stand near each other in the list.
    pub fn new(spots: Vec<Spot>, depth: f64) -> Tree {
        let mut flat = 0;
        while depth * (1u32 << flat) as f64 * 1.5 < 1.0 { flat += 1; }
        let mut keys: Vec<(u64, u32)> = spots.iter().enumerate().map(|(i, p)| (spread(p[0] >> 11) << 2 | spread(p[1] >> 11) << 1 | spread((p[2] >> 11) >> flat), i as u32)).collect();
        keys.sort_unstable();
        let spots: Vec<Spot> = keys.iter().map(|k| spots[k.1 as usize]).collect();
        let half = (0..=DEEPEST as u32).map(|l| { let h = |cuts: u32| 0.5 / (1u64 << cuts) as f64; [h(l), h(l), h(l.saturating_sub(flat)) * depth] }).collect();
        let middle = (0..=DEEPEST as u32).map(|l| [1u32 << (31 - l), 1 << (31 - l), 1 << (31 - l.saturating_sub(flat))]).collect();
        let mut t = Tree { spots, depth, nodes: vec![], flat, half, middle };
        t.nodes.push(Node { lo: 0, hi: keys.len() as u32, at: [0; 3], first: 0, kids: 0, level: 0 });
        let mut k = 0;
        while k < t.nodes.len() {
            let mut n = t.nodes[k];
            if n.len() > FEW && n.level < DEEPEST {
                n.first = t.nodes.len() as u32;
                let shift = 3 * (DEEPEST - n.level - 1) as u32;
                let mut lo = n.lo;
                while lo < n.hi {
                    let part = keys[lo as usize].0 >> shift;
                    let hi = lo + keys[lo as usize..n.hi as usize].partition_point(|x| x.0 >> shift == part) as u32;
                    let kid = t.cell(lo, hi, n.level + 1);
                    t.nodes.push(kid);
                    n.kids += 1;
                    lo = hi;
                }
                t.nodes[k] = n;
            }
            k += 1;
        }
        t
    }

    pub fn len(&self) -> usize { self.spots.len() }
    pub fn is_empty(&self) -> bool { self.spots.is_empty() }
    pub fn root(&self) -> Node { self.nodes[0] }

    /// The cell of a level in which these points stand.
    fn cell(&self, lo: u32, hi: u32, level: u8) -> Node {
        let p = self.spots[lo as usize];
        let (l, z) = (level as u32, (level as u32).saturating_sub(self.flat));
        Node { lo, hi, at: [corner(p[0], l), corner(p[1], l), corner(p[2], z)], first: 0, kids: 0, level }
    }

    /// The cells inside a cell. One that is not divided gives a cell for each of its points.
    pub fn inside(&self, n: Node, out: &mut [Node; 8]) -> usize {
        if n.kids > 0 {
            let from = n.first as usize;
            out[..n.kids as usize].copy_from_slice(&self.nodes[from..from + n.kids as usize]);
            return n.kids as usize;
        }
        for (k, i) in (n.lo..n.hi).enumerate() { out[k] = self.cell(i, i + 1, n.level + 1); }
        n.len() as usize
    }

    /// The square of the distance between two places, the short way around.
    #[inline(always)]
    pub fn between(&self, a: Spot, b: Spot) -> f64 {
        let d = |k: usize| a[k].wrapping_sub(b[k]) as i32 as f64 * STEP;
        let (x, y, z) = (d(0), d(1), d(2) * self.depth);
        x * x + y * y + z * z
    }

    /// The square of the distance from a place to the nearest point of a cell, and to one that no point of it lies beyond.
    #[inline(always)]
    fn away(&self, p: Spot, n: &Node) -> (f64, f64) {
        let (half, middle) = (&self.half[n.level as usize], &self.middle[n.level as usize]);
        let (mut near, mut far) = (0.0, 0.0);
        for k in 0..3 {
            let side = if k == 2 { self.depth } else { 1.0 };
            let d = (p[k].wrapping_sub(n.at[k].wrapping_add(middle[k])) as i32 as f64 * STEP * side).abs();
            let gap = (d - half[k]).max(0.0);
            near += gap * gap;
            far += (d + half[k]) * (d + half[k]);
        }
        (near, far)
    }

    /// How many cells of their level two cells lie apart along the three sides: 0 the same, 1 beside each other.
    #[inline(always)]
    pub fn apart(&self, a: &Node, b: &Node) -> [u32; 3] {
        let d = |k: usize, cuts: u32| if cuts == 0 { 0 } else { (a.at[k].wrapping_sub(b.at[k]) as i32).unsigned_abs() >> (32 - cuts) };
        let (l, z) = (a.level as u32, (a.level as u32).saturating_sub(self.flat));
        [d(0, l), d(1, l), d(2, z)]
    }
    /// The least square of a distance between points of two cells of a level that lie so far apart.
    pub fn gap(&self, level: usize, apart: [u32; 3]) -> f64 {
        (0..3).map(|k| { let g = apart[k].saturating_sub(1) as f64 * 2.0 * self.half[level][k]; g * g }).sum()
    }
    pub fn levels(&self) -> usize { self.half.len() }

    /// All points nearer to a place than the root of `reach`, itself too if it is one.
    pub fn within(&self, p: Spot, reach: f64, mut found: impl FnMut(u32, f64)) {
        let mut stack = [0u32; 160];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let n = &self.nodes[stack[top] as usize];
            if self.away(p, n).0 >= reach { continue; }
            if n.kids > 0 { for k in 0..n.kids as u32 { stack[top] = n.first + k; top += 1; } continue; }
            for j in n.lo..n.hi { let d = self.between(p, self.spots[j as usize]); if d < reach { found(j, d); } }
        }
    }

    /// How many points that would find, without looking at each.
    pub fn crowd(&self, p: Spot, reach: f64) -> u32 {
        let (mut stack, mut top, mut sum) = ([0u32; 160], 1, 0);
        while top > 0 {
            top -= 1;
            let n = &self.nodes[stack[top] as usize];
            let (near, far) = self.away(p, n);
            if near >= reach { continue; }
            if far < reach { sum += n.len(); continue; }
            if n.kids > 0 { for k in 0..n.kids as u32 { stack[top] = n.first + k; top += 1; } continue; }
            for j in n.lo..n.hi { sum += (self.between(p, self.spots[j as usize]) < reach) as u32; }
        }
        sum
    }

    /// The `k` points closest to point `i`, the closest first, with the squares of their distances.
    pub fn closest(&self, i: u32, k: usize, best: &mut Vec<(f64, u32)>) {
        best.clear();
        if k > 0 { self.closer(self.nodes[0], i, k, best); }
    }
    fn closer(&self, n: Node, i: u32, k: usize, best: &mut Vec<(f64, u32)>) {
        let p = self.spots[i as usize];
        if n.kids == 0 {
            for j in n.lo..n.hi {
                if j == i { continue; }
                let new = (self.between(p, self.spots[j as usize]), j);
                if best.len() == k { if new >= best[k - 1] { continue; } best.pop(); }
                let mut at = best.len();
                best.push(new);
                while at > 0 && best[at - 1] > new { best[at] = best[at - 1]; at -= 1; }
                best[at] = new;
            }
            return;
        }
        // The nearest cell first: then the others can mostly be left out.
        let mut order = [(0.0, 0u32); 8];
        let many = n.kids as usize;
        for c in 0..many {
            let new = (self.away(p, &self.nodes[n.first as usize + c]).0, n.first + c as u32);
            let mut at = c;
            while at > 0 && order[at - 1].0 > new.0 { order[at] = order[at - 1]; at -= 1; }
            order[at] = new;
        }
        for &(gap, c) in &order[..many] { if best.len() < k || gap <= best[k - 1].0 { self.closer(self.nodes[c as usize], i, k, best); } }
    }

    /// For the distances of a point to all others: near ones one by one, and far ones cell by cell,
    /// each cell through one of its points, taken by chance, which stands for all of them.
    pub fn look_around(&self, i: u32, mut luck: impl FnMut() -> u64, mut seen: impl FnMut(f64, f64)) {
        let p = self.spots[i as usize];
        let (mut stack, mut top) = ([0u32; 160], 1);
        while top > 0 {
            top -= 1;
            let n = &self.nodes[stack[top] as usize];
            let wide = 2.0 * self.half[n.level as usize][0];
            if n.len() > 1 && self.away(p, n).0 >= wide * wide {
                let j = n.lo + crate::rng::below(luck(), n.len());
                seen(self.between(p, self.spots[j as usize]), n.len() as f64);
            } else if n.kids > 0 { for k in 0..n.kids as u32 { stack[top] = n.first + k; top += 1; } }
            else { for j in n.lo..n.hi { if j != i { seen(self.between(p, self.spots[j as usize]), 1.0); } } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::mix2;

    #[test]
    fn it_finds_what_asking_everybody_finds() {
        for (n, depth) in [(300u32, 1.0), (300, 0.13), (40, 0.02), (700, 0.5)] {
            // Half of them stand in a very small corner that lies across the edge.
            let spots: Vec<Spot> = (0..n).map(|i| [0, 1, 2].map(|k| { let h = mix2(i as u64, k) as u32; if i % 2 == 0 { h } else { (h >> 12).wrapping_sub(1 << 19) } })).collect();
            let t = Tree::new(spots, depth);
            for i in 0..n {
                let p = t.spots[i as usize];
                let mut all: Vec<(f64, u32)> = (0..n).filter(|&j| j != i).map(|j| (t.between(p, t.spots[j as usize]), j)).collect();
                all.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let mut best = vec![];
                t.closest(i, 9, &mut best);
                assert_eq!(best, all[..9]);
                for r in [1e-8, 0.001, 0.02, 0.3] {
                    let mut got = vec![];
                    t.within(p, r, |j, d| if j != i { got.push((d, j)) });
                    got.sort_by(|a, b| a.partial_cmp(b).unwrap());
                    let want: Vec<_> = all.iter().copied().filter(|x| x.0 < r).collect();
                    assert_eq!(got, want);
                    assert_eq!(t.crowd(p, r) as usize, want.len() + 1);
                }
                let (mut sum, mut h) = (0.0, i as u64);
                t.look_around(i, || crate::geo::plain::next(&mut h), |_, w| sum += w);
                assert_eq!(sum, n as f64 - 1.0);
            }
        }
    }
}
