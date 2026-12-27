//! Chance for the rules of the first Graph of Life: our own, or read from a tape on which the old program wrote every number it drew.

use crate::rng::{below, mix};
use std::io::Read;

/// Every kind of draw has a number, so that a tape that does not fit is noticed at once.
#[derive(Clone, Copy, Debug)]
pub enum Draw { Unit = 1, Noise, Normal, Pick, Order, Deal, Which, Side, Coin, Some }

pub enum Luck { Own(u64), Tape(Box<dyn Read + Send>) }

fn next(at: &mut u64) -> u64 {
    *at = at.wrapping_add(1);
    mix(*at)
}
fn fresh(at: &mut u64) -> f64 { (next(at) >> 11) as f64 / (1u64 << 53) as f64 }
fn bell(at: &mut u64) -> f64 { (-2.0 * (1.0 - fresh(at)).ln()).sqrt() * (std::f64::consts::TAU * fresh(at)).cos() }

/// On the tape each draw has a head of three numbers: its kind, how many numbers follow, and out of how many was picked.
fn read(tape: &mut dyn Read, kind: Draw, n: usize, of: usize) -> Vec<f64> {
    let mut bytes = vec![0; 24 + 8 * n];
    tape.read_exact(&mut bytes).unwrap_or_else(|_| panic!("the tape ends where {n} draws of {kind:?} are due"));
    let mut all = bytes.chunks_exact(8).map(|b| f64::from_le_bytes(b.try_into().unwrap()));
    let head = [all.next().unwrap(), all.next().unwrap(), all.next().unwrap()];
    assert!(head == [kind as u32 as f64, n as f64, of as f64], "the tape has kind, count and range {head:?}, and {kind:?} {n} {of} is due");
    all.collect()
}

impl Clone for Luck {
    fn clone(&self) -> Luck { match self { Luck::Own(at) => Luck::Own(*at), Luck::Tape(_) => panic!("a tape is read only once") } }
}

impl Luck {
    /// Luck for one of our own rules. The old program never asked for this.
    pub fn number(&mut self) -> u64 { match self { Luck::Own(at) => next(at), Luck::Tape(_) => panic!("the old program had no small minds") } }

    pub fn unit(&mut self) -> f64 { match self { Luck::Own(at) => fresh(at), Luck::Tape(t) => read(t, Draw::Unit, 1, 0)[0] } }

    pub fn units(&mut self, n: usize) -> Vec<f64> { match self { Luck::Own(at) => (0..n).map(|_| fresh(at)).collect(), Luck::Tape(t) => read(t, Draw::Unit, n, 0) } }

    pub fn noise(&mut self, out: &mut Vec<f64>, n: usize) {
        match self {
            Luck::Own(at) => { out.clear(); out.extend((0..n).map(|_| 4.0 * fresh(at) - 2.0)); }
            Luck::Tape(t) => *out = read(t, Draw::Noise, n, 0),
        }
    }

    pub fn coins(&mut self, out: &mut Vec<f64>, n: usize) {
        match self {
            Luck::Own(at) => { out.clear(); out.extend((0..n).map(|_| (next(at) >> 63) as f64)); }
            Luck::Tape(t) => *out = read(t, Draw::Coin, n, 0),
        }
    }

    pub fn normals(&mut self, n: usize, width: f64) -> Vec<f64> {
        match self { Luck::Own(at) => (0..n).map(|_| width * bell(at)).collect(), Luck::Tape(t) => read(t, Draw::Normal, n, 0) }
    }

    /// Out of `n` places each with this chance, and a number around 0 for it. The old program draws
    /// a number for every place, too, sometimes only if at least one place is hit (`lazy`).
    pub fn some(&mut self, n: usize, chance: f64, width: f64, lazy: bool) -> Vec<(usize, f64)> {
        match self {
            Luck::Own(at) => (0..n).filter_map(|k| (fresh(at) < chance).then(|| (k, width * bell(at)))).collect(),
            Luck::Tape(t) => {
                let hit = read(t, Draw::Unit, n, 0);
                if lazy && !hit.iter().any(|&h| h < chance) { return vec![]; }
                let by = read(t, Draw::Normal, n, 0);
                (0..n).filter(|&k| hit[k] < chance).map(|k| (k, by[k])).collect()
            }
        }
    }

