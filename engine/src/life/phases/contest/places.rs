//! What follows from the stakes at places.

use super::decide::{worth, Claim, Judge};
use super::stakes::{Open, Stakes};
use super::{conquer, move_in};
use crate::life::phases::in_turn;
use crate::life::story::{Event, Scene};
use crate::life::table::*;
use crate::life::world::{Why, World, NOBODY};

/// A place lives on, whoever wins it: with its links, its age and its name. The stakes that won stay there, and the
/// winner's mind moves in. The other stakes are lost, and go where lost tokens go, as seen from this place.
pub fn settle(w: &mut World, s: &Stakes, joins: impl Fn(u32, usize) -> bool, helps: impl Fn(u32, usize) -> bool) {
    let (mut at, mut taken, mut most) = (Place::default(), vec![], vec![0.0f64; w.id.len()]);
    for a in 0..w.live.len() {
        let p = w.live[a];
        if let Some(by) = at.decide(w, p, s, &joins, &helps, &mut most) { taken.push((p, by)); }
    }
    s.note(w, |_, to| most[to as usize]);
    move_in(w, taken);
}

/// The same, but one place is decided before the next one, and all stake there only then.
pub fn settle_in_turn(w: &mut World, open: &mut Open, joins: impl Fn(u32, usize) -> bool, helps: impl Fn(u32, usize) -> bool) {
    let (mut at, mut s, mut most) = (Place::default(), Stakes::none(w), vec![0.0f64; w.id.len()]);
    for p in in_turn(w, w.live.clone(), w.law.contest_turns) {
        if stake(w, open, &mut s, p) { w.tell(Event::Turn); }
        let winner = at.decide(w, p, &s, &joins, &helps, &mut most);
        for &(i, n) in &at.gone { open.gone(i, n); }
        if let Some(by) = winner { conquer(w, &[(p, by)]); }
    }
    s.note(w, |_, to| most[to as usize]);
    w.scene(Scene::DecideInTurn);
}

/// All who like this place stake there now. Whether anybody but its owner does.
fn stake(w: &World, open: &mut Open, s: &mut Stakes, p: u32) -> bool {
    s.home[p as usize] = open.home(w, p);
    let mut some = false;
    for l in &w.links[p as usize] {
        let n = open.away(w, l.to, l.rev as usize);
        s.lay(w, l.to, l.rev as usize, n);
        some |= n > 0;
    }
    some
}

/// Room to work in while places are decided.
#[derive(Default)]
struct Place {
    judge: Judge,
    claims: Vec<Claim>,
    /// Where minds choose their side: for each claim the one that stands for it, itself or the first one, who lives there.
    sides: Vec<usize>,
    /// Whose stakes went to somebody else.
    gone: Vec<(u32, u32)>,
}

impl Place {
    /// Decides one place and moves the tokens. Says who won it, if it was somebody else. `most` gets the largest stake.
    fn decide(&mut self, w: &mut World, p: u32, s: &Stakes, joins: &impl Fn(u32, usize) -> bool, helps: &impl Fn(u32, usize) -> bool, most: &mut [f64]) -> Option<u32> {
        let (union, side, lost_to) = (w.law.union != Union::No, w.law.side, w.law.lost_to);
        let Place { judge, claims, sides, gone } = self;
        gone.clear();
        let from = s.from[p as usize] as usize;
        claims.clear();
        claims.push(Claim { who: p, n: s.home[p as usize], joins: false });
        sides.clear();
        sides.push(0);
        for (k, l) in w.links[p as usize].iter().enumerate() {
            let n = s.on[from + k];
            if n > 0 && side == Side::Mind { sides.push(if helps(l.to, l.rev as usize) { 0 } else { claims.len() }); }
            if n > 0 { claims.push(Claim { who: l.to, n, joins: union && joins(l.to, l.rev as usize) }); }
        }
        // Nobody else wants it.
        if claims.len() == 1 { return None; }
        most[p as usize] = (0..claims.len()).map(|k| worth(&w.law, claims, k)).fold(0.0, f64::max);
        let here = w.name(p);
        let name = |i: u32| w.name(i);
        if side == Side::Mind { judge.sides.clone_from(sides); } else if side != Side::Nobody {
            let keys = claims.iter().enumerate().flat_map(|(k, c)| {
                let u = c.who as usize;
                let [a, b] = w.parents[u];
                if side == Side::SameMind { [(w.mind[u].name, k), (NOBODY, k), (NOBODY, k)] } else { [(w.id[u], k), (a, k), (b, k)] }
            }).collect();
            judge.part(claims, keys, name);
        }
        let winner = judge.decide(&w.law, claims, name, |who| w.luck(Why::Win, here, who)).unwrap_or(0);

        let mut lost = 0;
        for (k, c) in claims.iter().enumerate() {
            let from = w.name(c.who);
            if judge.won[k] || lost_to == To::Winner {
                if k > 0 { let n = w.take(c.who, c.n); w.give(p, n, from); gone.push((c.who, n)); }
            } else if lost_to != To::Back {
                lost += w.take(c.who, c.n);
                gone.push((c.who, c.n));
                if k > 0 { w.tell(Event::Tokens { from, to: here, n: c.n }); }
            }
        }
        w.owe(lost, here, lost_to, NOBODY);
        (winner > 0).then(|| claims[winner].who)
    }
}

