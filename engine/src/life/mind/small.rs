//! The small minds: a table with one answer for each question and each case the
//! mind can tell apart. A mind that sees more only has a larger table.

use super::*;
use crate::rng::{below, mix2};

/// How many of each a mind can tell apart. 1: it does not see this.
#[derive(Clone, Copy, Debug)]
struct Cases { rich: usize, deeds: usize, signs: usize, lucks: usize }

#[derive(Debug)]
pub struct Table { cases: Cases, answers: Vec<u8> }

/// Answers about itself in one row: all questions, and the sign it shows.
const ROW: usize = OWN + 1;

impl Cases {
    fn of(kind: Kind, sight: &Sight) -> Cases {
        let (compares, remembers, listens) = (kind != Kind::Fixed, matches!(kind, Kind::Remembers | Kind::Listens), kind == Kind::Listens);
        Cases { rich: if compares { 3 } else { 1 }, deeds: if remembers { sight.deeds } else { 1 }, signs: if listens { SIGNS } else { 1 }, lucks: if remembers { sight.lucks } else { 1 } }
    }
    /// How many rows are about others. The rows about itself follow.
    fn about(&self) -> usize { self.rich * self.deeds * self.signs }
    /// Where the answers to a case begin.
    #[inline(always)]
    fn row(&self, itself: bool, c: &Case) -> usize {
        let (rich, last, sign) = ((c.rich as usize).min(self.rich - 1), c.last as usize, (c.sign as usize).min(self.signs - 1));
        if itself { self.about() * TOWARDS + (rich * self.lucks + last.min(self.lucks - 1)) * ROW } else { ((rich * self.deeds + last.min(self.deeds - 1)) * self.signs + sign) * TOWARDS }
    }
    /// The number by which luck knows the answer at a place. Questions of the first days stand in rows of nine, as they always did.
    fn ticket(&self, place: usize) -> u64 {
        let (others, t) = (self.about() * TOWARDS, TICKET[self.at(place).0]);
        let row = 9 * if place < others { place / TOWARDS } else { (place - others) / ROW };
        (row + match t { 0..=8 => t, 9..=17 => self.about() * 9 + t - 9, _ => (t - 17) << 16 }) as u64
    }
    fn len(&self) -> usize { self.about() * TOWARDS + self.rich * self.lucks * ROW }
    /// Which question stands at a place, and in which case.
    fn at(&self, place: usize) -> (usize, Case) {
        let others = self.about() * TOWARDS;
        if place < others {
            let n = place / TOWARDS;
            (place % TOWARDS, Case { rich: (n / self.signs / self.deeds) as u8, last: (n / self.signs % self.deeds) as u8, sign: (n % self.signs) as u8, looks: 0 })
        } else {
            let n = (place - others) / ROW;
            (TOWARDS + (place - others) % ROW, Case { rich: (n / self.lucks) as u8, last: (n % self.lucks) as u8, sign: 0, looks: 0 })
        }
    }
}

impl Table {
    pub fn founder(sight: &Sight, kind: Kind, luck: u64) -> Table {
        let cases = Cases::of(kind, sight);
        Table { cases, answers: (0..cases.len()).map(|p| below(mix2(luck, cases.ticket(p)), sight.answers(cases.at(p).0)) as u8).collect() }
    }

    /// The answers in this case: to all questions about another one, or to all about itself.
    #[inline(always)]
    pub fn say(&self, itself: bool, c: &Case, out: &mut [f32]) {
        let from = self.cases.row(itself, c);
        for (o, &a) in out.iter_mut().zip(&self.answers[from..]) { *o = a as f32; }
    }

    /// One answer to a question that is asked in this world becomes another one.
    pub fn changed(&self, sight: &Sight, asked: &[usize], luck: u64) -> Table {
        let q = asked[below(mix2(luck, 1), asked.len() as u32) as usize];
        let places: Vec<usize> = (0..self.answers.len()).filter(|&p| self.cases.at(p).0 == q).collect();
        let place = places[below(mix2(luck, 2), places.len() as u32) as usize];
        let mut answers = self.answers.clone();
        answers[place] = other(answers[place], sight.answers(q), mix2(luck, 3));
        Table { answers, ..*self }
    }

    /// Each answer from the one or the other. If the other one tells apart more or less, its answer in the same case counts.
    pub fn mixed(&self, them: &Table, luck: u64) -> Table {
        let answers = self.answers.iter().enumerate().map(|(p, &mine)| {
            if mix2(luck, self.cases.ticket(p)) & 1 == 0 { return mine; }
            let (q, case) = self.cases.at(p);
            if q < TOWARDS { them.answers[them.cases.row(false, &case) + q] } else { them.answers[them.cases.row(true, &case) + q - TOWARDS] }
        }).collect();
        Table { answers, ..*self }
    }
}
