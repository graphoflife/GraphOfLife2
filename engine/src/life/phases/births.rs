//! Who has a child, what it gets, and whom it is linked with.
//!
//! First everybody who has a child makes a plan, then the plans are carried
//! out. Where all act at once there is one round for all of them. Else each
//! has a round of its own, and plans when its turn comes.

use super::in_turn;
use crate::life::mind::{share, Looks, Own, To2, TOWARDS};
use crate::life::story::{Event, Scene};
use crate::life::table::*;
use crate::life::world::{Why, World, NOBODY};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

struct Plan {
    parent: u32,
    dowry: u32,
    /// The neighbours offered to the child, in an order by luck, and whether the parent hands its own link over.
    offers: Vec<(u32, bool)>,
    /// Whether the child is linked with its parent, and who pays for its links.
    bound: bool,
    payer: Pays,
}

/// What minds said when the phase began. It holds for the whole phase, however links move meanwhile.
pub struct Said {
    looks: Option<Looks>,
    /// For each agent, by the place of the neighbour, the answers about it.
    near: Vec<Vec<(u32, [f32; TOWARDS])>>,
}

impl Said {
    /// `of_others`: whether answers about neighbours are wanted.
    pub fn new(w: &World, looks: Option<Looks>, of_others: bool) -> Said {
        let mut near = vec![];
        if let (true, Some(s)) = (of_others, &looks) {
            near.resize(w.id.len(), vec![]);
            for &i in &w.live {
                near[i as usize] = w.neighbours(i).enumerate().map(|(k, j)| (j, s.all(i, k))).collect();
                near[i as usize].sort_unstable_by_key(|s| s.0);
            }
        }
        Said { looks, near }
    }
    fn now(w: &World) -> Said {
        let l = &w.law;
        let of_others = l.offered == Offered::Mind || l.given == Given::Mind || l.second_parent == Mate::Mind || l.mate_pays == If::Mind;
        let looks = (of_others || l.births == When::Mind || matches!(l.dowry, Dowry::Any | Dowry::Either) || l.birth_payer == Pays::Mind || l.with_parent == If::Mind).then(|| w.look());
        Said::new(w, looks, of_others)
    }
    pub fn looks(&self) -> Option<&Looks> { self.looks.as_ref() }
    pub fn own(&self, i: u32, q: Own) -> f64 { self.looks.as_ref().map_or(0.0, |s| s.own(i, q)) }
    /// Who became a neighbour since then is looked at now.
    pub fn about(&self, w: &World, i: u32, j: u32, q: To2) -> f64 {
        // Newborns may stand beyond the end of the list, and nobody looked at them yet.
        let known = self.near.get(i as usize).and_then(|near| near.binary_search_by_key(&j, |s| s.0).ok().map(|k| near[k].1));
        known.unwrap_or_else(|| w.meet(i, j))[q as usize] as f64
    }
}

pub fn play(w: &mut World) {
    let said = Said::now(w);
    if let Some(looks) = &said.looks { w.heard(looks); }
    let who = in_turn(w, w.live.clone(), w.law.birth_turns);
    // Who has a child in this phase, by place.
    let mut has_child = vec![false; w.id.len()];
    if w.law.birth_turns == Turns::Together {
        let mut plans: Vec<Plan> = who.iter().filter_map(|&i| plan(w, &said, i)).collect();
        if w.law.offered == Offered::Fair { apart(w, &mut plans); }
        round(w, &said, &plans, &mut has_child);
        w.scene(Scene::Bind);
    } else {
        for i in who { if let Some(p) = plan(w, &said, i) { w.tell(Event::Turn); round(w, &said, &[p], &mut has_child); } }
        w.scene(Scene::BornInTurn);
    }
}

