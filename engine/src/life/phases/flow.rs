//! Tokens run along links by themselves.
//!
//! All at once: everybody sends by what was there when the phase began, and
//! tokens that run several links go by that too. One after another: each sends
//! by what is there when its turn comes, and its tokens run to their end before
//! the next one sends.

use super::in_turn;
use super::income::some_of;
use crate::life::mind::{share, Looks, Own, To2};
use crate::life::story::{Event, Scene};
use crate::life::table::*;
use crate::life::world::{Why, World, NOBODY};
use crate::rng::mix2;
use std::borrow::Cow;

/// Tokens that run over link `k` of the agent `from`.
struct Run { from: u32, k: u32, n: u32 }

/// Stands in place of a link: the agent sends to itself, and the tokens stay.
const ITSELF: u32 = u32::MAX;

pub fn play(w: &mut World) {
    let ground = w.law.flow_of == Lies::Ground;
    if w.law.flow == Runs::River { find_ways(w); }
    let must = w.law.must || ground && matches!(w.law.flow, Runs::River | Runs::Chance);
    let looks = (w.law.flow == Runs::Mind || w.law.flow_amount == Sent::Mind).then(|| w.look());
    if let Some(l) = &looks { w.heard(l); }
    let (mut runs, mut crossed) = (vec![], vec![]);
    if w.law.flow_turns == Turns::Together {
        let has = if ground { w.ground.clone() } else { w.tokens.clone() };
        let before = Before { has: &has, must, looks: looks.as_ref() };
        let ways = Ways::new(w, &before);
        for &i in &w.live { ways.of(i).start(w, &before, i, &mut runs); }
        run(w, ground, runs, &mut crossed, |_, i| ways.of(i));
    } else {
        fn now<'a>(w: &'a World, ground: bool, must: bool, looks: Option<&'a Looks>) -> Before<'a> { Before { has: if ground { &w.ground } else { &w.tokens }, must, looks } }
        // Some ways stay the same however many tokens there are.
        let same = (w.law.flow == Runs::Mind || must && matches!(w.law.flow, Runs::River | Runs::Chance)).then(|| Ways::new(w, &now(w, ground, must, looks.as_ref())));
        let way = |w: &World, i: u32| match &same { Some(ways) => ways.of(i), None => Way::of(w, &now(w, ground, must, looks.as_ref()), i) };
        for i in in_turn(w, w.live.clone(), w.law.flow_turns) {
            way(w, i).start(w, &now(w, ground, must, looks.as_ref()), i, &mut runs);
            run(w, ground, std::mem::take(&mut runs), &mut crossed, way);
        }
    }
    if w.law.veins { fit_veins(w, crossed); }
    w.scene(Scene::Flow);
}

/// These tokens set out together and run to their end. `way` says where they may run from a place.
fn run<'a>(w: &mut World, ground: bool, mut runs: Vec<Run>, crossed: &mut Vec<(u32, u32)>, way: impl Fn(&World, u32) -> Way<'a>) {
    runs.retain(|r| r.k != ITSELF);
    for r in &runs { if ground { w.ground[r.from as usize] -= r.n; } else { w.take(r.from, r.n); } }
    for hop in 1..=w.law.reach {
        if runs.is_empty() { return; }
        w.tell(Event::Turn);
        // All look before the first one arrives.
        let ways: Vec<Way> = if hop == w.law.reach { vec![] } else { runs.iter().map(|r| way(w, w.links[r.from as usize][r.k as usize].to)).collect() };
        let mut on: Vec<Run> = vec![];
        for (at, r) in runs.iter().enumerate() {
            let l = w.links[r.from as usize][r.k as usize];
            let (from, to) = (w.name(r.from), w.name(l.to));
            w.use_link(r.from, r.k as usize);
            if w.law.veins { crossed.push(if r.from < l.to { (r.from, r.k) } else { (l.to, l.rev) }); }
            // They end here if this was the last link, if there is no way on, or if they are kept as toll.
            let ends = hop == w.law.reach || ways[at].k.is_empty();
            let stay = if ends { r.n } else { some_of(r.n, w.law.toll, w.luck(Why::Toll, to, mix2(from, hop as u64))) };
            if ground { w.lay(l.to, stay); w.tell(Event::Ground { from, to, n: r.n }); } else { w.give(l.to, stay, from); }
            if stay == r.n { continue; }
            if !ground { w.tell(Event::Tokens { from, to, n: r.n - stay }); }
            ways[at].send(w, l.to, Some(l.rev), r.n - stay, hop, &mut on);
        }
        // They were on their way, and end where they are.
        for r in on.extract_if(.., |r| r.k == ITSELF) { if ground { w.lay(r.from, r.n); } else { w.tokens[r.from as usize] += r.n; w.counts.moved += r.n as u64; } }
        // What runs over the same link goes on together.
        on.sort_unstable_by_key(|r| (r.from, r.k));
        on.dedup_by(|b, a| { let same = (a.from, a.k) == (b.from, b.k); if same { a.n += b.n; } same });
        runs = on;
    }
}

