//! Minds. Whatever a mind is made of, what it does is one table of 48 entries,
//! each a small number. A net acts out such a table too, so its table is worked out
//! once, when the net is made, and minds of every kind cost the same to play
//! and can be compared entry by entry. One kind does not fit in the table: the
//! wide net sees too much. What it does to a neighbour is worked out each time,
//! and its table holds its answers in some usual cases, for the readings.
//!
//! Entries that a law or a mind never reads still mutate. They are the null
//! inside every run: what selection does shows as the difference between the
//! entries that are read and the ones that are not.

use crate::law::{self, Law};
use crate::rng::{below, mix2};
use std::sync::Arc;

/// Towards a neighbour: (poorer, equal, richer) x (what it last did to me) x (its signal).
pub const TOWARDS: usize = 0;
/// Towards my own place: by how many tokens I have for my links. Where food
/// runs downhill, `DAM` keeps the food there and nothing is eaten.
pub const HOME: usize = 36;
pub const DAM: u8 = 2;
/// Whether to have a child: no, with one token, with half.
pub const BREED: usize = 39;
/// Which signal to show.
pub const SIGNAL: usize = 42;
/// Whether to join a coalition against a neighbour's place: 1 joins.
pub const JOIN: usize = 45;
pub const ENTRIES: usize = 48;

/// Where a law lets minds choose links, they also answer yes or no: to linking
/// a child with one of its parent's neighbours, and to buying a link to a
/// neighbour's neighbour. They know the same as when they fight, so each
/// question has as many answers as there are entries towards a neighbour. The
/// answers stand beside the table, one bit each, and are 0 in all other laws.
pub const CHILD: usize = 0;
pub const BUY: usize = 1;

pub const FIXED: u8 = 0;
pub const COMPARE: u8 = 1;
pub const REMEMBER: u8 = 2;
pub const LISTEN: u8 = 3;
pub const NET: u8 = 4;
/// The same as `NET`, with four times the hidden units.
pub const LARGE: u8 = 5;
/// The same as `LARGE`, and it sees how many tokens and links both sides have.
pub const WIDE: u8 = 6;
pub const LAST: u8 = WIDE;

pub type Table = [u8; ENTRIES];

const INPUTS: usize = 9;
const OUTPUTS: usize = 4;
/// What the wide net sees more: its own last deed, and four steps each of its
/// tokens, its links, the neighbour's tokens and the neighbour's links.
const MORE: usize = 2 + 4 * STEPS;
const STEPS: usize = 4;

/// Inputs and hidden units.
fn shape(kind: u8) -> (usize, usize) {
    match kind {
        NET => (INPUTS, 8),
        LARGE => (INPUTS, 32),
        _ => (INPUTS + MORE, 32),
    }
}

/// First the weights into each hidden unit in turn, then those out of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Net { inputs: usize, hidden: usize, weights: Vec<i8> }

/// One side of a link, as the wide net sees it.
#[derive(Clone, Copy)]
pub struct Side { pub tokens: u32, pub links: u32, pub did: usize }

#[derive(Clone, Debug)]
pub struct Mind {
    pub kind: u8,
    pub table: Table,
    pub yes: [u64; 2],
    pub net: Option<Arc<Net>>,
    /// Changes since the founder, in entries that are read and that are not.
    pub changed_read: u32,
    pub changed_unread: u32,
    /// A name that a copy keeps and a change replaces.
    pub name: u64,
}

/// Which entry of `TOWARDS` a mind of this kind looks up.
#[inline(always)]
pub fn towards(kind: u8, compare: usize, did: usize, signal: usize) -> usize {
    match kind {
        FIXED => 0,
        COMPARE => compare * 12,
        REMEMBER => compare * 12 + did * 3,
        _ => compare * 12 + did * 3 + signal,
    }
}

/// What a law makes of the table: which entries are ever read, and how many
/// answers each may give.
#[derive(Clone, Debug)]
pub struct Use {
    pub read: [bool; ENTRIES],
    pub answers: [u8; ENTRIES],
    /// Which yes and no answers are ever asked for.
    pub choices: [u64; 2],
}

impl Use {
    /// A name for what a mind does: the same for all that answer alike.
    pub fn name(&self, mind: &Mind, start: u64) -> u64 {
        let mut h = (0..ENTRIES).filter(|&k| self.read[k]).fold(start, |h, k| mix2(h, mind.table[k] as u64));
        for (yes, asked) in mind.yes.iter().zip(self.choices) { if asked != 0 { h = mix2(h, yes & asked); } }
        h
    }
}