fn plan(w: &World, said: &Said, i: u32) -> Option<Plan> {
    let (l, has, gain) = (&w.law, w.tokens[i as usize], w.gain[i as usize]);
    let wants = match l.births { When::Can => true, When::Enough => has as u64 >= 2 * (w.degree(i) as u64 + 1), When::Mind => said.own(i, Own::Breed) > 0.0, When::Won => gain > 0, When::Crowded => w.neighbours(i).all(|j| w.degree(j) <= w.degree(i)) };
    let dowry = match l.dowry {
        Dowry::Least => l.least_child,
        Dowry::Half => l.least_child.max(has / 2),
        Dowry::Either => if said.own(i, Own::Give) > said.own(i, Own::Hold) { l.least_child.max(has / 2) } else { l.least_child },
        Dowry::Gain => if gain > 0 { l.least_child.max((gain as u64).div_ceil(2) as u32) } else { 0 },
        Dowry::Any => (share(said.own(i, Own::Give), said.own(i, Own::Hold)) * has as f64) as u32,
        Dowry::Most => has,
    }.min(if l.parent_keeps { w.spare(i) } else { has });
    if !wants || dowry < l.least_child { return None; }
    let bound = match l.with_parent { If::No => false, If::Yes => true, If::Mind => said.own(i, Own::Bind) > 0.0 };
    let payer = if l.birth_payer == Pays::Parent || l.birth_payer == Pays::Mind && said.own(i, Own::Treat) > 0.0 { Pays::Parent } else { Pays::Child };
    let offers = if l.offered == Offered::Fair {
        fair(w, &by_luck(w, i), links_of_child(l, dowry, if payer == Pays::Child { dowry } else { has - dowry }, payer).checked_sub(bound as usize)?)?
    } else { offers(w, said, i) };
    let plan = Plan { parent: i, dowry, offers, bound, payer };
    (!bound || room_for_child(w, &plan)).then_some(plan)
}

/// Whether parent and child can be linked: else the child would be born apart from everybody. It counts the links that
/// the parent hands over, as far as the child can take them.
fn room_for_child(w: &World, p: &Plan) -> bool {
    let l = &w.law;
    let pays = |by: Pays| if p.payer == by { l.price } else { 0 };
    let (Some(child), Some(parent)) = (p.dowry.checked_sub(pays(Pays::Child)), (w.tokens[p.parent as usize] - p.dowry).checked_sub(pays(Pays::Parent))) else { return false };
    let most = |tokens: u32| (if l.room == Room::Free { u32::MAX } else { tokens }).min(if l.most_links == 0 { u32::MAX } else { l.most_links });
    let handed = (p.offers.iter().filter(|o| o.1).count() as u32).min(most(child).saturating_sub(1));
    child > 0 && (l.price == 0 || parent > 0) && w.degree(p.parent) as u32 + 1 - handed <= most(parent)
}

/// How many links a child can have at most: each must be paid for, the last token is never paid, and there must be room.
fn links_of_child(l: &Law, dowry: u32, purse: u32, payer: Pays) -> usize {
    let paid = purse.saturating_sub(1).checked_div(l.price).unwrap_or(u32::MAX);
    let room = if l.room == Room::Free { u32::MAX } else { dowry / (1 + if payer == Pays::Child { l.price } else { 0 }) };
    paid.min(room).min(if l.most_links == 0 { u32::MAX } else { l.most_links }) as usize
}

/// Two neighbours who divide at the same moment cut across each other. So of those side by side only the one whose turn
/// comes first has a child now. The plans stand in the order of their tickets.
fn apart(w: &World, plans: &mut Vec<Plan>) {
    let mut turn = vec![usize::MAX; w.id.len()];
    for (k, p) in plans.iter().enumerate() { turn[p.parent as usize] = k; }
    let mut k = 0;
    plans.retain(|p| { k += 1; w.neighbours(p.parent).all(|j| turn[j as usize] >= k) });
}

/// The neighbours of an agent, in the order in which they are offered.
fn by_luck(w: &World, i: u32) -> Vec<u32> {
    let mut near: Vec<(u64, u32)> = w.neighbours(i).map(|j| (w.luck(Why::Offer, w.name(i), w.name(j)), j)).collect();
    near.sort_unstable();
    near.into_iter().map(|n| n.1).collect()
}

fn offers(w: &World, said: &Said, i: u32) -> Vec<(u32, bool)> {
    let l = &w.law;
    if !l.offers() { return vec![]; }
    let mut near = by_luck(w, i);
    let mut by_chance = l.by_chance_too;
    match l.offered {
        Offered::Border | Offered::Fair => return far_half(w, &near),
        Offered::Everybody => {}
        Offered::Half => near.truncate(near.len().div_ceil(2)),
        // The order is by luck already, so the first ones with room that the mind did not choose are drawn by chance.
        Offered::Nobody | Offered::Mind => near.retain(|&j| {
            let drawn = !(l.offered == Offered::Mind && said.about(w, i, j, To2::Child) > 0.0);
            if drawn && (by_chance == 0 || !w.has_room(j)) { return false; }
            by_chance -= drawn as u32;
            true
        }),
    }
    near.into_iter().map(|j| (j, match l.given { Given::Copied => false, Given::Handed => true, Given::Mind => said.about(w, i, j, To2::Hand) > 0.0 })).collect()
}

