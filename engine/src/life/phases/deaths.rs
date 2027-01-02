//! Who dies, and what closes the gaps.
//!
//! Three rounds: who has nothing, is too old or has bad luck; who only hangs
//! on; and pieces. In each round all who die are chosen first, by what is there
//! at its start. Then all of them go, and then the gaps close, before the next
//! round looks. Nobody dies in a gap that closes, and nobody loses its last
//! token there. So no round leaves behind somebody who should have died in it.
//!
//! Where they die one after another, the first two rounds ask one at a time,
//! and each gap closes before the next one is asked.

use super::births::{among, hub, Said};
use super::in_turn;
use crate::life::mind::{Looks, Own};
use crate::life::story::{Event, Scene};
use crate::life::table::*;
use crate::life::world::{Why, World, NOBODY};

pub fn play(w: &mut World) {
    if w.law.death_turns == Turns::Together {
        let who = first_round(w);
        go(w, who, Scene::Die);
        if w.law.hangers != Hang::Stay { let who = hangers(w); go(w, who, Scene::Hang); }
    } else { one_by_one(w); }
    if w.law.pieces != Pieces::Live { let who = pieces(w); go(w, who, Scene::Break); }
}

fn asks_to_live(w: &World) -> bool { w.law.oldest > 0 && w.law.buys_life == If::Mind || w.law.by_chance > 0.0 && w.law.struck == Struck::Mind }
fn unlucky(w: &World, i: u32) -> bool { w.chance(Why::Die, w.name(i), 0) < w.law.by_chance }
/// Whether bad luck may strike this one, as it stands now.
fn open_to_luck(w: &World, looks: Option<&Looks>, i: u32) -> bool {
    match w.law.struck { Struck::Anybody => true, Struck::Fewest => w.neighbours(i).all(|j| w.degree(j) >= w.degree(i)), Struck::Mind => looks.is_some_and(|l| l.own(i, Own::Live) <= 0.0) }
}
fn too_old(w: &World, i: u32) -> bool { w.law.oldest > 0 && w.step as u32 - w.born[i as usize] > w.law.oldest }

/// Another step costs a token, if it wants that. Nobody pays with its last one.
fn buys_life(w: &mut World, looks: Option<&Looks>, i: u32) -> bool {
    let wants = match w.law.buys_life { If::No => false, If::Yes => true, If::Mind => looks.is_some_and(|l| l.own(i, Own::Live) > 0.0) };
    if !wants || w.spare(i) == 0 { return false; }
    let paid = w.take(i, 1);
    w.owe(paid, w.name(i), w.law.dead_to, NOBODY);
    true
}

/// Who has nothing, and who is struck by a disaster. By place.
fn certain(w: &World) -> Vec<bool> {
    let l = &w.law;
    let mut dies: Vec<bool> = (0..w.id.len()).map(|u| w.id[u] != NOBODY && w.tokens[u] == 0 && w.ground[u] == 0).collect();
    if l.disaster > 0.0 && !w.live.is_empty() && w.chance(Why::Disaster, 0, 0) < l.disaster {
        for i in within(w, w.anybody(w.luck(Why::Disaster, 0, 1)), l.radius) { dies[i as usize] = true; }
    }
    dies
}

/// Who has nothing, who is struck by a disaster, and who dies of age or by chance.
fn first_round(w: &mut World) -> Vec<u32> {
    let looks = asks_to_live(w).then(|| w.look());
    if let Some(l) = &looks { w.heard(l); }
    let mut dies = certain(w);
    let l = w.law.clone();
    if l.by_chance == 0.0 && l.oldest == 0 { return living(w, |i| dies[i as usize]); }
    let mut asked = vec![];
    for i in living(w, |i| !dies[i as usize]) {
        if unlucky(w, i) && open_to_luck(w, looks.as_ref(), i) || too_old(w, i) && !buys_life(w, looks.as_ref(), i) { asked.push(i); }
    }
    if l.gap == Gap::Clean { asked = without_trace(w, &dies, asked); }
    for i in asked { dies[i as usize] = true; }
    living(w, |i| dies[i as usize])
}

