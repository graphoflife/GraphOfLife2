//! Which links end. First every link says whether it is a candidate: because it
//! was unused, because nobody pays for it, or because minds want to cut it.
//! Then of the candidates those go whose ends share enough neighbours.
//!
//! Where agents act one after another, nobody pays for a link that a neighbour
//! already paid for, and links are asked in turn whether they may go.

use super::in_turn;
use crate::life::mind::{Looks, To2};
use crate::life::story::{Event, Scene};
use crate::life::table::*;
use crate::life::world::{pair, Link, Why, World};

pub fn play(w: &mut World) {
    for a in 0..w.live.len() {
        let i = w.live[a] as usize;
        for l in &mut w.links[i] { l.idle = l.idle.saturating_add(1); }
    }
    let asked = w.law.minds_cut != Cuts::No || matches!(w.law.ends, Ends::Unpaid | Ends::Both);
    let looks = asked.then(|| w.look());
    let (candidates, payments) = judge(w, looks.as_ref());
    if let Some(l) = &looks { w.heard(l); }
    let turns = w.law.upkeep_turns != Turns::Together;
    let mut last = u32::MAX;
    for (payer, other) in payments {
        if turns && payer != last { w.tell(Event::Turn); last = payer; }
        let paid = w.take(payer, 1);
        w.owe(paid, w.name(payer), w.law.upkeep_to, w.name(other));
    }
    w.scene(Scene::Upkeep);
    for (i, j) in may_go(w, candidates) { if w.law.end_turns != Turns::Together { w.tell(Event::Turn); } w.cut_between(i, j); }
    w.scene(Scene::Cut);
}

/// The links that may end, and who pays for a link (and with whom it is linked). Payments stand in the order of turns.
fn judge(w: &World, looks: Option<&Looks>) -> (Vec<(u32, u32)>, Vec<(u32, u32)>) {
    let l = &w.law;
    let says = |i: u32, k: usize, q: To2| looks.map_or(0.0, |s| s.each(i, k, q));
    let unused = |x: &Link| x.idle as u32 > l.unused_for;
    let cut = |i: u32, k: usize, x: &Link| {
        let wants = |i: u32, k: usize| says(i, k, To2::Cut) > 0.0;
        match l.minds_cut { Cuts::No => false, Cuts::Either => wants(i, k) || wants(x.to, x.rev as usize), Cuts::Both => wants(i, k) && wants(x.to, x.rev as usize) }
    };
    // Nobody pays for a link that minds cut anyway.
    let costs = |i: u32, k: usize, x: &Link| (l.ends == Ends::Unpaid || l.ends == Ends::Both && unused(x)) && !cut(i, k, x);
    // For which of its links each would pay: the most wanted ones, as far as its tokens reach.
    let mut offers: Vec<Vec<u32>> = vec![];
    let (mut candidates, mut payments) = (vec![], vec![]);
    let turns = l.upkeep_turns != Turns::Together;
    if matches!(l.ends, Ends::Unpaid | Ends::Both) {
        offers.resize(w.id.len(), vec![]);
        for i in if turns { in_turn(w, w.live.clone(), l.upkeep_turns) } else { w.live.clone() } {
            let paid = |x: &Link| turns && offers[x.to as usize].binary_search(&x.rev).is_ok();
            let mut some: Vec<(f64, u64, u32)> = w.links[i as usize].iter().enumerate().filter(|(k, x)| says(i, *k, To2::Keep) > 0.0 && costs(i, *k, x) && !paid(x)).map(|(k, x)| (says(i, k, To2::Keep), w.luck(Why::End, w.name(i), w.name(x.to)), k as u32)).collect();
            some.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            offers[i as usize] = some.iter().take(w.spare(i) as usize).map(|o| o.2).collect();
            if turns { payments.extend(offers[i as usize].iter().map(|&k| (i, w.links[i as usize][k as usize].to))); }
            offers[i as usize].sort_unstable();
        }
    }
    let pays = |i: u32, k: u32| offers[i as usize].binary_search(&k).is_ok();
    for &i in &w.live {
        for (k, x) in w.links[i as usize].iter().enumerate() {
            let j = x.to;
            if w.name(i) > w.name(j) { continue; }
            if costs(i, k, x) {
                match (pays(i, k as u32), pays(j, x.rev)) {
                    (false, false) => candidates.push((i, j)),
                    _ if turns => {}
                    // If both would pay, one of them by luck does.
                    (true, true) => payments.push(if pair(w, Why::End, i, j) & 1 == 0 { (i, j) } else { (j, i) }),
                    (true, false) => payments.push((i, j)),
                    (false, true) => payments.push((j, i)),
                }
            } else if cut(i, k, x) || l.ends == Ends::Unused && unused(x) { candidates.push((i, j)); }
        }
    }
    (candidates, payments)
}