/// Carries out plans that were made at the same moment.
fn round(w: &mut World, said: &Said, plans: &[Plan], has_child: &mut [bool]) {
    for p in plans { has_child[p.parent as usize] = true; }
    let mates: Vec<Option<u32>> = plans.iter().map(|p| mate(w, said, p.parent, has_child)).collect();
    // Everybody pays for its own child first. Only what is left can go to a child with somebody else.
    for p in plans { w.take(p.parent, p.dowry); }
    let children: Vec<u32> = plans.iter().zip(mates).map(|(p, mate)| {
        let name = w.name(p.parent);
        let (mut mind, mut gets) = (w.mind[p.parent as usize].clone(), p.dowry);
        if let Some(m) = mate {
            mind = mind.mixed(&w.mind[m as usize], &w.law, w.luck(Why::Mate, name, NOBODY));
            let pays = match w.law.mate_pays { If::No => false, If::Yes => true, If::Mind => said.about(w, m, p.parent, To2::Gift) > 0.0 };
            if pays && w.spare(m) >= p.dowry { gets += w.take(m, p.dowry); }
        }
        let mind = mind.copy(&w.law, w.luck(Why::Copy, name, NOBODY));
        let child = w.spawn(p.parent, mate, gets, mind);
        let to = w.name(child);
        w.tell(Event::Tokens { from: name, to, n: p.dowry });
        if let Some(m) = mate.filter(|_| gets > p.dowry) { let from = w.name(m); w.tell(Event::Tokens { from, to, n: gets - p.dowry }); }
        child
    }).collect();
    if w.law.birth_turns == Turns::Together { w.scene(Scene::Born); }
    // Room and money may be scarce. The plans stand in the order of their turns, or of their tickets.
    for (p, child) in plans.iter().zip(children) {
        let payer = if p.payer == Pays::Parent { p.parent } else { child };
        let mut waits = p.bound && !w.link(payer, p.parent, child);
        for &(j, handed) in &p.offers {
            if handed { w.link_instead(payer, j, child, (p.parent, j)); } else { w.link(payer, j, child); }
            // A parent without room for its child has some as soon as it handed a link over.
            if waits { waits = !w.link(payer, p.parent, child); }
        }
    }
}

fn mate(w: &World, said: &Said, i: u32, has_child: &[bool]) -> Option<u32> {
    let luck = |j: u32| w.luck(Why::Mate, w.name(i), w.name(j));
    match w.law.second_parent {
        Mate::No => None,
        Mate::Any => w.neighbours(i).min_by_key(|&j| luck(j)),
        Mate::Richest => w.neighbours(i).max_by_key(|&j| (w.tokens[j as usize], luck(j))),
        Mate::Mind => {
            let likes = |j: u32| said.about(w, i, j, To2::Mate);
            w.neighbours(i).filter(|&j| likes(j) > 0.0).max_by(|&a, &b| likes(a).total_cmp(&likes(b)).then(luck(a).cmp(&luck(b))))
        }
        // The newborn may stand beyond the end of the list. They have no child yet.
        Mate::Parents => w.neighbours(i).filter(|&j| has_child.get(j as usize) == Some(&true)).min_by_key(|&j| luck(j)),
    }
}

