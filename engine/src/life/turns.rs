//! One after another: whoever comes later sees what those before it did. Small worlds, worked out by hand.

use super::number::tests::drawn;
use super::table::*;
use super::world::World;

/// These agents, linked as `links` says. In a step with one phase.
fn world(words: &str, tokens: &[u32], links: &[(u32, u32)]) -> World {
    let words = format!("{words},founders={},tokens={}", tokens.len(), tokens.iter().sum::<u32>().max(tokens.len() as u32));
    let mut w = World::new(Law::read(&words).unwrap_or_else(|e| panic!("{words}: {e}")));
    for i in 0..tokens.len() as u32 { while w.degree(i) > 0 { w.cut(i, 0); } }
    for &(i, j) in links { assert!(w.link(i, i, j)); }
    let sum: u32 = tokens.iter().sum();
    w.reserve = w.tokens.iter().sum::<u32>() as u64 - sum as u64;
    w.tokens = tokens.to_vec();
    w.check().unwrap();
    w
}
fn stepped(mut w: World) -> World { w.step(); w.check().unwrap(); w }
const CHAIN: &[(u32, u32)] = &[(0, 1), (1, 2), (2, 3), (3, 4)];

#[test]
fn a_token_can_run_on_in_the_same_step() {
    let far = |turns: &str| (0..40).map(|seed| {
        let mut w = world(&format!("order=f,flow=river,must=yes,flow_turns={turns},seed={seed}"), &[1, 0, 0, 0, 0], CHAIN);
        for i in 0..5 { w.way[i] = w.id[(i + 1) % 5]; }
        w.way[4] = w.id[3];
        stepped(w).tokens.iter().position(|&n| n == 1).unwrap()
    }).max().unwrap();
    assert_eq!(far("together"), 1);
    assert!(far("chance") > 1);
}

#[test]
fn a_gift_can_be_given_on_in_the_same_step() {
    let gives = |turns: &str| {
        let mut w = world(&format!("order=g,gifts=kin,gift_turns={turns}"), &[5, 1, 0, 9], &[(0, 1), (1, 2), (2, 3), (3, 0)]);
        (w.parents[1][0], w.parents[2][0]) = (w.id[0], w.id[1]);
        stepped(w).tokens
    };
    assert_eq!(gives("together"), [4, 2, 0, 9]);
    assert_eq!(gives("richest"), [4, 1, 1, 9]);
    // The poorest are asked first, when nothing has come yet.
    assert_eq!(gives("poorest"), [4, 2, 0, 9]);
}

#[test]
fn a_loan_can_be_paid_with_what_just_came_back() {
    let pays = |turns: &str| {
        let mut w = world(&format!("order=g,gifts=kin,loan=1,gift_turns={turns}"), &[5, 1, 0, 9], &[(0, 1), (1, 2), (2, 3), (3, 0)]);
        let id = w.id.clone();
        for (by, to, n) in [(0, 1, 4), (1, 2, 5)] { w.debts.push(super::world::Debt { by: id[by], to: id[to], n, due: 0 }); }
        stepped(w).tokens
    };
    assert_eq!(pays("together"), [1, 4, 1, 9]);
    assert_eq!(pays("richest"), [1, 0, 5, 9]);
}

#[test]
fn a_mind_can_go_through_the_world_in_one_step() {
    let minds = |turns: &str| {
        let w = stepped(world(&format!("order=cm,change=richest,living=1,mistakes=0,moves_in=0,keep_home=1,mind_turns={turns}"), &[9, 8, 7, 6, 5], CHAIN));
        let mut all: Vec<u64> = w.mind.iter().map(|m| m.name).collect();
        all.sort_unstable();
        all.dedup();
        all.len()
    };
    // The richest one copies the second one, and the others copy the one before them.
    assert_eq!(minds("together"), 4);
    assert_eq!(minds("richest"), 1);
}

#[test]
fn a_chain_falls_link_by_link() {
    let lives = |turns: &str| stepped(world(&format!("order=d,hangers=leaves,death_turns={turns}"), &[5, 4, 3, 2, 1], CHAIN)).live.len();
    assert_eq!(lives("together"), 3);
    // Each is the end of the chain when its turn comes. The last one has no link left, so it does not hang on.
    assert_eq!(lives("richest"), 1);
}