/// Which candidates go. Their turns to go come by luck, or by the tokens of the richer or poorer end.
///
/// One after another: a link goes if its ends share enough neighbours over links that still stand when its turn comes.
///
/// All at once: no link can know whether another candidate goes. So of the candidates only those count whose turn (their
/// ticket) comes later. That can be said of all links at the same moment.
///
/// Neither breaks the network if at least one shared neighbour is needed. Let all that go do so in the order of their
/// turns. When the turn of a link comes, the two links to the shared neighbour still stand: they are no candidates,
/// or their turn comes later, or it came and they stayed. So there is a way round it, and what hung together before it
/// went still does after it. This holds for each of them, so for all.
fn may_go(w: &World, mut candidates: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
    let needs = w.law.needs_shared as usize;
    if needs == 0 { return candidates; }
    // A link whose ends share nobody cannot go, and no other link asks about it. Most links of a world like a tree are so.
    candidates.retain(|&(i, j)| {
        let (few, many) = if w.degree(i) <= w.degree(j) { (i, j) } else { (j, i) };
        w.degree(few) > 1 && w.neighbours(few).any(|c| c != many && w.linked(many, c))
    });
    if candidates.is_empty() { return candidates; }
    let turns = w.law.end_turns;
    candidates.sort_by_cached_key(|&(i, j)| {
        let (a, b) = (w.tokens[i as usize], w.tokens[j as usize]);
        let first = match turns { Turns::Together | Turns::Chance => 0, Turns::Richest => u32::MAX - a.max(b), Turns::Poorest => a.min(b) };
        (first, pair(w, Why::Cut, i, j), w.name(i))
    });
    let mut stands = Stands::new(w);
    for (turn, &(i, j)) in candidates.iter().enumerate() { stands.set(i, j, turn as u32); }
    let mut turn = 0;
    candidates.retain(|&(i, j)| {
        let (few, many) = if w.degree(i) <= w.degree(j) { (i, j) } else { (j, i) };
        // What went has had its turn, so it is not counted here.
        let shared = stands.of(few).iter().filter(|&&(c, until)| until > turn && stands.get(many, c).is_some_and(|until| until > turn)).take(needs).count();
        let goes = shared >= needs;
        // One after another: who comes later sees that this one stayed.
        if !goes && turns != Turns::Together { stands.set(i, j, FOREVER); }
        turn += 1;
        goes
    });
    candidates
}

/// This link is no candidate, or it was asked and stayed.
const FOREVER: u32 = u32::MAX;

/// For every agent its neighbours by place, and until which turn the link to them surely stands. Sorted, because a hub is asked often.
struct Stands { from: Vec<usize>, ends: Vec<(u32, u32)> }

