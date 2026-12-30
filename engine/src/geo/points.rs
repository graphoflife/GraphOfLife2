//! Where the points are: patterns, chance, and chance with dense and empty regions.

use super::{number::Recipe, plain::{exp, next, part, pow, unit}, tree::Spot};
use crate::rng::{below, mix2};

const AROUND: f64 = 4_294_967_296.0;
/// The finest map has so many places along a side.
const FINEST: usize = 128;
/// Points of a pattern are moved by at least this share of the way to the next one. Nobody sees it, but no two
/// distances are the same then: which of six equally close points comes first is chance, and not always the one on the left.
const HAIR: f64 = 1e-4;

/// How dense each region of the box is.
pub struct Density {
    pub size: [usize; 3],
    /// x runs fastest, then y.
    pub at: Vec<f32>,
    /// Whether the density goes over from place to place, or jumps from cube to cube.
    pub smooth: bool,
    mean: f64,
}

/// What a number is on a circle of `n`.
fn turn(i: usize, n: usize) -> usize { if i >= n { i - n } else { i } }

impl Density {
    fn new(size: [usize; 3], at: Vec<f32>, smooth: bool) -> Density {
        let mean = at.iter().map(|&v| v as f64).sum::<f64>() / at.len() as f64;
        Density { size, at, smooth, mean }
    }
    fn places(size: [usize; 3]) -> usize { size[0] * size[1] * size[2] }
    /// The density at the eight corners of a small cube of the map.
    fn corners(&self, [x, y, z]: [usize; 3]) -> [f64; 8] {
        let [a, b, c] = self.size;
        let (x1, y1, z1) = (turn(x + 1, a), turn(y + 1, b), turn(z + 1, c));
        let v = |x: usize, y: usize, z: usize| self.at[x + a * (y + b * z)] as f64;
        [v(x, y, z), v(x1, y, z), v(x, y1, z), v(x1, y1, z), v(x, y, z1), v(x1, y, z1), v(x, y1, z1), v(x1, y1, z1)]
    }
    fn amid(c: &[f64; 8], f: [f64; 3]) -> f64 {
        let l = |a: f64, b: f64, t: f64| a + (b - a) * t;
        l(l(l(c[0], c[1], f[0]), l(c[2], c[3], f[0]), f[1]), l(l(c[4], c[5], f[0]), l(c[6], c[7], f[0]), f[1]), f[2])
    }
    /// How dense it is somewhere, against the mean of the box. The place is given in shares of the three sides.
    pub fn read(&self, place: [f64; 3]) -> f64 {
        let (mut cell, mut f) = ([0; 3], [0.0; 3]);
        for k in 0..3 {
            let v = place[k] * self.size[k] as f64;
            cell[k] = (v as usize).min(self.size[k] - 1);
            f[k] = v - cell[k] as f64;
        }
        let v = if self.smooth { Density::amid(&self.corners(cell), f) } else { self.at[cell[0] + self.size[0] * (cell[1] + self.size[1] * cell[2])] as f64 };
        v / self.mean.max(1e-300)
    }

    /// Points by chance, dense where the map says so. Inside a small cube the density is followed exactly.
    fn scatter(&self, n: usize, seed: u64) -> Vec<Spot> {
        let [a, b, c] = self.size;
        let mut sum = 0.0;
        let mut upto = Vec::with_capacity(self.at.len());
        for z in 0..c { for y in 0..b { for x in 0..a {
            sum += if self.smooth { self.corners([x, y, z]).iter().sum::<f64>() / 8.0 } else { self.at[x + a * (y + b * z)] as f64 };
            upto.push(sum);
        } } }
        (0..n).map(|i| {
            let mut h = mix2(seed, i as u64);
            let goal = unit(next(&mut h)) * sum;
            let k = upto.partition_point(|&v| v <= goal).min(upto.len() - 1);
            let cell = [k % a, k / a % b, k / a / b];
            let mut f = [0; 3].map(|_| unit(next(&mut h)));
            if self.smooth {
                let corners = self.corners(cell);
                let most = corners.iter().fold(0.0f64, |a, &b| a.max(b));
                while unit(next(&mut h)) * most > Density::amid(&corners, f) { f = [0; 3].map(|_| unit(next(&mut h))); }
            }
            [0, 1, 2].map(|k| ((cell[k] as f64 + f[k]) / self.size[k] as f64 * AROUND) as u64 as u32)
        }).collect()
    }
}

