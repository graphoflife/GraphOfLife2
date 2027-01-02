//! What a mind says is done. Each test plays one phase and compares it with what
//! the minds said just before it.

use super::mind::{share, Looks, Own, To2};
use super::order::Phase;
use super::table::*;
use super::world::World;
use std::collections::HashSet;

const BEAT: usize = 1;

/// A world that has run a little, so that its minds and tokens differ, and what its minds say now.
fn world(words: &str, seed: u32) -> (World, Looks) {
    let kind = ["rules", "net", "brain"][seed as usize % 3];
    let words = format!("{words},minds={kind},tokens=1200,founders=200,ring=6,moved=0.3,seed={seed}");
    let mut w = World::new(Law::read(&words).unwrap_or_else(|e| panic!("{words}: {e}")));
    for i in 0..w.tokens.len() { let n = w.tokens[i] / 2; let j = (i * 7 + 3) % w.tokens.len(); w.tokens[i] -= n; w.tokens[j] += n; }
    w.check().unwrap();
    w.begin();
    // Luck hangs on the phase, and some minds decide by luck between two that they like alike.
    w.beat = BEAT;
    let looks = w.look();
    (w, looks)
}
/// The world after one phase, and before it.
fn after(mut w: World, phase: Phase) -> (World, World) { let was = w.clone(); w.play(BEAT, phase); w.check().unwrap(); (w, was) }
fn links(w: &World) -> HashSet<(u64, u64)> { w.live.iter().flat_map(|&i| w.neighbours(i).map(move |j| (w.name(i), w.name(j)))).collect() }
/// The neighbour it likes most, if it likes any.
fn dearest(w: &World, l: &Looks, i: u32, q: To2) -> Option<u32> {
    (0..w.degree(i)).filter(|&k| l.each(i, k, q) > 0.0).max_by(|&a, &b| l.each(i, a, q).total_cmp(&l.each(i, b, q))).map(|k| w.links[i as usize][k].to)
}
/// Whether two neighbours are liked alike. Then luck decides, and a test has nothing to say.
fn torn(w: &World, l: &Looks, i: u32, q: To2) -> bool {
    let mut all: Vec<f64> = (0..w.degree(i)).map(|k| l.each(i, k, q)).collect();
    all.sort_by(f64::total_cmp);
    all.windows(2).any(|x| x[0] == x[1])
}

#[test]
fn tokens_run_as_minds_like() {
    let (mut uphill, mut silent) = (0, 0);
    for seed in 0..12 {
        // Tokens run from everybody at once. So everybody has what it had, less what it sent, and what came.
        for must in ["no", "yes"] {
            let (w, l) = world(&format!("order=f,flow=mind,flow_amount=mind,must={must}"), seed);
            let (w, was) = after(w, Phase::Flow);
            for i in was.in_order() {
                let (u, has) = (i as usize, was.tokens[i as usize]);
                let likes = |j: u32| was.between(j, i).is_some_and(|k| l.each(j, k, To2::Run) > 0.0);
                let part = (share(l.own(i, Own::Send), l.own(i, Own::Hold)) * has as f64) as u32;
                if must == "no" {
                    let sends = if dearest(&was, &l, i, To2::Run).is_some() { part.min(was.spare(i)) } else { 0 };
                    assert!(w.tokens[u] >= has - sends, "it sent more than it likes");
                    let near: Vec<u32> = was.neighbours(i).collect();
                    if !near.iter().any(|&j| likes(j)) { assert_eq!(w.tokens[u], has - sends, "nobody likes it, so nothing comes"); silent += 1; }
                    uphill += near.iter().filter(|&&j| likes(j) && was.tokens[j as usize] < has && w.tokens[u] > has).count();
                } else if has > 0 {
                    assert!(w.tokens[u] + part.max(1) >= has);
                }
            }
        }
    }
    assert!(uphill > 0 && silent > 0, "{uphill} {silent}");
}

#[test]
fn who_likes_to_keep_tokens_sends_them_to_itself() {
    let (mut kept, mut went) = (0, 0);
    for seed in 0..12 {
        let (w, l) = world("order=f,flow=mind,flow_amount=all,must=yes,flow_self=yes", seed);
        let (w, was) = after(w, Phase::Flow);
        for &i in &was.live {
            let (has, holds) = (was.tokens[i as usize], l.own(i, Own::Hold));
            let likes: f64 = (0..was.degree(i)).map(|k| l.each(i, k, To2::Run).max(0.0)).sum();
            // Its part stays, but for one token that does not divide.
            if holds > 0.0 && has > 0 { assert!(w.tokens[i as usize] as f64 >= (has as f64 * holds / (holds + likes)).floor() - 1.0); kept += (likes > 0.0) as u32; }
            if holds <= 0.0 && likes > 0.0 { went += 1; }
        }
    }
    assert!(kept > 0 && went > 0, "{kept} {went}");
}

