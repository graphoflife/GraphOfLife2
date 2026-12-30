//! Small worlds with stakes and answers set by hand: each rule does what its text in the table says.

use super::decide::{Claim, Judge};
use super::stakes::{Stakes, Wishes};

/// What `Wishes` make of these three.
fn put(w: &World, home: impl Fn(u32) -> f64, away: impl Fn(u32, usize) -> f64, spreads: impl Fn(u32) -> bool) -> Stakes { Wishes { home, away, spreads }.put(w) }
use super::*;
use crate::rng::mix2;

fn law(words: &str) -> Law { Law::read(&format!("Oc,{words}")).unwrap() }

/// A star: agent 0 is linked with all others, who have no other links. `tokens` says what each has.
fn star(words: &str, tokens: &[u32]) -> World {
    let mut w = World::new(law(&format!("{words},founders={},tokens=1000000", tokens.len())));
    for i in 0..tokens.len() as u32 { while w.degree(i) > 0 { w.cut(i, 0); } }
    w.tokens.fill(1000);
    for i in 1..tokens.len() as u32 { assert!(w.link(0, 0, i)); }
    w.tokens.copy_from_slice(tokens);
    w.settle();
    w
}

/// Stakes in a star at the middle: the first is that of the middle itself. The rest of everybody lies at home.
fn at_the_middle(w: &World, n: &[u32]) -> Stakes {
    let mut s = Stakes::none(w);
    s.home.copy_from_slice(&w.tokens);
    s.home[0] = n[0];
    for i in 1..n.len() { s.lay(w, i as u32, 0, n[i]); s.home[i] -= n[i]; }
    s
}

fn judged(words: &str, n: &[u32], joins: &[usize], sides: &[u64], luck: u64) -> (Option<usize>, Vec<bool>) {
    let claims: Vec<Claim> = n.iter().enumerate().map(|(k, &n)| Claim { who: k as u32, n, joins: joins.contains(&k) }).collect();
    let mut j = Judge::default();
    let name = |i: u32| i as u64 + 1;
    if !sides.is_empty() { j.part(&claims, sides.iter().copied().zip(0..).collect(), name); }
    let won = j.decide(&law(words), &claims, name, |x| mix2(luck, x));
    (won, j.won)
}
/// How often each wins out of 4,000 times.
fn often(words: &str, n: &[u32], sides: &[u64]) -> Vec<f64> {
    let mut wins = vec![0.0; n.len()];
    for luck in 0..4000 { wins[judged(words, n, &[], sides, luck).0.unwrap()] += 1.0 / 4000.0; }
    wins
}
fn near(a: &[f64], b: &[f64]) { assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.03), "{a:?} is not near {b:?}"); }

#[test]
fn the_largest_stake_wins_a_place_and_chance_between_equals() {
    assert_eq!(judged("", &[2, 5, 3], &[], &[], 1).0, Some(1));
    assert_eq!(judged("", &[0, 0, 1], &[], &[], 1).0, Some(2));
    assert_eq!(judged("", &[0, 0, 0], &[], &[], 1).0, None);
    near(&often("", &[4, 4, 1, 4], &[]), &[0.333, 0.333, 0.0, 0.333]);
}

#[test]
fn a_token_at_home_counts_as_the_law_says() {
    assert_eq!(judged("home_weight=1.5", &[4, 5], &[], &[], 1).0, Some(0));
    assert_eq!(judged("home_weight=0.5", &[9, 5], &[], &[], 1).0, Some(1));
    near(&often("home_weight=1.5", &[2, 3], &[]), &[0.5, 0.5]);
    near(&often("winner=lottery,home_weight=2", &[1, 2, 4], &[]), &[0.25, 0.25, 0.5]);
}

#[test]
fn a_lottery_goes_by_the_stakes() { near(&often("winner=lottery", &[1, 0, 3, 4], &[]), &[0.125, 0.0, 0.375, 0.5]); }

#[test]
fn the_smaller_ones_win_together() {
    let won = |words, joins: &[usize]| judged(words, &[1, 6, 3, 4], joins, &[], 1);
    // 3 and 4 are more than 6, and the larger one of them wins. Both stakes won.
    assert_eq!(won("union=tokens", &[2, 3]), (Some(3), vec![false, false, true, true]));
    assert_eq!(won("union=tokens", &[3]).0, Some(1));
    assert_eq!(won("union=no", &[2, 3]).0, Some(1));
    // As many is not more, and the largest one cannot join against itself.
    assert_eq!(judged("union=tokens", &[0, 7, 3, 4], &[2, 3], &[], 1).0, Some(1));
    assert_eq!(judged("union=tokens", &[0, 7, 3, 4], &[1, 3], &[], 1).0, Some(1));
    // Two heads are enough whatever they staked, one is not.
    assert_eq!(judged("union=heads", &[1, 90, 1, 2], &[2, 3], &[], 1).0, Some(3));
    assert_eq!(judged("union=heads", &[1, 90, 1, 2], &[3], &[], 1).0, Some(1));
}

