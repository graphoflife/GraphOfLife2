//! Agents give tokens to neighbours. A gift may be a loan, which comes back later.
//!
//! All at once: everybody gives of what it had when the phase began. One after
//! another: each gives of what it has when its turn comes.

use super::in_turn;
use crate::life::mind::{share, Looks, Own, To2};
use crate::life::story::{Event, Scene};
use crate::life::table::*;
use crate::life::world::{apportion, Debt, Why, World};

/// A gift: who gives, over which of its links, and how much.
type Gift = (u32, usize, u32);

pub fn play(w: &mut World) {
    pay_back(w);
    w.scene(Scene::Repay);
    let looks = (w.law.gifts == Gives::Mind).then(|| w.look());
    if let Some(l) = &looks { w.heard(l); }
    if w.law.gift_turns == Turns::Together {
        let gifts = gifts(w, &w.live, looks.as_ref());
        // What was given last time has been read now.
        for l in w.links.iter_mut().flatten() { l.gave = 0; }
        give(w, gifts);
    } else {
        for i in in_turn(w, w.live.clone(), w.law.gift_turns) {
            let gifts = gifts(w, &[i], looks.as_ref());
            // Its neighbours read what it gave last time until now.
            for l in &mut w.links[i as usize] { l.gave = 0; }
            if !gifts.is_empty() { w.tell(Event::Turn); give(w, gifts); }
        }
    }
    w.scene(Scene::Give);
}

/// What some agents give, as the world stands.
fn gifts(w: &World, who: &[u32], looks: Option<&Looks>) -> Vec<Gift> {
    match w.law.gifts {
        Gives::Mind => { let l = looks.unwrap(); as_minds_like(w, who, |i| share(l.own(i, Own::Gifts), l.own(i, Own::Hold)), |i, k| l.each(i, k, To2::Gift)) }
        Gives::Kin => one_each(w, who, |i, k| { let j = w.links[i as usize][k].to; w.tokens[j as usize] < w.tokens[i as usize] && w.relatives(i, j) }),
        Gives::Givers => one_each(w, who, |i, k| { let l = &w.links[i as usize][k]; w.links[l.to as usize][l.rev as usize].gave > 0 }),
    }
}

fn give(w: &mut World, gifts: Vec<Gift>) {
    let due = w.step + w.law.loan as u64;
    for (i, k, n) in gifts {
        let to = w.links[i as usize][k].to;
        let n = w.take(i, n);
        w.give(to, n, w.name(i));
        w.links[i as usize][k].gave = n;
        w.use_link(i, k);
        if w.law.loan > 0 { w.debts.push(Debt { by: w.name(to), to: w.name(i), n, due }); }
    }
}

/// Each deals a part of what it can spare to the neighbours it likes.
fn as_minds_like(w: &World, givers: &[u32], part: impl Fn(u32) -> f64, likes: impl Fn(u32, usize) -> f64) -> Vec<Gift> {
    let (mut all, mut out): (Vec<Gift>, Vec<u32>) = (vec![], vec![]);
    for &i in givers {
        let n = (part(i) * w.spare(i) as f64).floor() as u32;
        if n == 0 { continue; }
        let (who, weights): (Vec<usize>, Vec<f64>) = (0..w.degree(i)).map(|k| (k, likes(i, k))).filter(|x| x.1 > 0.0).unzip();
        apportion(&weights, n, |x| ticket(w, i, who[x]), &mut out);
        all.extend(who.iter().zip(&out).filter(|x| *x.1 > 0).map(|(&k, &n)| (i, k, n)));
    }
    all
}

/// One token over each link that fits. Who cannot spare so many gives to some of them by chance.
fn one_each(w: &World, givers: &[u32], fits: impl Fn(u32, usize) -> bool) -> Vec<Gift> {
    let mut all = vec![];
    for &i in givers {
        let spare = w.spare(i) as usize;
        if spare == 0 { continue; }
        let mut who: Vec<usize> = (0..w.degree(i)).filter(|&k| fits(i, k)).collect();
        if who.len() > spare { who.sort_unstable_by_key(|&k| ticket(w, i, k)); who.truncate(spare); }
        all.extend(who.into_iter().map(|k| (i, k, 1)));
    }
    all
}

fn ticket(w: &World, i: u32, k: usize) -> u64 { w.luck(Why::Gift, w.name(i), w.name(w.links[i as usize][k].to)) }

/// Loans that are due come back, also with the last token. Who has not enough gives what it has, and that settles it.
/// If it owes to more than one, chance says who comes first. Debts of the dead and to the dead are forgotten.
fn pay_back(w: &mut World) {
    if w.debts.is_empty() { return; }
    let (mut due, later): (Vec<Debt>, Vec<Debt>) = std::mem::take(&mut w.debts).into_iter().partition(|d| d.due <= w.step);
    w.debts = later;
    due.sort_unstable_by_key(|d| (d.by, w.luck(Why::Gift, d.by, d.to), d.to, d.due, d.n));
    if w.law.gift_turns == Turns::Together { return settle(w, &due); }
    let mut who: Vec<u32> = due.iter().filter_map(|d| w.find(d.by)).collect();
    who.dedup();
    for i in in_turn(w, who, w.law.gift_turns) {
        let id = w.name(i);
        w.tell(Event::Turn);
        settle(w, &due[due.partition_point(|d| d.by < id)..due.partition_point(|d| d.by <= id)]);
    }
}

