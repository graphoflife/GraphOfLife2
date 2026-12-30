//! The contest. Everybody makes a move or stakes tokens, on links or at places.
//! `stakes` says who puts how many tokens where, `decide` who wins a place, and
//! `places` and here what follows from it.
//!
//! Tokens that are staked stay with their agent until all is decided, so only
//! those that change hands ever move, and none can get lost on the way.
//!
//! One after another: a place or a link is decided before the next one. Minds
//! say once, at the start, how gladly they stake where. When a place has its
//! turn, each puts there the part of what it has not staked yet that this place
//! deserves among those that are still open. What somebody won before is staked
//! too, but what it has put down once stays put down.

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
use crate::life::phases::in_turn;
use stakes::{Open, Stakes, Wishes};

pub fn play(w: &mut World) {
    let looks = w.look();
    w.heard(&looks);
    let had = w.tokens.clone();
    for a in 0..w.live.len() { let i = w.live[a]; w.taker[i as usize] = w.name(i); }
    let wishes = Wishes { home: |i| looks.own(i, Own::Home), away: |i, k| looks.each(i, k, To2::Stake), spreads: |i| looks.own(i, Own::Spread) > 0.0 };
    let (joins, helps) = (|i, k| looks.each(i, k, To2::Join) > 0.0, |i, k| looks.each(i, k, To2::Side) > 0.0);
    let says = |i, k| looks.each(i, k, To2::Move);
    if w.law.contest_turns == Turns::Together {
        let stakes = |w: &mut World| { let s = wishes.put(w); s.show(w); s };
        match w.law.contest {
            Fight::Moves => moves(w, &had, says),
            Fight::Links => { let s = stakes(w); links(w, &s) }
            Fight::Places => { let s = stakes(w); places::settle(w, &s, joins, helps) }
            Fight::Pot => { let s = stakes(w); places::pot(w, &s) }
        }
    } else {
        match w.law.contest {
            Fight::Moves => moves_in_turn(w, says),
            Fight::Links => { let mut open = Open::new(w, &wishes); links_in_turn(w, &mut open) }
            Fight::Places => { let mut open = Open::new(w, &wishes); places::settle_in_turn(w, &mut open, joins, helps) }
            Fight::Pot => { let mut open = Open::new(w, &wishes); places::pot_in_turn(w, &mut open) }
        }
    }
    // What the contest itself changed. What third ones get comes later and is not won.
    for a in 0..w.live.len() { let i = w.live[a] as usize; w.gain[i] = w.tokens[i] as i64 - had[i] as i64; }
}