/// Those who may die are asked one after another, and then those who hang on. Minds speak once, before the first one goes.
fn one_by_one(w: &mut World) {
    let will = w.law.gap == Gap::Mind || w.law.to_liked();
    let looks = (asks_to_live(w) || will).then(|| w.look());
    if let Some(l) = looks.as_ref().filter(|_| asks_to_live(w)) { w.heard(l); }
    let said = Said::new(w, looks, will);
    let certain = certain(w);
    for i in in_turn(w, living(w, |i| certain[i as usize] || unlucky(w, i) || too_old(w, i)), w.law.death_turns) {
        let struck = unlucky(w, i) && open_to_luck(w, said.looks(), i);
        let lives = !certain[i as usize] && (!struck && (!too_old(w, i) || buys_life(w, said.looks(), i)) || w.law.gap == Gap::Clean && !clean(w, i));
        if !lives { leave(w, &said, i); }
    }
    w.scene(Scene::DieInTurn);
    if w.law.hangers == Hang::Stay { return; }
    for i in in_turn(w, w.live.clone(), w.law.death_turns) { if hangs(w, i) { leave(w, &said, i); } }
    w.scene(Scene::HangInTurn);
}

/// One agent dies, and its gap closes.
fn leave(w: &mut World, said: &Said, i: u32) {
    w.tell(Event::Turn);
    w.last_word(i, said);
    let near = if w.law.gap == Gap::Open { vec![] } else { around(w, &[i], w.neighbours(i).collect()) };
    w.bury(i);
    if near.len() > 1 { let heir = heir(w, &near); close(w, &near, heir); }
}

fn living(w: &World, fits: impl Fn(u32) -> bool) -> Vec<u32> { w.live.iter().copied().filter(|&i| fits(i)).collect() }

fn within(w: &World, center: u32, radius: u32) -> Vec<u32> {
    let mut seen = vec![false; w.id.len()];
    seen[center as usize] = true;
    let (mut all, mut from) = (vec![center], 0);
    for _ in 0..radius {
        let end = all.len();
        for a in from..end { for j in w.neighbours(all[a]) { if !std::mem::replace(&mut seen[j as usize], true) { all.push(j); } } }
        if end == all.len() { break; }
        from = end;
    }
    all
}

/// Whether the gap of this one can close without a trace.
fn clean(w: &World, i: u32) -> bool {
    let gap = Around::new(w, w.neighbours(i).collect(), Some(i));
    gap.who.is_empty() || gap.hangs_together() && gap.silent(w).into_iter().enumerate().any(|(k, silent)| silent && gap.able(w, k, Some(i)))
}

/// Of those who would die of age or by chance, those whose gap closes without a trace: the neighbours hang together
/// without it, and one of them can take over and bring no strangers together.
///
/// Two gaps side by side could spoil each other. So of all within two links of each other only the one with the lowest
/// ticket dies, and nobody where somebody dies for certain. Then no two of the dead share a neighbour.
/// The others are asked again when the phase comes next.
fn without_trace(w: &World, certain: &[bool], asked: Vec<u32>) -> Vec<u32> {
    let mut asked: Vec<u32> = asked.into_iter().filter(|&i| clean(w, i)).collect();
    let mut ticket = vec![u64::MAX; w.id.len()];
    for &i in &w.live { if certain[i as usize] { ticket[i as usize] = 0; } }
    for &i in &asked { ticket[i as usize] = w.luck(Why::Die, w.name(i), 2); }
    let lowest = |of: &[u64], i: u32| w.neighbours(i).map(|j| of[j as usize]).fold(of[i as usize], u64::min);
    let mut beside = vec![u64::MAX; w.id.len()];
    for &i in &w.live { beside[i as usize] = lowest(&ticket, i); }
    asked.retain(|&i| lowest(&beside, i) == ticket[i as usize]);
    asked
}

