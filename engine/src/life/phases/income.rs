//! Tokens come and go: agents pick up what lies at their place, fields grow
//! again, living costs something, and new tokens come.

use crate::life::mind::Own;
use crate::life::order::Phase;
use crate::life::story::Scene;
use crate::life::table::*;
use crate::life::world::{Why, World, NOBODY};
use crate::rng::{below, mix2};

pub fn play(w: &mut World) {
    if w.live.is_empty() { return; }
    // An agent picks up once in a step, however often this phase comes.
    if w.plan().iter().find(|p| p.1 == Phase::Income).is_some_and(|p| p.0 == w.beat) { eat(w); }
    // First the field, so that nothing grows from a token that only falls now.
    if w.law.regrow > 0.0 { regrow(w); w.scene(Scene::Regrow); }
    if w.law.tax != Tax::No { tax(w); w.scene(Scene::Tax); }
    if w.law.new_tokens > 0 { new_tokens(w); w.scene(Scene::New); }
}

/// Everybody picks up from the ground at its place.
pub fn eat(w: &mut World) {
    if !w.law.to_ground() { return; }
    let looks = (w.law.bite == Bite::Mind).then(|| w.look());
    for at in 0..w.live.len() {
        let i = w.live[at];
        let lies = w.ground[i as usize];
        let n = match w.law.bite {
            Bite::All => lies,
            Bite::Mind if looks.as_ref().is_some_and(|l| l.own(i, Own::Eat) <= 0.0) => 0,
            Bite::One | Bite::Mind => lies.min(1),
        };
        w.ground[i as usize] -= n;
        w.give(i, n, NOBODY);
    }
    if let Some(l) = looks { w.heard(&l); }
    w.scene(Scene::Eat);
}

fn tax(w: &mut World) {
    let looks = (w.law.tax == Tax::Mind).then(|| w.look());
    if let Some(l) = &looks { w.heard(l); }
    let chance = 1.0 / (1u64 << w.law.wear) as f64;
    for at in 0..w.live.len() {
        let i = w.live[at];
        let id = w.name(i);
        let n = match w.law.tax {
            Tax::No => 0,
            Tax::Each => 1,
            Tax::Wear => some_of(w.tokens[i as usize], chance, w.luck(Why::Tax, id, 0)),
            Tax::Mind => if looks.as_ref().is_some_and(|l| l.own(i, Own::Pay) > 0.0) { w.spare(i).min(1) } else { 0 },
        };
        let n = w.take(i, n);
        w.owe(n, id, w.law.tax_to, NOBODY);
    }
}

fn new_tokens(w: &mut World) {
    let n = w.fresh(w.law.new_tokens);
    if w.law.income_to != To::Ground { return w.owe(n, NOBODY, w.law.income_to, NOBODY); }
    let who = w.in_order();
    for k in 0..n as u64 { w.lay(who[below(w.luck(Why::New, k, 0), who.len() as u32) as usize], 1); }
}

/// What luck is asked for while a field grows. The number of a token is added to these.
const GROWS: u64 = 0;
const TICKET: u64 = 1 << 32;
const AWAY: u64 = 2 << 32;
const WHERE: u64 = 3 << 32;

/// Tokens on the ground bring more out of the reserve, at their place or next to it.
fn regrow(w: &mut World) {
    let mut grows: Vec<(u32, u32)> = w.live.iter().map(|&i| (i, some_of(w.ground[i as usize], w.law.regrow, w.luck(Why::Regrow, w.name(i), GROWS)))).filter(|g| g.1 > 0).collect();
    if grows.iter().map(|g| g.1 as u64).sum::<u64>() > w.reserve {
        // Not enough for all: each new token draws a ticket, and the lowest ones get what is there.
        let mut asks: Vec<(u64, usize)> = grows.iter().enumerate().flat_map(|(at, &(i, n))| { let w = &*w; (0..n as u64).map(move |k| (w.luck(Why::Regrow, w.name(i), TICKET + k), at)) }).collect();
        asks.select_nth_unstable(w.reserve as usize);
        for g in &mut grows { g.1 = 0; }
        for a in &asks[..w.reserve as usize] { grows[a.1].1 += 1; }
    }
    for (i, n) in grows {
        w.reserve -= n as u64;
        let id = w.name(i);
        let mut near: Vec<u32> = w.neighbours(i).collect();
        near.sort_unstable_by_key(|&j| w.name(j));
        let away = if near.is_empty() { 0 } else { some_of(n, 0.5, w.luck(Why::Regrow, id, AWAY)) };
        w.lay(i, n - away);
        for k in 0..away as u64 { w.lay(near[below(w.luck(Why::Regrow, id, WHERE + k), near.len() as u32) as usize], 1); }
    }
}

/// How many of `n` tokens it hits, if it hits each with this chance. It is exact, and fast also for a million tokens:
/// every token draws a number between 0 and 1, bit by bit, 64 tokens at a time. It is hit if its number is below the
/// chance, and with each bit half of the tokens that are still open are decided.
pub(super) fn some_of(n: u32, chance: f64, luck: u64) -> u32 {
    if chance >= 1.0 { return n; }
    let (mut open, mut hit, mut rest, mut bit) = (n, 0, chance, 0);
    while open > 0 && rest > 0.0 {
        let zeros = heads(open, mix2(luck, bit));
        rest *= 2.0;
        bit += 1;
        // A 0 where the chance has a 1 is below it. A 1 where the chance has a 0 is above it.
        if rest >= 1.0 { rest -= 1.0; hit += zeros; open -= zeros; } else { open = zeros; }
    }
    hit
}

