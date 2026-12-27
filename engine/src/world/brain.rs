//! The brains of the first Graph of Life: nets with real numbers, with real numbers of half the size, or with -1, 0 and 1.

use super::hand::Hand;
use super::Luck;
use crate::rules::{Curve, Kind, Rules};

/// Rounds to a number of half the usual size, as the first project keeps its weights.
pub fn half(x: f64) -> f32 {
    if x == 0.0 { return 0.0; }
    let e = ((x.to_bits() >> 52) & 0x7ff) as i32 - 1023;
    let unit = 2f64.powi(e.max(-14) - 10);
    ((x / unit).round_ties_even() * unit) as f32
}

trait Number: Copy { fn up(self) -> f64; fn keep(x: f64) -> Self; }
impl Number for f32 {
    #[inline(always)]
    fn up(self) -> f64 { self as f64 }
    fn keep(x: f64) -> f32 { half(x) }
}
impl Number for f64 {
    #[inline(always)]
    fn up(self) -> f64 { self }
    fn keep(x: f64) -> f64 { x }
}

#[derive(Clone, PartialEq, Debug)]
struct Layer<T> {
    from: usize,
    to: usize,
    /// The weights out of the first input, then those out of the second, and so on.
    w: Vec<T>,
    b: Vec<T>,
}

#[derive(Clone, Debug, PartialEq)]
enum Net { Small(Vec<Layer<f32>>), Full(Vec<Layer<f64>>) }

macro_rules! with { ($net:expr, $layers:ident => $do:expr) => { match $net { Net::Small($layers) => $do, Net::Full($layers) => $do } } }

#[derive(Clone, Debug)]
pub struct Brain {
    pub name: u32,
    /// How many numbers a mistake changes, where brains inherit that.
    step: usize,
    /// The family it belongs to, and its lock and key, where there are such.
    pub family: u32,
    pub lock: Vec<bool>,
    pub key: Vec<bool>,
    /// A rule written by hand, in place of a net. It never changes.
    pub hand: Option<Hand>,
    net: Net,
}

