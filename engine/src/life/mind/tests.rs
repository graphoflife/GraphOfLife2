//! What must hold for every kind of mind. The worlds are drawn from the whole
//! table, and between two looks chance does what rules would do.

use super::*;
use crate::life::number::tests::drawn;
use crate::life::phases;
use std::collections::HashMap;

const KINDS: [&str; 8] = ["minds=fixed", "minds=compares", "minds=remembers", "minds=listens", "minds=rules", "minds=net", "minds=brain", "minds=brain,digits=signs"];
/// Every question is asked here.
const ALL: &str = "order=ifgcbnudm,tax_to=ground;tax=wear,bite=mind,union=tokens,births=mind,dowry=any,offered=mind,given=mind,ends=unpaid,minds_cut=either,ring=6,moved=0.5";

fn world(more: &str) -> World { World::new(Law::read(&format!("{ALL};{more}")).unwrap()) }

/// Tokens, stakes, gifts and links change by luck. All of it hangs on names only.
fn stir(w: &mut World) {
    w.step += 1;
    for i in w.in_order() {
        let (u, me) = (i as usize, w.name(i));
        let luck = w.luck(Why::Tax, me, 0);
        w.tokens[u] = 1 + below(luck, [4, 40, 4000][(luck % 3) as usize]);
        w.ground[u] = below(mix2(luck, 1), 9);
        w.gain[u] = below(mix2(luck, 2), 9) as i64 - 4;
        for k in 0..w.degree(i) {
            let to = w.name(w.links[u][k].to);
            let luck = w.luck(Why::Stake, me, to);
            if luck % 5 == 0 { w.taker[u] = w.taker[u].max(to); }
            let l = &mut w.links[u][k];
            (l.did, l.staked, l.gave, l.idle) = (below(luck, 5) as u8, below(mix2(luck, 1), 30), below(mix2(luck, 2), 3), 0);
        }
        // One link goes, and one comes.
        if let Some(k) = (0..w.degree(i)).min_by_key(|&k| pair(w, Why::Cut, i, w.links[u][k].to)).filter(|_| luck % 7 == 0) { w.cut(i, k); }
        let j = w.anybody(mix2(luck, 3));
        w.link(i, i, j);
    }
}

/// All answers by name, to the last bit. The neighbours in an order that hangs on names.
type Said = Vec<(u64, u64, Vec<u32>, Vec<i8>)>;
fn said(w: &World, l: &Looks) -> Said {
    let (mut out, m) = (vec![], w.law.says());
    for &i in &w.live {
        out.push((w.name(i), NOBODY, l.own[i as usize].iter().map(|x| x.to_bits()).collect(), vec![]));
        for (k, t) in w.links[i as usize].iter().enumerate() {
            let at = l.from[i as usize] as usize + k;
            out.push((w.name(i), w.name(t.to), l.each[at].iter().map(|x| x.to_bits()).collect(), l.words[at * m..(at + 1) * m].to_vec()));
        }
    }
    out.sort_unstable();
    out
}

#[test]
fn looks_do_not_hang_on_places_in_memory_and_strangers_are_met_alike() {
    let mut kinds = HashMap::new();
    for k in 0..700 {
        let mut a = World::new(drawn(k));
        *kinds.entry(format!("{:?}", a.law.minds)).or_insert(0) += 1;
        for step in 0..4 {
            stir(&mut a);
            let mut b = a.shuffled(step + 1);
            let (x, y) = (a.look(), b.look());
            for (x, y) in said(&a, &x).iter().zip(&said(&b, &y)) { assert_eq!(x, y, "{} step {step}", a.law.number()); }
            for &i in &a.live {
                for (k, t) in a.links[i as usize].iter().enumerate() { assert_eq!(a.meet(i, t.to), x.each[x.from[i as usize] as usize + k], "{}", a.law.number()); }
                let (me, stranger) = (a.name(i), a.anybody(a.name(i)));
                if stranger != i { assert_eq!(a.meet(i, stranger), b.meet(b.at[&me], b.at[&a.name(stranger)])); }
            }
            a.heard(&x);
            b.heard(&y);
            phases::play(&mut a, Phase::Minds);
            phases::play(&mut b, Phase::Minds);
            assert_eq!(a.fingerprint(), b.fingerprint(), "{} step {step}", a.law.number());
        }
    }
    assert_eq!(kinds.len(), 7);
}

