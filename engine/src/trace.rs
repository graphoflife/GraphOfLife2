//! One step in slow motion: a picture of the world after each part of it, and
//! the tokens that moved. The page "Learn" shows it. Watching changes nothing.

use crate::world::World;

/// What a move is.
pub const PAID: u8 = 0;
pub const STAKED: u8 = 1;
pub const TO_GROUND: u8 = 2;
/// A mind moves in; no token does.
pub const MIND: u8 = 3;
pub const BIRTH: u8 = 4;
/// Falls anywhere in the world: it comes from nobody who still lives.
pub const RAIN: u8 = 5;
pub const TAKEN_IN: u8 = 6;
/// Food, from one place to another.
pub const FOOD: u8 = 7;

/// From, to, tokens, what.
pub type Move = (u32, u32, u32, u8);

#[derive(Clone, Debug)]
pub struct Frame {
    pub part: &'static str,
    /// Name, tokens, tokens on the ground, signal, mark for its own place, kind of mind.
    pub agents: Vec<(u64, u32, u32, u8, u8, u64)>,
    /// Both names, and what each last did to the other.
    pub links: Vec<(u64, u64, u8, u8)>,
    pub moves: Vec<(u64, u64, u32, u8)>,
}

#[derive(Clone, Debug, Default)]
pub struct Trace {
    pub frames: Vec<Frame>,
    pub moves: Vec<Move>,
}

/// A name short enough for the page to read as a whole number.
pub fn short(id: u64) -> u64 { id >> 12 }

impl Trace {
    pub fn json(&self) -> String {
        let list = |items: Vec<String>| format!("[{}]", items.join(","));
        list(self.frames.iter().map(|f| {
            let agents = f.agents.iter().map(|a| format!("[{},{},{},{},{},{}]", a.0, a.1, a.2, a.3, a.4, a.5)).collect();
            let links = f.links.iter().map(|l| format!("[{},{},{},{}]", l.0, l.1, l.2, l.3)).collect();
            let moves = f.moves.iter().map(|m| format!("[{},{},{},{}]", m.0, m.1, m.2, m.3)).collect();
            format!("{{\"part\":\"{}\",\"agents\":{},\"links\":{},\"moves\":{}}}", f.part, list(agents), list(links), list(moves))
        }).collect())
    }
}

impl World {
    /// Plays one step and keeps every part of it.
    pub fn slow_step(&mut self) -> Trace {
        self.trace = Some(Box::default());
        self.step();
        *self.trace.take().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::law::{self, all_laws, Spec};
    use crate::rng::{below, mix};

    #[test]
    fn slow_motion_changes_nothing_and_loses_no_token() {
        let all = all_laws();
        for i in 0..800u64 {
            let law = all[below(mix(i ^ 0x7ACE), all.len() as u32) as usize];
            let s = Spec { law, game: (i % 51) as u16, mind: (i % 8) as u8, mu: 3, tokens: 96, seed: i, trial: 0, founders: 12, rival: None, wear: crate::law::WEAR, meet: 0, crumb: 0, trades: (i % 3) as u8 * 2, keep: if i % 4 == 1 { 300 } else { 0 }, weigh: 1000 + (i % 3) as u32 * 500, more: crate::world::some_rules(i) }.canonical();
            let (mut a, mut b) = (World::new(s), World::new(s));
            for _ in 0..12 {
                a.step();
                let t = b.slow_step();
                assert_eq!(a.fingerprint(), b.fingerprint(), "{}", s.text());
                let mut before: Vec<(u64, u32)> = vec![];
                for f in &t.frames {
                    let held: u32 = f.agents.iter().map(|x| x.1 + x.2).sum();
                    let staked: u32 = f.moves.iter().filter(|m| m.3 == STAKED).map(|m| m.2).sum();
                    assert_eq!(held + staked, 96, "{} at {}", s.text(), f.part);
                    // What is shown to move is all that moves (stakes are followed by their own frame).
                    if !["look", "stake", "settle"].contains(&f.part) {
                        let mut sum: std::collections::HashMap<u64, i64> = before.iter().map(|&(n, t)| (n, t as i64)).collect();
                        for m in &f.moves {
                            if m.3 != RAIN { *sum.entry(m.0).or_default() -= m.2 as i64; }
                            *sum.entry(m.1).or_default() += m.2 as i64;
                        }
                        for x in &f.agents { assert_eq!(sum[&x.0], (x.1 + x.2) as i64, "{} at {}", s.text(), f.part); }
                    }
                    before = f.agents.iter().map(|x| (x.0, x.1 + x.2)).collect();
                }
                if b.agents() < 3 { break; }
            }
        }
        let _ = law::NOTHING;
    }
}