/// The poorer one goes first.
fn rank(w: &World, i: u32) -> (u32, u64, u64) { (w.tokens[i as usize], w.luck(Why::Die, w.name(i), 1), w.name(i)) }

/// Whether it has only one link, or only stands between two strangers and is poorer than both.
fn hangs(w: &World, i: u32) -> bool {
    match w.links[i as usize][..] {
        [_] => true,
        [a, b] => w.law.hangers == Hang::Passages && rank(w, i) < rank(w, a.to).min(rank(w, b.to)) && !w.linked(a.to, b.to),
        _ => false,
    }
}

/// Who only hangs on. Of two who hang on each other only the poorer one goes, else a pair would vanish as a whole, and so would a ring.
fn hangers(w: &World) -> Vec<u32> { living(w, |i| hangs(w, i) && !w.neighbours(i).any(|j| hangs(w, j) && rank(w, j) < rank(w, i))) }

/// Everybody in a piece that is too small, or not the largest.
fn pieces(w: &World) -> Vec<u32> {
    let all = groups(w, w.live.clone(), |_| true);
    if w.law.pieces == Pieces::Small { return all.into_iter().filter(|p| p.len() <= w.law.small as usize).flatten().collect(); }
    // Of two as large, luck picks one.
    let largest = (0..all.len()).max_by_key(|&k| (all[k].len(), w.luck(Why::Die, first_name(w, &all[k]), 3)));
    all.into_iter().enumerate().filter(|(k, _)| Some(*k) != largest).flat_map(|(_, p)| p).collect()
}
fn first_name(w: &World, who: &[u32]) -> u64 { who.iter().map(|&i| w.name(i)).min().unwrap_or(NOBODY) }

/// Those of `who` who are linked with each other, over others who fit, stand in one group.
fn groups(w: &World, who: Vec<u32>, fits: impl Fn(u32) -> bool) -> Vec<Vec<u32>> {
    let mut seen = vec![false; w.id.len()];
    let mut all = vec![];
    for i in who {
        if std::mem::replace(&mut seen[i as usize], true) { continue; }
        let (mut group, mut at) = (vec![i], 0);
        while at < group.len() {
            for j in w.neighbours(group[at]) { if fits(j) && !std::mem::replace(&mut seen[j as usize], true) { group.push(j); } }
            at += 1;
        }
        all.push(group);
    }
    all
}

/// All these die at once. Those who were linked leave one gap together.
fn go(w: &mut World, mut who: Vec<u32>, scene: Scene) {
    if who.is_empty() { return w.scene(scene); }
    w.last_words(&who);
    let mut gaps: Vec<(u64, Vec<u32>)> = vec![];
    if w.law.gap != Gap::Open {
        let mut dies = vec![false; w.id.len()];
        for &i in &who { dies[i as usize] = true; }
        for dead in groups(w, who.clone(), |j| dies[j as usize]) {
            let near = around(w, &dead, dead.iter().flat_map(|&i| w.neighbours(i)).filter(|&j| !dies[j as usize]).collect());
            if near.len() > 1 { gaps.push((w.luck(Why::Gap, first_name(w, &dead), NOBODY), near)); }
        }
        // Two gaps may want the same room.
        gaps.sort_unstable();
    }
    who.sort_unstable_by_key(|&i| w.name(i));
    for i in who { w.bury(i); }
    w.scene(scene);
    // All heirs are found before the first link is made.
    let heirs: Vec<Option<u32>> = gaps.iter().map(|(_, near)| heir(w, near)).collect();
    for ((_, near), heir) in gaps.iter().zip(heirs) { close(w, near, heir); }
    w.scene(Scene::Close);
}