#[test]
fn who_gives_a_token_to_the_world_says_so() {
    let mut gave = 0;
    for seed in 0..12 {
        let (w, l) = world("order=i,tax=mind,tax_to=reserve,new_tokens=0", seed);
        let (w, was) = after(w, Phase::Income);
        for &i in &was.live {
            let gives = l.own(i, Own::Pay) > 0.0 && was.tokens[i as usize] > 1;
            assert_eq!(w.tokens[i as usize] + gives as u32, was.tokens[i as usize]);
            gave += gives as u32;
        }
    }
    assert!(gave > 0);
}

#[test]
fn a_child_has_the_parents_and_links_that_minds_like() {
    let (mut two, mut alone, mut bound) = (0, 0, 0);
    for seed in 0..12 {
        let (w, l) = world("order=b,births=can,dowry=least,least_child=2,second_parent=mind,mate_pays=mind,with_parent=mind,offered=nobody,by_chance_too=1", seed);
        let (w, was) = after(w, Phase::Births);
        for &c in w.live.iter().filter(|&&c| !was.at.contains_key(&w.name(c))) {
            let [a, b] = w.parents[c as usize];
            let i = was.at[&a];
            assert_eq!(w.linked(c, w.at[&a]), l.own(i, Own::Bind) > 0.0);
            if l.own(i, Own::Bind) > 0.0 { bound += 1; } else { alone += 1; }
            let mate = dearest(&was, &l, i, To2::Mate);
            if !torn(&was, &l, i, To2::Mate) || mate.is_none() { assert_eq!(was.at.get(&b).copied().filter(|&m| m != i), mate); }
            let Some(&m) = was.at.get(&b).filter(|&&m| m != i) else { assert_eq!(w.tokens[c as usize], 2); continue };
            if l.each(m, was.between(m, i).unwrap(), To2::Gift) <= 0.0 { assert_eq!(w.tokens[c as usize], 2, "the other parent did not like to pay"); }
            two += (w.tokens[c as usize] == 4) as u32;
        }
    }
    assert!(two > 0 && alone > 0 && bound > 0, "{two} {alone} {bound}");
}

#[test]
fn who_pays_for_the_links_of_a_child_is_up_to_its_parent() {
    let mut seen = [0, 0];
    for seed in 0..12 {
        let (w, l) = world("order=b,births=can,dowry=least,least_child=4,second_parent=no,with_parent=yes,offered=mind,by_chance_too=0,price=1,price_to=reserve,birth_payer=mind", seed);
        let (w, was) = after(w, Phase::Births);
        for &c in w.live.iter().filter(|&&c| !was.at.contains_key(&w.name(c))) {
            let treats = l.own(was.at[&w.parents[c as usize][0]], Own::Treat) > 0.0;
            assert_eq!(w.tokens[c as usize], 4 - if treats { 0 } else { w.degree(c) as u32 });
            seen[treats as usize] += 1;
        }
    }
    assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
}

#[test]
fn a_link_that_was_stepped_over_ends_only_if_its_mind_gives_it_up() {
    let (mut made, mut cut) = (0, 0);
    for seed in 0..12 {
        let (w, l) = world("order=n,seekers=everybody,seek_rate=1,finds=walk,way=2,fare=free,consent=nobody,instead=mind", seed);
        let (w, was) = after(w, Phase::Search);
        let (old, new) = (links(&was), links(&w));
        made += new.difference(&old).count();
        for (a, b) in old.difference(&new) {
            let up = |a: &u64, b: &u64| { let i = was.at[a]; l.each(i, was.between(i, was.at[b]).unwrap(), To2::Cut) > 0.0 };
            assert!(up(a, b) || up(b, a));
            cut += 1;
        }
    }
    assert!(cut > 0 && made > cut, "{made} {cut}");
}