impl Stands {
    fn new(w: &World) -> Stands {
        let mut s = Stands { from: vec![0], ends: Vec::with_capacity(2 * w.link_count) };
        for list in &w.links {
            let at = s.ends.len();
            s.ends.extend(list.iter().map(|l| (l.to, FOREVER)));
            s.ends[at..].sort_unstable();
            s.from.push(s.ends.len());
        }
        s
    }
    fn of(&self, i: u32) -> &[(u32, u32)] { &self.ends[self.from[i as usize]..self.from[i as usize + 1]] }
    fn get(&self, i: u32, j: u32) -> Option<u32> { self.of(i).binary_search_by_key(&j, |e| e.0).ok().map(|k| self.of(i)[k].1) }
    fn set(&mut self, i: u32, j: u32, until: u32) {
        for (a, b) in [(i, j), (j, i)] {
            let k = self.of(a).binary_search_by_key(&b, |e| e.0).unwrap();
            self.ends[self.from[a as usize] + k].1 = until;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::births::tests::built;
    use super::*;
    use crate::rng::mix2;

    fn pieces(w: &World) -> usize {
        let mut seen = vec![false; w.id.len()];
        w.live.iter().filter(|&&i| {
            let new = !std::mem::replace(&mut seen[i as usize], true);
            let mut all = if new { vec![i] } else { vec![] };
            while let Some(i) = all.pop() { for j in w.neighbours(i) { if !std::mem::replace(&mut seen[j as usize], true) { all.push(j); } } }
            new
        }).count()
    }

    #[test]
    fn a_cut_never_breaks_the_network_if_one_shared_neighbour_is_needed() {
        let mut cuts = [0; 4];
        for seed in 0..600u64 {
            let turns = seed as usize % 4;
            let word = ["together", "chance", "richest", "poorest"][turns];
            let needs = 1 + seed % 3;
            let law = Law::read(&format!("order=u,ends=unused,needs_shared={needs},end_turns={word},tokens=400,founders={},ring={},moved={},seed={seed}", 20 + seed % 80, 4 + 2 * (seed % 5), ["0", "0.05", "0.2", "1"][seed as usize / 4 % 4])).unwrap();
            let mut w = World::new(law);
            let before = pieces(&w);
            for step in 0..6 {
                // Some links were used, in every third world none.
                for i in w.live.clone() { for k in 0..w.degree(i) {
                    let l = w.links[i as usize][k];
                    if w.name(i) < w.name(l.to) {
                        let idle = if seed % 3 == 0 || mix2(seed + step, mix2(w.name(i), w.name(l.to))) % 3 > 0 { 9 } else { 0 };
                        w.links[i as usize][k].idle = idle;
                        w.links[l.to as usize][l.rev as usize].idle = idle;
                    }
                } }
                cuts[turns] += w.step().cut;
                assert_eq!(pieces(&w), before, "{}", w.law.number());
            }
        }
        assert!(cuts.iter().all(|&c| c > 2000), "{cuts:?}");
    }

    #[test]
    fn of_an_idle_triangle_one_link_goes_and_without_need_all_go() {
        for turns in ["together", "chance", "richest", "poorest"] {
            let mut w = built(&format!("order=u,end_turns={turns}"), &[1, 2, 3], &[(0, 1), (1, 2), (0, 2)]);
            assert_eq!(w.step().cut, 0);
            assert_eq!(w.step().cut, 1);
            if turns == "richest" { assert!(w.linked(0, 1)); }
            if turns == "poorest" { assert!(w.linked(1, 2)); }
            for _ in 0..5 { assert_eq!(w.step().cut, 0); }
        }
        let mut w = built("order=u,needs_shared=0,unused_for=4", &[1, 1, 1], &[(0, 1), (1, 2)]);
        for _ in 0..4 { assert_eq!(w.step().cut, 0); }
        w.use_link(0, 0);
        assert_eq!(w.step().cut, 1);
        assert!(w.linked(0, 1));
        // Two shared neighbours are needed: four who all know each other may lose two links, and are a square then.
        let four = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
        let mut w = built("order=u,needs_shared=2,end_turns=chance", &[1; 4], &four);
        for _ in 0..5 { w.step(); }
        assert_eq!(w.link_count, 4);
        let mut w = built("order=u,needs_shared=3", &[1; 4], &four);
        for _ in 0..5 { w.step(); }
        assert_eq!(w.link_count, 6);
    }

    #[test]
    fn links_stay_if_somebody_pays() {
        let star: Vec<(u32, u32)> = (1..7).map(|j| (0, j)).collect();
        for seed in 0..60 {
            for both in [false, true] {
                let mut w = built(&format!("order=u,ends={},needs_shared=0,upkeep_to=reserve,seed={seed}", if both { "unused_and_unpaid" } else { "unpaid" }), &[3, 1, 1, 1, 1, 1, 1], &star);
                // The hub can pay for two links and wants some of them. The others have nothing to spare.
                if both { // A new link counts as used, so nobody has to pay yet.
                    let mut young = w.clone();
                    young.step();
                    assert_eq!((young.link_count, young.reserve), (6, 0));
                    for l in 0..6 { w.links[0][l].idle = 1; let (to, rev) = (w.links[0][l].to, w.links[0][l].rev); w.links[to as usize][rev as usize].idle = 1; }
                }
                let looks = w.look();
                let says: Vec<(u32, f64)> = (0..6).map(|k| (w.links[0][k].to, looks.each(0, k, To2::Keep))).collect();
                let mut wants: Vec<f64> = says.iter().map(|x| x.1).filter(|&x| x > 0.0).collect();
                wants.sort_unstable_by(|a, b| b.total_cmp(a));
                wants.truncate(2);
                w.step();
                assert_eq!((w.link_count, w.reserve, w.tokens[0]), (wants.len(), wants.len() as u64, 3 - wants.len() as u32));
                // Several links may be worth the same to it. Then luck decides between them.
                let mut kept: Vec<f64> = says.iter().filter(|x| w.linked(0, x.0)).map(|x| x.1).collect();
                kept.sort_unstable_by(|a, b| b.total_cmp(a));
                assert_eq!(kept, wants);
            }
        }
    }

    #[test]
    fn minds_cut_links() {
        let ring: Vec<(u32, u32)> = (0..50).map(|k| (k, (k + 1) % 50)).collect();
        for (cuts, share) in [("either", 0.75), ("both", 0.25)] {
            let left: usize = (0..20).map(|seed| {
                let mut w = built(&format!("order=u,ends=never,minds_cut={cuts},needs_shared=0,seed={seed}"), &[1; 50], &ring);
                w.step();
                w.link_count
            }).sum();
            assert!((left as f64 / 1000.0 - (1.0 - share)).abs() < 0.07, "{cuts} {left}");
        }
    }
}
