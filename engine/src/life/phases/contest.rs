//! The contest. Everybody makes a move or stakes tokens, on links or at places.
//! `stakes` says who puts how many tokens where, `decide` who wins a place, and
//! `places` and here what follows from it.
//!
//! Tokens that are staked stay with their agent until all is decided, so only
//! those that change hands ever move, and none can get lost on the way.

mod decide;
mod places;
mod stakes;
#[cfg(test)]
mod tests;

use crate::games;
use crate::life::mind::{Mind, Own, To2};
use crate::life::story::{Event, Scene};
use crate::life::table::*;
use crate::life::world::{pair, unit, Why, World, NOBODY};
use stakes::Stakes;

pub fn play(w: &mut World) {
    let looks = w.look();
    w.heard(&looks);
    let had = w.tokens.clone();
    for a in 0..w.live.len() { let i = w.live[a]; w.taker[i as usize] = w.name(i); }
    let stakes = |w: &mut World| { let s = stakes::put(w, |i| looks.own(i, Own::Home), |i, k| looks.each(i, k, To2::Stake), |i| looks.own(i, Own::Spread) > 0.0); s.show(w); s };
    match w.law.contest {
        Fight::Moves => moves(w, &had, |i, k| looks.each(i, k, To2::Move)),
        Fight::Links => { let s = stakes(w); links(w, &s) }
        Fight::Places => { let s = stakes(w); places::settle(w, &s, |i, k| looks.each(i, k, To2::Join) > 0.0, |i, k| looks.each(i, k, To2::Side) > 0.0) }
        Fight::Pot => { let s = stakes(w); places::pot(w, &s) }
    }
    // What the contest itself changed. What third ones get comes later and is not won.
    for a in 0..w.live.len() { let i = w.live[a] as usize; w.gain[i] = w.tokens[i] as i64 - had[i] as i64; }
}

/// A small game on each link. `says` is the move of an agent towards its neighbour `k`.
fn moves(w: &mut World, had: &[u32], says: impl Fn(u32, usize) -> f64) {
    let game = &games::all()[w.law.game as usize];
    let choice = |i: u32, k: usize| (says(i, k).max(0.0) as usize) % game.moves as usize;
    w.scene_with(Scene::Choose, |w, s| for &i in &w.live { for (k, l) in w.links[i as usize].iter().enumerate() { s.moves.push((w.name(i), w.name(l.to), choice(i, k) as u8)); } });
    let (mut lost, mut taken) = (vec![], vec![]);
    for a in 0..w.live.len() {
        let i = w.live[a];
        lost.clear();
        for k in 0..w.degree(i) {
            let l = w.links[i as usize][k];
            let mine = choice(i, k);
            let beats = game.beats[mine][choice(l.to, l.rev as usize)];
            // Each end sets its own half. After a draw nothing goes over the link, so it was not used.
            w.links[i as usize][k].did = mine as u8 + 1;
            if beats != 0 { w.links[i as usize][k].idle = 0; }
            if beats < 0 { lost.push(Loss { to: l.to, n: 1, ticket: w.luck(Why::Win, w.name(i), w.name(l.to)) }); }
        }
        // Who owes more than it has pays only some, by luck.
        lost.sort_unstable_by_key(|l| l.ticket);
        lost.truncate(had[i as usize] as usize);
        pay(w, i, &lost, &mut taken);
    }
    move_in(w, taken);
}

/// The two stakes on each link meet.
fn links(w: &mut World, s: &Stakes) {
    let lottery = w.law.winner == Winner::Lottery;
    let (mut lost, mut taken) = (vec![], vec![]);
    for a in 0..w.live.len() {
        let i = w.live[a];
        lost.clear();
        for (l, at) in w.links[i as usize].iter().zip(s.from[i as usize] as usize..) {
            let (mine, theirs) = (s.out[at], s.on[at]);
            if mine > 0 && loses(lottery, mine, theirs, w.name(i) < w.name(l.to), || unit(pair(w, Why::Win, i, l.to))) {
                lost.push(Loss { to: l.to, n: mine, ticket: w.luck(Why::Win, w.name(i), w.name(l.to)) });
            }
        }
        pay(w, i, &lost, &mut taken);
    }
    s.note(w, |at, _| s.out[at].max(s.on[at]) as f64);
    move_in(w, taken);
}

/// Whether the first of two stakes loses. Both ends ask with the same luck, and one of them counts from the other side.
fn loses(lottery: bool, mine: u32, theirs: u32, first: bool, luck: impl Fn() -> f64) -> bool {
    if !lottery || mine == 0 || theirs == 0 { return mine < theirs; }
    let all = mine as f64 + theirs as f64;
    let first_wins = luck() * all < if first { mine } else { theirs } as f64;
    first_wins != first
}

/// What one agent lost on a link, to whom, and luck between those to whom it lost as much.
struct Loss { to: u32, n: u32, ticket: u64 }

/// The losses of one agent on its links. All together go where lost tokens go.
fn pay(w: &mut World, i: u32, lost: &[Loss], taken: &mut Vec<(u32, u32)>) {
    let Some(most) = lost.iter().min_by_key(|l| (u32::MAX - l.n, l.ticket)) else { return };
    let me = w.name(i);
    match w.law.lost_to {
        To::Back => {}
        To::Winner => for l in lost { let n = w.take(i, l.n); w.give(l.to, n, me); }
        to => { let n = w.take(i, lost.iter().map(|l| l.n).sum()); w.owe(n, me, to, NOBODY); }
    }
    taken.push((i, most.to));
}

/// Pairs of who lost and who won over it. Now and then the winner's mind moves in, as it was before the contest.
fn move_in(w: &mut World, taken: Vec<(u32, u32)>) {
    w.counts.conquests += taken.len() as u32;
    for &(i, by) in &taken {
        let (over, by) = (w.name(i), w.name(by));
        w.taker[i as usize] = by;
        w.tell(Event::Won { over, by });
    }
    w.scene(Scene::Decide);
    let copies: Vec<(u32, u64, Mind)> = taken.into_iter().filter_map(|(i, by)| {
        let (a, b) = (w.name(i), w.name(by));
        (w.chance(Why::MovesIn, a, b) < w.law.moves_in).then(|| (i, b, w.mind[by as usize].copy(&w.law, w.luck(Why::Copy, a, b))))
    }).collect();
    for (i, from, mind) in copies { w.move_in(i, mind, from); }
    w.scene(Scene::MoveIn);
}