/// Who closes the gap that some dead leave together, in an order by luck or as they liked them. `near`: their neighbours who live.
fn around(w: &World, dead: &[u32], mut near: Vec<u32>) -> Vec<u32> {
    near.sort_unstable();
    near.dedup();
    let name = first_name(w, dead);
    near.sort_by_cached_key(|&j| w.luck(Why::Gap, name, w.name(j)));
    // Those whom any of the dead liked more come first.
    if w.law.gap == Gap::Mind {
        let most = |j: u32| dead.iter().map(|&i| w.liked(w.name(i), j)).fold(f64::NEG_INFINITY, f64::max);
        near.sort_by(|&a, &b| most(b).total_cmp(&most(a)));
    }
    if w.law.gap == Gap::Hands { one_of_each(w, near) } else { near }
}

/// Who of them takes over all links, if one does.
fn heir(w: &World, near: &[u32]) -> Option<u32> {
    match w.law.gap {
        Gap::Open | Gap::Hands | Gap::Chain => None,
        Gap::Mind => near.first().copied(),
        // Of two as good, the first one by luck.
        Gap::Heir => near.iter().rev().copied().max_by_key(|&j| w.tokens[j as usize]),
        Gap::Clean => {
            let gap = Around::new(w, near.to_vec(), None);
            let silent = gap.silent(w);
            // How many links it needs, and how many it has then.
            let costs = |k: usize| near.len() - gap.links[k].len() + match w.law.heir { Heir::Nearest => 0, Heir::Fewest => w.degree(near[k]) };
            (0..near.len()).min_by_key(|&k| (!(silent[k] && gap.able(w, k, None)), costs(k), k)).map(|k| near[k])
        }
    }
}

fn close(w: &mut World, near: &[u32], heir: Option<u32>) {
    if let Some(heir) = heir { for &j in near { w.mend(heir, heir, j); } return; }
    // Each is linked with the next one and pays for that. If it cannot, the next one may. The last link makes a ring of the chain.
    for (k, &a) in near.iter().enumerate().take(near.len() - (w.law.gap == Gap::Chain) as usize) {
        let b = near[(k + 1) % near.len()];
        if !w.mend(a, a, b) { w.mend(b, a, b); }
    }
}

/// Of each group that hangs together around a gap the one with the fewest links. The order stays.
fn one_of_each(w: &World, near: Vec<u32>) -> Vec<u32> {
    let around = Around::new(w, near, None);
    let mut seen = vec![false; around.who.len()];
    (0..around.who.len()).filter_map(|k| around.group(k, &mut seen).into_iter().map(|m| around.who[m as usize]).min_by_key(|&j| (w.degree(j), w.name(j)))).collect()
}

/// Agents around a gap, and whom they know.
struct Around {
    who: Vec<u32>,
    /// The links among them, as places in the list.
    links: Vec<Vec<u32>>,
    /// Others, each with the one of the list it is linked with. The links of the hub are left out.
    others: Vec<(u32, u32)>,
}