/// Adds what every input sends to the units of a layer.
#[inline(always)]
fn send<T: Number>(layer: &Layer<T>, x: &[f64], z: &mut [f64]) {
    for (z, &b) in z.iter_mut().zip(&layer.b) { *z = b.up(); }
    let n = layer.to;
    let mut rows = layer.w.chunks_exact(4 * n);
    let mut xs = x.chunks_exact(4);
    for (w, x) in (&mut rows).zip(&mut xs) {
        let (a, rest) = w.split_at(n);
        let (b, rest) = rest.split_at(n);
        let (c, d) = rest.split_at(n);
        for k in 0..n { z[k] += a[k].up() * x[0] + b[k].up() * x[1] + c[k].up() * x[2] + d[k].up() * x[3]; }
    }
    for (w, &x) in rows.remainder().chunks_exact(n).zip(xs.remainder()) {
        for k in 0..n { z[k] += w[k].up() * x; }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn send_wide<T: Number>(layer: &Layer<T>, x: &[f64], z: &mut [f64]) { send(layer, x, z) }

fn think<T: Number>(layers: &[Layer<T>], r: &Rules, x: &mut Vec<f64>, z: &mut Vec<f64>) {
    for (k, layer) in layers.iter().enumerate() {
        z.clear();
        z.resize(layer.to, 0.0);
        #[cfg(target_arch = "x86_64")]
        if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") { unsafe { send_wide(layer, x, z) } } else { send(layer, x, z) }
        #[cfg(not(target_arch = "x86_64"))]
        send(layer, x, z);
        if k + 1 < layers.len() {
            for v in z.iter_mut() {
                *v = if r.brain_kind == Kind::Binary { (*v > 0.0) as u32 as f64 } else if r.hidden_activation == Curve::Tanh { v.tanh() } else {
                    let e = (-v.abs()).exp();
                    if *v >= 0.0 { 1.0 / (1.0 + e) } else { e / (1.0 + e) }
                };
            }
        }
        std::mem::swap(x, z);
    }
}

fn draw<T: Number>(sizes: &[usize], r: &Rules, luck: &mut Luck) -> Vec<Layer<T>> {
    sizes.windows(2).map(|s| {
        let n = s[0] * s[1];
        let drawn = if r.brain_kind == Kind::Binary {
            luck.units(n).into_iter().map(|u| if u < 1.0 / 6.0 { -1.0 } else if u > 5.0 / 6.0 { 1.0 } else { 0.0 }).collect()
        } else { luck.normals(n, 1.0 / (s[0] as f64).sqrt()) };
        let mut w = vec![T::keep(0.0); n];
        for (k, x) in drawn.into_iter().enumerate() { w[(k % s[0]) * s[1] + k / s[0]] = T::keep(x); }
        Layer { from: s[0], to: s[1], w, b: vec![T::keep(0.0); s[1]] }
    }).collect()
}

/// Small changes to a share of all numbers, and now and then some of a part are drawn anew.
fn change<T: Number>(layers: &mut [Layer<T>], r: &Rules, luck: &mut Luck) {
    for l in layers {
        let (from, to) = (l.from, l.to);
        let small = r.mutation_noise_std * (1.0 / (from as f64).sqrt());
        for part in 0..2 {
            let at = |k: usize| if part == 0 { (k % from) * to + k / from } else { k };
            let values = if part == 0 { &mut l.w } else { &mut l.b };
            let n = values.len();
            if r.brain_kind == Kind::Binary {
                let limit = if part == 0 { 1.0 } else { (from / 4).clamp(1, 127) as f64 };
                for (k, by) in luck.steps(n, r.mutation_sparsity) { values[at(k)] = T::keep((values[at(k)].up() + by).clamp(-limit, limit)); }
                continue;
            }
            if r.mutation_sparsity <= 0.0 { continue; }
            let anew = if part == 0 { 1.0 / (from as f64).sqrt() } else if small > 0.0 { small } else { 0.01 };
            let nudged = if small > 0.0 { luck.some(n, r.mutation_sparsity, small, false) } else { vec![] };
            let redrawn = if luck.unit() < r.mutation_sparsity { luck.some(n, r.mutation_sparsity, anew, true) } else { vec![] };
            for (k, by) in nudged { values[at(k)] = T::keep(values[at(k)].up() + by); }
            for (k, x) in redrawn { values[at(k)] = T::keep(x); }
        }
    }
}

/// Changes so many single numbers, each drawn out of all.
fn nudge<T: Number>(layers: &mut [Layer<T>], k: usize, r: &Rules, luck: &mut Luck) {
    let n = layers.len();
    let sizes: Vec<usize> = layers.iter().map(|l| l.w.len()).chain(layers.iter().map(|l| l.b.len())).collect();
    for part in luck.which(k, &sizes) {
        let l = &mut layers[part % n];
        let width = r.mutation_noise_std / (l.from as f64).sqrt();
        let unit = luck.pick(l.to);
        let from = luck.pick(if part < n { l.from } else { 1 });
        let v = if part < n { &mut l.w[from * l.to + unit] } else { &mut l.b[unit] };
        *v = T::keep(v.up() + luck.normals(1, width)[0]);
    }
}

/// Each unit by an even chance from the other brain. With one hidden layer a unit comes with all its links.
fn mix<T: Number>(mine: &mut [Layer<T>], other: &[Layer<T>], luck: &mut Luck) {
    let deep = mine.len() != 2;
    let into = |l: &mut Layer<T>, o: &Layer<T>, luck: &mut Luck, weights: bool| -> Vec<bool> {
        let take: Vec<bool> = luck.units(l.to).into_iter().map(|u| u < 0.5).collect();
        for u in (0..l.to).filter(|&u| take[u]) {
            if weights { for k in 0..l.from { l.w[k * l.to + u] = o.w[k * l.to + u]; } }
            l.b[u] = o.b[u];
        }
        take
    };
    if deep {
        for (l, o) in mine.iter_mut().zip(other) { into(l, o, luck, true); }
        return;
    }
    let take = into(&mut mine[0], &other[0], luck, true);
    let to = mine[1].to;
    for u in (0..take.len()).filter(|&u| take[u]) { mine[1].w[u * to..(u + 1) * to].copy_from_slice(&other[1].w[u * to..(u + 1) * to]); }
    into(&mut mine[1], &other[1], luck, false);
}

impl Brain {
    pub fn founder(name: u32, answers: usize, r: &Rules, luck: &mut Luck) -> Brain {
        let [flags, many, bits] = r.rows();
        let mut sizes = vec![flags + bits + many * if r.brain_kind == Kind::Binary { r.brain_bits } else { 1 }];
        sizes.extend(&r.hidden_layers);
        sizes.push(answers);
        let numbers: usize = sizes.windows(2).map(|s| s[0] * s[1] + s[1]).sum();
        let step = if r.inherited_step { ((numbers as f64 * r.mutation_sparsity).round_ties_even() as usize).max(1) } else { 0 };
        let net = if r.brain_kind == Kind::Float { Net::Full(draw(&sizes, r, luck)) } else { Net::Small(draw(&sizes, r, luck)) };
        Brain { name, step, family: name, lock: vec![], key: vec![], hand: None, net }
    }

    pub fn by_hand(hand: Hand) -> Brain { Brain { name: hand.name, step: 0, family: hand.name, lock: vec![], key: vec![], hand: Some(hand), net: Net::Small(vec![]) } }

    /// Whether anything changed: a binary brain without a chance for a step stays what it is.
    pub fn change(&mut self, r: &Rules, luck: &mut Luck) -> bool {
        if r.brain_kind == Kind::Binary && r.mutation_sparsity <= 0.0 { return false; }
        if r.inherited_step {
            let numbers: usize = with!(&self.net, l => l.iter().map(|l| l.w.len() + l.b.len()).sum());
            self.step = if luck.unit() < 0.5 { (self.step * 2).min(numbers) } else { (self.step / 2).max(1) };
        }
        let k = if r.inherited_step { self.step } else { r.mutation_numbers };
        with!(&mut self.net, l => if k > 0 { nudge(l, k, r, luck) } else { change(l, r, luck) });
        true
    }

    /// A lock or a key gets a bit flipped, a bit more, or a bit less.
    pub fn refit(&mut self, luck: &mut Luck) {
        let bits = if luck.pick(2) == 0 { &mut self.lock } else { &mut self.key };
        match if bits.is_empty() { 1 } else { luck.pick(3) } {
            0 => { let k = luck.pick(bits.len()); bits[k] = !bits[k]; }
            1 => bits.push(luck.pick(2) == 1),
            _ => { bits.pop(); }
        }
    }

    /// Whether this key opens that lock: both are points on a circle, and a key opens the half circle behind it.
    pub fn opens(&self, other: &Brain) -> bool {
        let n = self.key.len().max(other.lock.len()).max(1);
        // key - lock round the circle, bit by bit from the last; only whether it is below a half counts, and that is the first bit.
        let bit = |v: &[bool], k: usize| v.get(k).copied().unwrap_or(false) as i32;
        let (mut borrow, mut first) = (0, 0);
        for k in (0..n).rev() {
            let d = bit(&self.key, k) - bit(&other.lock, k) - borrow;
            borrow = (d < 0) as i32;
            first = d.rem_euclid(2);
        }
        first == 0
    }

    pub fn mixed(&self, other: &Brain, luck: &mut Luck) -> Brain {
        let mut child = self.clone();
        if self.hand.is_some() || other.hand.is_some() { return child; }
        match (&mut child.net, &other.net) {
            (Net::Small(a), Net::Small(b)) => mix(a, b, luck),
            (Net::Full(a), Net::Full(b)) => mix(a, b, luck),
            _ => unreachable!("all brains of a world are of one kind"),
        }
        child
    }

    pub fn same(&self, other: &Brain) -> bool { self.hand == other.hand && self.net == other.net }

    /// What is in `x` is what the agent sees of a candidate, and then its answers.
    pub fn think(&self, r: &Rules, x: &mut Vec<f64>, z: &mut Vec<f64>) {
        if r.brain_kind == Kind::Binary { ladder(r, x, z); }
        with!(&self.net, l => think(l, r, x, z))
    }
}

/// Spreads each size over a ladder of bits: which stretch of the scale it lies in, and where in that stretch.
fn ladder(r: &Rules, x: &mut Vec<f64>, z: &mut Vec<f64>) {
    let [flags, many, _] = r.rows();
    let fine = (r.brain_bits / 4).max(1);
    let bands = r.brain_bits - fine;
    let step = 12.0 / bands as f64;
    z.clear();
    z.extend_from_slice(&x[..flags]);
    for &v in &x[flags..flags + many] {
        let placed = v / step;
        let band = placed.floor().clamp(0.0, (bands - 1) as f64);
        let within = (placed - band).clamp(0.0, 1.0);
        z.extend((0..bands).map(|k| (band >= k as f64) as u32 as f64));
        z.extend((0..fine).map(|k| {
            let rung = if fine == 1 { 0.0 } else if k == fine - 1 { 1.0 } else { k as f64 * (1.0 / (fine - 1) as f64) };
            (within >= rung) as u32 as f64
        }));
    }
    z.extend(x[flags + many..].iter().map(|v| v.trunc()));
    std::mem::swap(x, z);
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
    fn a_key_opens_half_of_all_locks() {
        let mut b = Brain::founder(1, 9, &Rules::parse("B2").unwrap(), &mut Luck::Own(1));
        let bits = |k: u32| (0..4).rev().map(|i| k >> i & 1 == 1).collect::<Vec<_>>();
        for key in 0..16u32 {
            for lock in 0..16u32 {
                (b.key, b.lock) = (bits(key), bits(lock));
                assert_eq!(b.opens(&b), (key + 16 - lock) % 16 < 8, "{key} {lock}");
            }
        }
        (b.key, b.lock) = (vec![true], vec![]);
        assert!(!b.opens(&b));
    }
}