#[test]
fn stakes_of_one_side_count_together() {
    // 2 and 3 share a mind. The larger one of them wins.
    assert_eq!(judged("side=same_mind", &[4, 5, 3, 4], &[], &[7, 8, 9, 9], 1), (Some(3), vec![false, false, true, true]));
    // The one who lives there keeps its place with the help of its side, even with nothing at home.
    assert_eq!(judged("side=same_mind", &[0, 5, 3, 4], &[], &[7, 8, 7, 7], 1).0, Some(0));
    // Nobody joins against its own side.
    assert_eq!(judged("side=same_mind,union=tokens", &[0, 5, 3, 4], &[2, 3], &[7, 8, 8, 9], 1).0, Some(1));
    // A side wins as often as it has tokens, and two sides as large win alike, however many they are.
    near(&often("side=same_mind,winner=lottery", &[1, 2, 3, 4], &[1, 2, 2, 3]), &[0.1, 0.0, 0.5, 0.4]);
    near(&often("side=same_mind", &[0, 4, 1, 3], &[1, 2, 3, 3]), &[0.0, 0.5, 0.0, 0.5]);
}

#[test]
fn relatives_of_relatives_are_on_one_side() {
    let claims: Vec<Claim> = (0..5).map(|who| Claim { who, n: 1, joins: false }).collect();
    // Names 11 to 15. 12 is a child of 11, 13 a child of 12, 14 and 15 have one parent who is not here.
    let parents = [[0, 0], [11, 0], [12, 0], [40, 0], [41, 40]];
    let keys = parents.iter().enumerate().flat_map(|(k, p)| [(k as u64 + 11, k), (p[0], k), (p[1], k)]).collect();
    let mut j = Judge::default();
    j.part(&claims, keys, |i| i as u64 + 11);
    assert_eq!(j.sides, [0, 0, 0, 3, 3]);
}

/// Agent 2 takes the middle of a star with 4 against 3 and 2.
fn conquered(words: &str) -> World {
    let mut w = star(words, &[5, 6, 7]);
    let s = at_the_middle(&w, &[3, 2, 4]);
    // The other two tokens of the middle were staked at 1, where they lose against 4.
    let mut s = s;
    s.lay(&w, 0, 0, 2);
    places::settle(&mut w, &s, |_, _| false, |_, _| false);
    w
}

#[test]
fn a_place_goes_on_with_the_stakes_that_won_and_with_the_mind_of_the_winner() {
    let w = conquered("lost_to=winner,mistakes=0");
    assert_eq!(w.tokens, [9, 6, 3]);
    assert_eq!(w.mind[0].name, w.mind[2].name);
    assert_ne!(w.mind[1].name, w.mind[2].name);
    assert_eq!((w.taker[0], w.taker[1], w.counts.conquests), (w.id[2], w.id[1], 1));
    // What lies on the links: 1 staked something at the middle, 2 staked most there.
    let end = |i: usize| (w.links[i][0].staked, w.links[i][0].did);
    assert_eq!((end(1), end(2), end(0)), ((2, 2), (4, 3), (2, 2)));
    assert_eq!((w.links[0][1].staked, w.links[0][1].did), (0, 1));
}

#[test]
fn who_helps_a_neighbour_counts_for_it() {
    // At home lie 5, 1 stakes 3 there and 2 stakes 7. Alone 2 wins. If it helps, the one who lives there stays.
    for helps in [false, true] {
        let mut w = star("side=mind,lost_to=winner,mistakes=0", &[5, 6, 8]);
        let was = w.mind[0].name;
        let s = at_the_middle(&w, &[5, 3, 7]);
        places::settle(&mut w, &s, |_, _| false, |i, _| helps && i == 2);
        assert_eq!(w.mind[0].name == was, helps);
        assert_eq!(w.taker[0], if helps { w.id[0] } else { w.id[2] });
    }
}

#[test]
fn lost_stakes_go_where_the_law_says() {
    // Who lost gets everything back, and still another mind lives in the middle now.
    let w = conquered("lost_to=back,mistakes=0");
    assert_eq!((&w.tokens[..], w.mind[0].name == w.mind[2].name), (&[9, 6, 3][..], true));
    let mut w = conquered("lost_to=ground");
    w.settle();
    assert_eq!((&w.tokens[..], &w.ground[..]), (&[4, 4, 3][..], &[5, 2, 0][..]));
    // 5 fall at the middle, for 1 and 2; and 2 fall at 1, whose only neighbour is the middle.
    let mut w = conquered("lost_to=neighbours");
    w.settle();
    assert_eq!((w.tokens[0], w.tokens[1] + w.tokens[2]), (6, 12));
    let mut w = conquered("lost_to=reserve");
    w.settle();
    assert_eq!((&w.tokens[..], w.reserve), (&[4, 4, 3][..], 7));
}