    /// The same with a step down or up in place of the number.
    pub fn steps(&mut self, n: usize, chance: f64) -> Vec<(usize, f64)> {
        match self {
            Luck::Own(at) => (0..n).filter_map(|k| (fresh(at) < chance).then(|| (k, if next(at) >> 63 == 1 { 1.0 } else { -1.0 }))).collect(),
            Luck::Tape(t) => {
                let hit = read(t, Draw::Unit, n, 0);
                let by = read(t, Draw::Side, n, 0);
                (0..n).filter(|&k| hit[k] < chance).map(|k| (k, by[k])).collect()
            }
        }
    }

    pub fn pick(&mut self, n: usize) -> usize {
        match self { Luck::Own(at) => below(next(at), n as u32) as usize, Luck::Tape(t) => read(t, Draw::Pick, 1, n)[0] as usize }
    }

    /// One place out of many, with chances in proportion to the weights.
    pub fn weighted(&mut self, weights: &[f64]) -> usize {
        match self {
            Luck::Own(at) => {
                let mut left = fresh(at) * weights.iter().sum::<f64>();
                for (k, w) in weights.iter().enumerate() {
                    if left < *w { return k; }
                    left -= w;
                }
                weights.iter().rposition(|&w| w > 0.0).unwrap_or(0)
            }
            Luck::Tape(t) => read(t, Draw::Pick, 1, weights.len())[0] as usize,
        }
    }

    /// `k` parts, each drawn by its size.
    pub fn which(&mut self, k: usize, sizes: &[usize]) -> Vec<usize> {
        match self {
            Luck::Own(at) => {
                let all: usize = sizes.iter().sum();
                (0..k).map(|_| {
                    let mut left = below(next(at), all as u32) as usize;
                    sizes.iter().position(|&n| if left < n { true } else { left -= n; false }).unwrap()
                }).collect()
            }
            Luck::Tape(t) => read(t, Draw::Which, k, sizes.len()).into_iter().map(|x| x as usize).collect(),
        }
    }

    pub fn order(&mut self, n: usize) -> Vec<usize> {
        match self {
            Luck::Own(at) => {
                let mut all: Vec<usize> = (0..n).collect();
                for k in (1..n).rev() { all.swap(k, below(next(at), k as u32 + 1) as usize); }
                all
            }
            Luck::Tape(t) => read(t, Draw::Order, n, 0).into_iter().map(|x| x as usize).collect(),
        }
    }

    /// `k` different ones out of a list.
    pub fn take(&mut self, k: usize, from: &[usize]) -> Vec<usize> {
        match self {
            Luck::Own(_) => self.order(from.len()).into_iter().take(k).map(|i| from[i]).collect(),
            Luck::Tape(t) => read(t, Draw::Some, k, from.len()).into_iter().map(|x| x as usize).collect(),
        }
    }

    /// Deals tokens to `n` agents, each token by itself.
    pub fn deal(&mut self, tokens: u32, n: usize) -> Vec<u32> {
        match self {
            Luck::Own(at) => {
                let mut got = vec![0; n];
                for _ in 0..tokens { got[below(next(at), n as u32) as usize] += 1; }
                got
            }
            Luck::Tape(t) => read(t, Draw::Deal, n, 0).into_iter().map(|x| x as u32).collect(),
        }
    }

    pub fn deal_by(&mut self, tokens: u32, weights: &[f64]) -> Vec<u32> {
        match self {
            Luck::Own(at) => {
                let ends: Vec<f64> = weights.iter().scan(0.0, |sum, w| { *sum += w; Some(*sum) }).collect();
                let mut got = vec![0; weights.len()];
                for _ in 0..tokens {
                    let x = fresh(at) * ends[ends.len() - 1];
                    got[ends.partition_point(|&e| e <= x).min(weights.len() - 1)] += 1;
                }
                got
            }
            Luck::Tape(t) => read(t, Draw::Deal, weights.len(), 0).into_iter().map(|x| x as u32).collect(),
        }
    }
}
