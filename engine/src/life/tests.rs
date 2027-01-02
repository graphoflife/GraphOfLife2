//! What must hold in every world, whatever its rules are. New rules need no new
//! tests of this kind: the worlds are drawn from the whole table.

use super::number::tests::drawn;
use super::table::*;
use super::world::World;
use std::thread;

const STEPS: u64 = 24;

/// Plays many drawn worlds on some threads. `each` says what is wrong with one.
fn many(worlds: u64, each: impl Fn(Law) -> Result<(), String> + Sync) {
    let threads = 4;
    let wrong: Vec<String> = thread::scope(|s| {
        let all: Vec<_> = (0..threads).map(|t| { let each = &each; s.spawn(move || (t..worlds).step_by(threads as usize).filter_map(|k| {
            let law = drawn(k);
            let number = law.number();
            let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| each(law))).unwrap_or_else(|_| Err("it broke down".into()));
            answer.err().map(|why| format!("{number}\n   {why}"))
        }).collect::<Vec<_>>()) }).collect();
        all.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{} of {worlds} worlds are wrong. The first:\n{}", wrong.len(), wrong.iter().take(3).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn no_token_is_lost_and_no_link_is_broken() {
    many(3000, |law| {
        let mut w = World::new(law);
        w.check()?;
        while w.step < STEPS && !w.over() {
            for (k, phase) in w.begin() { w.play(k, phase); w.check().map_err(|e| format!("after {}: {e}", phase.word()))?; }
            w.finish();
            w.check()?;
        }
        Ok(())
    });
}

#[test]
fn nothing_hangs_on_places_in_memory() {
    many(3000, |law| {
        let (mut a, mut b) = (World::new(law.clone()), World::new(law));
        while a.step < STEPS && !a.over() {
            b = b.shuffled(a.step + 1);
            b.check().map_err(|e| format!("shuffling is wrong: {e}"))?;
            let plan = a.begin();
            b.begin();
            for (k, phase) in plan {
                a.play(k, phase);
                b.play(k, phase);
                if a.fingerprint() != b.fingerprint() { return Err(format!("step {}, phase {}: the same world came out otherwise after everybody moved in memory", a.step, phase.word())); }
            }
            a.finish();
            b.finish();
            if a.fingerprint() != b.fingerprint() { return Err(format!("step {}: the end of the step hangs on places in memory", a.step)); }
        }
        Ok(())
    });
}

#[test]
fn nobody_has_more_links_than_it_may() {
    many(1500, |law| {
        let mut w = World::new(law);
        w.step();
        while w.step < STEPS && !w.over() {
            w.step();
            for &i in &w.live {
                let l = &w.law;
                if l.most_links > 0 && w.degree(i) > l.most_links as usize { return Err(format!("{} links at step {}", w.degree(i), w.step)); }
                // Tokens that arrive last at the end of a step can only make more room.
                if l.room != Room::Free && l.crowded == Crowded::End && w.degree(i) > w.tokens[i as usize] as usize { return Err(format!("{} links and {} tokens at step {}", w.degree(i), w.tokens[i as usize], w.step)); }
            }
        }
        Ok(())
    });
}

#[test]
fn links_that_are_handed_on_keep_the_network_whole() {
    let handed = std::sync::atomic::AtomicUsize::new(0);
    many(1500, |mut law| {
        if law.room == Room::Free { law.room = Room::Tokens; }
        (law.crowded, law.most_links) = (Crowded::Hand, 0);
        let mut w = World::new(law);
        while w.step < STEPS && !w.over() {
            for (k, phase) in w.begin() { w.play(k, phase); }
            let (before, links) = (w.net().largest().1.len(), w.fingerprint());
            w.finish();
            if w.net().largest().1.len() != before { return Err(format!("{before} pieces became {} at step {}", w.net().largest().1.len(), w.step)); }
            handed.fetch_add((w.fingerprint() != links) as usize, std::sync::atomic::Ordering::Relaxed);
        }
        Ok(())
    });
    assert!(handed.into_inner() > 1000);
}

#[test]
fn tokens_of_the_last_ones_leave_the_world() {
    for to in ["poorest", "anybody", "springs", "ground", "newborns", "not_relatives"] {
        let mut w = World::new(Law::read(&format!("start,order=d,by_chance=1,dead_to={to}")).unwrap());
        w.step();
        assert!(w.live.is_empty() || w.live.len() == w.law.founders() as usize, "{to}");
        w.check().unwrap();
    }
}

/// Dealing links out again changes only who is linked with whom.
#[test]
fn dealing_keeps_everybody_and_all_tokens() {
    let mut done = 0;
    for k in 0..400 {
        let mut w = World::new(super::number::tests::drawn(k));
        while w.step < 40 && !w.over() { w.step(); }
        if w.over() || w.live.len() < 30 { continue; }
        let state = |w: &World| -> Vec<(u64, u32, usize)> { w.in_order().into_iter().map(|i| (w.name(i), w.tokens[i as usize], w.degree(i))).collect() };
        let (before, links, pieces) = (state(&w), w.link_count, w.net().largest().1.len());
        w.deal_links(7);
        w.check().unwrap();
        assert_eq!((state(&w), w.link_count, w.net().largest().1.len()), (before, links, pieces), "{}", w.law.number());
        for _ in 0..10 { if !w.over() { w.step(); w.check().unwrap(); } }
        done += 1;
    }
    assert!(done > 50, "{done}");
}

/// The means of a world are those of sixteen looks over its second half, and every birth in it is counted.
#[test]
fn means_are_of_the_second_half() {
    use super::measure::{Means, LOOKS};
    for (law, steps) in [("grown,tokens=2048", 96), ("grown,tokens=1024", 101), ("river,tokens=1024", 20)] {
        let (mut w, mut means, mut agents, mut births, mut lived) = (World::new(Law::read(law).unwrap()), Means::new(steps), vec![], 0.0, 0.0);
        let (every, mut window) = ((steps.div_ceil(2) / LOOKS).max(1), (0.0, 0.0));
        while w.step < steps {
            let c = w.step();
            means.see(&w, &c);
            if w.step <= steps / 2 || agents.len() as u64 == LOOKS { continue; }
            window = (window.0 + c.births as f64, window.1 + w.live.len() as f64);
            if (w.step - steps / 2) % every == 0 { agents.push(w.live.len() as f64); births += window.0 / window.1; lived += 1.0; window = (0.0, 0.0); }
        }
        let (readings, shape) = means.told();
        let of = |r: &crate::structure::Reading, k: &str| r.iter().find(|x| x.0 == k).unwrap().1;
        assert_eq!(means.looks as usize, agents.len(), "{law}");
        assert!(agents.len() as u64 == LOOKS.min(steps.div_ceil(2)), "{law}: {}", agents.len());
        let middle = agents.iter().sum::<f64>() / agents.len() as f64;
        assert!((of(&readings, "all_agents") - middle).abs() < 1e-9 && (of(&shape, "nodes") - middle).abs() < 1e-3 && (of(&readings, "births") - births / lived).abs() < 1e-12, "{law}");
    }
}