/// Every agent without a way out takes one of its links by chance, and keeps it as long as the link lasts. They do so
/// one after another, in an order by chance, so that two do not send to each other where one of them has another choice.
fn find_ways(w: &mut World) {
    let itself = w.law.flow_self;
    let mut lost: Vec<(u64, u64, u32)> = w.live.iter().filter(|&&i| !(itself && w.way[i as usize] == w.name(i)) && !w.neighbours(i).any(|j| w.name(j) == w.way[i as usize])).map(|&i| (w.luck(Why::Way, w.name(i), 0), w.name(i), i)).collect();
    lost.sort_unstable();
    // What an old way pointed to is gone, and must not count as a choice.
    for x in &lost { w.way[x.2 as usize] = NOBODY; }
    for (_, id, i) in lost {
        let own = (itself && w.degree(i) > 0).then_some(i);
        let best = w.neighbours(i).chain(own).min_by_key(|&j| (w.way[j as usize] == id, w.luck(Why::Way, id, w.name(j))));
        w.way[i as usize] = best.map_or(NOBODY, |j| w.name(j));
    }
}

/// What was there when the phase began, or what is there now, and what minds said at the beginning.
struct Before<'a> { has: &'a [u32], /** Whether everybody sends, also uphill and its last one. */ must: bool, looks: Option<&'a Looks> }

/// How gladly a mind sends something over a link, as a whole number, because these can be added up in any order.
pub fn weight(likes: f64) -> u64 { if likes > 0.0 { ((likes.min(1e6) * 65536.0) as u64).max(1) } else { 0 } }

/// Over which of its links tokens may run from one place.
/// With weights they may run over all of these. Without (then `upto` is 0) they run over the first one, and the
/// second one is for those that came over the first.
struct Way<'a> {
    k: Cow<'a, [u32]>,
    /// The sum of the weights up to here.
    upto: Cow<'a, [u64]>,
}

/// The ways from all places, in one long list.
struct Ways {
    /// Where the list of each agent begins.
    from: Vec<u32>,
    k: Vec<u32>,
    upto: Vec<u64>,
}

impl Ways {
    fn new(w: &World, before: &Before) -> Ways {
        let (mut ways, mut some) = (Ways { from: vec![0], k: vec![], upto: vec![] }, vec![]);
        for i in 0..w.links.len() {
            find(w, before, i, &mut some, &mut ways.k, &mut ways.upto);
            ways.from.push(ways.k.len() as u32);
        }
        ways
    }
    fn of(&self, i: u32) -> Way<'_> {
        let at = self.from[i as usize] as usize..self.from[i as usize + 1] as usize;
        Way { k: Cow::Borrowed(&self.k[at.clone()]), upto: Cow::Borrowed(&self.upto[at]) }
    }
}