#[test]
fn minds_move_in_as_often_as_the_law_says() {
    let w = conquered("moves_in=0");
    assert_eq!((w.mind[0].name != w.mind[2].name, w.taker[0], w.tokens[0]), (true, w.id[2], 9));
}

#[test]
fn on_a_link_the_smaller_stake_is_lost() {
    let run = |words: &str| {
        let mut w = star(&format!("contest=links,mistakes=0,{words}"), &[10, 10, 10, 10]);
        let mut s = Stakes::none(&w);
        for (k, (mine, theirs)) in [(2, 5), (4, 1), (3, 3)].into_iter().enumerate() { s.lay(&w, 0, k, mine); s.lay(&w, k as u32 + 1, 0, theirs); }
        links(&mut w, &s);
        w.settle();
        w
    };
    let w = run("lost_to=winner");
    assert_eq!(w.tokens, [9, 12, 9, 10]);
    assert_eq!((w.taker[0], w.taker[2], w.taker[3]), (w.id[1], w.id[0], w.id[3]));
    assert_eq!(w.mind[0].name, mix_free(1));
    assert_eq!(run("lost_to=back").tokens, [10; 4]);
    let w = run("lost_to=ground");
    assert_eq!((&w.tokens[..], &w.ground[..]), (&[8, 10, 9, 10][..], &[2, 0, 1, 0][..]));
    // A lottery takes one of two equal stakes too.
    let w = run("lost_to=winner,winner=lottery");
    assert_ne!(w.tokens[3], 10);
    /// The mind that founder `k` was born with.
    fn mix_free(k: usize) -> u64 { World::new(law("contest=links,mistakes=0,lost_to=winner,founders=4,tokens=100")).mind[k].name }
}

#[test]
fn both_ends_of_a_link_agree_on_a_lottery() {
    let mut wins = 0;
    for k in 0..4000 {
        let u = unit(mix2(9, k));
        assert_ne!(loses(true, 3, 1, true, || u), loses(true, 1, 3, false, || u));
        assert_ne!(loses(true, 3, 1, false, || u), loses(true, 1, 3, true, || u));
        wins += !loses(true, 3, 1, false, || u) as u32;
    }
    assert!((2900..3100).contains(&wins), "{wins}");
    assert!(!loses(false, 2, 2, true, || 0.0) && !loses(false, 2, 2, false, || 0.0));
}

#[test]
fn who_loses_more_than_it_has_pays_some_by_luck() {
    let mut w = star("contest=moves,lost_to=winner", &[2, 5, 5, 5]);
    let had = w.tokens.clone();
    // Paper beats rock: find the move that beats move 0.
    let beats = (0..3).find(|&m| games::all()[8].beats[m][0] > 0).unwrap() as f64;
    moves(&mut w, &had, |i, _| if i == 0 { 0.0 } else { beats });
    assert_eq!((w.tokens[0], w.tokens[1..].iter().sum::<u32>()), (0, 17));
    assert!(w.tokens[1..].iter().all(|&n| n <= 6));
    // It takes the mind of one it paid.
    let by = w.find(w.taker[0]).unwrap() as usize;
    assert_eq!(w.tokens[by], 6);
    assert_eq!((w.links[0][0].did, w.links[1][0].did), (1, beats as u8 + 1));
}

#[test]
fn tokens_are_split_as_the_mind_says() {
    let away = |i: u32, k: usize| if i > 0 { -1.0 } else { [3.0, 1.0, -2.0][k] };
    let split = |words: &str, n: u32, home: f64| { let w = star(words, &[n, 4, 4, 4]); let s = put(&w, |_| home, away, |_| true); assert_eq!(s.on[s.from[1] as usize], s.out[s.from[0] as usize]); (s.home[0], s.out[s.from[0] as usize..][..3].to_vec(), s.home[1]) };
    assert_eq!(split("", 12, 2.0), (4, vec![6, 2, 0], 4));
    assert_eq!(split("split=even", 12, 2.0), (4, vec![4, 4, 0], 4));
    assert_eq!(split("split=even", 12, -1.0), (0, vec![6, 6, 0], 4));
    // Only what it likes most counts. The neighbours like nothing and stay at home.
    assert_eq!(split("split=best", 12, 2.0), (0, vec![12, 0, 0], 4));
    assert_eq!(split("split=best", 12, 3.0), (6, vec![6, 0, 0], 4));
    assert_eq!(split("split=best", 12, -1.0), (0, vec![12, 0, 0], 4));
    // A half stays at home, and the rest is dealt out.
    // The neighbours like nothing, so they deal their other half out evenly.
    assert_eq!(split("keep_home=0.5", 16, -1.0), (8, vec![6, 2, 0], 3));
    // Three tokens are bound by three links. They lie at home, but are no stake.
    assert_eq!(split("room=bound", 15, 2.0), (4, vec![6, 2, 0], 3));
    // On links a yes or no knows no home, and as the mind likes it is the weight of keeping.
    assert_eq!(split("contest=links,split=even", 12, 2.0).1, [6, 6, 0]);
    assert_eq!(split("contest=links", 12, 2.0).1, [6, 2, 0]);
}