/// All of these pay before anybody is paid, so nobody can pay with what comes back only now.
fn settle(w: &mut World, due: &[Debt]) {
    let mut paid: Vec<(u32, u32, u32)> = vec![];
    for d in due {
        let (Some(by), Some(to)) = (w.find(d.by), w.find(d.to)) else { continue };
        paid.push((by, to, w.take(by, d.n)));
    }
    for (by, to, n) in paid {
        if n == 0 { continue; }
        w.give(to, n, w.name(by));
        // It goes along their link, if they still have one.
        if let Some(k) = w.between(by, to) { w.use_link(by, k); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(words: &str) -> World { World::new(Law::read(words).unwrap_or_else(|e| panic!("{words}: {e}"))) }

    #[test]
    fn minds_give_to_whom_they_like_and_keep_one() {
        let mut w = world("order=g,ring=6,founders=100,tokens=2000");
        let was = w.tokens.clone();
        // The same looks as in the phase, which is the first one of the step.
        w.beat = 0;
        let looks = w.look();
        w.step();
        w.check().unwrap();
        for i in 0..100u32 {
            let gave: u32 = w.links[i as usize].iter().map(|l| l.gave).sum();
            let liked = (0..6).any(|k| looks.each(i, k, To2::Gift) > 0.0);
            let budget = (share(looks.own(i, Own::Gifts), looks.own(i, Own::Hold)) * (was[i as usize] - 1) as f64) as u32;
            assert_eq!(gave, if liked { budget } else { 0 });
            for (k, l) in w.links[i as usize].iter().enumerate() { assert!(l.gave == 0 || looks.each(i, k, To2::Gift) > 0.0); }
        }
        assert!(w.counts.moved > 0);
    }

    #[test]
    fn kin_get_one_if_they_are_poorer() {
        let mut w = world("order=g,gifts=kin,founders=5,tokens=30");
        // 0 is the parent of 1 and of 4, and 3 is a stranger.
        let parent = w.id[0];
        w.parents[1][0] = parent;
        w.parents[4][0] = parent;
        w.tokens = vec![10, 2, 12, 4, 2];
        w.step();
        assert_eq!(w.tokens, [8, 3, 12, 4, 3]);
        // With one token to spare only one of them gets something.
        w.tokens = vec![2, 1, 22, 4, 1];
        w.step();
        assert_eq!((w.tokens[0], w.tokens[1] + w.tokens[4]), (1, 3));
        w.check().unwrap();
    }

    #[test]
    fn who_gave_gets_and_who_did_not_does_not() {
        let mut w = world("order=g,gifts=givers,founders=6,tokens=60");
        for l in w.links.iter_mut().flatten() { l.gave = 0; }
        let k = w.between(0, 1).unwrap();
        w.links[0][k].gave = 7;
        // The gift goes to and fro.
        for tokens in [[11, 9], [10, 10], [11, 9]] { w.step(); assert_eq!(w.tokens[..2], tokens); assert_eq!(w.counts.moved, 1); }
    }

    #[test]
    fn a_new_neighbour_counts_as_a_giver() {
        let mut w = world("order=g,gifts=givers,founders=6,tokens=60");
        w.step();
        assert_eq!(w.counts.moved, 12);
    }

    #[test]
    fn a_loan_comes_back() {
        for (loan, back) in [(1, 1), (4, 4)] {
            let mut w = world(&format!("order=g,gifts=kin,loan={loan},founders=4,tokens=40"));
            w.parents[1][0] = w.id[0];
            w.tokens = vec![12, 8, 10, 10];
            w.step();
            assert_eq!((w.tokens[0], w.tokens[1], w.debts.len()), (11, 9, 1));
            // No more gifts, only what is owed.
            w.parents[1][0] = 0;
            for _ in 1..back { w.step(); assert_eq!(w.tokens[0], 11); }
            w.step();
            assert_eq!((w.tokens[0], w.tokens[1], w.debts.len()), (12, 8, 0));
        }
    }

    #[test]
    fn who_cannot_pay_gives_what_it_has_and_the_dead_owe_nothing() {
        let mut w = world("order=g,gifts=kin,loan=1,founders=4,tokens=40");
        let id = w.id.clone();
        w.debts = vec![Debt { by: id[0], to: id[1], n: 6, due: 0 }, Debt { by: id[0], to: id[2], n: 6, due: 0 }, Debt { by: id[3], to: 77, n: 6, due: 0 }, Debt { by: 77, to: id[3], n: 6, due: 0 }];
        w.step();
        assert_eq!((w.tokens[0], w.tokens[1] + w.tokens[2], w.tokens[3], w.debts.len()), (0, 30, 10, 0));
        assert!(w.tokens[1] == 16 || w.tokens[2] == 16);
        w.check().unwrap();
    }
}
