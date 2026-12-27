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
use crate::world::Brain;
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
/// A list of rules that can grow. Each says what to do to a neighbour, if it is
/// so rich, did this last, and looks like that. How somebody looks is written
/// in its own rules, so rules are about rules (tree Q).
pub const RULES: u8 = 7;
pub const LAST: u8 = RULES;
/// A neural net with numbers, as in the first Graph of Life (`world/brain.rs`).
/// It answers for every neighbour anew. Before each of our rules asks, its
/// answers are written into its table, so the rules need not know about it.
pub const BRAIN: u8 = 8;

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

/// The longest list, only so that a mind has some bound.
const MOST_RULES: usize = 32;
/// The longest pattern.
const MOST_BITS: u8 = 6;

/// If the neighbour is as rich as `rich` says (1 poorer, 2 equal, 3 richer, 0
/// any), did `last` - 1 to me (0: any), and has the pattern in its looks: do `deed`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rule { pub rich: u8, pub last: u8, pub bits: u8, pub len: u8, pub deed: u8 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rules {
    pub list: Vec<Rule>,
    /// How somebody looks who uses only the first rule, the first two, and so
    /// on: one bit for every pattern of up to `MOST_BITS` bits, on if it occurs
    /// anywhere in those rules written as bits.
    pub looks: Vec<u128>,
}

impl Rule {
    /// The same rule as bits: two for the deed, two for `rich`, three for `last`, and the pattern.
    fn write(&self, out: &mut Vec<u8>) {
        for (v, n) in [(self.deed, 2), (self.rich, 2), (self.last, 3), (self.bits, self.len)] {
            out.extend((0..n).rev().map(|k| v >> k & 1));
        }
    }

    fn drawn(luck: u64, deeds: u8) -> Rule {
        let mut r = Rule { rich: below(mix2(luck, 1), 4) as u8, last: below(mix2(luck, 2), deeds as u32 + 1) as u8, deed: below(mix2(luck, 3), deeds as u32) as u8, len: below(mix2(luck, 4), 3) as u8, bits: 0 };
        r.bits = below(mix2(luck, 5), 1 << r.len) as u8;
        r
    }
}

/// Where a pattern stands in a look. The empty one is in every look.
#[inline(always)]
fn place(len: u8, bits: u8) -> u32 { (1 << len) - 1 + bits as u32 }

impl Rules {
    pub fn new(list: Vec<Rule>) -> Rules {
        let (mut all, mut look, mut looks) = (vec![], 1u128, vec![]);
        for r in &list {
            let from = all.len();
            r.write(&mut all);
            for end in from + 1..=all.len() {
                let mut bits = 0;
                for len in 1..=MOST_BITS.min(end.min(255) as u8) {
                    bits |= all[end - len as usize] << (len - 1);
                    look |= 1 << place(len, bits);
                }
            }
            looks.push(look);
        }
        Rules { list, looks }
    }

    /// Who has few tokens uses only its first rules: one for each token.
    #[inline(always)]
    pub fn used(&self, tokens: u32) -> usize { self.list.len().min(tokens as usize) }

    #[inline(always)]
    pub fn look(&self, tokens: u32) -> u128 {
        match self.used(tokens) { 0 => 1, n => self.looks[n - 1] }
    }

    /// The first rule that fits decides. Without one the answer is 0.
    #[inline(always)]
    pub fn fits(&self, tokens: u32, compare: usize, did: usize, look: u128) -> Option<usize> {
        self.list[..self.used(tokens)].iter().position(|r| {
            (r.rich == 0 || r.rich as usize == compare + 1) && (r.last == 0 || r.last as usize == did + 1) && look >> place(r.len, r.bits) & 1 == 1
        })
    }

    #[inline(always)]
    pub fn towards(&self, tokens: u32, compare: usize, did: usize, look: u128) -> u8 {
        self.fits(tokens, compare, did, look).map_or(0, |k| self.list[k].deed)
    }

    /// What it does to somebody who looks like itself.
    fn act_out(&self, table: &mut Table) {
        let look = self.looks.last().copied().unwrap_or(1);
        for (entry, slot) in table[..HOME].iter_mut().enumerate() { *slot = self.towards(u32::MAX, entry / 12, entry / 3 % 4, look); }
    }

