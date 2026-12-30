//! A mind made of rules: a list that can grow. The first rule that fits decides.
//! A rule can ask whether the other one has a certain answer in its own list.
//! So rules are about rules: minds can know each other, and be mistaken.

use super::*;
use crate::rng::{below, mix2};

/// The longest list, only so that a mind has some bound.
const MOST: usize = 64;

/// To question `asks` answer `answer`, if the other one is so rich (0: any, else its case and 1), did this last
/// (0: any, else its case and 1), and has such a rule itself (0: any, else its `look`). A question about itself is
/// about how it stands among its neighbours, what the last contest brought, and its own rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rule { asks: u8, answer: u8, rich: u8, last: u8, knows: u64 }

#[derive(Debug)]
pub struct Rules {
    list: Vec<Rule>,
    /// How it looks: one bit for each question and answer that stands together in one of its rules.
    pub looks: u64,
}

/// The bit for this answer to this question. The question about spreading comes after bit 63 and begins again at bit 0,
/// where the question about moves stands: no world asks both.
fn look(asks: u8, answer: u8) -> u64 { 1u64.wrapping_shl((asks * 4 + answer) as u32) }

impl Rule {
    fn drawn(sight: &Sight, asked: &[usize], asks: usize, luck: u64) -> Rule {
        // Each condition is there in half of all rules.
        let some = |k: u64, n: u32| if n < 2 || mix2(luck, k) & 1 == 0 { 0 } else { 1 + below(mix2(luck, k), n) as u8 };
        Rule { asks: asks as u8, answer: below(mix2(luck, 0), sight.answers(asks)) as u8, rich: some(1, 3), last: some(2, sight.lasts(asks)), knows: known(sight, asked, mix2(luck, 3)) }
    }
}

/// Something to know about another one, or in half of all cases nothing.
fn known(sight: &Sight, asked: &[usize], luck: u64) -> u64 {
    let q = asked[below(mix2(luck, 1), asked.len() as u32) as usize];
    if luck & 1 == 0 { 0 } else { look(q as u8, below(mix2(luck, 2), sight.answers(q)) as u8) }
}

/// A new rule never says the same as the next one after it that asks the same, else it would be no exception.
fn insert(list: &mut Vec<Rule>, at: usize, mut new: Rule, sight: &Sight, luck: u64) {
    if new.answer == list[at..].iter().find(|r| r.asks == new.asks).map_or(0, |r| r.answer) { new.answer = other(new.answer, sight.answers(new.asks as usize), luck); }
    list.insert(at, new);
}

impl Rules {
    fn new(list: Vec<Rule>) -> Rules { Rules { looks: list.iter().fold(0, |l, r| l | look(r.asks, r.answer)), list } }

    /// An answer to each question that is asked in this world, and before it one exception.
    pub fn founder(sight: &Sight, asked: &[usize], luck: u64) -> Rules {
        let mut list: Vec<Rule> = asked.iter().enumerate().map(|(k, &q)| Rule { rich: 0, last: 0, knows: 0, ..Rule::drawn(sight, asked, q, mix2(luck, k as u64)) }).collect();
        for (k, &q) in asked.iter().enumerate() { insert(&mut list, 0, Rule::drawn(sight, asked, q, mix2(luck, 100 + k as u64)), sight, mix2(luck, 200 + k as u64)); }
        Rules::new(list)
    }

    /// Where no rule fits the answer is 0, which means no.
    pub fn say(&self, itself: bool, c: &Case, out: &mut [f32]) {
        out.fill(0.0);
        let from = if itself { TOWARDS } else { 0 };
        // From the last to the first, so that the first one stays.
        for r in self.list.iter().rev() {
            let Some(o) = out.get_mut((r.asks as usize).wrapping_sub(from)) else { continue };
            if (r.rich == 0 || r.rich == c.rich + 1) && (r.last == 0 || r.last == c.last + 1) && r.knows & !c.looks == 0 { *o = r.answer as f32; }
        }
    }

    /// One mistake: something about a rule, a rule more or a rule less.
    pub fn changed(&self, sight: &Sight, asked: &[usize], luck: u64) -> Rules {
        // Not every try changes something: an empty list has no rule to lose.
        let list = (0..).map(|t| self.tried(sight, asked, mix2(luck, t))).find(|l| *l != self.list).unwrap();
        Rules::new(list)
    }
    fn tried(&self, sight: &Sight, asked: &[usize], luck: u64) -> Vec<Rule> {
        let mut list = self.list.clone();
        let (what, draw) = (below(mix2(luck, 1), 6), mix2(luck, 3));
        if what == 0 {
            if list.len() < MOST {
                // A new rule stands somewhere before the last one that asks the same, else it would rarely be reached.
                let new = Rule::drawn(sight, asked, asked[below(mix2(draw, 5), asked.len() as u32) as usize], mix2(draw, 6));
                let end = list.iter().rposition(|r| r.asks == new.asks).unwrap_or(list.len());
                insert(&mut list, below(mix2(luck, 4), end as u32 + 1) as usize, new, sight, mix2(luck, 5));
            }
            return list;
        }
        let at = below(mix2(luck, 2), list.len().max(1) as u32) as usize;
        let Some(r) = list.get_mut(at) else { return list };
        let q = r.asks as usize;
        match what {
            1 => { list.remove(at); }
            2 => r.answer = other(r.answer, sight.answers(q), draw),
            3 => r.rich = other(r.rich, 4, draw),
            4 => if sight.lasts(q) > 1 { r.last = other(r.last, sight.lasts(q) + 1, draw) },
            _ => r.knows = known(sight, asked, draw),
        }
        list
    }

    /// The first rules come from the one, the rest from the other.
    pub fn mixed(&self, them: &Rules, luck: u64) -> Rules {
        let (first, rest) = if luck & 1 == 0 { (self, them) } else { (them, self) };
        let cut = below(mix2(luck, 1), first.list.len().min(rest.list.len()) as u32 + 1) as usize;
        Rules::new(first.list[..cut].iter().chain(&rest.list[cut..]).copied().collect())
    }

    #[cfg(test)]
    pub fn len(&self) -> usize { self.list.len() }
}