/// Each staked token lifts one from the ground, and all around the place share.
pub fn pot(w: &mut World, s: &Stakes) {
    w.scene_with(Scene::Pot, |w, state| {
        s.lie(w, state);
        for &p in &w.live { state.pool(w.name(p), s.home[p as usize]); }
    });
    let (mut most, mut around) = (vec![0.0f64; w.id.len()], vec![]);
    for a in 0..w.live.len() { let p = w.live[a]; share(w, s, p, &mut most, &mut around); }
    w.scene(Scene::Share);
    s.note(w, |_, to| most[to as usize]);
}

/// The same, but one pot is shared before all put something into the next one.
pub fn pot_in_turn(w: &mut World, open: &mut Open) {
    let (mut s, mut most, mut around) = (Stakes::none(w), vec![0.0f64; w.id.len()], vec![]);
    for p in in_turn(w, w.live.clone(), w.law.contest_turns) {
        if !stake(w, open, &mut s, p) && s.home[p as usize] == 0 { continue; }
        w.tell(Event::Turn);
        let (here, from) = (w.name(p), s.from[p as usize] as usize);
        for k in 0..w.degree(p) { let n = s.on[from + k]; if n > 0 { let from = w.name(w.links[p as usize][k].to); w.tell(Event::Tokens { from, to: here, n }); } }
        // All of it goes into the pot. What comes back is new.
        open.gone(p, s.home[p as usize]);
        for k in 0..w.degree(p) { open.gone(w.links[p as usize][k].to, s.on[from + k]); }
        share(w, &s, p, &mut most, &mut around);
    }
    w.scene(Scene::PotInTurn);
    s.note(w, |_, to| most[to as usize]);
}

/// The pot at one place. `most` gets the largest stake there.
fn share(w: &mut World, s: &Stakes, p: u32, most: &mut [f64], around: &mut Vec<(u64, u32)>) {
    let (here, from, d) = (w.name(p), s.from[p as usize] as usize, w.degree(p));
    let mut staked = w.take(p, s.home[p as usize]);
    most[p as usize] = staked as f64;
    for k in 0..d {
        let n = s.on[from + k];
        if n == 0 { continue; }
        let who = w.links[p as usize][k].to;
        staked += w.take(who, n);
        most[p as usize] = most[p as usize].max(n as f64);
    }
    if staked == 0 { return; }
    let lifted = staked.min(w.ground[p as usize]);
    w.ground[p as usize] -= lifted;
    let all = staked + lifted;
    let (each, rest) = (all / (d as u32 + 1), (all % (d as u32 + 1)) as usize);
    around.clear();
    around.extend(w.neighbours(p).chain([p]).map(|i| (w.luck(Why::Settle, here, w.name(i)), i)));
    // What does not divide goes to the lowest tickets.
    if rest > 0 { around.select_nth_unstable(rest); }
    for (k, &(_, i)) in around.iter().enumerate() { w.give(i, each + (k < rest) as u32, here); }
}