impl Around {
    /// `gone`: who stands in the gap still, and does not count.
    fn new(w: &World, who: Vec<u32>, gone: Option<u32>) -> Around {
        let mut others = vec![];
        let mut links = among(w, &who, |j, k| if Some(j) != gone { others.push((j, k)); });
        for l in &mut links { l.sort_unstable(); }
        others.sort_unstable();
        Around { who, links, others }
    }
    fn hangs_together(&self) -> bool { self.group(0, &mut vec![false; self.who.len()]).len() == self.who.len() }
    /// All who hang together with one of them, without the gap. Nobody if it was seen before.
    fn group(&self, first: usize, seen: &mut [bool]) -> Vec<u32> {
        if std::mem::replace(&mut seen[first], true) { return vec![]; }
        let (mut all, mut at) = (vec![first as u32], 0);
        while at < all.len() {
            for &j in &self.links[all[at] as usize] { if !std::mem::replace(&mut seen[j as usize], true) { all.push(j); } }
            at += 1;
        }
        all
    }
    /// Whether one of them has the tokens and the room for all links it would need. Else the gap would stay open in part.
    /// When somebody goes, what its links held comes back.
    fn able(&self, w: &World, k: usize, gone: Option<u32>) -> bool {
        let (l, i) = (&w.law, self.who[k]);
        let back = gone.and_then(|g| w.between(i, g)).map(|at| w.links[i as usize][at].held as u64);
        let new = self.who.len() - 1 - self.links[k].len();
        let links = w.degree(i) - back.is_some() as usize + new;
        let (has, price) = (w.tokens[i as usize] as u64 + back.unwrap_or(0), l.price as u64 * new as u64);
        new == 0 || (price == 0 || has > price) && (l.most_links == 0 || links <= l.most_links as usize) && (l.room == Room::Free || !l.crowded.ends() || links as u64 + price <= has)
    }
    /// Who of them could take over and bring no strangers together: whoever around the gap shares a friend elsewhere
    /// with it is linked with it already. Else a triangle would close that was open before.
    fn silent(&self, w: &World) -> Vec<bool> {
        let hub = hub(w, &self.who);
        let mut silent = vec![true; self.who.len()];
        for friends in self.others.chunk_by(|a, b| a.0 == b.0) {
            let mut near: Vec<u32> = friends.iter().map(|f| f.1).collect();
            if let Some(h) = hub.filter(|&h| w.linked(friends[0].0, self.who[h])) { near.push(h as u32); }
            for &k in &near {
                let knows = &self.links[k as usize];
                if silent[k as usize] && (near.len() > knows.len() + 1 || near.iter().any(|m| *m != k && knows.binary_search(m).is_err())) { silent[k as usize] = false; }
            }
        }
        silent
    }
}

#[cfg(test)]
mod tests {
    use super::super::births::tests::{built, near, sphere, OCTAHEDRON};
    use super::*;

    fn ring(n: u32) -> Vec<(u32, u32)> { (0..n).map(|k| (k, (k + 1) % n)).collect() }

    #[test]
    fn who_cannot_pay_leaves_a_trace() {
        // In the middle of a ring of four. Whoever takes over needs one new link.
        let links = [(0, 1), (0, 2), (0, 3), (0, 4), (1, 2), (2, 3), (3, 4), (4, 1)];
        let left = |tokens: u32, words: &str| { let mut w = built(&format!("order=d,gap=clean,by_chance=1,{words}"), &[9, tokens, tokens, tokens, tokens], &links); w.step(); w.live.contains(&0) as usize };
        let stays = |tokens, words: &str| (0..20).map(|seed| left(tokens, &format!("{words},seed={seed}"))).sum::<usize>();
        // The others may die too, if their gaps close. Who stands in the middle stays at times only for that.
        assert!(stays(9, "price=3") < 20 && stays(9, "price=0") < 20 && stays(9, "most_links=2") == 20);
        assert_eq!(stays(3, "price=3"), 20);
    }

