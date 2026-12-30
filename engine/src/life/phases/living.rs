//! Living minds change, each by itself or by looking at a neighbour. Nobody dies of it.
use crate::life::mind::{Mind, To2};
use crate::life::story::Scene;
use crate::life::table::*;
use crate::life::world::{Why, World};

pub fn play(w: &mut World) {
    let looks = (w.law.change == Change::Mind).then(|| w.look());
    if let Some(l) = &looks { w.heard(l); }
    // All minds are copied as they were before.
    let new: Vec<(u32, Mind, u64)> = w.live.iter().filter(|&&i| w.chance(Why::Living, w.name(i), 0) < w.law.living).filter_map(|&i| {
        let me = w.name(i);
        let luck = |k: usize| w.luck(Why::Living, me, w.name(w.links[i as usize][k].to));
        let from = match w.law.change {
            Change::Mistake => return Some((i, w.mind[i as usize].changed(&w.law, w.luck(Why::Living, me, 1)), me)),
            Change::Richest => (0..w.degree(i)).max_by_key(|&k| (w.tokens[w.links[i as usize][k].to as usize], luck(k))),
            Change::Mind => { let likes = |k: usize| looks.as_ref().map_or(0.0, |l| l.each(i, k, To2::Learn)); (0..w.degree(i)).filter(|&k| likes(k) > 0.0).max_by(|&a, &b| likes(a).total_cmp(&likes(b)).then(luck(a).cmp(&luck(b)))) }
        };
        let j = w.links[i as usize][from?].to;
        let its = w.name(j);
        Some((i, w.mind[j as usize].copy(&w.law, w.luck(Why::Copy, me, its)), its))
    }).collect();
    for (i, mind, from) in new { w.move_in(i, mind, from); }
    w.scene(Scene::Change);
}