/// Smooth hills and valleys, `waves` of them along each side, added to a map `much` times as high.
/// Heights drawn by chance stand on a coarse grid and are blended by a bell-like curve, so no direction stands out.
fn hills(map: &mut [f32], size: [usize; 3], waves: [usize; 3], much: f64, seed: u64) {
    let [a, b, c] = waves;
    let mut now: Vec<f32> = (0..a * b * c).map(|i| { let mut h = mix2(seed, i as u64); ((0..4).map(|_| unit(next(&mut h))).sum::<f64>() - 2.0) as f32 }).collect();
    // One side after the other is made finer.
    let mut have = waves;
    for k in 0..3 {
        let (from, to) = (have[k], size[k]);
        let begins = below(mix2(seed, u64::MAX - k as u64), to as u32) as usize;
        let steps: Vec<([usize; 4], [f32; 4])> = (0..to).map(|i| {
            let way = (i + begins) % to * from;
            let (cell, t) = (way / to, (way % to) as f64 / to as f64);
            let (t2, t3) = (t * t, t * t * t);
            ([from - 1, 0, 1, 2].map(|d| (cell + d) % from), [(1.0 - t) * (1.0 - t) * (1.0 - t), 3.0 * t3 - 6.0 * t2 + 4.0, -3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0, t3].map(|w| (w / 6.0) as f32))
        }).collect();
        let (inner, outer) = (have[..k].iter().product::<usize>(), have[k + 1..].iter().product::<usize>());
        let mut finer = vec![0f32; inner * to * outer];
        for o in 0..outer { for (i, (cells, weights)) in steps.iter().enumerate() {
            let row = &mut finer[(o * to + i) * inner..][..inner];
            for (cell, w) in cells.iter().zip(weights) { for (x, v) in row.iter_mut().zip(&now[(o * from + cell) * inner..][..inner]) { *x += w * v; } }
        } }
        now = finer;
        have[k] = to;
    }
    let much = much as f32;
    for (x, v) in map.iter_mut().zip(&now) { *x += much * v; }
}

fn along(n: usize, depth: f64) -> [usize; 3] { [n, n, ((n as f64 * depth + 0.5) as usize).max(1)] }

/// Heights become densities: `contrast` is the power of e for one usual hill.
fn dense(size: [usize; 3], mut map: Vec<f32>, contrast: f64) -> Density {
    let n = map.len() as f64;
    let mean = map.iter().map(|&v| v as f64).sum::<f64>() / n;
    let wide = (map.iter().map(|&v| (v as f64 - mean) * (v as f64 - mean)).sum::<f64>() / n).sqrt().max(1e-12);
    for v in &mut map { *v = exp(((*v as f64 - mean) / wide * contrast).min(60.0)) as f32; }
    Density::new(size, map, true)
}