    /// One mistake: something about a rule, a rule more or a rule less.
    fn changed(&self, luck: u64, deeds: u8) -> Rules {
        let mut list = self.list.clone();
        let what = below(mix2(luck, 1), 6);
        let n = list.len() as u32;
        let at = below(mix2(luck, 2), n.max(1)) as usize;
        let draw = mix2(luck, 3);
        let other = |now: u8, of: u8| (now + 1 + below(draw, of as u32 - 1) as u8) % of;
        match what {
            0 => if n < MOST_RULES as u32 {
                // As often a second one of a rule that is there as a new one.
                let new = if n > 0 && draw & 1 == 1 { list[at] } else { Rule::drawn(mix2(draw, 6), deeds) };
                list.insert(below(mix2(luck, 4), n + 1) as usize, new);
            },
            1 => if n > 0 { list.remove(at); },
            _ if n == 0 => {}
            2 => list[at].deed = other(list[at].deed, deeds),
            3 => list[at].rich = other(list[at].rich, 4),
            4 => list[at].last = other(list[at].last, deeds + 1),
            _ => {
                let r = &mut list[at];
                match below(draw, 3) {
                    0 if r.len < MOST_BITS => { r.bits = r.bits << 1 | (draw >> 40 & 1) as u8; r.len += 1; }
                    1 if r.len > 0 => { r.bits >>= 1; r.len -= 1; }
                    _ if r.len > 0 => r.bits ^= 1 << below(mix2(draw, 7), r.len as u32),
                    _ => {}
                }
            }
        }
        Rules::new(list)
    }
}

/// One side of a link, as the wide net sees it.
#[derive(Clone, Copy)]
pub struct Side { pub tokens: u32, pub links: u32, pub did: usize }

#[derive(Clone, Debug)]
pub struct Mind {
    pub kind: u8,
    pub table: Table,
    pub yes: [u64; 2],
    pub net: Option<Arc<Net>>,
    pub rules: Option<Arc<Rules>>,
    pub brain: Option<Arc<Brain>>,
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
        REMEMBER | RULES => compare * 12 + did * 3,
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
        if mind.kind == BRAIN { return crate::rng::mix(mind.name); }
        let mut h = (0..ENTRIES).filter(|&k| self.read[k]).fold(start, |h, k| mix2(h, mind.table[k] as u64));
        if let Some(rules) = &mind.rules {
            for r in &rules.list { h = mix2(h, u64::from_le_bytes([r.rich, r.last, r.bits, r.len, r.deed, 1, 0, 0])); }
        }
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
        out[SIGNAL + i] = law.signals() && kind >= LISTEN && kind != RULES;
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
    pub fn of_brain(brain: Arc<Brain>) -> Mind { Mind { kind: BRAIN, table: [0; ENTRIES], yes: [0; 2], net: None, rules: None, name: brain.name as u64, brain: Some(brain), changed_read: 0, changed_unread: 0 } }

    pub fn founder(kind: u8, luck: u64, usage: &Use) -> Mind {
        let mut mind = Mind { kind, table: [0; ENTRIES], yes: [0; 2], net: None, rules: None, brain: None, changed_read: 0, changed_unread: 0, name: mix2(luck, 77) };
        if (NET..=WIDE).contains(&kind) {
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
            if kind == RULES {
                let rules = Rules::new((0..2).map(|k| Rule::drawn(mix2(luck, 200 + k), usage.answers[TOWARDS])).collect());
                rules.act_out(&mut mind.table);
                mind.rules = Some(Arc::new(rules));
            }
        }
        mind
    }