/// How many of `n` fair coins show heads.
fn heads(n: u32, luck: u64) -> u32 {
    (0..n.div_ceil(64)).map(|k| {
        let (coins, left) = (mix2(luck, k as u64), n - 64 * k);
        (if left < 64 { coins & ((1 << left) - 1) } else { coins }).count_ones()
    }).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(words: &str) -> World { World::new(Law::read(words).unwrap_or_else(|e| panic!("{words}: {e}"))) }
    fn all(v: &[u32]) -> u64 { v.iter().map(|&n| n as u64).sum() }
    /// Moves all tokens of the agents out of the world, and lays some on the ground.
    fn field(w: &mut World, lies: impl Fn(usize) -> u32) {
        w.reserve = all(&w.tokens);
        w.tokens.fill(0);
        for i in 0..w.id.len() { w.ground[i] = lies(i); w.reserve -= lies(i) as u64; }
        w.check().unwrap();
    }

    #[test]
    fn as_many_are_hit_as_the_chance_says() {
        for (n, p) in [(1, 0.3), (5, 0.5), (64, 1.0 / 32.0), (1000, 0.01), (100_000, 0.77)] {
            let hits: Vec<f64> = (0..4000).map(|k| some_of(n, p, mix2(n as u64, k)) as f64).collect();
            let mean = hits.iter().sum::<f64>() / 4000.0;
            let spread = hits.iter().map(|h| (h - mean) * (h - mean)).sum::<f64>() / 4000.0;
            let (want, wide) = (n as f64 * p, n as f64 * p * (1.0 - p));
            assert!((mean - want).abs() < 4.0 * (wide / 4000.0).sqrt(), "{n} {p}: {mean} in place of {want}");
            assert!((spread / wide - 1.0).abs() < 0.12, "{n} {p}: spread {spread} in place of {wide}");
        }
        assert_eq!((some_of(9, 0.0, 1), some_of(9, 1.0, 1), some_of(0, 0.5, 1)), (0, 9, 0));
    }

    #[test]
    fn living_costs_a_token_each_or_wears_off() {
        let mut w = world("order=i,tax=each,tax_to=reserve,founders=100,tokens=1000");
        w.step();
        assert!(w.tokens.iter().all(|&n| n == 9) && w.reserve == 100);
        let mut w = world("order=i,tax=wear,wear=3,tax_to=reserve,founders=100,tokens=80000");
        w.step();
        assert!((w.reserve as f64 / 10_000.0 - 1.0).abs() < 0.05, "{}", w.reserve);
    }

    #[test]
    fn what_wears_off_falls_where_it_was() {
        let mut w = world("order=i,tax=each,tax_to=ground,founders=50,tokens=500");
        w.step();
        assert!(w.tokens.iter().all(|&n| n == 9) && w.ground.iter().all(|&n| n == 1));
        // In the next step it is picked up before the tax is taken.
        w.step();
        assert!(w.tokens.iter().all(|&n| n == 9) && w.ground.iter().all(|&n| n == 1));
    }

    #[test]
    fn new_tokens_come_from_the_reserve_first() {
        for to in ["ground", "springs", "anybody"] {
            let mut w = world(&format!("order=i,new_tokens=10,income_to={to},founders=50,tokens=500"));
            field(&mut w, |i| (i > 0) as u32 * 10);
            w.reserve -= 6;
            w.tokens[0] += 6;
            w.step();
            assert_eq!((w.reserve, w.made), (0, 6), "{to}");
            w.check().unwrap();
        }
    }

    #[test]
    fn agents_pick_up_as_much_as_the_rule_says_and_only_once_in_a_step() {
        for (bite, order, left) in [("one", "i", 4), ("one", "ii", 4), ("one", "u", 4), ("one", "ui2.1", 4), ("all", "i", 0)] {
            let mut w = world(&format!("order={order}d,dead_to=ground,bite={bite},founders=50,tokens=500"));
            field(&mut w, |_| 5);
            w.step();
            assert!(w.ground.iter().all(|&n| n == left) && w.tokens.iter().all(|&n| n == 5 - left), "{bite} {order}");
        }
        let mut w = world("order=id,dead_to=ground,bite=mind,founders=200,tokens=2000");
        field(&mut w, |_| 5);
        w.step();
        assert!((40..160).contains(&w.ground.iter().filter(|&&n| n == 4).count()) && w.ground.iter().all(|&n| n == 4 || n == 5));
    }

    #[test]
    fn a_field_grows_only_where_something_is_left_and_never_overdraws_the_reserve() {
        let words = "order=id,dead_to=ground,regrow=1,founders=100,tokens=1000";
        let mut w = world(words);
        field(&mut w, |i| if i == 50 { 101 } else { 0 });
        regrow(&mut w);
        // On a ring: at its place or at the two next to it.
        assert_eq!(all(&w.ground), 202);
        assert_eq!(all(&w.ground[49..52]), 202);
        assert!((130..175).contains(&w.ground[50]) && w.ground[49] > 10 && w.ground[51] > 10, "{:?}", &w.ground[49..52]);
        // Eaten bare: nothing comes back.
        let mut w = world(words);
        field(&mut w, |_| 0);
        regrow(&mut w);
        assert_eq!(all(&w.ground), 0);
        // 900 lie there and ask for as many, but only 100 are left.
        let mut w = world(words);
        field(&mut w, |_| 9);
        regrow(&mut w);
        assert_eq!((w.reserve, all(&w.ground)), (0, 1000));
        w.check().unwrap();
    }
}