#[test]
fn every_kind_answers_every_question_with_yes_and_with_no() {
    for kind in KINDS.iter().copied().chain(["at_random=yes"]) {
        for contest in ["contest=places", "contest=moves,game=20"] {
            let mut w = world(&format!("{kind},{contest}"));
            stir(&mut w);
            let l = w.look();
            let agents = w.live.len() as f64;
            let asked = w.law.asked();
            for q in (0..OWN).filter(|q| asked[TOWARDS + q]) {
                let yes = w.live.iter().filter(|&&i| l.own[i as usize][q] > 0.0).count() as f64 / agents;
                assert!((0.15..0.9).contains(&yes), "{kind}, question {q} about itself: {yes} say yes");
            }
            for q in (1..TOWARDS).filter(|&q| asked[q]) {
                let yes = l.each.iter().filter(|a| a[q] > 0.0).count() as f64 / l.each.len() as f64;
                assert!((0.15..0.9).contains(&yes), "{kind}, question {q} about others: {yes} say yes");
            }
            for m in if asked[0] { 0..4 } else { 0..0 } {
                let share = l.each.iter().filter(|a| a[0] == m as f32).count() as f64 / l.each.len() as f64;
                assert!(share > 0.1, "{kind}: move {m} comes in {share}");
            }
        }
    }
}

/// What everybody answers if every second one has this mind. The others keep theirs, so it meets many kinds of others.
fn answers(w: &mut World, mind: &Mind) -> Said {
    for &i in w.live.iter().step_by(2) { w.mind[i as usize] = mind.clone(); }
    let l = w.look();
    said(w, &l)
}

#[test]
fn a_copy_answers_alike_and_a_change_nearly_always_matters() {
    for kind in KINDS {
        let mut w = world(&format!("{kind},mistakes=0,tokens=1000"));
        stir(&mut w);
        let (law, mut other) = (w.law.clone(), 0);
        for n in 0..60 {
            let mind = Mind::founder(&law, law.minds, mix2(5, n));
            let was = answers(&mut w, &mind);
            let copy = mind.copy(&law, n);
            assert_eq!(copy.name, mind.name);
            assert!(answers(&mut w, &copy) == was);
            let changed = mind.changed(&law, mix2(6, n));
            assert!(changed.name != mind.name && changed.kind == mind.kind);
            other += (answers(&mut w, &changed) != was) as u32;
        }
        assert!(other >= 36, "{kind}: only {other} of 60 changes matter");
    }
}

/// Rules are the only minds that grow. By chance alone they become longer and shorter, and stay within their bound.
#[test]
fn rules_grow_and_shrink() {
    let law = Law::read("minds=rules").unwrap();
    let mut mind = Mind::founder(&law, Kind::Rules, 4);
    let lengths: Vec<usize> = (0..20_000).map(|n| {
        mind = mind.changed(&law, n);
        if let Make::Rules(r) = &mind.make { r.len() } else { unreachable!() }
    }).collect();
    assert!(lengths.contains(&0) && lengths.iter().max().is_some_and(|&n| n > 10 && n <= 64));
}

#[test]
fn a_mixed_mind_has_something_from_both() {
    for kind in KINDS {
        let mut w = world(&format!("{kind},tokens=1000"));
        stir(&mut w);
        let (law, mut both) = (w.law.clone(), 0);
        for n in 0..40 {
            let [a, b] = [1, 2].map(|k| Mind::founder(&law, law.minds, mix2(k, n)));
            let child = a.mixed(&b, &law, n);
            assert_eq!(a.mixed(&a.clone(), &law, n).name, a.name);
            let [a, b, c] = [&a, &b, &child].map(|m| answers(&mut w, m));
            both += (c != a && c != b) as u32;
            // A small mind has each answer from the one or the other.
            if matches!(law.minds, Kind::Fixed | Kind::Compares | Kind::Remembers) { for k in 0..c.len() { for q in 0..c[k].2.len() { assert!(c[k].2[q] == a[k].2[q] || c[k].2[q] == b[k].2[q]); } } }
        }
        assert!(both >= 30, "{kind}: {both} of 40");
    }
}

/// Nets have units for later questions just where one of these is asked.
#[test]
fn nets_have_units_for_all_questions() {
    let mut seen = [false; QUESTIONS];
    for k in 0..20_000 {
        let law = drawn(k);
        let asked = law.asked();
        for (s, a) in seen.iter_mut().zip(asked) { *s |= a; }
        assert_eq!(law.asks_more(), asked[FIRST..TOWARDS].contains(&true), "{}", law.number());
    }
    assert!(seen[..SIGN].iter().all(|&s| s), "no drawn world asks some question: {seen:?}");
    let mut tickets = TICKET;
    tickets.sort_unstable();
    assert!(tickets.into_iter().eq(0..QUESTIONS));
}