/// The map of densities, for the rules that have one.
pub fn density(r: &Recipe, depth: f64) -> Option<Density> {
    let seed = mix2(r.seed(), 0x6d61_70);
    let fine = 1usize << r.count("fineness");
    Some(match r.word("points") {
        "smooth" => {
            let waves = r.count("bumps");
            let size = along((waves * 4).next_power_of_two().clamp(16, FINEST), depth);
            let mut map = vec![0.0; Density::places(size)];
            hills(&mut map, size, along(waves, depth), 1.0, seed);
            dense(size, map, r.get("contrast"))
        }
        "fractal" => {
            // Hills of 2, 4, 8 ... along a side. Their strength falls so that the waves of the sum follow a power law.
            let size = along((2 * fine).max(16), depth);
            let mut map = vec![0.0; Density::places(size)];
            let less = pow(2.0, (3.0 - r.get("slope")) / 2.0);
            let mut much = 1.0;
            for k in 1..=r.count("fineness") { hills(&mut map, size, along(1 << k, depth), much, mix2(seed, k as u64)); much *= less; }
            dense(size, map, r.get("contrast"))
        }
        "cascade" => {
            let size = along(2 * fine, depth);
            let mut map = vec![1f32; Density::places(size)];
            let poorer = r.get("poorer");
            for k in 1..=r.count("fineness") {
                // Each cut begins elsewhere, so that no place of the box is special.
                let (parts, key) = (along(1 << k, depth), mix2(seed, k as u64));
                let begins = [0, 1, 2].map(|d| below(mix2(key, u64::MAX - d as u64), size[d] as u32) as usize);
                let part_of = [0, 1, 2].map(|d| (0..size[d]).map(|i| (i + begins[d]) % size[d] * parts[d] / size[d]).collect::<Vec<_>>());
                let weight: Vec<f32> = (0..Density::places(parts)).map(|i| (if mix2(key, i as u64) & 1 == 1 { 1.0 + poorer } else { 1.0 - poorer }) as f32).collect();
                let mut i = 0;
                for &z in &part_of[2] { for &y in &part_of[1] { for &x in &part_of[0] { map[i] *= weight[x + parts[0] * (y + parts[1] * z)]; i += 1; } } }
            }
            Density::new(size, map, false)
        }
        "clusters" => { let size = along(fine, depth); Density::new(size, largest_cluster(size, r.get("open"), seed), false) }
        _ => return None,
    })
}

/// Cubes that are open by chance; 1 for those in the largest open piece. If none is open, all count.
fn largest_cluster(size: [usize; 3], open: f64, seed: u64) -> Vec<f32> {
    let [a, b, c] = size;
    let mut piece: Vec<u32> = (0..a * b * c).map(|i| if unit(mix2(seed, i as u64)) < open { 0 } else { u32::MAX }).collect();
    let (mut pieces, mut best, mut most, mut stack) = (0, 0, 0, vec![]);
    for root in 0..piece.len() {
        if piece[root] != 0 { continue; }
        pieces += 1;
        piece[root] = pieces;
        stack.push(root);
        let mut many = 0;
        while let Some(i) = stack.pop() {
            many += 1;
            let (x, y, z) = (i % a, i / a % b, i / a / b);
            for (x, y, z) in [(turn(x + 1, a), y, z), (turn(x + a - 1, a), y, z), (x, turn(y + 1, b), z), (x, turn(y + b - 1, b), z), (x, y, turn(z + 1, c)), (x, y, turn(z + c - 1, c))] {
                let j = x + a * (y + b * z);
                if piece[j] == 0 { piece[j] = pieces; stack.push(j); }
            }
        }
        if many > most { (best, most) = (pieces, many); }
    }
    if most == 0 { return vec![1.0; piece.len()]; }
    piece.iter().map(|&p| (p == best) as u32 as f32).collect()
}

/// How often a pattern repeats along the wide sides and along the short one, for about `n` points. The box takes the depth that fits.
pub fn repeats(each: usize, n: usize, depth: f64) -> [usize; 2] {
    let mut best = ([1, 1], usize::MAX);
    for wide in 1.. {
        let deep = ((wide as f64 * depth + 0.5) as usize).max(1);
        let all = each * wide * wide * deep;
        let off = all.abs_diff(n);
        if off < best.1 { best = ([wide, deep], off); }
        if all > n { return best.0; }
    }
    unreachable!()
}

/// The points of a pattern in one of its cubes, in halves of its side.
fn cube(points: &str) -> &'static [[u8; 3]] {
    match points { "cubic" => &[[0, 0, 0]], "body" => &[[0, 0, 0], [1, 1, 1]], _ => &[[0, 0, 0], [1, 1, 0], [1, 0, 1], [0, 1, 1]] }
}