/// Parts the neighbours of a parent. The child gets the border, and the far half is handed over to it.
///
/// The near half grows from an agent at an outer end, always by the one of the border who brings the fewest new ones
/// to the border, so that the border stays short. The border are those outside of the near half who are linked with
/// it. So nobody in the far half is linked with the near one. In a surface the neighbours form a ring and the border
/// are two agents, with the parent on one side and the child on the other: it is still a surface.
/// `who` stands in an order by luck, and that order settles all ties.
fn far_half(w: &World, who: &[u32]) -> Vec<(u32, bool)> {
    #[derive(Clone, Copy, PartialEq)]
    enum In { Far, Border, Near }
    let n = who.len();
    if n == 0 { return vec![]; }
    let links = among(w, who, |_, _| {});
    let mut part = vec![In::Far; n];
    // How many in the far half each is linked with.
    let mut beyond: Vec<u32> = links.iter().map(|l| l.len() as u32).collect();
    let (mut near, mut border) = (0, 0);
    // The border, fewest first. An entry is out of date if its agent went over or knows fewer by now. Then a newer one stands there.
    let mut next = BinaryHeap::new();
    let mut others = 0..n;
    let mut start = Some(farthest(&links));
    while near < n - near - border {
        let j = start.take().unwrap_or_else(|| loop {
            match next.pop() {
                Some(Reverse((b, j))) => if part[j as usize] == In::Border && beyond[j as usize] == b { break j as usize; },
                // Nobody else hangs on the near half, so it goes on elsewhere.
                None => { let j = others.next().unwrap(); if part[j] == In::Far { break j; } }
            }
        });
        // Who leaves the far half.
        let mut leave = vec![];
        if part[j] == In::Border { border -= 1; } else { leave.push(j); }
        part[j] = In::Near;
        near += 1;
        for &k in &links[j] { if part[k as usize] == In::Far { part[k as usize] = In::Border; border += 1; leave.push(k as usize); } }
        for &k in &leave { for &m in &links[k] {
            beyond[m as usize] -= 1;
            if part[m as usize] == In::Border { next.push(Reverse((beyond[m as usize], m))); }
        } }
        for k in leave { if part[k] == In::Border { next.push(Reverse((beyond[k], k as u32))); } }
    }
    (0..n).filter(|&k| part[k] != In::Near).map(|k| (who[k], part[k] == In::Far)).collect()
}

/// From how many neighbours the near half is tried, so that an agent with very many costs no more than that.
const STARTS: usize = 32;

/// The careful way to part the neighbours of a parent, or nothing if there is none. The near half grows as in `far_half`,
/// from each neighbour in turn. Its border is fair if everybody there knows equally many of the others on it, but not all
/// of them, and somebody in each half, if there is room for one more link, and if the far half hangs together. So on a surface the border is two strangers,
/// and in three dimensions a closed ring. Of all fair borders the one with the most equal halves is taken, if the
/// child does not get more than `most` of the neighbours.
fn fair(w: &World, who: &[u32], most: usize) -> Option<Vec<(u32, bool)>> {
    #[derive(Clone, Copy, PartialEq)]
    enum In { Far, Border, Near }
    let n = who.len();
    // Two strangers on the border, and somebody on each side.
    if n < 4 { return None; }
    let links = among(w, who, |_, _| {});
    let mut best: Option<(usize, Vec<In>)> = None;
    for first in 0..n.min(STARTS) {
        let mut part = vec![In::Far; n];
        let mut beyond: Vec<u32> = links.iter().map(|l| l.len() as u32).collect();
        let (mut near, mut j) = (0, first);
        let mut border: Vec<usize> = vec![];
        loop {
            let mut leave = vec![];
            if part[j] == In::Border { border.retain(|&k| k != j); } else { leave.push(j); }
            part[j] = In::Near;
            near += 1;
            for &k in &links[j] { let k = k as usize; if part[k] == In::Far { part[k] = In::Border; border.push(k); leave.push(k); } }
            for &k in &leave { for &m in &links[k] { beyond[m as usize] -= 1; } }
            let far = n - near - border.len();
            // From here on the halves only become less equal, or nothing is left.
            if far == 0 || border.is_empty() { break; }
            let uneven = far.abs_diff(near);
            if n - near <= most && best.as_ref().is_none_or(|b| uneven < b.0) && border.iter().all(|&k| w.has_room(who[k])) && is_fair(&links, &border, |k| part[k] == In::Far, |k| part[k] == In::Border, &beyond, far) { best = Some((uneven, part.clone())); }
            if near > far && best.as_ref().is_some_and(|b| near - far >= b.0) { break; }
            j = border.iter().copied().min_by_key(|&k| (beyond[k], k)).unwrap();
        }
    }
    let part = best?.1;
    Some((0..n).filter(|&k| part[k] != In::Near).map(|k| (who[k], part[k] == In::Far)).collect())
}