#[test]
fn a_gap_closes_before_the_next_one_dies() {
    // The two in the middle die. Together they leave one gap. One after another each leaves its own, and the first gap makes a new link to the second one.
    for turns in ["together", "chance"] { for seed in 0..10 {
        let w = stepped(world(&format!("order=d,gap=chain,death_turns={turns},seed={seed}"), &[5, 4, 0, 0, 5], CHAIN));
        assert!(w.live.len() == 3 && w.linked(1, 4) && w.link_count == 2, "{turns}");
    } }
    // Three around a dead one, and one of them dies as well: a chain that is made first may lead over it, and closes again.
    let star = &[(0, 1), (0, 2), (0, 3)];
    for seed in 0..10 { let w = stepped(world(&format!("order=d,gap=heir,death_turns=chance,seed={seed}"), &[0, 0, 5, 6], star)); assert!(w.live.len() == 2 && w.linked(2, 3)); }
}

#[test]
fn nobody_pays_for_a_link_that_is_paid_for() {
    // A ring in which each can pay for one link. If all choose at once some links are paid for twice in the wishes, and others by nobody.
    let ends = |turns: &str| (0..60).map(|seed| {
        let mut w = World::new(Law::read(&format!("order=u,ends=unpaid,needs_shared=0,at_random=yes,upkeep_turns={turns},founders=60,tokens=120,ring=4,seed={seed}")).unwrap());
        w.step().cut
    }).sum::<u32>();
    let (together, turn) = (ends("together"), ends("chance"));
    assert!(turn * 100 < together * 95, "{turn} {together}");
}

#[test]
fn fewer_links_end_where_one_sees_which_are_gone() {
    let cut = |turns: &str| (0..20).map(|seed| World::new(Law::read(&format!("order=d,most_links=4,ring=8,trim_turns={turns},founders=100,tokens=400,seed={seed}")).unwrap()).step().cut).sum::<u32>();
    let together = cut("together");
    for turns in ["chance", "richest", "poorest"] { let n = cut(turns); assert!(n < together && n >= 20 * 200, "{turns}: {n} and not {together}"); }
}

/// Where nothing changes hands it makes no difference when a link is decided: the same tokens lie on it, but for the one that does not divide.
#[test]
fn stakes_are_the_same_part_as_at_once() {
    let mut seen = 0;
    for seed in 0..60 { for split in ["any", "even", "best", "either"] {
        let play = |turns: &str| stepped(World::new(Law::read(&format!("order=c,contest=links,lost_to=back,moves_in=0,split={split},contest_turns={turns},minds=net,founders=60,tokens=1500,ring=4,moved=0.3,seed={seed}")).unwrap()));
        let (a, b) = (play("together"), play("chance"));
        for i in 0..60 { for (x, y) in a.links[i].iter().zip(&b.links[i]) { assert!(x.to == y.to && x.staked.abs_diff(y.staked) <= 2, "{split} {seed}: {} {}", x.staked, y.staked); seen += y.staked; } }
        for i in 0..60 { assert!(b.links[i].iter().map(|l| l.staked).sum::<u32>() <= b.tokens[i]); }
    } }
    assert!(seen > 10_000);
}

/// Each order is played by many worlds and changes some of them.
#[test]
fn every_order_makes_a_difference() {
    let names: Vec<&str> = TABLE.iter().filter(|s| s.name.ends_with("_turns")).map(|s| s.name).collect();
    assert_eq!(names.len(), 10);
    for name in names {
        let (mut other, mut played) = (0, 0);
        for k in 0..400 {
            let law = drawn(k);
            if (find(name).unwrap().idle)(&law).is_some() { continue; }
            let after = |to: &str| { let mut l = law.clone(); l.put(name, to).unwrap(); l.quiet(); let mut w = World::new(l); for _ in 0..6 { if !w.over() { w.step(); } } w.fingerprint() };
            let all: Vec<u64> = ["together", "chance", "richest", "poorest"].into_iter().map(after).collect();
            played += 1;
            other += (all.iter().collect::<std::collections::HashSet<_>>().len() > 1) as u32;
        }
        assert!(played > 20 && other * 8 > played, "{name}: {other} of {played}");
    }
}