    #[test]
    fn luck_strikes_the_fewest_and_the_fewest_take_over() {
        // A star with one more link: the one in the middle has the most links, 1 and 2 have two, and the others one.
        let links = [(0, 1), (0, 2), (0, 3), (0, 4), (1, 2)];
        for turns in ["together", "chance", "richest", "poorest"] { for seed in 0..10 {
            let mut w = built(&format!("order=d,gap=open,by_chance=1,struck=fewest,death_turns={turns},seed={seed}"), &[9; 5], &links);
            w.step();
            // At once, who stands in a tie dies with the other. In turn, the others go on until nobody has a neighbour with fewer.
            if turns == "together" { assert_eq!(w.live, [0]); } else { assert!(!w.live.contains(&3) && !w.live.contains(&4)); }
        } }
        // 0 dies in the middle of a ring of five. Everybody there needs two new links, and 4 has the fewest.
        let mut links: Vec<(u32, u32)> = (1..6).flat_map(|k| [(0, k), (k, k % 5 + 1)]).collect();
        links.extend([(1, 6), (2, 7), (3, 8), (5, 9), (6, 7), (7, 8), (8, 9), (9, 6)]);
        let heirs = |heir: &str| (0..30).map(|seed| {
            let mut w = built(&format!("order=d,gap=clean,heir={heir},seed={seed}"), &[0, 9, 9, 9, 9, 9, 9, 9, 9, 9], &links);
            w.step();
            (1..6).find(|&i| (1..6).all(|j| j == i || w.linked(i, j))).unwrap()
        }).collect::<std::collections::BTreeSet<u32>>();
        assert_eq!(heirs("fewest").into_iter().collect::<Vec<_>>(), [4]);
        assert!(heirs("nearest").len() > 2);
    }

    #[test]
    fn linked_dead_leave_one_gap() {
        // 0, 1 and 2 stand in a row and die. Around them stand 3 to 7, who do not know each other.
        let links = [(0, 1), (1, 2), (0, 3), (0, 4), (1, 5), (2, 6), (2, 7), (2, 3)];
        for seed in 0..20 {
            let after = |gap: &str| { let mut w = built(&format!("order=d,gap={gap},seed={seed}"), &[0, 0, 0, 2, 3, 9, 4, 5], &links); w.step(); assert_eq!(w.live.len(), 5); w.check().unwrap(); w };
            assert_eq!(after("open").link_count, 0);
            let w = after("hands");
            assert!(w.link_count == 5 && w.live.iter().all(|&i| w.degree(i) == 2));
            let w = after("chain");
            assert!(w.link_count == 4 && w.live.iter().filter(|&&i| w.degree(i) == 1).count() == 2);
            let w = after("heir");
            assert_eq!((w.link_count, near(&w, 5)), (4, vec![3, 4, 6, 7]));
            // Who has nothing dies in any case, also if that leaves a trace.
            assert_eq!(after("clean").link_count, 4);
        }
    }

    #[test]
    fn gap_links_are_paid_and_need_room() {
        let star: Vec<(u32, u32)> = (1..6).map(|j| (0, j)).collect();
        let mut w = built("order=d,gap=heir,price=2,price_to=reserve", &[0, 1, 1, 1, 1, 6], &star);
        w.step();
        // The heir has six tokens. It can pay twice and keep one.
        assert_eq!((w.degree(5), w.tokens[5], w.reserve), (2, 2, 4));
        let mut w = built("order=d,gap=heir,most_links=3", &[0, 1, 1, 1, 1, 6], &star);
        w.step();
        assert_eq!(w.degree(5), 3);
        let mut w = built("order=d,gap=hands,price=1", &[0, 1, 1, 1, 1, 6], &star);
        w.step();
        // Only one of them can pay, and it pays for both of its links.
        assert_eq!((w.link_count, w.degree(5), w.tokens[5]), (2, 2, 4));
    }

    #[test]
    fn a_surface_stays_whole_while_agents_die_without_a_trace() {
        let mut dead = 0;
        for seed in 0..12 {
            let mut w = built(&format!("order=bd,births=can,offered=border,dowry=half,birth_turns=chance,gap=clean,by_chance={},oldest={},seed={seed}", ["0.1", "0.03", "0"][seed % 3], ["0", "50", "6"][seed % 3]), &[100; 6], &OCTAHEDRON);
            for _ in 0..40 { dead += w.step().deaths; assert!(sphere(&w), "{} agents at step {}", w.live.len(), w.step); }
        }
        assert!(dead > 5000, "{dead}");
        // On a ring the neighbours do not hang together, so nobody dies by chance.
        let mut w = built("order=d,gap=clean,by_chance=1", &[1; 9], &ring(9));
        assert_eq!(w.step().deaths, 0);
        // In a crowd where all know all, one goes at a time.
        let mut w = built("order=d,gap=clean,by_chance=1", &[1; 4], &[(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)]);
        assert_eq!(w.step().deaths, 1);
    }

