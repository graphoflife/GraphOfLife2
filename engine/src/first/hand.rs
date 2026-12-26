//! Rules written by hand that sit where a brain sits: they see what a brain sees and answer what a brain answers.
//! These are the 200 rules of the first project's `gol_strategies.py`: its hundred without a memory, then its hundred that remember the last game.

use super::rules::{Heads, Pool, Rules, GIVE, LINK, LINK_MODE, STAKE, STAKE_MODE};

/// Each rule is one choice from each part: when it has a child, whom the child is linked to, where it stakes, whom it gives to, which links it cuts, whether it revolts.
const PARTS: [&[&str]; 6] = [
    &["never", "least", "half-above-median", "third-above-all"],
    &["parent", "kin", "richer", "poorer", "all"],
    &["home", "weakest", "richest-takeable", "spread", "cautious", "echo", "grudge", "forgive", "stay-or-shift", "bully"],
    &["none", "kin", "poorer"],
    &["none", "strangers", "richer"],
    &["never", "always"],
];
/// Ways of staking from here on remember the last game.
const REMEMBERS: u8 = 5;
/// The name of the first rule. No brain gets so far.
const NAMES: u32 = 1_900_000_013;
/// Rules know their own kind by the first four numbers of a message.
const SIGN: [f64; 4] = [0.9, -0.9, 0.9, -0.9];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand { pub name: u32, parts: [u8; 6] }

/// What a rule sees of one candidate.
pub struct Col { pub me: bool, pub tokens: f64, pub mate: bool, pub hit_me: f64, pub hit_it: f64, pub took_me: bool }

/// All rules, in the first project's order.
pub fn all() -> Vec<Hand> {
    include_str!("hands.txt").lines().enumerate().map(|(k, line)| {
        let mut parts = [0; 6];
        for ((part, options), word) in parts.iter_mut().zip(PARTS).zip(line.split('/')) { *part = options.iter().position(|o| *o == word).expect("a known choice") as u8; }
        Hand { name: NAMES + k as u32, parts }
    }).collect()
}

/// Whether these words carry the sign.
pub fn signed(words: Option<&[f64]>) -> bool { words.is_some_and(|w| w.iter().zip(SIGN).all(|(w, s)| (w - s).abs() < 0.02)) }

fn first_of(cols: &[Col], among: impl Fn(&Col) -> bool, better: impl Fn(&Col, &Col) -> bool) -> Option<usize> {
    let mut best: Option<usize> = None;
    for k in (0..cols.len()).filter(|&k| among(&cols[k])) { if best.is_none_or(|b| better(&cols[k], &cols[b])) { best = Some(k); } }
    best
}

impl Hand {
    pub fn remembers(&self) -> bool { self.parts[2] >= REMEMBERS }
    pub fn text(&self) -> String { self.parts.iter().zip(PARTS).map(|(&k, o)| o[k as usize]).collect::<Vec<_>>().join("/") }