pub fn usage(law: &Law, kind: u8, moves: u8) -> Use {
    let mut out = [false; ENTRIES];
    let mut answers = [3u8; ENTRIES];
    let deeds = if law.contest == law::LINK_MOVES { moves } else { 3 };
    answers[TOWARDS..HOME].fill(deeds);
    if law.fights() {
        for compare in 0..3 {
            for did in 0..deeds as usize {
                for signal in 0..if law.signals() { 3 } else { 1 } {
                    out[TOWARDS + towards(kind, compare, did, signal)] = true;
                }
            }
        }
    }
    for i in 0..3 {
        out[HOME + i] = law.stakes() || law.flows();
        out[BREED + i] = law.birth == 1;
        out[SIGNAL + i] = law.signals() && kind >= LISTEN;
        out[JOIN + i] = law.contest == law::PLACE_STAKES && law.decide == law::COALITION;
    }
    // Without fights nobody does anything to anybody, so there is nothing to remember.
    let mut seen = 0;
    for compare in 0..3 {
        for did in 0..if law.fights() { deeds as usize } else { 1 } {
            for signal in 0..if law.signals() { 3 } else { 1 } { seen |= 1 << towards(kind, compare, did, signal); }
        }
    }
    // Strangers have done nothing yet.
    let strangers = (0..3).flat_map(|c| (0..3).map(move |s| 1 << towards(kind, c, 0, if law.signals() { s } else { 0 }))).fold(0, |a, b: u64| a | b);
    Use { read: out, answers, choices: [if law.child == law::CHOSEN { seen } else { 0 }, if law.buys() { strangers } else { 0 }] }
}

/// The question asked, and what the table knows when it is asked.
fn inputs(question: usize, compare: usize, did: usize, signal: usize) -> [i32; INPUTS + MORE] {
    let mut x = [0; INPUTS + MORE];
    x[0] = 1;
    x[1] = compare as i32 - 1;
    (x[2], x[3]) = deed(did);
    x[4] = (signal == 1) as i32;
    x[5] = (signal == 2) as i32;
    x[6] = (question & 1) as i32;
    x[7] = (question >> 1 & 1) as i32;
    x[8] = (question >> 2 & 1) as i32;
    x
}

fn deed(did: usize) -> (i32, i32) { ((did == 1) as i32, (did == 2) as i32 - (did == 3) as i32) }

/// What the wide net sees more. Sizes are seen in steps: 2, 4, 8 and 16 or more.
fn see(x: &mut [i32; INPUTS + MORE], me: Side, other: Side) {
    let more = &mut x[INPUTS..];
    (more[0], more[1]) = deed(me.did);
    for (k, size) in [me.tokens, me.links, other.tokens, other.links].into_iter().enumerate() {
        for step in 0..STEPS { more[2 + k * STEPS + step] = (size >= 2 << step) as i32; }
    }
}

impl Net {
    fn answer(&self, x: &[i32], answers: u8) -> u8 {
        let (into, from) = self.weights.split_at(self.inputs * self.hidden);
        let mut out = [0i32; OUTPUTS];
        for (into, from) in into.chunks_exact(self.inputs).zip(from.chunks_exact(OUTPUTS)) {
            let sum: i32 = x.iter().zip(into).map(|(&x, &w)| x * w as i32).sum();
            let on = sum.clamp(-4, 4);
            for (o, &w) in out.iter_mut().zip(from) { *o += on * w as i32; }
        }
        (0..answers as usize).max_by_key(|&o| (out[o], OUTPUTS - o)).unwrap() as u8
    }

    /// What the wide net does to one neighbour (question 0), or whether it says yes to a link.
    pub fn towards(&self, question: usize, me: Side, other: Side, signal: usize, answers: u8) -> u8 {
        let compare = match other.tokens.cmp(&me.tokens) { std::cmp::Ordering::Less => 0, std::cmp::Ordering::Equal => 1, _ => 2 };
        let mut x = inputs(question, compare, other.did, signal);
        see(&mut x, me, other);
        self.answer(&x, answers)
    }

    fn yes(&self, choices: [u64; 2]) -> [u64; 2] {
        let mut out = [0; 2];
        for (which, bits) in out.iter_mut().enumerate() {
            if choices[which] == 0 { continue; }
            for entry in 0..HOME {
                let usual = Side { tokens: 4, links: 4, did: 0 };
                let mut x = inputs(5 + which, entry / 12, entry / 3 % 4, entry % 3);
                if self.inputs > INPUTS { see(&mut x, usual, Side { tokens: 2 << (entry / 12), ..usual }); }
                *bits |= (self.answer(&x[..self.inputs], 2) as u64) << entry;
            }
        }
        out
    }

    fn act_out(&self, answers: &[u8; ENTRIES]) -> Table {
        let mut table = [0u8; ENTRIES];
        for (entry, slot) in table.iter_mut().enumerate() {
            // The usual case for the wide net: four tokens, four links, and
            // half or twice as many where the table says poorer or richer.
            let usual = Side { tokens: 4, links: 4, did: 0 };
            let (x, me, other) = if entry < HOME {
                let (compare, did) = (entry / 12, entry / 3 % 4);
                (inputs(0, compare, did, entry % 3), usual, Side { tokens: 2 << compare, ..usual })
            } else {
                let means = (entry - HOME) % 3;
                (inputs(1 + (entry - HOME) / 3, means, 0, 0), Side { tokens: 2 << means, ..usual }, Side { tokens: 0, links: 0, did: 0 })
            };
            let mut x = x;
            if self.inputs > INPUTS { see(&mut x, me, other); }
            *slot = self.answer(&x[..self.inputs], answers[entry]);
        }
        table
    }
}