    #[test]
    fn age_and_chance() {
        let mut w = built("order=d,oldest=3", &[5; 8], &ring(8));
        for _ in 0..4 { assert_eq!(w.step().deaths, 0); }
        assert_eq!(w.step().deaths, 8);
        // Who has three tokens can pay for two steps more.
        let mut w = built("order=d,oldest=3,buys_life=yes,dead_to=reserve", &[3; 8], &ring(8));
        for _ in 0..6 { assert_eq!(w.step().deaths, 0); }
        assert_eq!(w.reserve, 16);
        assert_eq!(w.step().deaths, 8);
        let mut w = built("order=d,by_chance=0.2", &[1; 1000], &ring(1000));
        assert!((150..250).contains(&w.step().deaths));
        // What lies at its place keeps an agent alive.
        let mut w = built("order=d,dead_to=ground", &[1, 1, 1], &ring(3));
        w.tokens = vec![0, 0, 1];
        w.ground = vec![2, 0, 0];
        assert_eq!(w.step().deaths, 1);
    }

    #[test]
    fn who_only_hangs_on() {
        // Two who only have each other: one stays. A star keeps its centre.
        let mut w = built("order=d,hangers=leaves", &[1; 7], &[(0, 1), (2, 3), (2, 4), (2, 5), (2, 6)]);
        assert_eq!(w.step().deaths, 5);
        assert_eq!((w.live.len(), w.id[2] != NOBODY), (2, true));
        // In a triangle everybody has two neighbours who know each other.
        let mut w = built("order=d,hangers=passages", &[1; 3], &ring(3));
        assert_eq!(w.step().deaths, 0);
        // A ring grows shorter and never vanishes at once.
        let mut w = built("order=d,hangers=passages,gap=hands", &[1; 60], &ring(60));
        let gone = w.step().deaths;
        assert!((10..=30).contains(&gone));
        assert!(w.link_count == w.live.len() && w.live.iter().all(|&i| w.degree(i) == 2));
        for _ in 0..30 { w.step(); }
        assert_eq!((w.live.len(), w.link_count), (3, 3));
    }

    #[test]
    fn pieces_and_disasters() {
        // Pieces of 3, 4 and 6.
        let links: Vec<(u32, u32)> = [(0, 3), (3, 4), (7, 6)].iter().flat_map(|&(from, n)| (0..n).map(move |k| (from + k, from + (k + 1) % n))).collect();
        let left = |words: &str| { let mut w = built(&format!("order=d,{words}"), &[1; 13], &links); w.step(); w.live.len() };
        assert_eq!((left("pieces=live"), left("pieces=small,small=2"), left("pieces=small,small=4"), left("pieces=largest")), (13, 13, 6, 6));
        // Of two as large one lives.
        let mut w = built("order=d,pieces=largest", &[1; 6], &[(0, 1), (1, 2), (3, 4), (4, 5)]);
        w.step();
        assert_eq!(w.live.len(), 3);
        // A passage dies first, and what breaks off by that is judged after it.
        let mut w = built("order=d,hangers=passages,pieces=largest", &[1; 8], &[(0, 1), (1, 2), (0, 2), (2, 3), (3, 4), (4, 5), (5, 6), (4, 6), (4, 7), (5, 7)]);
        w.step();
        assert_eq!((w.live.len(), w.find(w.id[5]).is_some()), (4, true));
        for radius in 0..4 {
            let mut w = built(&format!("order=d,disaster=1,radius={radius}"), &[1; 20], &ring(20));
            assert_eq!(w.step().deaths, 1 + 2 * radius);
        }
    }
}
