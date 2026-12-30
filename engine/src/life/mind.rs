//! Minds. Whatever a mind is made of, all rules ask it the same way: once at the
//! start of a phase everybody looks at itself and its neighbours (`look`), and
//! the answers to all questions stand in `Looks`. Every kind of mind answers
//! every question, so no rule needs a certain kind.
//!
//! An answer above 0 means yes. Where a rule asks how much, answers are weights.

use super::table::*;
use super::world::*;
use crate::rng::mix2;

/// Questions about another agent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To2 { /** The move in a small game: 0, 1, 2 or 3. */ Move, /** How much to stake there. */ Stake, /** Whether to join the smaller ones against the largest at its place. */ Join,
    /** Whether to link a child with it. */ Child, /** Whether to hand the own link over to the child. */ Hand, /** How much to give it. */ Gift, /** Whether to pay for the link. */ Keep, /** Whether to cut the link. */ Cut,
    /** Whether to be linked with it, asked about strangers; and how gladly to walk there. */ Meet }
pub const TOWARDS: usize = 9;

/// Questions about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Own { /** How much to stake at home. */ Home, /** Whether to have a child. */ Breed, /** Which part of its tokens the child gets: weights for giving and for keeping. */ Give, Hold,
    /** Which part it gives away as gifts. */ Gifts, /** Whether to pick up what lies on the ground. */ Eat, /** Whether to look for new neighbours. */ Seek }
pub const OWN: usize = 7;

#[derive(Clone, Debug)]
pub struct Mind {
    pub kind: Kind,
    /// A copy keeps it, a change replaces it. Two minds with one name answer alike.
    pub name: u64,
}

impl Rival { pub fn kind(self) -> Option<Kind> { [None, Some(Kind::Fixed), Some(Kind::Compares), Some(Kind::Remembers), Some(Kind::Listens), Some(Kind::Rules), Some(Kind::Net), Some(Kind::Brain)][self as usize] } }

impl Law {
    /// How many numbers a brain writes to each neighbour. 0 in a world without brains.
    #[inline(always)]
    pub fn says(&self) -> usize { if self.minds == Kind::Brain || self.rival == Rival::Brain { self.message as usize } else { 0 } }
}

impl Mind {
    /// The mind of a founder, drawn by chance.
    pub fn founder(_law: &Law, kind: Kind, luck: u64) -> Mind { Mind { kind, name: luck } }
    /// A copy, now and then with a mistake.
    pub fn copy(&self, law: &Law, luck: u64) -> Mind { if unit(luck) < law.mistakes { self.changed(law, mix2(luck, 1)) } else { self.clone() } }
    /// Changed for certain.
    pub fn changed(&self, _law: &Law, luck: u64) -> Mind { Mind { name: mix2(self.name, luck), ..self.clone() } }
    /// Each part from one of two parents.
    pub fn mixed(&self, other: &Mind, _law: &Law, luck: u64) -> Mind { if luck & 1 == 0 { self.clone() } else { other.clone() } }
}

/// What everybody answers, by place in memory. `each(i, k, …)` is about the neighbour at `links[i][k]`.
pub struct Looks { from: Vec<u32>, own: Vec<[f32; OWN]>, each: Vec<[f32; TOWARDS]> }

impl Looks {
    #[inline(always)]
    pub fn own(&self, i: u32, q: Own) -> f64 { self.own[i as usize][q as usize] as f64 }
    #[inline(always)]
    pub fn each(&self, i: u32, k: usize, q: To2) -> f64 { self.each[self.from[i as usize] as usize + k][q as usize] as f64 }
}

impl World {
    /// Everybody looks. What brains write to each other is read in the next look, so this changes nothing yet: hand the looks to `heard`.
    pub fn look(&self) -> Looks {
        let n = self.id.len();
        let mut l = Looks { from: vec![0; n], own: vec![[0.0; OWN]; n], each: vec![] };
        for &i in &self.live {
            l.from[i as usize] = l.each.len() as u32;
            // For now minds answer by chance.
            for q in 0..OWN { l.own[i as usize][q] = unit(self.luck(Why::Dice, self.name(i), q as u64)) as f32 - 0.5; }
            for t in &self.links[i as usize] { l.each.push(self.meet(i, t.to)); }
        }
        l
    }
    /// What an agent would answer about somebody, also about a stranger.
    pub fn meet(&self, i: u32, j: u32) -> [f32; TOWARDS] {
        std::array::from_fn(|q| { let u = unit(self.luck(Why::Dice, mix2(self.name(i), q as u64 + 50), self.name(j))) as f32; if q == To2::Move as usize { (u * 3.0).floor() } else { u - 0.5 } })
    }
    pub fn heard(&mut self, _l: &Looks) {}
}

/// The part of the first of two answers.
pub fn share(a: f64, b: f64) -> f64 { if a <= 0.0 { 0.0 } else { a / (a + b.max(0.0)) } }