impl Mind {
    pub fn founder(kind: u8, luck: u64, usage: &Use) -> Mind {
        let mut mind = Mind { kind, table: [0; ENTRIES], yes: [0; 2], net: None, changed_read: 0, changed_unread: 0, name: mix2(luck, 77) };
        if kind >= NET {
            let (inputs, hidden) = shape(kind);
            let weights = (0..(inputs + OUTPUTS) * hidden).map(|i| below(mix2(luck, i as u64), 7) as i8 - 3).collect();
            let net = Net { inputs, hidden, weights };
            mind.table = net.act_out(&usage.answers);
            mind.yes = net.yes(usage.choices);
            mind.net = Some(Arc::new(net));
        } else {
            for which in [CHILD, BUY] {
                if usage.choices[which] != 0 { mind.yes[which] = mix2(luck, 100 + which as u64) & ((1 << HOME) - 1); }
            }
            for (i, v) in mind.table.iter_mut().enumerate() {
                *v = below(mix2(luck, i as u64), usage.answers[i] as u32) as u8;
            }
        }
        mind
    }

    /// A copy; with a chance of 1 in 2^mu one entry (or one weight, by one) differs.
    #[inline]
    pub fn copy(&self, mu: u8, luck: u64, usage: &Use) -> Mind {
        let mut mind = self.clone();
        // The answers to links change at the same rate, each on its own, so
        // that the rest of a mind changes as fast as in a law without them.
        if self.net.is_none() && mu < 63 {
            for which in [CHILD, BUY] {
                let luck = mix2(luck, 100 + which as u64);
                if usage.choices[which] != 0 && luck & ((1u64 << mu) - 1) == 0 { mind.yes[which] ^= 1 << below(mix2(luck, 5), HOME as u32); }
            }
        }
        if mu >= 63 || luck & ((1u64 << mu) - 1) != 0 {
            return mind;
        }
        let luck = mix2(luck, 5);
        mind.name = luck;
        if let Some(net) = &self.net {
            let mut net = (**net).clone();
            let w = &mut net.weights[below(luck, (net.inputs + OUTPUTS) as u32 * net.hidden as u32) as usize];
            *w = if luck & 1 == 0 { w.saturating_add(1) } else { w.saturating_sub(1) };
            mind.table = net.act_out(&usage.answers);
            mind.yes = net.yes(usage.choices);
            mind.net = Some(Arc::new(net));
            for i in 0..ENTRIES {
                if mind.table[i] != self.table[i] {
                    if usage.read[i] { mind.changed_read += 1 } else { mind.changed_unread += 1 }
                }
            }
        } else {
            let at = below(luck, ENTRIES as u32) as usize;
            let n = usage.answers[at];
            mind.table[at] = (mind.table[at] + 1 + below(mix2(luck, 9), n as u32 - 1) as u8) % n;
            if usage.read[at] { mind.changed_read += 1 } else { mind.changed_unread += 1 }
        }
        mind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn use_all() -> Use {
        Use { read: [true; ENTRIES], answers: [3; ENTRIES], choices: [0; 2] }
    }

    #[test]
    fn nets_act_out_many_tables() {
        for kind in [NET, LARGE, WIDE] {
            let tables: std::collections::HashSet<Table> = (0..200).map(|i| Mind::founder(kind, i, &use_all()).table).collect();
            assert!(tables.len() > 190, "{kind}: {}", tables.len());
        }
    }

    /// The table of a wide net says what it does in the usual cases, and
    /// outside of them it often does something else.
    #[test]
    fn a_wide_net_sees_more_than_its_table() {
        let (mut other, mut all) = (0, 0);
        for luck in 0..100 {
            let mind = Mind::founder(WIDE, luck, &use_all());
            let net = mind.net.as_ref().unwrap();
            for entry in TOWARDS..HOME {
                let (compare, did, signal) = (entry / 12, entry / 3 % 4, entry % 3);
                let look = |me, tokens, links| net.towards(0, Side { tokens: me, links: 4, did: 0 }, Side { tokens, links, did }, signal, 3);
                assert_eq!(look(4, 2 << compare, 4), mind.table[entry]);
                all += 1;
                other += (look(16, [4, 16, 32][compare], 16) != mind.table[entry]) as u32;
            }
        }
        assert!(other * 5 > all && other * 5 < all * 4, "{other} of {all}");
    }

    #[test]
    fn a_change_is_one_entry() {
        let a = Mind::founder(REMEMBER, 3, &use_all());
        let mut changed = 0;
        for i in 0..4000u64 {
            let b = a.copy(2, crate::rng::mix(i), &use_all());
            let d = (0..ENTRIES).filter(|&k| a.table[k] != b.table[k]).count();
            assert!(d <= 1);
            changed += d;
        }
        assert!((changed as f64 / 4000.0 - 0.25).abs() < 0.03, "{changed}");
    }
}