#[test]
fn minds_say_who_lives_on_and_who_comes_after_the_dead() {
    let (mut paid, mut died, mut heirs) = (0, 0, 0);
    for seed in 0..12 {
        let (mut w, _) = world("order=d,by_chance=0,oldest=100,buys_life=mind,dead_to=reserve,gap=open", seed);
        w.step = 5000;
        let l = w.look();
        let (w, was) = after(w, Phase::Deaths);
        for &i in &was.live {
            let lives = l.own(i, Own::Live) > 0.0 && was.tokens[i as usize] > 1;
            match w.at.get(&was.name(i)) {
                Some(&now) => { assert!(lives); assert_eq!(w.tokens[now as usize] + 1, was.tokens[i as usize]); paid += 1; }
                None => { assert!(!lives); died += 1; }
            }
        }
        // Bad luck strikes everybody here, and only those go who do not want to live.
        for turns in ["together", "chance"] {
            let (w, l) = world(&format!("order=d,by_chance=1,struck=mind,dead_to=reserve,gap=open,death_turns={turns}"), seed);
            let (w, was) = after(w, Phase::Deaths);
            for &i in &was.live { assert_eq!(w.at.contains_key(&was.name(i)), l.own(i, Own::Live) > 0.0); }
        }
        // Whom the dead liked most takes over all its links.
        let (w, l) = world("order=d,by_chance=0.02,dead_to=liked,gap=mind", seed);
        let (w, was) = after(w, Phase::Deaths);
        let dead = |i: u32| !w.at.contains_key(&was.name(i));
        for &i in was.live.iter().filter(|&&i| dead(i) && !was.neighbours(i).any(dead) && !torn(&was, &l, i, To2::Gift)) {
            let near: Vec<u32> = was.neighbours(i).collect();
            let Some(heir) = (0..near.len()).max_by(|&a, &b| l.each(i, a, To2::Gift).total_cmp(&l.each(i, b, To2::Gift))).map(|k| near[k]) else { continue };
            for &j in near.iter().filter(|&&j| j != heir) { assert!(w.linked(w.at[&was.name(heir)], w.at[&was.name(j)])); }
            // Nobody gets tokens whom it does not like, if it likes any and no other dead one is near.
            if dearest(&was, &l, i, To2::Gift).is_some() {
                for (k, &j) in near.iter().enumerate().filter(|x| was.neighbours(*x.1).filter(|&a| dead(a)).count() == 1) {
                    if l.each(i, k, To2::Gift) <= 0.0 { assert_eq!(w.tokens[w.at[&was.name(j)] as usize], was.tokens[j as usize]); }
                }
            }
            heirs += 1;
        }
    }
    assert!(paid > 0 && died > 0 && heirs > 0, "{paid} {died} {heirs}");
}

#[test]
fn a_living_mind_learns_from_whom_it_likes_or_from_the_richest() {
    for how in ["mind", "richest"] {
        let mut learned = 0;
        for seed in 0..12 {
            let (w, l) = world(&format!("order=gm,living=1,mistakes=0,change={how}"), seed);
            let (w, was) = after(w, Phase::Minds);
            for &i in &was.live {
                let most = was.neighbours(i).map(|j| was.tokens[j as usize]).max().unwrap_or(0);
                let from: Vec<u32> = if how == "richest" { was.neighbours(i).filter(|&j| was.tokens[j as usize] == most).collect() }
                    else if torn(&was, &l, i, To2::Learn) { continue } else { dearest(&was, &l, i, To2::Learn).into_iter().collect() };
                if from.is_empty() { assert_eq!(w.mind[i as usize].name, was.mind[i as usize].name); continue; }
                assert!(from.iter().any(|&j| w.mind[i as usize].name == was.mind[j as usize].name));
                learned += 1;
            }
        }
        assert!(learned > 0);
    }
}

#[test]
fn of_too_many_links_the_least_liked_end() {
    let mut ended = 0;
    for seed in 0..12 {
        let (mut w, _) = world("order=f,flow=chance,room=tokens,crowded=mind", seed);
        w.beat = super::story::END;
        let (was, l) = (w.clone(), w.look());
        w.finish();
        let mut gone = HashSet::new();
        for &i in &was.live {
            let many = was.degree(i).saturating_sub(was.tokens[i as usize] as usize);
            let mut all: Vec<usize> = (0..was.degree(i)).collect();
            all.sort_by(|&a, &b| l.each(i, a, To2::Keep).total_cmp(&l.each(i, b, To2::Keep)));
            if many > 0 && many < all.len() && l.each(i, all[many - 1], To2::Keep) == l.each(i, all[many], To2::Keep) { continue; }
            for &k in &all[..many] { gone.insert((was.name(i), was.name(was.links[i as usize][k].to))); }
        }
        let still = links(&w);
        for g in &gone { assert!(!still.contains(g)); }
        ended += gone.len();
    }
    assert!(ended > 0);
}
