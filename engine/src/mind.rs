//! Minds. Whatever a mind is made of, what it does is one table of 48 entries,
//! each a small number. A net acts out such a table too, so its table is worked out
//! once, when the net is made, and minds of every kind cost the same to play
//! and can be compared entry by entry.
//!
//! Entries that a law or a mind never reads still mutate. They are the null
//! inside every run: what selection does shows as the difference between the
//! entries that are read and the ones that are not.

use crate::law::{self, Law};
use crate::rng::{below, mix2};
use std::sync::Arc;

/// Towards a neighbour: (poorer, equal, richer) x (what it last did to me) x (its signal).
pub const TOWARDS: usize = 0;
/// Towards my own place: by how many tokens I have for my links.
pub const HOME: usize = 36;
/// Whether to have a child: no, with one token, with half.
pub const BREED: usize = 39;
/// Which signal to show.
pub const SIGNAL: usize = 42;
/// Whether to join a coalition against a neighbour's place: 1 joins.
pub const JOIN: usize = 45;
pub const ENTRIES: usize = 48;

pub const FIXED: u8 = 0;
pub const COMPARE: u8 = 1;
pub const REMEMBER: u8 = 2;
pub const LISTEN: u8 = 3;
pub const NET: u8 = 4;
pub const LAST: u8 = NET;

pub type Table = [u8; ENTRIES];

const INPUTS: usize = 9;
const HIDDEN: usize = 8;
const OUTPUTS: usize = 4;
pub const WEIGHTS: usize = INPUTS * HIDDEN + HIDDEN * OUTPUTS;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Net(pub [i8; WEIGHTS]);

#[derive(Clone, Debug)]
pub struct Mind {
    pub table: Table,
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
}

pub fn usage(law: &Law, kind: u8, moves: u8) -> Use {
    let mut out = [false; ENTRIES];
    let mut answers = [3u8; ENTRIES];
    let deeds = if law.contest == law::LINK_MOVES { moves } else { 3 };
    answers[TOWARDS..HOME].fill(deeds);
    if law.contest != law::NOTHING {
        for compare in 0..3 {
            for did in 0..deeds as usize {
                for signal in 0..if law.signals() { 3 } else { 1 } {
                    out[TOWARDS + towards(kind, compare, did, signal)] = true;
                }
            }
        }
    }
    for i in 0..3 {
        out[HOME + i] = law.stakes();
        out[BREED + i] = law.birth == 1;
        out[SIGNAL + i] = law.signals() && kind >= LISTEN;
        out[JOIN + i] = law.contest == law::PLACE_STAKES && law.decide == law::COALITION;
    }
    Use { read: out, answers }
}

fn act_out(net: &Net, answers: &[u8; ENTRIES]) -> Table {
    let mut table = [0u8; ENTRIES];
    let w = &net.0;
    for (entry, slot) in table.iter_mut().enumerate() {
        // The question asked, and what is known when it is asked.
        let mut x = [0i32; INPUTS];
        x[0] = 1;
        let (question, compare, did, signal) = if entry < HOME {
            (0, entry / 12, entry / 3 % 4, entry % 3)
        } else {
            (1 + (entry - HOME) / 3, (entry - HOME) % 3, 0, 0)
        };
        x[1] = compare as i32 - 1;
        x[2] = (did == 1) as i32;
        x[3] = (did == 2) as i32 - (did == 3) as i32;
        x[4] = (signal == 1) as i32;
        x[5] = (signal == 2) as i32;
        x[6] = (question & 1) as i32;
        x[7] = (question >> 1 & 1) as i32;
        x[8] = (question >> 2 & 1) as i32;
        let mut out = [0i32; OUTPUTS];
        for h in 0..HIDDEN {
            let sum: i32 = (0..INPUTS).map(|i| x[i] * w[h * INPUTS + i] as i32).sum();
            let on = sum.clamp(-4, 4);
            for (o, v) in out.iter_mut().enumerate() {
                *v += on * w[INPUTS * HIDDEN + h * OUTPUTS + o] as i32;
            }
        }
        *slot = (0..answers[entry] as usize).max_by_key(|&o| (out[o], OUTPUTS - o)).unwrap() as u8;
    }
    table
}

impl Mind {
    pub fn founder(kind: u8, luck: u64, usage: &Use) -> Mind {
        let mut mind = Mind { table: [0; ENTRIES], net: None, changed_read: 0, changed_unread: 0, name: mix2(luck, 77) };
        if kind == NET {
            let mut w = [0i8; WEIGHTS];
            for (i, v) in w.iter_mut().enumerate() {
                *v = below(mix2(luck, i as u64), 7) as i8 - 3;
            }
            let net = Net(w);
            mind.table = act_out(&net, &usage.answers);
            mind.net = Some(Arc::new(net));
        } else {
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
        if mu >= 63 || luck & ((1u64 << mu) - 1) != 0 {
            return mind;
        }
        let luck = mix2(luck, 5);
        mind.name = luck;
        if let Some(net) = &self.net {
            let mut net = (**net).clone();
            let at = below(luck, WEIGHTS as u32) as usize;
            net.0[at] = if luck & 1 == 0 { net.0[at].saturating_add(1) } else { net.0[at].saturating_sub(1) };
            mind.table = act_out(&net, &usage.answers);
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
        Use { read: [true; ENTRIES], answers: [3; ENTRIES] }
    }

    #[test]
    fn nets_act_out_many_tables() {
        let tables: std::collections::HashSet<Table> =
            (0..200).map(|i| Mind::founder(NET, i, &use_all()).table).collect();
        assert!(tables.len() > 190, "{}", tables.len());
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