/// Everybody on the border is there because it knows somebody in the near half.
fn is_fair(links: &[Vec<u32>], border: &[usize], far: impl Fn(usize) -> bool, on: impl Fn(usize) -> bool, beyond: &[u32], many: usize) -> bool {
    if border.iter().any(|&k| beyond[k] == 0) { return false; }
    let know = |k: usize| links[k].iter().filter(|&&m| on(m as usize)).count();
    let same = know(border[0]);
    if same + 1 == border.len() || border.iter().any(|&k| know(k) != same) { return false; }
    let start = links[border[0]].iter().map(|&m| m as usize).find(|&m| far(m)).unwrap();
    let mut seen = vec![false; links.len()];
    seen[start] = true;
    let mut wave = vec![start];
    let mut count = 0;
    while let Some(k) = wave.pop() {
        count += 1;
        for &m in &links[k] { let m = m as usize; if far(m) && !std::mem::replace(&mut seen[m], true) { wave.push(m); } }
    }
    count == many
}

/// Who is farthest from the first one. Who cannot be reached is farther than all others.
fn farthest(links: &[Vec<u32>]) -> usize {
    let mut far = vec![u32::MAX; links.len()];
    far[0] = 0;
    let mut wave = VecDeque::from([0]);
    while let Some(j) = wave.pop_front() {
        for &k in &links[j] { if far[k as usize] == u32::MAX { far[k as usize] = far[j] + 1; wave.push_back(k as usize); } }
    }
    (0..links.len()).max_by_key(|&k| (far[k], Reverse(k))).unwrap()
}