/// Finds the ways from one place and puts them at the end of the lists. `some` is only room to work in: the key, which
/// decides the order, the weight, and the link.
fn find(w: &World, before: &Before, i: usize, some: &mut Vec<(u64, u64, u64, u32)>, k: &mut Vec<u32>, upto: &mut Vec<u64>) {
    let &Before { has, must, looks } = before;
    let links = &w.links[i];
    let (id, mine) = (w.id[i], has[i]);
    let less = |j: u32| mine.saturating_sub(has[j as usize]);
    let runs = |j: u32| must || matches!(w.law.flow, Runs::Richest | Runs::Mind) || less(j) >= 2;
    let near = || links.iter().enumerate().filter(|(_, l)| runs(l.to)).map(|(k, l)| (k as u32, l));
    // Itself, if it may also send there.
    let own = |key: u64, tie: u64, weight: u64| w.law.flow_self.then_some((key, tie, weight, ITSELF));
    let first = |wealth: &dyn Fn(u32) -> u32, some: &mut Vec<(u64, u64, u64, u32)>| {
        some.clear();
        some.extend(near().map(|(k, l)| (wealth(has[l.to as usize]) as u64, w.luck(Why::Flow, id, w.name(l.to)), 0, k)));
        some.extend(own(wealth(mine) as u64, w.luck(Why::Flow, id, id), 0));
        some.sort_unstable();
        some.truncate(2);
    };
    some.clear();
    match w.law.flow {
        Runs::Poorest => first(&|n| n, some),
        Runs::Richest => first(&|n| u32::MAX - n, some),
        Runs::River => some.extend(near().filter(|(_, l)| w.name(l.to) == w.way[i]).map(|(k, _)| (0, 0, 0, k)).chain(own(0, 0, 0).filter(|_| w.way[i] == id))),
        Runs::Chance => some.extend(near().map(|(k, l)| (w.name(l.to), 0, 1, k)).chain(own(id, 0, 1))),
        Runs::Poorer => {
            some.extend(near().filter(|(_, l)| less(l.to) > 0).map(|(k, l)| (w.name(l.to), 0, less(l.to) as u64 * l.width as u64, k)));
            // Who must send and has no choice among poorer ones sends to the poorest there is.
            if must && some.len() < 2 { first(&|n| n, some); }
        }
        Runs::Mind => {
            let likes = |k: u32| looks.map_or(0.0, |s| s.each(i as u32, k as usize, To2::Run));
            let keeps = looks.filter(|_| w.law.flow_self).map_or(0.0, |s| s.own(i as u32, Own::Hold));
            some.extend(near().map(|(k, l)| (w.name(l.to), 0, weight(likes(k)) * l.width as u64, k)).chain(own(id, 0, weight(keeps))).filter(|x| x.2 > 0));
            // Who must send and likes nobody sends to the one it dislikes least.
            if must && some.is_empty() {
                let mut all: Vec<(f64, u64, u32)> = near().map(|(k, l)| (likes(k), w.luck(Why::Flow, id, w.name(l.to)), k)).collect();
                if w.law.flow_self { all.push((keeps, w.luck(Why::Flow, id, id), ITSELF)); }
                all.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                some.extend(all.iter().take(2).enumerate().map(|(at, x)| (at as u64, 0, 0, x.2)));
            }
        }
    }
    some.sort_unstable();
    let mut sum = 0;
    for x in some.iter() { sum += x.2; k.push(x.3); upto.push(sum); }
}

