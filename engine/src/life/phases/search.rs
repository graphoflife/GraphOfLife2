//! Who looks for a new neighbour, how it finds one, and what the way costs.
//!
//! Where all act at once, all go their ways on the network as it was, then all
//! pay for their steps, then the new links are made in the order of tickets.
//! Else each goes, pays and is linked before the next one sets out.

use super::in_turn;
use crate::life::mind::{Looks, Own, To2};
use crate::life::story::{Event, Scene};
use crate::life::table::*;
use crate::life::world::{Why, World};
use crate::rng::{below, mix2};
use std::collections::HashSet;

struct Trip {
    who: u32,
    /// Where its first step led.
    first: Option<u32>,
    /// To whom it pays a token for a step.
    fares: Vec<u32>,
    met: Option<u32>,
    /// Whether it gives up the link it went over.
    steps_on: bool,
    /// Whom it saw on its way. Only for those who watch.
    path: Vec<u32>,
}

/// Neighbours in the order of their names, so that a step by chance need not ask all of them. A list is made when
/// somebody comes by for the first time. An empty one was not made yet.
struct Signposts(Vec<Vec<u32>>);

impl Signposts {
    fn at(&mut self, w: &World, i: u32) -> &[u32] {
        let list = &mut self.0[i as usize];
        if list.is_empty() {
            list.extend(w.neighbours(i));
            list.sort_unstable_by_key(|&j| w.name(j));
        }
        list
    }
    /// Two agents were linked, or are linked no more.
    fn change(&mut self, w: &World, i: u32, j: u32, linked: bool) {
        for (a, b) in [(i, j), (j, i)] {
            let list = &mut self.0[a as usize];
            if list.is_empty() { continue; }
            match list.binary_search_by_key(&w.name(b), |&x| w.name(x)) {
                Ok(k) if !linked => { list.remove(k); }
                Err(k) if linked => list.insert(k, b),
                _ => {}
            }
        }
    }
}

pub fn play(w: &mut World) {
    let looks = (w.law.seekers == Seeks::Mind).then(|| w.look());
    if let Some(l) = &looks { w.heard(l); }
    let who = in_turn(w, w.live.clone(), w.law.search_turns);
    let everybody = if w.law.meets_anybody() { w.in_order() } else { vec![] };
    let mut signs = Signposts(vec![vec![]; w.id.len()]);
    if w.law.search_turns == Turns::Together {
        let trips: Vec<Trip> = who.into_iter().filter(|&i| seeks(w, &looks, i)).map(|i| go(w, &mut signs, &everybody, i)).collect();
        arrive(w, &mut signs, &trips);
        w.scene(Scene::Meet);
    } else {
        for i in who { if seeks(w, &looks, i) { w.tell(Event::Turn); let trip = go(w, &mut signs, &everybody, i); arrive(w, &mut signs, &[trip]); } }
        w.scene(Scene::MeetInTurn);
    }
}

fn seeks(w: &World, looks: &Option<Looks>, i: u32) -> bool {
    (match w.law.seekers {
        Seeks::Everybody => true,
        Seeks::Mind => looks.as_ref().is_some_and(|l| l.own(i, Own::Seek) > 0.0),
        Seeks::Losers => w.gain[i as usize] < 0,
        Seeks::Lonely => w.degree(i) == 0,
    }) && w.chance(Why::Seek, w.name(i), 0) < w.law.seek_rate
}

fn go(w: &World, signs: &mut Signposts, everybody: &[u32], i: u32) -> Trip {
    let (l, name) = (&w.law, w.name(i));
    let mut trip = Trip { who: i, first: None, fares: vec![], met: None, steps_on: false, path: vec![] };
    let watched = w.story.is_some();
    let welcome = |x: u32| x != i && !w.linked(i, x) && agree(w, i, x);
    if l.meets_anybody() {
        let x = everybody[below(w.luck(Why::Walk, name, 0), everybody.len() as u32) as usize];
        if welcome(x) { trip.met = Some(x); if watched { trip.path.push(x); } }
        return trip;
    }
    let has = w.tokens[i as usize];
    let far = if l.way == 0 { has } else { l.way }.min(match l.fare { Fare::Free => u32::MAX, Fare::Limit => has, Fare::Paid => w.spare(i) });
    let mut here = i;
    // A mind says the same about the same agent for the whole phase. So who steers never goes back, or it would go in circles.
    let mut seen = HashSet::from([i]);
    for s in 0..far {
        let next = if l.finds == Finds::Steer {
            w.neighbours(here).filter(|x| !seen.contains(x)).map(|x| (w.meet(i, x)[To2::Meet as usize], w.luck(Why::Walk, name, w.name(x)), x)).max_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|x| x.2)
        } else {
            let near = signs.at(w, here);
            near.get(below(w.luck(Why::Walk, name, mix2(1, s as u64)), near.len() as u32) as usize).copied()
        };
        let Some(next) = next else { break };
        here = next;
        if watched { trip.path.push(here); }
        trip.first.get_or_insert(here);
        if l.finds == Finds::Steer { seen.insert(here); }
        if l.fare == Fare::Paid { trip.fares.push(here); }
        if l.finds != Finds::Walk && welcome(here) { trip.met = Some(here); break; }
    }
    if l.finds == Finds::Walk && welcome(here) { trip.met = Some(here); }
    if let (Some(first), Some(_)) = (trip.first, trip.met) { trip.steps_on = match l.instead { If::No => false, If::Yes => true, If::Mind => w.meet(i, first)[To2::Cut as usize] > 0.0 }; }
    trip
}

fn agree(w: &World, i: u32, x: u32) -> bool {
    let likes = |a: u32, b: u32| w.meet(a, b)[To2::Meet as usize] > 0.0;
    match w.law.consent { Agree::Nobody => true, Agree::Seeker => likes(i, x), Agree::Other => likes(x, i), Agree::Both => likes(i, x) && likes(x, i) }
}