#[test]
fn living_minds_change_as_often_as_the_law_says() {
    let mut w = world("living=0.2");
    let names: Vec<u64> = w.live.iter().map(|&i| w.mind[i as usize].name).collect();
    phases::play(&mut w, Phase::Minds);
    let changed = w.live.iter().zip(&names).filter(|(&i, &name)| w.mind[i as usize].name != name).count();
    assert!((150..260).contains(&changed) && w.counts.changed == changed as u32, "{changed} of {}", names.len());
}

#[test]
fn two_kinds_can_live_and_mix_in_one_world() {
    for one in KINDS { for two in ["fixed", "compares", "remembers", "listens", "rules", "net", "brain"] {
        let mut w = world(&format!("{one},rival={two},tokens=400"));
        let kinds = [w.law.minds, w.law.rival.kind().unwrap()];
        for n in 0..3 {
            stir(&mut w);
            let l = w.look();
            w.heard(&l);
            let law = w.law.clone();
            let children: Vec<Mind> = w.live.iter().map(|&i| w.mind[i as usize].mixed(&w.mind[w.anybody(mix2(n, w.name(i))) as usize], &law, mix2(w.name(i), n)).changed(&law, n)).collect();
            for (k, mind) in children.into_iter().enumerate() { let i = w.live[k]; w.mind[i as usize] = mind; }
            for k in kinds { assert!(w.live.iter().any(|&i| w.mind[i as usize].kind == k), "{one} {two}"); }
        }
    } }
}

#[test]
fn messages_reach_the_right_neighbour_and_go_with_their_link() {
    for kind in ["digits=real", "digits=signs", "digits=real,rival=listens"] {
        let mut w = world(&format!("minds=brain,message=3,{kind}"));
        for _ in 0..3 {
            stir(&mut w);
            let l = w.look();
            w.heard(&l);
            let mut wrote = HashMap::new();
            for &i in &w.live { for (k, t) in w.links[i as usize].iter().enumerate() { let at = (l.from[i as usize] as usize + k) * 3; wrote.insert((w.name(i), w.name(t.to)), l.words[at..at + 3].to_vec()); } }
            assert!(wrote.values().collect::<std::collections::HashSet<_>>().len() > 20);
            let hears = |w: &World, new: &mut u32| for &i in &w.live { for (t, words) in w.links[i as usize].iter().zip(w.words[i as usize].chunks_exact(3)) {
                match wrote.get(&(w.name(t.to), w.name(i))) { Some(x) => assert_eq!(x, words), None => { assert_eq!(words, [0; 3]); *new += 1; } }
            } };
            let mut new = 0;
            hears(&w, &mut new);
            assert_eq!(new, 0);
            // Many links go, and some come.
            for i in w.in_order() { if w.degree(i) > 2 { let k = below(w.name(i), w.degree(i) as u32) as usize; w.cut(i, k); } }
            for i in w.in_order() { let j = w.anybody(mix2(w.name(i), w.step)); if !wrote.contains_key(&(w.name(i), w.name(j))) { w.link(i, i, j); } }
            hears(&w, &mut new);
            assert!(new > 100, "{new}");
        }
    }
}

/// How long a look takes, if all minds are different and if there are only 64: `cargo test --release --lib how_long -- --ignored --nocapture`.
#[test]
#[ignore]
fn how_long_a_look_takes() {
    for ring in [4, 10] { for more in KINDS.iter().map(|k| k.to_string()).chain(["at_random=yes", "minds=brain,layers=32", "minds=brain,layers=50.45.40.35.30"].map(String::from)) {
        let mut w = World::new(Law::read(&format!("order=cbud,tokens=240000,founders=1:4,ring={ring},moved=1,{more}")).unwrap());
        for i in 0..w.live.len() { w.tokens[i] = 1 + below(mix2(i as u64, 1), 8); }
        let times = [false, true].map(|shared| {
            if shared { for i in 64..w.live.len() { w.mind[i] = w.mind[i % 64].clone(); } }
            let mut times: Vec<f64> = (0..15).map(|_| { w.step += 1; let t = std::time::Instant::now(); let l = w.look(); let t = t.elapsed().as_secs_f64(); w.heard(&l); t * 1e3 }).collect();
            times.sort_by(f64::total_cmp);
            format!("{:.0} ms (at best {:.0})", times[7], times[0])
        });
        println!("{} agents, {} links, {more}: {}, 64 minds: {}", w.live.len(), w.link_count, times[0], times[1]);
    } }
}
