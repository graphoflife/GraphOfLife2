//! Living minds change, each by itself or by looking at a neighbour. Nobody dies of it.
//!
//! All at once: all minds are copied as they were before. One after another:
//! as they are when somebody's turn comes.

use super::in_turn;
use crate::life::mind::{Looks, Mind, To2};
use crate::life::story::{Event, Scene};
use crate::life::table::*;
use crate::life::world::{Why, World};

pub fn play(w: &mut World) {
    let looks = (w.law.change == Change::Mind).then(|| w.look());
    if let Some(l) = &looks { w.heard(l); }
    let who: Vec<u32> = w.live.iter().copied().filter(|&i| w.chance(Why::Living, w.name(i), 0) < w.law.living).collect();
    if w.law.mind_turns == Turns::Together {
        let new: Vec<(u32, Mind, u64)> = who.into_iter().filter_map(|i| changed(w, looks.as_ref(), i).map(|(mind, from)| (i, mind, from))).collect();
        for (i, mind, from) in new { w.move_in(i, mind, from); }
    } else {
        for i in in_turn(w, who, w.law.mind_turns) {
            if let Some((mind, from)) = changed(w, looks.as_ref(), i) { w.tell(Event::Turn); w.move_in(i, mind, from); }
        }
    }
    w.scene(Scene::Change);
}

/// The new mind of an agent, and whose it was.
fn changed(w: &World, looks: Option<&Looks>, i: u32) -> Option<(Mind, u64)> {
    let me = w.name(i);
    let luck = |k: usize| w.luck(Why::Living, me, w.name(w.links[i as usize][k].to));
    let from = match w.law.change {
        Change::Mistake => return Some((w.mind[i as usize].changed(&w.law, w.luck(Why::Living, me, 1)), me)),
        Change::Richest => (0..w.degree(i)).max_by_key(|&k| (w.tokens[w.links[i as usize][k].to as usize], luck(k))),
        Change::Mind => { let likes = |k: usize| looks.map_or(0.0, |l| l.each(i, k, To2::Learn)); (0..w.degree(i)).filter(|&k| likes(k) > 0.0).max_by(|&a, &b| likes(a).total_cmp(&likes(b)).then(luck(a).cmp(&luck(b)))) }
    };
    let j = w.links[i as usize][from?].to;
    let its = w.name(j);
    Some((w.mind[j as usize].copy(&w.law, w.luck(Why::Copy, me, its)), its))
}