    /// The answers about every candidate, one after the other. `mine` is what the agent holds, `before` what it held before the last game.
    pub fn answer(&self, r: &Rules, h: &Heads, mine: f64, before: f64, cols: &[Col], said: &mut Vec<f64>) {
        let [breed, links, stake, gift, cut, revolt] = self.parts;
        let enemy = |c: &Col| !c.me && !c.mate;
        let richer = |c: &Col| !c.me && c.tokens > mine;
        let poorer = |c: &Col| !c.me && c.tokens < mine;
        let takeable = |c: &Col| enemy(c) && (1.0 - r.keep_home) * mine > r.incumbency * c.tokens;

        let mut theirs: Vec<f64> = cols.iter().filter(|c| !c.me).map(|c| c.tokens).collect();
        theirs.sort_by(f64::total_cmp);
        let n = theirs.len();
        let child = match breed {
            1 => { let (least, held) = (r.min_child.max(1) as f64, mine.round_ties_even()); if held > least { (least + 0.5) / held } else { 0.0 } }
            2 if n > 0 && mine > (theirs[(n - 1) / 2] + theirs[n / 2]) / 2.0 => 0.5,
            3 if n == 0 || mine > theirs[n - 1] => 1.0 / 3.0,
            _ => 0.0,
        };

        let one = |k: Option<usize>| -> Vec<f64> { let mut v = vec![0.0; cols.len()]; v[k.unwrap_or(0)] = 1.0; v };
        let home = || cols.iter().map(|c| c.me as u32 as f64).collect::<Vec<f64>>();
        let weakest = |among: &dyn Fn(&Col) -> bool| first_of(cols, among, |a, b| a.tokens < b.tokens);
        let hit = |c: &Col| enemy(c) && c.hit_me > 0.0 && (stake != 7 || c.took_me);
        let sum = |v: &[f64]| v.iter().sum::<f64>();
        let mut amounts = match stake {
            1 => one(weakest(&takeable)),
            2 => one(first_of(cols, takeable, |a, b| a.tokens > b.tokens)),
            3 => cols.iter().map(|c| if c.me { mine } else { c.tokens }).collect(),
            4 => one(if cols.iter().any(|c| enemy(c) && richer(c)) { None } else { weakest(&takeable) }),
            5 | 7 => if cols.iter().any(hit) { cols.iter().map(|c| if c.me { mine } else if hit(c) { c.hit_me } else { 0.0 }).collect() } else { home() },
            6 => match first_of(cols, hit, |a, b| a.hit_me > b.hit_me) { None => home(), some => one(some) },
            8 => {
                let staked: Vec<f64> = cols.iter().map(|c| c.hit_it).collect();
                let kept: f64 = cols.iter().filter(|c| c.me).map(|c| c.hit_it).sum();
                if mine >= before { if sum(&staked) > 0.0 { staked } else { home() } }
                else if kept * 2.0 >= sum(&staked) { match weakest(&takeable) { None => home(), some => one(some) } }
                else { home() }
            }
            9 => match weakest(&|c: &Col| takeable(c) && c.hit_me <= 0.0) { None => home(), some => one(some) },
            _ => one(None),
        };
        if sum(&amounts) <= 0.0 { amounts = one(None); }

        let given = |c: &Col| match gift { 1 => c.mate, 2 => poorer(c), _ => false };
        let gives = cols.iter().any(given);
        said.clear();
        for (c, &amount) in cols.iter().zip(&amounts) {
            let at = said.len();
            said.resize(at + h.all, 0.0);
            let y = &mut said[at..];
            let mut share = |row: usize, s: f64| { y[row] = s; y[row + 1] = 1.0 - s; };
            let yes = |b: bool| b as u32 as f64;
            share(GIVE, child);
            share(LINK, yes(match links { 1 => c.mate, 2 => richer(c), 3 => poorer(c), 4 => !c.me, _ => false }));
            share(LINK_MODE, 0.0);
            share(STAKE_MODE, 1.0);
            if r.allow_revolutions { share(h.revolt, yes(revolt == 1)); }
            if r.allow_handover { share(h.hand, 0.0); share(h.hand + 2, 0.0); }
            if r.allow_gifting { share(h.gift, if gives { 0.5 } else { 0.0 }); share(h.gift + 2, yes(given(c))); share(h.gift + 4, 0.0); }
            if h.upkeep > h.seek { share(h.seek, 0.0); share(h.seek + 2, 0.0); }
            if h.cut > h.upkeep { share(h.upkeep, 1.0); }
            if h.says > h.cut { share(h.cut, yes(match cut { 1 => enemy(c), 2 => richer(c), _ => false })); }
            y[STAKE] = amount;
            if r.message_amount >= SIGN.len() { for (k, s) in SIGN.iter().enumerate() { y[h.says + k] = s.atanh(); } }
        }
    }
}

/// Whether neighbours can tell their own kind by words here, or only by the side they stand on.
pub fn by_words(r: &Rules) -> bool { r.message_amount >= SIGN.len() }
pub fn by_side(r: &Rules) -> bool { !by_words(r) && r.pool != Pool::Off }

#[cfg(test)]
mod tests {
    #[test]
    fn all_rules_are_read_and_a_hundred_remember() {
        let all = super::all();
        assert_eq!((all.len(), all.iter().filter(|h| h.remembers()).count()), (200, 100));
        assert!(all.iter().zip(include_str!("hands.txt").lines()).all(|(h, l)| h.text() == l));
    }
}
