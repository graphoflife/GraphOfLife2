//! Who wins one place. It knows only the stakes there, so it can be tried by hand.

use crate::life::table::*;
use crate::life::world::{unit, NOBODY};

/// What one agent staked at the place, and whether it joins the others against the largest.
#[derive(Clone, Copy, Debug)]
pub struct Claim { pub who: u32, pub n: u32, pub joins: bool }

/// What the choice needs for a moment, and which stakes won.
#[derive(Default)]
pub struct Judge { pub won: Vec<bool>, sums: Vec<f64>, order: Vec<(u64, usize)>, /** For each claim the one that stands for its side. Empty: everybody plays alone. */ pub sides: Vec<usize> }

impl Judge {
    /// Parts the claims into sides: who shares a key is on one side, and so is whoever hangs on somebody there.
    /// The one with the smallest name stands for its side.
    pub fn part(&mut self, claims: &[Claim], mut keys: Vec<(u64, usize)>, name: impl Fn(u32) -> u64) {
        self.sides = (0..claims.len()).collect();
        fn top(sides: &[usize], mut k: usize) -> usize { while sides[k] != k { k = sides[k]; } k }
        keys.retain(|k| k.0 != NOBODY);
        keys.sort_unstable();
        for two in keys.windows(2).filter(|t| t[0].0 == t[1].0) {
            let (a, b) = (top(&self.sides, two[0].1), top(&self.sides, two[1].1));
            let (a, b) = if name(claims[a].who) <= name(claims[b].who) { (a, b) } else { (b, a) };
            self.sides[b] = a;
        }
        for k in 0..claims.len() { self.sides[k] = top(&self.sides, k); }
    }

    /// Who wins, as a place in the list, if anything was staked. The first claim is that of the agent who lives there, even if it is 0.
    /// `won` then says which stakes won: those of the winner's side, or of those who joined.
    pub fn decide(&mut self, law: &Law, claims: &[Claim], name: impl Fn(u32) -> u64, luck: impl Fn(u64) -> u64) -> Option<usize> {
        let sides = &self.sides;
        let side = |k: usize| if sides.is_empty() { k } else { sides[k] };
        let ticket = |k: usize| luck(name(claims[k].who));
        let largest = |among: &dyn Fn(usize) -> bool| (0..claims.len()).filter(|&k| claims[k].n > 0 && among(k)).reduce(|a, b| if claims[a].n > claims[b].n || claims[a].n == claims[b].n && ticket(a) < ticket(b) { a } else { b });

        let strongest = if law.winner == Winner::Lottery {
            // One ticket is drawn out of all. It wins for its whole side, so a side wins as often as it has tickets.
            self.order.clear();
            self.order.extend((0..claims.len()).filter(|&k| claims[k].n > 0).map(|k| (name(claims[k].who), k)));
            self.order.sort_unstable();
            let mut left = unit(luck(NOBODY)) * (claims[1..].iter().map(|c| c.n as f64).sum::<f64>() + worth(law, claims, 0));
            let hit = self.order.iter().find(|&&(_, k)| { left -= worth(law, claims, k); left < 0.0 }).or(self.order.last());
            side(hit?.1)
        } else {
            self.sums.clear();
            self.sums.resize(claims.len(), 0.0);
            // Home comes last: it may be no whole number, and then the order of a sum matters.
            for k in (0..claims.len()).rev() { self.sums[side(k)] += worth(law, claims, k); }
            let sums = &self.sums;
            (0..claims.len()).filter(|&k| sums[k] > 0.0).reduce(|a, b| if sums[a] > sums[b] || sums[a] == sums[b] && ticket(a) < ticket(b) { a } else { b })?
        };

        self.won.clear();
        if law.winner == Winner::Larger && law.union != Union::No {
            let joins = |k: usize| k > 0 && claims[k].joins && side(k) != strongest;
            let (mut heads, mut together) = (0, 0.0);
            for k in 1..claims.len() { if joins(k) && claims[k].n > 0 { heads += 1; together += claims[k].n as f64; } }
            if if law.union == Union::Heads { heads > 1 } else { together > self.sums[strongest] } {
                self.won.extend((0..claims.len()).map(joins));
                return largest(&joins);
            }
        }
        self.won.extend((0..claims.len()).map(|k| side(k) == strongest));
        if side(0) == strongest { Some(0) } else { largest(&|k| side(k) == strongest) }
    }
}

/// What a claim counts. A token at home may count more than one from outside, or less.
pub fn worth(law: &Law, claims: &[Claim], k: usize) -> f64 { claims[k].n as f64 * if k == 0 { law.home_weight } else { 1.0 } }