fn pattern(r: &Recipe, seed: u64) -> (Vec<Spot>, f64) {
    let cube = cube(r.word("points"));
    let [wide, deep] = repeats(cube.len(), r.count("number"), r.get("depth"));
    // A point has a small cube of its own, as large as the box divided by all points.
    let own = pow(1.0 / cube.len() as f64, 1.0 / 3.0);
    let shake = own * r.get("shake").max(HAIR);
    let sides = [wide, wide, deep];
    let mut out = Vec::with_capacity(cube.len() * wide * wide * deep);
    for z in 0..deep { for y in 0..wide { for x in 0..wide { for c in cube {
        let mut h = mix2(seed, out.len() as u64);
        let cell = [x, y, z];
        out.push([0, 1, 2].map(|k| {
            let v = (cell[k] as f64 + 0.25 + 0.5 * c[k] as f64 + shake * (unit(next(&mut h)) - 0.5)) / sides[k] as f64;
            ((v + 1.0) * AROUND) as u64 as u32
        }));
    } } } }
    (out, deep as f64 / wide as f64)
}

/// Points that one traveller after the other leaves behind, with jumps of all lengths.
fn flights(r: &Recipe, seed: u64, depth: f64) -> Vec<Spot> {
    let (n, many) = (r.count("number"), r.count("flights").min(r.count("number")));
    let (rare, short) = (-1.0 / r.get("jumps"), 0.25 * pow(depth / n as f64, 1.0 / 3.0));
    let mut out = Vec::with_capacity(n);
    for f in 0..many {
        let mut h = mix2(seed, f as u64);
        let mut at = [0; 3].map(|_| unit(next(&mut h)));
        for _ in n * f / many..n * (f + 1) / many {
            out.push(at.map(|v| (v * AROUND) as u64 as u32));
            // A direction: a point in a ball, seen from its middle.
            let (way, long) = loop {
                let v = [0; 3].map(|_| 2.0 * unit(next(&mut h)) - 1.0);
                let d = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
                if d <= 1.0 && d > 1e-6 { break (v, d.sqrt()); }
            };
            // A jump farther than across the whole box can end anywhere. So it need not be longer than a few boxes.
            let jump = (short * pow(part(next(&mut h)), rare)).min(4.0) / long;
            for k in 0..3 {
                let v = at[k] + way[k] * jump / if k == 2 { depth } else { 1.0 };
                at[k] = v - v.floor();
                if at[k] >= 1.0 { at[k] = 0.0; }
            }
        }
    }
    out
}

/// Where flights have left many points, as a map: each point is spread over the eight places around it.
fn seen(spots: &[Spot], depth: f64) -> Density {
    let size = along(32, depth);
    let mut map = vec![0f32; Density::places(size)];
    for p in spots {
        let v = [0, 1, 2].map(|k| p[k] as f64 / AROUND * size[k] as f64);
        for corner in 0..8usize {
            let (mut at, mut w) = ([0; 3], 1.0);
            for k in 0..3 { let one = corner >> k & 1; at[k] = turn(v[k] as usize + one, size[k]); let f = v[k] - (v[k] as usize) as f64; w *= if one == 1 { f } else { 1.0 - f }; }
            map[at[0] + size[0] * (at[1] + size[1] * at[2])] += w as f32;
        }
    }
    Density::new(size, map, true)
}

/// All points, how deep the box really is, and the map of densities if there is one.
pub fn points(r: &Recipe) -> (Vec<Spot>, f64, Option<Density>) {
    let (seed, depth) = (mix2(r.seed(), 0x706f_696e), r.get("depth"));
    if matches!(r.word("points"), "cubic" | "body" | "face") { let (spots, depth) = pattern(r, seed); return (spots, depth, None); }
    if r.word("points") == "flights" { let spots = flights(r, seed, depth); let map = seen(&spots, depth); return (spots, depth, Some(map)); }
    let map = density(r, depth);
    let spots = match &map {
        Some(map) => map.scatter(r.count("number"), seed),
        None => (0..r.count("number")).map(|i| { let mut h = mix2(seed, i as u64); [0; 3].map(|_| (next(&mut h) >> 32) as u32) }).collect(),
    };
    (spots, depth, map)
}