impl Way<'_> {
    /// The ways from one place as things stand now.
    fn of<'a>(w: &World, before: &Before, i: u32) -> Way<'a> {
        let (mut k, mut upto) = (vec![], vec![]);
        find(w, before, i as usize, &mut vec![], &mut k, &mut upto);
        Way { k: Cow::Owned(k), upto: Cow::Owned(upto) }
    }

    /// What an agent sends off at the start.
    fn start(&self, w: &World, before: &Before, i: u32, out: &mut Vec<Run>) {
        // Who need not send keeps its last one.
        let most = before.has[i as usize].saturating_sub(!before.must as u32);
        if most == 0 || self.k.is_empty() { return; }
        if matches!(w.law.flow, Runs::Poorer | Runs::Mind) && *self.upto.last().unwrap() > 0 {
            let n = amount(w, before, i, &self.k).min(most as u64) as u32;
            if n > 0 { self.send(w, i, None, n, 0, out); }
        } else {
            self.send(w, i, None, 1, 0, out);
            let r = out.last_mut().unwrap();
            if r.k == ITSELF { out.pop(); return; }
            r.n = amount(w, before, i, &[r.k]).min(most as u64) as u32;
            if r.n == 0 { out.pop(); }
        }
    }

    /// Sends tokens on from `i`. They came over its link `came`, and go straight back only where there is no other way.
    fn send(&self, w: &World, i: u32, came: Option<u32>, n: u32, hop: u32, out: &mut Vec<Run>) {
        let (list, upto) = (&self.k, &self.upto);
        let last = list.len() - 1;
        let name = |k: u32| if k == ITSELF { w.name(i) } else { w.name(w.links[i as usize][k as usize].to) };
        if upto[last] == 0 {
            let k = list.iter().copied().find(|&k| Some(k) != came).unwrap_or(list[0]);
            return out.push(Run { from: i, k, n });
        }
        // The list stands in the order of names, so the way back is found quickly also in a long one.
        let back = came.and_then(|c| list.binary_search_by_key(&name(c), |&k| name(k)).ok());
        let less = back.map_or(0, |b| upto[b] - if b > 0 { upto[b - 1] } else { 0 });
        let all = (upto[last] - less) as u128;
        if all == 0 { return out.push(Run { from: i, k: list[last], n }); }
        // All weights stand side by side on a line, without the way back. Tokens fall on it at even distances, the first
        // one by chance. So each neighbour gets its share, and only the last one of its tokens is luck.
        let luck = w.luck(Why::Flow, w.name(i), mix2(came.map_or(NOBODY, name), hop as u64));
        let shift = luck as u128 * all >> 64;
        // By chance they stay together: one falls for all.
        let (falls, each) = if w.law.flow == Runs::Chance { (1, n) } else { (n, 1) };
        let fallen = |x: usize| ((falls as u128 * (upto[x] - if back.is_some_and(|b| b <= x) { less } else { 0 }) as u128 + shift) / all) as u32;
        let (mut done, mut x) = (0, 0);
        while done < falls {
            // The next neighbour on which one falls.
            let mut end = last;
            while x < end { let mid = (x + end) / 2; if fallen(mid) > done { end = mid; } else { x = mid + 1; } }
            out.push(Run { from: i, k: list[x], n: (fallen(x) - done) * each });
            done = fallen(x);
            x += 1;
        }
    }
}

/// How much runs from `i` over all these links together, if it has that much. At least one, unless its mind may keep all.
/// What it sends to itself is a part of this, but does not make it more.
fn amount(w: &World, before: &Before, i: u32, over: &[u32]) -> u64 {
    let &Before { has, must, looks } = before;
    let mine = has[i as usize];
    let (mut gaps, mut weights, mut wide) = (0u64, 0u64, 0u64);
    let links = over.iter().filter(|&&k| k != ITSELF).count() as u64;
    if links == 0 { return 0; }
    for &k in over.iter().filter(|&&k| k != ITSELF) {
        let l = &w.links[i as usize][k as usize];
        let gap = mine.abs_diff(has[l.to as usize]) as u64;
        gaps += gap;
        // Of several links each counts as much as runs over it.
        let counts = if w.law.flow == Runs::Mind && over.len() > 1 { looks.map_or(1, |s| weight(s.each(i, k as usize, To2::Run))) } else { gap.max(1) };
        weights += counts;
        wide += counts * l.width as u64;
    }
    let n = match w.law.flow_amount {
        Sent::One => 1,
        // With one neighbour this is half of the difference. With more, nobody ends above the level that all would share.
        Sent::Level => gaps / (links + 1),
        Sent::Half => mine as u64 / 2,
        Sent::All => mine as u64,
        Sent::Mind => looks.map_or(0, |s| (share(s.own(i, Own::Send), s.own(i, Own::Hold)) * mine as f64) as u64),
    };
    let least = (must || w.law.flow_amount != Sent::Mind) as u64;
    // A link that is twice as wide takes twice as much.
    (n.max(least) as u128 * wide as u128 / weights as u128) as u64
}