/// A small game on each link. `says` is the move of an agent towards its neighbour `k`.
fn moves(w: &mut World, had: &[u32], says: impl Fn(u32, usize) -> f64) {
    let game = &games::all()[w.law.game as usize];
    let choice = |i: u32, k: usize| (says(i, k).max(0.0) as usize) % game.moves as usize;
    show_moves(w, &choice);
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

fn show_moves(w: &mut World, choice: &impl Fn(u32, usize) -> usize) {
    w.scene_with(Scene::Choose, |w, s| for &i in &w.live { for (k, l) in w.links[i as usize].iter().enumerate() { s.moves.push((w.name(i), w.name(l.to), choice(i, k) as u8)); } });
}

/// All links, each once, in the order in which they are decided: when the first of the two ends has its turn, and there by luck.
fn duels(w: &World) -> Vec<(u32, usize)> {
    let who = in_turn(w, w.live.clone(), w.law.contest_turns);
    let mut turn = vec![0; w.id.len()];
    for (t, &i) in who.iter().enumerate() { turn[i as usize] = t; }
    who.iter().flat_map(|&i| {
        let mut mine: Vec<(u64, usize)> = w.links[i as usize].iter().enumerate().filter(|(_, l)| turn[l.to as usize] > turn[i as usize]).map(|(k, l)| (w.luck(Why::Win, w.name(i), w.name(l.to)), k)).collect();
        mine.sort_unstable();
        mine.into_iter().map(move |(_, k)| (i, k))
    }).collect()
}

/// The game of moves, one link after another. The moves were chosen before the first one.
fn moves_in_turn(w: &mut World, says: impl Fn(u32, usize) -> f64) {
    let game = &games::all()[w.law.game as usize];
    let choice = |i: u32, k: usize| (says(i, k).max(0.0) as usize) % game.moves as usize;
    show_moves(w, &choice);
    for (i, k) in duels(w) {
        let l = w.links[i as usize][k];
        let (j, back) = (l.to, l.rev as usize);
        let (mine, its) = (choice(i, k), choice(j, back));
        let beats = game.beats[mine][its];
        w.links[i as usize][k].did = mine as u8 + 1;
        w.links[j as usize][back].did = its as u8 + 1;
        if beats == 0 { continue; }
        w.use_link(i, k);
        w.tell(Event::Turn);
        let (loser, to) = if beats < 0 { (i, j) } else { (j, i) };
        // Who has nothing left has nothing to lose.
        if w.tokens[loser as usize] > 0 { lose(w, loser, to, 1); }
    }
    w.scene(Scene::DecideInTurn);
}

/// One loses so much on a link to the other.
fn lose(w: &mut World, i: u32, to: u32, n: u32) {
    let mut taken = vec![];
    pay(w, i, &[Loss { to, n, ticket: 0 }], &mut taken);
    conquer(w, &taken);
}

/// Stakes on links, one link after another. Both ends stake when it has its turn.
fn links_in_turn(w: &mut World, open: &mut Open) {
    let lottery = w.law.winner == Winner::Lottery;
    let mut s = Stakes::none(w);
    for (i, k) in duels(w) {
        let l = w.links[i as usize][k];
        let (mine, its) = (open.away(w, i, k), open.away(w, l.to, l.rev as usize));
        s.lay(w, i, k, mine);
        s.lay(w, l.to, l.rev as usize, its);
        if mine == 0 && its == 0 { continue; }
        w.tell(Event::Turn);
        let first = w.name(i) < w.name(l.to);
        let luck = |w: &World| unit(pair(w, Why::Win, i, l.to));
        let (loser, to, n) = if mine > 0 && loses(lottery, mine, its, first, || luck(w)) { (i, l.to, mine) } else if its > 0 && loses(lottery, its, mine, !first, || luck(w)) { (l.to, i, its) } else { continue };
        lose(w, loser, to, n);
        if w.law.lost_to != To::Back { open.gone(loser, n); }
    }
    s.note(w, |at, _| s.out[at].max(s.on[at]) as f64);
    w.scene(Scene::DecideInTurn);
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
    won(w, &taken);
    w.scene(Scene::Decide);
    copy_in(w, &taken);
    w.scene(Scene::MoveIn);
}
/// The same where the next one is decided only after this.
fn conquer(w: &mut World, taken: &[(u32, u32)]) {
    won(w, taken);
    copy_in(w, taken);
}
fn won(w: &mut World, taken: &[(u32, u32)]) {
    w.counts.conquests += taken.len() as u32;
    for &(i, by) in taken {
        let (over, by) = (w.name(i), w.name(by));
        w.taker[i as usize] = by;
        w.tell(Event::Won { over, by });
    }
}
fn copy_in(w: &mut World, taken: &[(u32, u32)]) {
    let copies: Vec<(u32, u64, Mind)> = taken.iter().filter_map(|&(i, by)| {
        let (a, b) = (w.name(i), w.name(by));
        (w.chance(Why::MovesIn, a, b) < w.law.moves_in).then(|| (i, b, w.mind[by as usize].copy(&w.law, w.luck(Why::Copy, a, b))))
    }).collect();
    for (i, from, mind) in copies { w.move_in(i, mind, from); }
}