#[test]
fn one_by_one_nobody_adds_where_it_leads() {
    // Only the middle and 1 want anything, and both want place 1. The middle has more.
    let play = |words: &str, tokens: &[u32]| { let w = star(words, tokens); let s = put(&w, |i| if i == 1 { 1.0 } else { -1.0 }, |i, k| if i == 0 && k == 0 { 1.0 } else { -1.0 }, |_| true); (s.out[s.from[0] as usize], s.home[0], s.home[1]) };
    // It goes on until the poorer one has nothing left, puts one on top, and keeps the rest.
    assert_eq!(play("split=poorest_first", &[20, 5, 1]), (6, 14, 5));
    assert_eq!(play("split=richest_first", &[20, 5, 1]), (6, 14, 5));
    // Alone it needs one token only.
    assert_eq!(play("split=poorest_first", &[20, 0, 1]), (1, 19, 0));
    // By the weights, where others lead: 2 and 1 for the neighbours, who defend themselves.
    let w = star("split=poorest_first", &[9, 50, 50]);
    let s = put(&w, |i| if i == 0 { -1.0 } else { 1.0 }, |i, k| if i == 0 { [2.0, 1.0][k] } else { -1.0 }, |_| true);
    assert_eq!(s.out[s.from[0] as usize..][..2], [6, 3]);
}

#[test]
fn a_pot_lifts_tokens_and_is_shared_by_all_around() {
    let mut w = star("contest=pot", &[6, 6, 6]);
    w.ground.copy_from_slice(&[3, 0, 0]);
    let mut s = Stakes::none(&w);
    s.home[0] = 2;
    s.lay(&w, 1, 0, 4);
    places::pot(&mut w, &s);
    // 6 staked and 3 lifted make 9, and 2, who staked nothing, gets as much as the others.
    assert_eq!((&w.tokens[..], w.ground[0]), (&[7, 5, 9][..], 0));
}

#[test]
fn what_is_won_and_lost_adds_up() {
    for (k, words) in ["contest=moves", "contest=links", "", "side=relatives", "split=richest_first", "contest=pot"].into_iter().enumerate() {
        let mut w = World::new(law(&format!("{words},tokens=2000,seed={k}")));
        for _ in 0..5 { let had = w.tokens.clone(); w.step(); assert!(w.live.iter().all(|&i| w.gain[i as usize] == w.tokens[i as usize] as i64 - had[i as usize] as i64)); assert_eq!(w.gain.iter().sum::<i64>(), 0); }
        assert!(w.gain.iter().any(|&g| g > 0));
        w.check().unwrap();
    }
}

/// Not a test: `cargo test --release --lib how_fast -- --ignored --nocapture`.
#[test]
#[ignore]
fn how_fast() {
    let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1000.0;
    let staked = |w: &World, looks: &crate::life::mind::Looks| put(w, |i| looks.own(i, Own::Home), |i, k| looks.each(i, k, To2::Stake), |i| looks.own(i, Own::Spread) > 0.0);
    for words in ["", "split=even", "winner=lottery", "union=tokens", "side=relatives", "side=same_mind", "lost_to=neighbours", "split=poorest_first", "contest=links", "contest=moves", "contest=pot", "founders=165000,ring=2", "tokens=1048576"] {
        let mut w = World::new(law(&format!("ring=4,moved=0.2,tokens=262144,{words}")));
        for _ in 0..4 { w.step(); }
        let (mut look, mut step) = (f64::MAX, f64::MAX);
        for _ in 0..12 {
            let t = std::time::Instant::now();
            std::hint::black_box(w.look());
            look = look.min(ms(t));
            let t = std::time::Instant::now();
            w.step();
            step = step.min(ms(t));
        }
        println!("{:50} {} agents, {} links: {:.1} ms, and {look:.1} ms for the minds", w.law.number(), w.live.len(), w.link_count, step - look);
    }
    // One agent that all others hang on.
    for split in ["any", "poorest_first"] {
        let w = star(&format!("split={split}"), &[vec![100_000], vec![5; 50_000]].concat());
        let looks = w.look();
        let t = std::time::Instant::now();
        std::hint::black_box(staked(&w, &looks));
        println!("a star of 50,000, {split}: stakes in {:.1} ms", ms(t));
    }
}