/// Links over which something ran widen by one, all others narrow by one.
fn fit_veins(w: &mut World, mut crossed: Vec<(u32, u32)>) {
    crossed.sort_unstable();
    crossed.dedup();
    let wider: Vec<u8> = crossed.iter().map(|&(i, k)| w.links[i as usize][k as usize].width.saturating_add(1)).collect();
    for l in w.links.iter_mut().flatten() { l.width = (l.width - 1).max(1); }
    for ((i, k), width) in crossed.into_iter().zip(wider) {
        let l = &mut w.links[i as usize][k as usize];
        l.width = width;
        let (to, rev) = (l.to, l.rev);
        w.links[to as usize][rev as usize].width = width;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ring in which each agent has what stands here. If that is less than a world needs, the rest is out of the world.
    fn ring(words: &str, has: &[u32]) -> World {
        let (n, sum) = (has.len() as u32, has.iter().sum::<u32>());
        let words = format!("order=f,founders={n},tokens={},{words}", sum.max(n));
        let mut w = World::new(Law::read(&words).unwrap_or_else(|e| panic!("{words}: {e}")));
        w.tokens.copy_from_slice(has);
        w.reserve = (sum.max(n) - sum) as u64;
        w.check().unwrap();
        w
    }
    fn stepped(words: &str, has: &[u32]) -> Vec<u32> { let mut w = ring(words, has); w.step(); w.check().unwrap(); w.tokens }

    #[test]
    fn with_must_and_a_river_everybody_sends_one_token_and_keeps_its_way() {
        let mut w = ring("flow=river,must=yes,moved=0.5,ring=4", &[4; 200]);
        let mut ways = vec![];
        for _ in 0..10 {
            let was = w.tokens.clone();
            w.story = Some(vec![]);
            w.step();
            let sent: Vec<_> = w.story.take().unwrap().into_iter().filter_map(|e| if let Event::Tokens { from, to, n } = e { Some((from, to, n)) } else { None }).collect();
            assert_eq!(sent.len(), was.iter().filter(|&&n| n > 0).count());
            for (from, to, n) in sent { assert_eq!((n, w.way[w.at[&from] as usize]), (1, to)); }
            if ways.is_empty() { ways = w.way.clone(); }
            assert_eq!(ways, w.way);
        }
        // Two send to each other only where one of them has no other choice.
        for i in 0..200u32 { let j = w.at[&w.way[i as usize]]; assert!(w.way[j as usize] != w.name(i) || [i, j].iter().any(|&a| w.neighbours(a).filter(|&b| w.way[b as usize] == w.name(a)).count() >= w.degree(a) - 1)); }
    }

    #[test]
    fn a_river_finds_another_way_only_when_its_link_ends() {
        let mut w = ring("flow=river,must=yes,ring=4", &[4; 40]);
        w.step();
        let was = w.way.clone();
        let j = w.at[&was[7]];
        w.cut_between(7, j);
        w.step();
        assert!(w.way[7] != was[7] && w.neighbours(7).any(|b| w.name(b) == w.way[7]));
        assert!((0..40).filter(|&i| i != 7 && i != j as usize).all(|i| w.way[i] == was[i]));
    }

    #[test]
    fn downhill_only_where_the_other_one_is_poorer_by_two() {
        assert_eq!(stepped("flow=poorest", &[5, 4, 5, 4]), [5, 4, 5, 4]);
        assert_eq!(stepped("flow=poorest", &[9, 9, 7, 9]), [9, 8, 9, 8]);
        assert_eq!(stepped("flow=poorest,flow_amount=level", &[9, 1, 5, 9]), [5, 7, 5, 7]);
        assert_eq!(stepped("flow=poorest,flow_amount=all", &[9, 1, 8, 8]), [1, 16, 1, 8]);
        // Who must send does so also uphill, and its last token too.
        assert_eq!(stepped("flow=poorest,must=yes", &[1, 5, 6, 7]), [2, 6, 5, 6]);
    }

    #[test]
    fn one_who_sends_downhill_never_makes_another_richer_than_it_was() {
        for flow in ["poorest", "poorer", "river", "chance"] { for amount in ["one", "level"] { for seed in 0..40 {
            // Only the first one is high enough to send.
            let has = [3 + seed, 1, 1, 0, 1, 0];
            let now = stepped(&format!("flow={flow},flow_amount={amount},seed={seed}"), &has);
            assert!(now[0] >= 1 && now.iter().all(|&n| n <= has[0]), "{flow} {amount}: {now:?}");
        } } }
    }

    #[test]
    fn steeper_ways_get_more() {
        // The first one sends a third of 30 and 10. A quarter of that goes to the last one, which itself sends 4.
        let now = stepped("flow=poorer,flow_amount=level", &[40, 10, 22, 30]);
        assert!(now[0] == 27 && (now[3] == 29 || now[3] == 30), "{now:?}");
        // Single tokens are drawn by the same shares.
        let came: u32 = (0..400).map(|s| stepped(&format!("flow=poorer,seed={s}"), &[40, 10, 40, 30])[1] - 10).sum();
        assert!((550..650).contains(&came), "{came} in place of three quarters of 800");
    }

    #[test]
    fn uphill_the_poor_send_to_the_rich_and_keep_one() {
        let now = stepped("flow=richest", &[1, 2, 3, 9, 3, 2]);
        assert_eq!((now[0], now[1], now[3], now[5]), (1, 1, 10, 1));
        let now = stepped("flow=richest,flow_amount=all", &[1, 2, 3, 9, 3, 2]);
        assert_eq!((now[0], now[3]), (1, 5));
    }

    #[test]
    fn tokens_run_so_many_links_and_never_straight_back() {
        // On a ring a token that does not turn round comes three places farther.
        for flow in ["chance", "poorest", "richest", "poorer"] {
            let mut has = [0; 20];
            has[10] = 1;
            let now = stepped(&format!("flow={flow},must=yes,reach=3"), &has);
            assert!(now[7] + now[13] == 1, "{flow}: {now:?}");
        }
        // Downhill it stops where it does not go on downhill.
        assert_eq!(stepped("flow=poorest,reach=5", &[9, 7, 5, 4, 5, 8]), [8, 6, 7, 4, 6, 7]);
        // At the end of a chain there is no other way than back.
        let mut w = ring("flow=chance,must=yes,reach=2", &[1, 0, 0, 0]);
        w.cut_between(1, 2);
        w.cut_between(0, 3);
        w.step();
        assert_eq!(w.tokens, [1, 0, 0, 0]);
    }

    #[test]
    fn toll_keeps_tokens_on_the_way() {
        let mut has = [0; 20];
        has[10] = 10_000;
        for (toll, near, far) in [("0", 0..1, 10_000..10_001), ("1", 10_000..10_001, 0..1), ("0.3", 2_800..3_200, 6_800..7_200)] {
            let now = stepped(&format!("flow=chance,must=yes,flow_amount=all,reach=2,toll={toll}"), &has);
            assert!(near.contains(&(now[9] + now[11])) && far.contains(&(now[8] + now[12])), "{toll}: {now:?}");
        }
    }

    #[test]
    fn what_an_agent_sends_to_itself_stays() {
        // Who must send sends to itself if it is the poorest around, or the richest.
        assert_eq!(stepped("flow=poorest,must=yes,flow_self=yes", &[1, 5, 6, 7]), [3, 5, 5, 6]);
        assert_eq!(stepped("flow=richest,flow_self=yes", &[1, 2, 3, 9, 3, 2]), [1, 1, 3, 11, 3, 1]);
        // By chance: one of two neighbours or itself, each as often.
        let (mut stay, mut has) = (0, [0; 20]);
        has[10] = 1;
        for seed in 0..600 { stay += stepped(&format!("flow=chance,must=yes,flow_self=yes,seed={seed}"), &has)[10]; }
        assert!((160..240).contains(&stay), "{stay} of 600");
        // On a longer way too, and then it stays there. One that came to its second place goes on or stays, but not back.
        let mut at = [0; 20];
        for seed in 0..600 { for (a, n) in at.iter_mut().zip(stepped(&format!("flow=chance,must=yes,flow_self=yes,reach=2,seed={seed}"), &has)) { *a += n; } }
        for (k, share) in [(10, 200), (9, 100), (11, 100), (8, 100), (12, 100)] { assert!((share - 40..share + 40).contains(&(at[k] as i32)), "{at:?}"); }
        // A river ends in lakes, and they stay where they are.
        let mut w = ring("flow=river,must=yes,flow_self=yes,ring=4", &[4; 200]);
        w.step();
        let lakes: Vec<usize> = (0..200).filter(|&i| w.way[i] == w.id[i]).collect();
        assert!((25..70).contains(&lakes.len()), "{}", lakes.len());
        for _ in 0..200 { w.step(); }
        w.check().unwrap();
        assert!((0..200).filter(|&i| w.way[i] == w.id[i]).eq(lakes.iter().copied()));
        // They began with four each. The rest runs in circles.
        let held: u32 = lakes.iter().map(|&i| w.tokens[i]).sum();
        assert!(held > 3 * 4 * lakes.len() as u32, "{held} in {} lakes", lakes.len());
    }

    #[test]
    fn what_lies_on_the_ground_runs_and_agents_keep_theirs() {
        for flow in ["river", "chance", "poorest", "poorer", "richest"] {
            let mut w = ring(&format!("order=fd,dead_to=ground,flow={flow},flow_of=ground"), &[30; 30]);
            // Without the start of a step nobody picks up.
            for i in 0..30 { w.tokens[i] -= 10 * (i % 2) as u32; w.ground[i] = 10 * (i % 2) as u32; }
            let was = w.tokens.clone();
            w.play(0, crate::life::order::Phase::Flow);
            assert_eq!(w.tokens, was);
            assert!(w.ground.iter().sum::<u32>() == 150 && (0..30).any(|i| w.ground[i] != 10 * (i % 2) as u32), "{flow}");
        }
    }

    #[test]
    fn veins_widen_with_use_and_take_more() {
        let mut w = ring("flow=river,must=yes,veins=yes", &[1000; 12]);
        for step in 1..6 {
            let was = w.tokens.clone();
            let widths: Vec<Vec<u8>> = w.links.iter().map(|l| l.iter().map(|l| l.width).collect()).collect();
            w.story = Some(vec![]);
            w.step();
            w.check().unwrap();
            assert!(was.iter().all(|&n| n > 0));
            for e in w.story.take().unwrap() { if let Event::Tokens { from, to, n } = e {
                let (i, j) = (w.at[&from], w.at[&to]);
                let k = w.between(i, j).unwrap();
                assert_eq!((n, w.links[i as usize][k].width as u32), (widths[i as usize][k] as u32, step + 1));
            } }
        }
        // Unused ones narrow again, but not below one.
        w.law.must = false;
        w.tokens.fill(1000);
        for _ in 0..9 { w.step(); }
        assert!(w.links.iter().flatten().all(|l| l.width == 1));
    }

    #[test]
    fn a_hub_with_many_leaves_is_no_trouble() {
        let n = 60_000u32;
        let mut w = ring("flow=poorer,must=yes,reach=4,flow_amount=all", &vec![2; n as usize]);
        for i in 0..n { if let Some(k) = w.links[i as usize].iter().position(|l| l.to == (i + 1) % n) { w.cut(i, k); } }
        for i in 1..n { assert!(w.link(i, i, 0)); }
        let start = std::time::Instant::now();
        w.step();
        w.check().unwrap();
        assert!(start.elapsed().as_secs() < 5);
    }
}