fn arrive(w: &mut World, signs: &mut Signposts, trips: &[Trip]) {
    for t in trips { for &x in &t.fares {
        let paid = w.take(t.who, 1);
        w.owe(paid, w.name(t.who), To::OtherEnd, w.name(x));
    } }
    if w.story.is_some() {
        for t in trips { let who = w.name(t.who); let mut from = who; for &x in &t.path { let to = w.name(x); w.tell(Event::Walked { who, from, to }); from = to; } }
        if w.law.search_turns == Turns::Together { w.scene(Scene::Walk); }
    }
    for t in trips {
        let (i, Some(x)) = (t.who, t.met) else { continue };
        match t.first.filter(|_| t.steps_on) {
            Some(first) => if w.link_instead(i, i, x, (i, first)) { signs.change(w, i, x, true); signs.change(w, i, first, false); },
            None => if w.link(i, i, x) { signs.change(w, i, x, true); },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::births::tests::{built, near};
    use super::*;

    const PATH: [(u32, u32); 3] = [(0, 1), (1, 2), (2, 3)];

    #[test]
    fn a_walk_meets_who_is_at_its_end() {
        let (mut far, mut none) = (0, 0);
        for seed in 0..60 {
            let mut w = built(&format!("order=n,seekers=losers,finds=walk,way=2,consent=nobody,seed={seed}"), &[3; 4], &PATH);
            w.gain[0] = -1;
            w.step();
            // From the end of the path two steps lead to agent 2 or back home.
            match near(&w, 0)[..] { [1, 2] => far += 1, [1] => none += 1, _ => panic!() }
            assert_eq!(w.tokens, [3; 4]);
        }
        assert!(far > 15 && none > 15);
    }

    #[test]
    fn who_looks_or_steers_takes_the_first_stranger_and_may_step_on() {
        for (seed, finds) in (0..60).flat_map(|s| [(s, "look"), (s, "steer")]) {
            for instead in ["no", "yes"] {
                let mut w = built(&format!("order=n,seekers=losers,finds={finds},way=50,consent=nobody,instead={instead},seed={seed}"), &[3; 4], &PATH);
                w.gain[0] = -1;
                w.step();
                assert_eq!(near(&w, 0), if instead == "yes" { vec![2] } else { vec![1, 2] });
            }
            // With no room for one link more it can still step on.
            let mut w = built(&format!("order=n,seekers=losers,finds={finds},way=50,consent=nobody,instead=yes,most_links=3,room=tokens,seed={seed}"), &[1, 3, 3, 3], &PATH);
            w.gain[0] = -1;
            w.step();
            assert_eq!(near(&w, 0), [2]);
        }
    }

    #[test]
    fn steps_cost_what_the_fare_says() {
        let after = |words: &str, has: u32| {
            let mut w = built(&format!("order=n,seekers=losers,finds=steer,consent=nobody,{words}"), &[has, 1, 1, 1], &PATH);
            w.gain[0] = -1;
            w.step();
            (w.linked(0, 2), w.tokens)
        };
        for way in ["way=0", "way=2", "way=50"] {
            assert_eq!(after(&format!("fare=paid,{way}"), 5), (true, vec![3, 2, 2, 1]));
            // The last token is never paid, so one step is all it can afford.
            assert_eq!(after(&format!("fare=paid,{way}"), 2), (false, vec![1, 2, 1, 1]));
            assert_eq!(after(&format!("fare=paid,{way}"), 1), (false, vec![1; 4]));
            assert_eq!(after(&format!("fare=limit,{way}"), 2), (true, vec![2, 1, 1, 1]));
            assert_eq!(after(&format!("fare=limit,{way}"), 1), (false, vec![1; 4]));
        }
        // The price of the link comes on top.
        assert_eq!(after("fare=paid,price=2,price_to=reserve", 5), (true, vec![1, 2, 2, 1]));
        assert_eq!(after("fare=paid,price=2,price_to=reserve", 4), (false, vec![2, 2, 2, 1]));
    }

    #[test]
    fn those_are_asked_who_must_agree() {
        for seed in 0..40 {
            let linked = |consent: &str| {
                let mut w = built(&format!("order=n,seekers=losers,finds=look,way=1000,consent={consent},seed={seed}"), &[3; 3], &[(0, 1), (1, 2)]);
                w.gain[0] = -1;
                let likes = |a, b| w.meet(a, b)[To2::Meet as usize] > 0.0;
                let says = (likes(0, 2), likes(2, 0));
                w.step();
                (w.linked(0, 2), says)
            };
            assert!(linked("nobody").0);
            let (yes, says) = linked("seeker"); assert_eq!(yes, says.0);
            let (yes, says) = linked("other"); assert_eq!(yes, says.1);
            let (yes, says) = linked("both"); assert_eq!(yes, says.0 && says.1);
        }
    }

    #[test]
    fn the_lonely_find_anybody_and_turns_see_what_came_before() {
        // Nobody has a link. At once everybody makes its own. In turn, who was found is lonely no more.
        let links = |turns: &str, seed: u32| { let mut w = built(&format!("order=n,seekers=lonely,consent=nobody,search_turns={turns},seed={seed}"), &[2; 40], &[]); w.step(); w.link_count };
        let sum = |turns: &str| (0..20).map(|s| links(turns, s)).sum::<usize>() / 20;
        assert!(sum("together") >= 36);
        assert!(sum("chance") < 32);
        let mut w = built("order=n,seekers=everybody,seek_rate=0.1,finds=anybody,consent=nobody", &[2; 1000], &[]);
        w.step();
        assert!((60..140).contains(&w.link_count));
    }
}