/// The links among some agents, as places in the list `who`. `outside` hears of every link of theirs that leads
/// elsewhere (to whom, from which place in the list), except for those of the `hub`: it is beside many, and nobody
/// could read its long list for each of them.
pub(super) fn among(w: &World, who: &[u32], mut outside: impl FnMut(u32, u32)) -> Vec<Vec<u32>> {
    let mut at: Vec<(u32, u32)> = who.iter().enumerate().map(|(k, &i)| (i, k as u32)).collect();
    at.sort_unstable();
    let mut links = vec![vec![]; who.len()];
    let hub = hub(w, who);
    for (k, &i) in who.iter().enumerate() {
        if Some(k) == hub { continue; }
        for j in w.neighbours(i) {
            match at.binary_search_by_key(&j, |a| a.0) {
                Ok(m) => { let m = at[m].1; links[k].push(m); if Some(m as usize) == hub { links[m as usize].push(k as u32); } }
                Err(_) => outside(j, k as u32),
            }
        }
    }
    links
}
/// Which one of them has the most links.
pub(super) fn hub(w: &World, who: &[u32]) -> Option<usize> { (0..who.len()).max_by_key(|&k| (w.degree(who[k]), w.name(who[k]))) }

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::life::number::tests::drawn;
    use crate::life::order::Phase;
    use std::collections::HashSet;

    /// A world with these rules, these tokens and these links. Its founders stand at the places 0, 1, 2 and so on.
    pub fn built(words: &str, tokens: &[u32], links: &[(u32, u32)]) -> World {
        let law = Law::read(&format!("{words},founders={},tokens={},ring=2", tokens.len(), tokens.iter().sum::<u32>())).unwrap();
        let mut w = World::new(law.clone());
        w.law = Law::usual();
        for i in 0..tokens.len() as u32 { while w.degree(i) > 0 { w.cut(i, 0); } }
        for &(i, j) in links { assert!(w.link(i, i, j)); }
        w.tokens = tokens.to_vec();
        w.law = law;
        w.check().unwrap();
        w
    }
    pub fn near(w: &World, i: u32) -> Vec<u32> { let mut n: Vec<u32> = w.neighbours(i).collect(); n.sort_unstable(); n }
    /// Three pairs. Everybody is linked with everybody but the other one of its pair: the smallest surface without a hole that has no corner of three.
    pub const OCTAHEDRON: [(u32, u32); 12] = [(0, 2), (0, 3), (0, 4), (0, 5), (1, 2), (1, 3), (1, 4), (1, 5), (2, 4), (2, 5), (3, 4), (3, 5)];
    /// Whether the neighbours of everybody form one ring, and the whole has no hole.
    pub fn sphere(w: &World) -> bool {
        w.live.iter().all(|&i| {
            let who: Vec<u32> = w.neighbours(i).collect();
            let links = among(w, &who, |_, _| {});
            let (mut at, mut from, mut steps) = (links[0].first().copied().unwrap_or(0), 0, 1);
            while links.iter().all(|l| l.len() == 2) && at != 0 { let next = if links[at as usize][0] == from { links[at as usize][1] } else { links[at as usize][0] }; (from, at) = (at, next); steps += 1; }
            links.iter().all(|l| l.len() == 2) && steps == who.len()
        }) && w.link_count == 3 * w.live.len() - 6
    }

    #[test]
    fn a_surface_grows_and_stays_whole_along_borders() {
        for seed in 0..20 {
            let mut w = built(&format!("order=b,births=can,offered=border,dowry=half,birth_turns={},seed={seed}", ["chance", "richest", "poorest"][seed % 3]), &[100; 6], &OCTAHEDRON);
            assert!(sphere(&w));
            for _ in 0..8 { w.step(); assert!(sphere(&w), "{} agents", w.live.len()); }
            assert!(w.live.len() > 300);
        }
    }

    /// Four pairs, everybody linked with everybody but the other one of its pair: the smallest closed space.
    const PAIRS: [(u32, u32); 24] = {
        let (mut all, mut k, mut i) = ([(0, 0); 24], 0, 0);
        while i < 8 { let mut j = i + 1; while j < 8 { if i / 2 != j / 2 { all[k] = (i, j); k += 1; } j += 1; } i += 1; }
        all
    };
    /// Whether the neighbours of everybody are a surface like a ball, as in a space without a fault.
    fn space(w: &World) -> bool {
        w.live.iter().all(|&i| {
            let who: Vec<u32> = w.neighbours(i).collect();
            let links = among(w, &who, |_, _| {});
            // Each link of the ball lies in two triangles, and it has no hole.
            let shared = |a: usize, b: u32| links[a].iter().filter(|m| links[b as usize].contains(m)).count();
            links.iter().map(|l| l.len()).sum::<usize>() == 2 * (3 * who.len() - 6) && (0..who.len()).all(|a| links[a].iter().all(|&b| shared(a, b) == 2))
        })
    }

    #[test]
    fn with_care_surfaces_and_spaces_live_on_and_stay_whole() {
        for seed in 0..12 {
            let (turns, price) = (["together", "chance", "richest", "poorest"][seed % 4], [0, 1, 5][seed % 3]);
            let words = format!("order=fbd,flow_amount=level,births=crowded,offered=fair,dowry=half,least_child={},price={price},birth_turns={turns},death_turns={turns},gap=clean,heir={},struck={},by_chance=0.03,seed={seed}", 5 + 12 * price, ["nearest", "fewest"][seed / 4 % 2], ["anybody", "fewest"][seed / 2 % 2]);
            let (mut flat, mut deep) = (built(&words, &[500 * (1 + price); 6], &OCTAHEDRON), built(&words, &[1000 * (1 + price); 8], &PAIRS));
            let (mut died, mut most) = (0, 0);
            for _ in 0..150 {
                flat.step();
                deep.step();
                assert!(sphere(&flat), "{words}: {} agents", flat.live.len());
                assert!(space(&deep), "{words}: {} agents", deep.live.len());
                died += deep.counts.deaths;
                most = most.max(deep.live.len());
            }
            assert!(most > 60 && died > 60, "{words}: at most {most} agents, and {died} died");
        }
    }

    #[test]
    fn who_has_no_fair_border_has_no_child() {
        // In a tree nobody around the parent knows another one, and among three pairs at a corner of three all know each other.
        for (tokens, links) in [(vec![50; 6], (1..6).map(|j| (0, j)).collect::<Vec<_>>()), (vec![50; 4], vec![(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)])] {
            let mut w = built("order=b,births=can,offered=fair", &tokens, &links);
            w.step();
            assert_eq!(w.live.len(), tokens.len());
        }
        // Who has more links than all around it divides, and of several as good only those who are not neighbours do at once.
        let born = |words: &str| { let mut w = built(&format!("order=b,births=crowded,{words}"), &[50; 6], &[(0, 1), (0, 2), (0, 3), (3, 4), (4, 5)]); w.step(); w.live.len() - 6 };
        assert_eq!(born("offered=nobody"), 2);
    }

    #[test]
    fn a_child_gets_what_the_dowry_says() {
        let born = |words: &str, tokens: u32, gain: i64| {
            let mut w = built(&format!("order=b,births=can,{words}"), &[tokens, 1, 1], &[(0, 1), (0, 2)]);
            w.gain[0] = gain;
            w.step();
            if w.live.len() == 3 { return None; }
            assert_eq!(w.live.len(), 4);
            Some((w.tokens[0], w.tokens[3]))
        };
        assert_eq!(born("dowry=least", 9, 0), Some((8, 1)));
        assert_eq!(born("dowry=half", 9, 0), Some((5, 4)));
        assert_eq!(born("dowry=most", 9, 0), Some((1, 8)));
        assert_eq!(born("dowry=gain", 9, 5), Some((6, 3)));
        assert_eq!(born("dowry=gain", 9, 1), Some((8, 1)));
        assert_eq!(born("dowry=gain", 9, -5), None);
        assert_eq!(born("dowry=gain", 9, 100), Some((1, 8)));
        assert_eq!(born("dowry=half,least_child=5", 9, 0), Some((4, 5)));
        assert_eq!(born("dowry=half,least_child=5", 5, 0), None);
        assert_eq!(born("dowry=half,least_child=5", 10, 0), Some((5, 5)));
        assert_eq!(born("dowry=least,births=won", 9, 0), None);
        assert_eq!(born("dowry=least,births=won", 9, 1), Some((8, 1)));
    }

    #[test]
    fn a_child_is_linked_as_the_rules_say() {
        let star: Vec<(u32, u32)> = (1..6).map(|j| (0, j)).collect();
        // Links of the child with the parent's neighbours, and with the parent; links of the parent.
        let links = |words: &str| {
            let mut w = built(&format!("order=b,births=can,dowry=half,{words}"), &[20, 1, 1, 1, 1, 1], &star);
            w.step();
            let of = near(&w, 6);
            (of.iter().filter(|&&j| j > 0).count(), of.contains(&0), w.degree(0))
        };
        assert_eq!(links("offered=nobody"), (0, true, 6));
        assert_eq!(links("offered=nobody,by_chance_too=2"), (2, true, 6));
        assert_eq!(links("offered=half"), (3, true, 6));
        assert_eq!(links("offered=everybody"), (5, true, 6));
        assert_eq!(links("offered=everybody,with_parent=no"), (5, false, 5));
        assert_eq!(links("offered=everybody,given=handed"), (5, true, 1));
        assert_eq!(links("offered=half,given=handed"), (3, true, 3));
        // Who are strangers to each other are parted: the parent keeps some, the child gets the others.
        let (child, _, parent) = links("offered=border");
        assert_eq!((child + parent, child), (6, 2));
        for seed in 0..50 {
            let words = format!("offered=mind,seed={seed}");
            let (some, more) = (links(&words).0, links(&format!("{words},by_chance_too=2")).0);
            assert_eq!(more, (some + 2).min(5));
        }
        // Whoever has no room for one link more has room for the one that is handed over.
        assert_eq!(links("offered=everybody,given=handed,most_links=5"), (4, true, 2));
        assert_eq!(links("offered=everybody,with_parent=no,most_links=5"), (5, false, 5));
        let mut full = built("order=b,births=can,offered=everybody,most_links=5", &[20, 1, 1, 1, 1, 1], &star);
        full.step();
        assert_eq!(full.live.len(), 6, "a child was born though its parent had no room for it");
        assert_eq!(links("offered=half,given=handed,most_links=5"), (3, true, 3));
        // The child has 10 tokens, a link costs 3, and one token stays with it: the parent comes first.
        assert_eq!(links("offered=everybody,price=3"), (2, true, 6));
        assert_eq!(links("offered=everybody,price=3,given=handed"), (2, true, 4));
        assert_eq!(links("offered=everybody,price=3,birth_payer=parent,price_to=reserve"), (2, true, 6));
    }

    #[test]
    fn a_second_parent_pays_if_it_can() {
        let tokens = |words: &str, tokens: [u32; 3]| { let mut w = built(&format!("order=b,births=won,dowry=half,least_child=4,second_parent=richest,{words}"), &tokens, &[(0, 1), (0, 2)]); w.gain[0] = 1; w.step(); assert_eq!(w.parents[3], [w.id[0], w.id[1]]); w.tokens };
        assert_eq!(tokens("mate_pays=no", [8, 6, 3]), [4, 6, 3, 4]);
        assert_eq!(tokens("mate_pays=yes", [8, 6, 3]), [4, 2, 3, 8]);
        assert_eq!(tokens("mate_pays=yes", [8, 4, 3]), [4, 4, 3, 4]);
        // Only who has a child too can be the second parent.
        let mut w = built("order=b,births=can,dowry=half,least_child=4,second_parent=parents", &[8, 4, 9], &[(0, 1), (0, 2)]);
        w.step();
        assert_eq!(w.live.len(), 5);
        for i in 3..5 { let p = w.parents[i]; assert!(p == [w.id[0], w.id[2]] || p == [w.id[2], w.id[0]]); }
    }

    #[test]
    fn who_comes_first_gets_the_free_place() {
        // The agents 0 and 1 both have a child. Their neighbour 2 has room for one link more.
        let first = |turns: &str, seed: u32| {
            let mut w = built(&format!("order=b,births=can,dowry=half,least_child=3,offered=everybody,most_links=3,birth_turns={turns},seed={seed}"), &[8, 20, 1], &[(0, 2), (1, 2)]);
            w.step();
            assert_eq!(w.degree(2), 3);
            let child = w.neighbours(2).find(|&j| j > 2).unwrap();
            (w.parents[child as usize][0] == w.id[1]) as u32
        };
        assert_eq!((0..40).map(|s| first("richest", s)).sum::<u32>(), 40);
        assert_eq!((0..40).map(|s| first("poorest", s)).sum::<u32>(), 0);
        for turns in ["together", "chance"] { assert!((8..32).contains(&(0..40).map(|s| first(turns, s)).sum::<u32>())); }
    }

    /// Whatever makes a link, in worlds with any other rules: somebody paid the price for it, once, and kept a token.
    #[test]
    fn every_link_is_paid_for() {
        let (mut held, mut paid) = (0, 0);
        for k in 0..1200 {
            let mut law = drawn(k);
            let holds = k % 2 == 0;
            // What else could reach the reserve or the ground goes elsewhere.
            for (name, value) in [("price", ["1", "2", "5"][k as usize / 2 % 3]), ("price_to", if holds { "held" } else { "reserve" }), ("income_to", "anybody"), ("tax_to", "anybody"), ("lost_to", "winner"), ("upkeep_to", "other_end"), ("dead_to", "anybody")] { law.put(name, value).unwrap(); }
            if holds { law.put("birth_payer", "child").unwrap(); }
            let price = law.price;
            let mut w = World::new(law);
            let mut free: HashSet<(u64, u64)> = w.live.iter().flat_map(|&i| w.neighbours(i).map(|j| (w.name(i), w.name(j))).collect::<Vec<_>>()).collect();
            while w.step < 16 && !w.over() {
                for (beat, phase) in w.begin() {
                    let (reserve, linked) = (w.reserve, w.counts.linked);
                    w.story = Some(vec![]);
                    w.play(beat, phase);
                    let story = w.story.take().unwrap();
                    let children: HashSet<u64> = story.iter().filter_map(|e| if let Event::Born { child, .. } = e { Some(*child) } else { None }).collect();
                    for e in story { if let Event::Cut(a, b) = e { free.remove(&(a, b)); free.remove(&(b, a)); } }
                    if w.live.is_empty() { break; }
                    let new = w.counts.linked - linked;
                    if !holds && matches!(phase, Phase::Births | Phase::Search | Phase::Ends | Phase::Deaths) { assert_eq!(w.reserve - reserve, (new * price) as u64, "{}", w.law.number()); paid += new; }
                    if holds { for &i in &w.live { for l in &w.links[i as usize] {
                        let (mine, other) = (l.held as u32, w.links[l.to as usize][l.rev as usize].held as u32);
                        if free.contains(&(w.name(i), w.name(l.to))) { assert_eq!((mine, other), (0, 0)); continue; }
                        assert!((mine, other) == (price, 0) || (mine, other) == (0, price), "{}", w.law.number());
                        held += 1;
                        // A child pays for all of its links, and does not give its last token. In turn, a later child may be linked with an earlier one.
                        if children.contains(&w.name(i)) { assert!((mine == price || children.contains(&w.name(l.to))) && w.tokens[i as usize] > 0); }
                    } } }
                }
                w.story = Some(vec![]);
                w.finish();
                for e in w.story.take().unwrap() { if let Event::Cut(a, b) = e { free.remove(&(a, b)); free.remove(&(b, a)); } }
            }
        }
        assert!(held > 10_000 && paid > 10_000, "{held} {paid}");
    }
}