    /// A mind mixed from two of the same kind: each answer comes from the one
    /// or the other, by chance. Of a net all weights of a hidden unit come from
    /// one side. Of rules the first ones come from one side and the rest from
    /// the other.
    pub fn mixed(&self, other: &Mind, luck: u64, usage: &Use) -> Mind {
        let mut mind = self.clone();
        if self.kind != other.kind || self.name == other.name { return mind; }
        mind.name = mix2(luck, 6);
        let theirs = |k: u64| mix2(luck, 1000 + k) & 1 == 1;
        if let (Some(a), Some(b)) = (&self.net, &other.net) {
            let mut net = (**a).clone();
            let into = net.inputs * net.hidden;
            for h in (0..net.hidden).filter(|&h| theirs(h as u64)) {
                for range in [h * net.inputs..(h + 1) * net.inputs, into + h * OUTPUTS..into + (h + 1) * OUTPUTS] { net.weights[range.clone()].copy_from_slice(&b.weights[range]); }
            }
            mind.table = net.act_out(&usage.answers);
            mind.yes = net.yes(usage.choices);
            mind.net = Some(Arc::new(net));
            return mind;
        }
        for (i, v) in mind.table.iter_mut().enumerate() { if theirs(i as u64) { *v = other.table[i]; } }
        for (k, yes) in mind.yes.iter_mut().enumerate() {
            let from = mix2(luck, 1100 + k as u64);
            *yes = *yes & !from | other.yes[k] & from;
        }
        if let (Some(a), Some(b)) = (&self.rules, &other.rules) {
            let (first, rest) = if theirs(99) { (b, a) } else { (a, b) };
            let cut = below(mix2(luck, 98), first.list.len().min(rest.list.len()) as u32 + 1) as usize;
            let rules = Rules::new(first.list[..cut].iter().chain(&rest.list[cut..]).copied().collect());
            rules.act_out(&mut mind.table);
            mind.rules = Some(Arc::new(rules));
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
        // Of a mind made of rules, as often a rule changes as one of its other answers.
        if let Some(rules) = &self.rules {
            if luck >> 32 & 1 == 0 {
                let rules = rules.changed(mix2(luck, 11), usage.answers[TOWARDS]);
                rules.act_out(&mut mind.table);
                mind.rules = Some(Arc::new(rules));
                mind.changed_read += 1;
            } else {
                let at = HOME + below(luck, (ENTRIES - HOME) as u32) as usize;
                mind.table[at] = (mind.table[at] + 1 + below(mix2(luck, 9), usage.answers[at] as u32 - 1) as u8) % usage.answers[at];
                if usage.read[at] { mind.changed_read += 1 } else { mind.changed_unread += 1 }
            }
            return mind;
        }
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
    fn rules_read_looks() {
        // Deed 1, any wealth, any last deed, no pattern: 01 00 000. The second needs the pattern 101.
        let plain = Rule { deed: 1, ..Rule::default() };
        let picky = Rule { deed: 2, len: 3, bits: 0b101, ..Rule::default() };
        let (a, b) = (Rules::new(vec![picky, plain]), Rules::new(vec![plain, picky]));
        // Written out, b is 0100000 1000000101, which holds 101. One token shows and uses one rule only.
        assert_eq!((a.towards(9, 0, 0, b.look(2)), a.towards(9, 0, 0, b.look(1))), (2, 1));
        assert_eq!((a.towards(1, 0, 0, b.look(1)), a.towards(0, 0, 0, b.look(2))), (0, 0));
        assert_eq!(b.towards(9, 0, 0, b.look(2)), 1);
        // Wealth and what was done last time.
        let r = Rules::new(vec![Rule { deed: 1, rich: 3, last: 2, ..Rule::default() }]);
        assert_eq!((r.towards(9, 2, 1, 1), r.towards(9, 2, 0, 1), r.towards(9, 1, 1, 1)), (1, 0, 0));
    }

    /// Lists grow and shrink by chance alone, and keep within their bound.
    #[test]
    fn rules_change() {
        let (mut mind, usage) = (Mind::founder(RULES, 4, &use_all()), use_all());
        let mut lengths = vec![];
        for i in 0..20000u64 {
            mind = mind.copy(0, crate::rng::mix(i), &usage);
            let rules = mind.rules.as_ref().unwrap();
            assert_eq!(**rules, Rules::new(rules.list.clone()));
            assert!(rules.list.iter().all(|r| r.deed < 3 && r.rich < 4 && r.last < 4 && r.len <= MOST_BITS && (r.bits as u32) < 1 << r.len));
            lengths.push(rules.list.len());
        }
        assert!(lengths.iter().max().unwrap() <= &MOST_RULES && lengths.contains(&0) && *lengths.iter().max().unwrap() > 10);
    }

    #[test]
    fn a_mixed_mind_has_two_parents() {
        for kind in 0..=LAST {
            let (a, b) = (Mind::founder(kind, 1, &use_all()), Mind::founder(kind, 2, &use_all()));
            let m = a.mixed(&b, 3, &use_all());
            assert!(m.table != a.table && m.table != b.table, "{kind}");
            if kind < NET { assert!((0..ENTRIES).all(|i| m.table[i] == a.table[i] || m.table[i] == b.table[i])); }
            assert_eq!(a.mixed(&a, 3, &use_all()).table, a.table);
        }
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
