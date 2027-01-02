//! The state of a world, and the few ways in which it can change. Every phase
//! uses these and nothing else: `link` and `cut` for links, `take`, `owe` and
//! `settle` for tokens, `spawn` and `bury` for agents.
//!
//! No phase may let anything hang on where an agent stands in memory. A phase
//! first looks (`&World`), then acts (`&mut World`). Where two want the same,
//! or a number does not divide, `luck` decides, and luck hangs only on names.
//! `shuffled` moves everybody about in memory; the tests do that before each
//! step, and the world must stay the same.

use super::mind::{Looks, Mind, To2};
use super::order::Phase;
use super::phases::{in_turn, Said};
use super::story::{Event, Scene, State, BEGIN, END};
use super::table::*;
use crate::rng::{below, mix2, race};
use std::cell::OnceCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// Names are hashes already, so they need not be hashed again.
#[derive(Default)]
pub struct Plain(u64);
impl Hasher for Plain {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, _: &[u8]) { unreachable!() }
    fn write_u64(&mut self, x: u64) { self.0 = x; }
}
pub type Names<T> = HashMap<u64, T, BuildHasherDefault<Plain>>;

/// Nobody. No agent has this name.
pub const NOBODY: u64 = 0;

/// One end of a link. The other end is `links[to][rev]`.
#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub to: u32,
    pub rev: u32,
    /// Tokens of this end that the link holds.
    pub held: u16,
    /// What this end last did to the other: 0 nothing, else its move and 1.
    pub did: u8,
    /// Tokens this end last staked at the other, and gave it as a gift.
    pub staked: u32,
    pub gave: u32,
    /// How many times the phase `Ends` came since something went over it. The same at both ends.
    pub idle: u8,
    /// How wide it is, where links widen with use. 1 to 255, the same at both ends.
    pub width: u8,
}

/// What is left of an agent until its tokens are dealt out: who was near, its parents, and how much it liked each neighbour, if anybody asks.
#[derive(Clone, Debug)]
struct Grave { near: Vec<u64>, parents: [u64; 2], will: Vec<f64> }

/// Tokens on their way: from whom, to whom, and who is meant by `Winner` or `OtherEnd`.
#[derive(Clone, Copy, Debug)]
struct Due { n: u32, from: u64, to: To, other: u64 }

/// Lists of the whole world that some payees need. Each is made at most once while tokens are dealt out.
#[derive(Default)]
struct Crowd { order: OnceCell<Vec<u32>>, children: OnceCell<Names<Vec<u32>>>, looks: OnceCell<Looks> }

/// A gift that must be paid back.
#[derive(Clone, Copy, Debug)]
pub struct Debt { pub by: u64, pub to: u64, pub n: u32, pub due: u64 }

/// Counts of one step.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Counts { pub births: u32, pub deaths: u32, pub conquests: u32, pub linked: u32, pub cut: u32, pub moved: u64, pub changed: u32 }

/// Every use of luck has its own number, so that no two hang together.
#[derive(Clone, Copy)]
#[repr(u64)]
pub enum Why { Start = 1, Settle, Tax, New, Regrow, Flow, Toll, Way, Gift, Move, Stake, Win, Join, MovesIn, Birth, Mate, Offer, Hand, Copy, Seek, Walk, Meet, End, Cut, Trim, Die, Gap, Disaster, Living, Input, Order, Dice }

#[derive(Clone)]
pub struct World {
    pub law: Law,
    pub step: u64,
    /// The place of the running phase in the order of a step.
    pub beat: usize,
    // One entry for each place in memory. A place may be empty: `id` is `NOBODY` there.
    pub id: Vec<u64>,
    pub tokens: Vec<u32>,
    pub ground: Vec<u32>,
    pub born: Vec<u32>,
    /// Since when it has this mind.
    pub since: Vec<u32>,
    pub mind: Vec<Mind>,
    pub parents: Vec<[u64; 2]>,
    /// The step in which it last had a child, and 1. 0: never.
    pub bred: Vec<u32>,
    /// What it won in the last contest, less what it lost; and who took its place, if anybody (else itself).
    pub gain: Vec<i64>,
    pub taker: Vec<u64>,
    /// Which neighbour its tokens run to, where they always run the same way.
    pub way: Vec<u64>,
    pub springs: Vec<u32>,
    pub links: Vec<Vec<Link>>,
    /// What brains wrote to an agent last: `law.says()` numbers for each of its links, in the order of `links`. Read by `look`.
    pub words: Vec<Vec<i8>>,
    /// The places that are taken, and those that are free.
    pub live: Vec<u32>,
    free: Vec<u32>,
    /// Where each stands in `live`.
    spot: Vec<u32>,
    pub at: Names<u32>,
    pub link_count: usize,
    /// Tokens that left the world and may come back; tokens that were made anew.
    pub reserve: u64,
    pub made: u64,
    pub debts: Vec<Debt>,
    dues: Vec<Due>,
    graves: Names<Grave>,
    homeless: u32,
    pub counts: Counts,
    /// What happens, if somebody wants to watch. See `story.rs`.
    pub story: Option<Vec<Event>>,
}

impl World {
    pub fn new(law: Law) -> World {
        let n = law.founders() as usize;
        let mut w = World {
            step: 0, beat: 0, id: vec![], tokens: vec![], ground: vec![], born: vec![], since: vec![], mind: vec![], parents: vec![], bred: vec![], gain: vec![], taker: vec![], way: vec![], springs: vec![],
            links: vec![], words: vec![], live: vec![], free: vec![], spot: vec![], at: Names::default(), link_count: 0, reserve: 0, made: 0, debts: vec![], dues: vec![], graves: Names::default(), homeless: 0, counts: Counts::default(), story: None, law,
        };
        let (each, rest) = (w.law.tokens / n as u32, w.law.tokens % n as u32);
        for k in 0..n {
            let id = mix2(w.law.seed ^ 0xF0, k as u64 + 1) | 1;
            let kind = if k % 2 == 1 { w.law.rival.kind() } else { None }.unwrap_or(w.law.minds);
            let mind = Mind::founder(&w.law, kind, mix2(id, 7));
            w.settle_at(id, each + (k < rest as usize) as u32, mind, [NOBODY; 2]);
        }
        w.first_links(n);
        if w.law.to_springs() { for k in 0..w.law.springs { let at = below(w.luck(Why::Start, 1, k as u64), n as u32); w.springs[at as usize] += 1; } }
        w
    }

    /// The founders stand on a ring. Some of the links lead to somebody else. Nobody pays for these links.
    fn first_links(&mut self, n: usize) {
        let near = (self.law.ring as usize / 2).max(1);
        for k in 0..n {
            for by in 1..=near {
                let (a, mut b) = (k, (k + by) % n);
                let luck = self.luck(Why::Start, k as u64, by as u64);
                if unit(luck) < self.law.moved {
                    // Somebody else, who is no neighbour yet. After a few tries the link stays.
                    if let Some(c) = (0..20).map(|t| below(mix2(luck, t + 1), n as u32) as usize).find(|&c| c != a && !self.linked(a as u32, c as u32)) { b = c; }
                }
                if a != b && !self.linked(a as u32, b as u32) { self.tie(a as u32, b as u32, 0, 0); }
            }
        }
        self.counts = Counts::default();
    }

    // ---------------------------- luck

    /// A number by chance that hangs only on the seed, the step, the phase, the rule and the two names.
    #[inline(always)]
    pub fn luck(&self, why: Why, a: u64, b: u64) -> u64 { mix2(mix2(mix2(self.law.seed, self.step << 5 | self.beat as u64) ^ why as u64, a), b) }
    #[inline(always)]
    pub fn chance(&self, why: Why, a: u64, b: u64) -> f64 { unit(self.luck(why, a, b)) }

    // ---------------------------- a step

    pub fn over(&self) -> bool { self.live.len() < 2 }

    /// The phases of a step, each with its place in the list.
    pub fn plan(&self) -> Vec<(usize, Phase)> { self.law.order.0.iter().copied().enumerate().collect() }

    pub fn step(&mut self) -> Counts {
        for (k, phase) in self.begin() { self.play(k, phase); }
        self.finish()
    }
    /// What comes in this step. Who watches plays the phases one by one, then calls `finish`.
    pub fn begin(&mut self) -> Vec<(usize, Phase)> {
        self.counts = Counts::default();
        self.beat = BEGIN;
        let plan = self.plan();
        if self.law.to_ground() && !plan.iter().any(|p| p.1 == Phase::Income) { self.tell(Event::Beat(BEGIN)); super::phases::eat(self); self.settle(); }
        plan
    }
    pub fn play(&mut self, beat: usize, phase: Phase) {
        self.beat = beat;
        self.tell(Event::Beat(beat));
        super::phases::play(self, phase);
        self.settle();
    }
    pub fn finish(&mut self) -> Counts {
        self.beat = END;
        self.tell(Event::Beat(END));
        if self.law.room != Room::Free || self.law.most_links > 0 { self.trim(); self.scene(Scene::Trim); }
        self.settle();
        while self.homeless > 0 && !self.live.is_empty() {
            self.homeless -= 1;
            let who = self.anybody(self.luck(Why::Settle, 99, self.homeless as u64));
            self.springs[who as usize] += 1;
        }
        self.step += 1;
        self.counts
    }

    // ---------------------------- who

    #[inline(always)]
    pub fn degree(&self, i: u32) -> usize { self.links[i as usize].len() }
    #[inline(always)]
    pub fn name(&self, i: u32) -> u64 { self.id[i as usize] }
    pub fn find(&self, id: u64) -> Option<u32> { self.at.get(&id).copied() }
    /// The place of the link between two agents in the list of the first.
    pub fn between(&self, i: u32, j: u32) -> Option<usize> {
        if self.degree(i) <= self.degree(j) { self.links[i as usize].iter().position(|l| l.to == j) }
        else { self.links[j as usize].iter().find(|l| l.to == i).map(|l| l.rev as usize) }
    }
    pub fn linked(&self, i: u32, j: u32) -> bool { self.between(i, j).is_some() }
    pub fn neighbours(&self, i: u32) -> impl Iterator<Item = u32> + '_ { self.links[i as usize].iter().map(|l| l.to) }

    /// Parents, children, brothers and sisters.
    pub fn relatives(&self, i: u32, j: u32) -> bool { related(self.name(i), self.parents[i as usize], self.name(j), self.parents[j as usize]) }

    /// Somebody by chance. Slow, because it asks everybody. Who needs many takes `in_order` once and draws from that list.
    pub fn anybody(&self, luck: u64) -> u32 { self.fair(luck, |_| true).unwrap() }

    /// Somebody by chance among those who fit: the lowest ticket wins.
    pub fn fair(&self, luck: u64, fits: impl Fn(u32) -> bool) -> Option<u32> {
        self.live.iter().copied().filter(|&i| fits(i)).min_by_key(|&i| mix2(luck, self.name(i)))
    }

    // ---------------------------- tokens

    /// Tokens that somebody may spend without losing its last one.
    #[inline(always)]
    pub fn spare(&self, i: u32) -> u32 { self.tokens[i as usize].saturating_sub(1) }

    /// Takes tokens from an agent, at most what it has. They must go somewhere: `owe` them, `give` them or `lay` them down.
    pub fn take(&mut self, i: u32, n: u32) -> u32 {
        let n = n.min(self.tokens[i as usize]);
        self.tokens[i as usize] -= n;
        n
    }
    /// Gives tokens that somebody else had.
    pub fn give(&mut self, i: u32, n: u32, from: u64) {
        if n == 0 { return; }
        self.tokens[i as usize] += n;
        self.counts.moved += n as u64;
        let to = self.name(i);
        self.tell(Event::Tokens { from, to, n });
    }
    pub fn lay(&mut self, i: u32, n: u32) { self.ground[i as usize] += n; }

    /// Tokens that were taken from somebody go to `to`. They arrive when the phase is over, all at once.
    /// `other` is who is meant by the winner or by the other end.
    pub fn owe(&mut self, n: u32, from: u64, to: To, other: u64) { if n > 0 { self.dues.push(Due { n, from, to, other }); } }

    /// Tokens out of the reserve, or made anew where it is empty.
    pub fn fresh(&mut self, n: u32) -> u32 {
        let old = (n as u64).min(self.reserve);
        self.reserve -= old;
        self.made += n as u64 - old;
        n
    }

    /// Deals out all that is on its way. Everybody is seen as it was before the first token arrives.
    pub fn settle(&mut self) {
        // Where nobody is left to get anything, it leaves the world.
        if self.live.is_empty() && !self.dues.is_empty() { self.reserve += self.dues.drain(..).map(|d| d.n as u64).sum::<u64>(); self.scene(Scene::Deal); }
        if self.dues.is_empty() { self.graves.clear(); return; }
        let mut dues = std::mem::take(&mut self.dues);
        // In an order that hangs on names only.
        dues.sort_unstable_by_key(|d| (d.to as u8, d.from, d.other, d.n));
        let mut gets: Vec<(u32, u32, u64)> = vec![];
        let mut falls: Vec<(u32, u32, u64)> = vec![];
        let mut lost = 0u64;
        let crowd = Crowd::default();
        let mut from = 0;
        while from < dues.len() {
            // All that goes to the same kind of payee is dealt together where that is one pot for the whole world.
            let to = dues[from].to;
            let end = from + dues[from..].iter().take_while(|d| d.to == to).count();
            let part = &dues[from..end];
            from = end;
            let all: u64 = part.iter().map(|d| d.n as u64).sum();
            let whole = |w: &World, fits: &dyn Fn(u32) -> bool| -> Vec<u32> { w.live.iter().copied().filter(|&i| fits(i)).collect() };
            let now = self.step as u32;
            match to {
                To::Reserve => lost += all,
                To::Poorest => self.fill(whole(self, &|_| true), all, NOBODY, &mut gets),
                To::Newborns => { let who = whole(self, &|i| now - self.born[i as usize] <= 1 && self.parents[i as usize][0] != NOBODY); self.share(who, all, 1, &crowd, &mut gets, &mut lost); }
                To::Parents => { let who = whole(self, &|i| self.bred[i as usize] > 0 && now + 1 - self.bred[i as usize] <= 1); self.share(who, all, 2, &crowd, &mut gets, &mut lost); }
                To::NotParents => { let who = whole(self, &|i| self.bred[i as usize] == 0 || now + 1 - self.bred[i as usize] > 1); self.share(who, all, 3, &crowd, &mut gets, &mut lost); }
                To::Anybody => self.scatter(all, 4, &crowd, &mut gets, &mut lost),
                To::ByWealth => self.by_wealth(all, &crowd, &mut gets, &mut lost),
                To::Springs => {
                    let mut who: Vec<(u64, u32, u32)> = self.live.iter().filter(|&&i| self.springs[i as usize] > 0).map(|&i| (self.name(i), i, self.springs[i as usize])).collect();
                    who.sort_unstable();
                    let holes: Vec<u32> = who.iter().flat_map(|&(_, i, n)| std::iter::repeat_n(i, n as usize)).collect();
                    if holes.is_empty() { self.scatter(all, 5, &crowd, &mut gets, &mut lost); } else { self.deal(&holes, all, 5, NOBODY, &mut gets); }
                }
                _ => for d in part { self.near(*d, &crowd, &mut gets, &mut falls, &mut lost); }
            }
        }
        self.reserve += lost;
        gets.sort_unstable_by_key(|g| (self.name(g.0), g.2, g.1));
        for (i, n, from) in gets { self.give(i, n, from); }
        for (i, n, from) in falls {
            self.ground[i as usize] += n;
            let to = self.name(i);
            self.tell(Event::Ground { from, to, n });
        }
        dues.clear();
        self.dues = dues;
        self.graves.clear();
        self.scene(Scene::Deal);
    }

    /// Payees that hang on who had the tokens.
    fn near(&self, d: Due, crowd: &Crowd, gets: &mut Vec<(u32, u32, u64)>, falls: &mut Vec<(u32, u32, u64)>, lost: &mut u64) {
        let home = self.find(d.from);
        let (near, parents): (Vec<u32>, [u64; 2]) = match home {
            Some(i) => (self.neighbours(i).collect(), self.parents[i as usize]),
            None => self.graves.get(&d.from).map_or((vec![], [NOBODY; 2]), |g| (g.near.iter().filter_map(|&v| self.find(v)).collect(), g.parents)),
        };
        let all = d.n as u64;
        let stranger = |i: u32| !related(d.from, parents, self.name(i), self.parents[i as usize]);
        let who: Vec<u32> = match d.to {
            To::Back => home.into_iter().collect(),
            To::Winner | To::OtherEnd => self.find(d.other).into_iter().collect(),
            To::Ground => {
                if let Some(i) = home { falls.push((i, d.n, d.from)); return; }
                let mut parts = vec![];
                self.deal(&near, all, 6, d.from, &mut parts);
                if near.is_empty() { *lost += all; }
                falls.extend(parts);
                return;
            }
            To::PoorestNeighbour if !near.is_empty() => return self.fill(near, all, d.from, gets),
            To::Liked => {
                // Nobody hears what is said here: that would change what others see before their tokens arrive.
                let likes: Vec<f64> = match home {
                    Some(i) => { let looks = crowd.looks.get_or_init(|| self.look()); (0..near.len()).map(|k| looks.each(i, k, To2::Gift)).collect() }
                    None => near.iter().map(|&j| self.liked(d.from, j)).collect(),
                };
                let (some, weights): (Vec<u32>, Vec<f64>) = near.iter().zip(likes).filter(|x| x.1 > 0.0).unzip();
                if some.is_empty() { near } else {
                    let mut parts = vec![];
                    apportion(&weights, d.n, |k| self.luck(Why::Settle, mix2(13, d.from), self.name(some[k])), &mut parts);
                    gets.extend(some.into_iter().zip(parts).filter(|g| g.1 > 0).map(|(j, n)| (j, n, d.from)));
                    return;
                }
            }
            To::Children => {
                let all = crowd.children.get_or_init(|| {
                    let mut all = Names::<Vec<u32>>::default();
                    for &i in &self.live { for p in self.parents[i as usize] { if p != NOBODY { all.entry(p).or_default().push(i); } } }
                    all
                });
                all.get(&d.from).cloned().unwrap_or(near)
            }
            To::NotRelatives => {
                let some: Vec<u32> = near.iter().copied().filter(|&i| stranger(i)).collect();
                if some.is_empty() {
                    // Anybody who is no relative. Nearly all are none, so a few draws find one.
                    let who = self.order(crowd);
                    for k in 0..d.n {
                        let one = (0..32).filter(|_| !who.is_empty()).map(|t| who[below(self.luck(Why::Settle, mix2(9, d.from), (k as u64) << 8 | t), who.len() as u32) as usize]).find(|&i| stranger(i) && Some(i) != home);
                        match one { Some(i) => gets.push((i, 1, d.from)), None => *lost += 1 }
                    }
                    return;
                }
                some
            }
            _ => near,
        };
        let other = if d.to == To::Liked { NOBODY } else { d.other };
        if who.is_empty() { self.scatter(all, mix2(7, d.from), crowd, gets, lost) } else { self.deal(&who, all, mix2(8, d.from ^ other), d.from, gets) }
    }

    /// Evenly, and what does not divide goes to some by chance.
    fn deal(&self, who: &[u32], n: u64, luck: u64, from: u64, gets: &mut Vec<(u32, u32, u64)>) {
        if who.is_empty() || n == 0 { return; }
        let (each, rest) = ((n / who.len() as u64) as u32, (n % who.len() as u64) as usize);
        let mut order: Vec<(u64, u64, u32)> = who.iter().enumerate().map(|(k, &i)| (mix2(self.luck(Why::Settle, luck, self.name(i)), twin(who, k)), self.name(i), i)).collect();
        if rest > 0 { order.sort_unstable(); }
        gets.extend(order.into_iter().enumerate().map(|(k, o)| (o.2, each + (k < rest) as u32, from)).filter(|g| g.1 > 0));
    }
    fn share(&self, who: Vec<u32>, n: u64, luck: u64, crowd: &Crowd, gets: &mut Vec<(u32, u32, u64)>, lost: &mut u64) { if who.is_empty() { self.scatter(n, luck, crowd, gets, lost) } else { self.deal(&who, n, luck, NOBODY, gets) } }

    /// Every token to somebody drawn by chance.
    fn scatter(&self, n: u64, luck: u64, crowd: &Crowd, gets: &mut Vec<(u32, u32, u64)>, lost: &mut u64) {
        if self.live.is_empty() { *lost += n; return; }
        let who = self.order(crowd);
        // More than some for everybody go out evenly first.
        let each = (n / who.len() as u64).saturating_sub(4);
        if each > 0 { gets.extend(who.iter().map(|&i| (i, each as u32, NOBODY))); }
        for k in 0..n - each * who.len() as u64 { gets.push((who[below(self.luck(Why::Settle, mix2(luck, 0xA), k), who.len() as u32) as usize], 1, NOBODY)); }
    }
    fn by_wealth(&self, n: u64, crowd: &Crowd, gets: &mut Vec<(u32, u32, u64)>, lost: &mut u64) {
        let who = self.order(crowd);
        let mut sum = 0u64;
        let up: Vec<u64> = who.iter().map(|&i| { sum += self.tokens[i as usize] as u64; sum }).collect();
        if sum == 0 { return self.scatter(n, 0xB, crowd, gets, lost); }
        for k in 0..n {
            let ticket = (self.luck(Why::Settle, 0xB, k) as u128 * sum as u128 >> 64) as u64;
            gets.push((who[up.partition_point(|&u| u <= ticket)], 1, NOBODY));
        }
    }
    /// Raises the poorest to one level, as high as the tokens reach. What is left goes to some of them by chance.
    fn fill(&self, who: Vec<u32>, n: u64, from: u64, gets: &mut Vec<(u32, u32, u64)>) {
        let mut who: Vec<(u32, u64, u32)> = who.into_iter().map(|i| (self.tokens[i as usize], self.luck(Why::Settle, 0xC ^ from, self.name(i)), i)).collect();
        if who.is_empty() { return; }
        who.sort_unstable();
        let (mut some, mut sum) = (0u64, 0u64);
        // So many of the poorest can be raised to the level of the next one.
        while some < who.len() as u64 && who[some as usize].0 as u64 * some - sum <= n { sum += who[some as usize].0 as u64; some += 1; }
        let (level, rest) = ((n + sum) / some, (n + sum) % some);
        let mut some: Vec<(u64, u32, u32)> = who[..some as usize].iter().map(|x| (x.1, x.0, x.2)).collect();
        some.sort_unstable();
        gets.extend(some.into_iter().enumerate().map(|(k, x)| (x.2, (level - x.1 as u64) as u32 + ((k as u64) < rest) as u32, from)).filter(|g| g.1 > 0));
    }
    fn order<'a>(&self, crowd: &'a Crowd) -> &'a [u32] { crowd.order.get_or_init(|| self.in_order()) }
    /// All who live, in an order that hangs on names only.
    pub fn in_order(&self) -> Vec<u32> {
        let mut who = self.live.clone();
        who.sort_unstable_by_key(|&i| self.name(i));
        who
    }

    // ---------------------------- links

    /// The contract for every new link: whether there is room at both ends, and whether `payer` can pay and keep a token.
    /// `old`, if there is one, is a link that would end first: an agent and the place in its list. `gap`: it closes the gap of a dead one.
    fn may(&self, payer: u32, i: u32, j: u32, old: Option<(u32, usize)>, gap: bool) -> bool {
        let l = &self.law;
        let ends = old.map(|(a, k)| { let x = self.links[a as usize][k]; [(a, x.held), (x.to, self.links[x.to as usize][x.rev as usize].held)] });
        // Links and tokens of an agent once the old link is gone and what it held came back.
        let then = |x: u32| match ends.iter().flatten().find(|e| e.0 == x) { Some(e) => (self.degree(x) - 1, self.tokens[x as usize] + e.1 as u32), None => (self.degree(x), self.tokens[x as usize]) };
        let room = |x: u32| {
            let (links, tokens) = then(x);
            // What the other end is paid for the link counts for its room.
            let keeps = if x == payer { tokens.saturating_sub(l.price) } else if l.price_to == To::OtherEnd { tokens + l.price } else { tokens };
            // Where the network must stay whole, a link too many is no reason to refuse one: it is handed on later. So is no link that only changes its other end.
            let easy = !l.crowded.ends() && (gap || links < self.degree(x));
            (l.most_links == 0 || links < l.most_links as usize) && (l.room == Room::Free || easy || links < keeps as usize)
        };
        i != j && !self.linked(i, j) && room(i) && room(j) && (l.price == 0 || then(payer).1 > l.price)
    }

    /// Whether an agent may have one more link, as it stands.
    pub fn has_room(&self, i: u32) -> bool {
        let (l, links) = (&self.law, self.degree(i));
        (l.most_links == 0 || links < l.most_links as usize) && (l.room == Room::Free || links < self.tokens[i as usize] as usize)
    }

    /// As `link`, but in place of the link between the two agents `old`. Its room and the tokens it held come free for
    /// the new one, and it only ends if the new one can be made. False also if it is gone already: a link cannot be handed over twice.
    pub fn link_instead(&mut self, payer: u32, i: u32, j: u32, old: (u32, u32)) -> bool {
        let Some(k) = self.between(old.0, old.1) else { return false };
        if !self.may(payer, i, j, Some((old.0, k)), false) { return false; }
        self.cut(old.0, k);
        self.pay_and_tie(payer, i, j);
        true
    }

    /// The only way in which a link is made while a world runs. `payer` wants it: it pays the price, and keeps at
    /// least one token. False if there is no room, no money, or a link already.
    pub fn link(&mut self, payer: u32, i: u32, j: u32) -> bool {
        let good = self.may(payer, i, j, None, false);
        if good { self.pay_and_tie(payer, i, j); }
        good
    }
    /// As `link`, to close the gap of a dead one.
    pub fn mend(&mut self, payer: u32, i: u32, j: u32) -> bool {
        let good = self.may(payer, i, j, None, true);
        if good { self.pay_and_tie(payer, i, j); }
        good
    }
    fn pay_and_tie(&mut self, payer: u32, i: u32, j: u32) {
        let price = self.law.price;
        let paid = self.take(payer, price);
        if self.law.price_to == To::Held && (payer == i || payer == j) {
            let (a, b) = if payer == i { (paid, 0) } else { (0, paid) };
            self.tie(i, j, a as u16, b as u16);
        } else {
            self.tie(i, j, 0, 0);
            let to = if self.law.price_to == To::Held { To::OtherEnd } else { self.law.price_to };
            let other = self.name(if payer == i { j } else { i });
            self.owe(paid, self.name(payer), to, other);
        }
    }
    fn tie(&mut self, i: u32, j: u32, a: u16, b: u16) {
        let (x, y) = (self.degree(i) as u32, self.degree(j) as u32);
        // It counts as if both had given, else nobody would ever begin where only who gave gets something.
        let new = Link { to: j, rev: y, held: a, did: 0, staked: 0, gave: 1, idle: 0, width: 1 };
        self.links[i as usize].push(new);
        self.links[j as usize].push(Link { to: i, rev: x, held: b, ..new });
        let m = self.law.says();
        if m > 0 { for (k, n) in [(i, x), (j, y)] { self.words[k as usize].resize((n as usize + 1) * m, 0); } }
        self.link_count += 1;
        self.counts.linked += 1;
        let (a, b) = (self.name(i), self.name(j));
        self.tell(Event::Linked(a, b));
    }

    /// The only way in which a link ends. What it held goes back to who paid it. The last link of `i` moves to place `k`.
    pub fn cut(&mut self, i: u32, k: usize) {
        let l = self.links[i as usize][k];
        let back = self.links[l.to as usize][l.rev as usize].held;
        self.drop_end(i, k);
        self.drop_end(l.to, l.rev as usize);
        self.link_count -= 1;
        self.counts.cut += 1;
        self.tokens[i as usize] += l.held as u32;
        self.tokens[l.to as usize] += back as u32;
        let (a, b) = (self.name(i), self.name(l.to));
        self.tell(Event::Cut(a, b));
    }
    fn drop_end(&mut self, i: u32, k: usize) {
        let mine = &mut self.links[i as usize];
        mine.swap_remove(k);
        if let Some(&Link { to, rev, .. }) = mine.get(k) { self.links[to as usize][rev as usize].rev = k as u32; }
        let m = self.law.says();
        if m > 0 {
            let words = &mut self.words[i as usize];
            let last = words.len() - m;
            words.copy_within(last.., k * m);
            words.truncate(last);
        }
    }
    /// Deals all links out again by chance, to see whether the structure is made or only left over. Everybody keeps its tokens,
    /// its mind and how many links it has, and the network lies in as many pieces as before. No rule does this.
    pub fn deal_links(&mut self, seed: u64) {
        let edges = crate::deal::whole_twin(&self.net(), seed);
        let order = self.in_order();
        let mut next = vec![0u32; self.id.len()];
        for (a, b) in edges {
            let (i, j) = (order[a as usize], order[b as usize]);
            let (x, y) = (next[i as usize], next[j as usize]);
            for (i, k, to, rev) in [(i, x, j, y), (j, y, i, x)] {
                next[i as usize] += 1;
                let l = &mut self.links[i as usize][k as usize];
                *l = Link { to, rev, idle: 0, width: 1, ..*l };
            }
        }
    }

    pub fn cut_between(&mut self, i: u32, j: u32) -> bool { self.between(i, j).map(|k| self.cut(i, k)).is_some() }

    /// Something went over this link.
    pub fn use_link(&mut self, i: u32, k: usize) {
        let l = &mut self.links[i as usize][k];
        l.idle = 0;
        let (to, rev) = (l.to, l.rev);
        self.links[to as usize][rev as usize].idle = 0;
    }

    /// Nobody keeps more links than it may have.
    fn trim(&mut self) {
        if self.law.crowded == Crowded::Hand && self.law.room != Room::Free { self.hand_on(); }
        let looks = (self.law.crowded == Crowded::Mind).then(|| self.look());
        if let Some(l) = &looks { self.heard(l); }
        self.give_up(looks);
    }

    /// Who has more links than tokens lets go of those whose two ends share a neighbour. If that is not enough, the neighbour
    /// with the most room takes others over. The network stays whole, so one after another must do it, by luck.
    fn hand_on(&mut self) {
        let mut crowded: Vec<(u64, u32)> = self.live.iter().filter(|&&i| self.degree(i) > self.tokens[i as usize] as usize).map(|&i| (self.luck(Why::Trim, self.name(i), NOBODY), i)).collect();
        crowded.sort_unstable();
        // Whose neighbour somebody is, as far as it is known here.
        let mut beside = vec![u32::MAX; self.id.len()];
        for (_, i) in crowded {
            let over = |w: &World| w.degree(i) > w.tokens[i as usize] as usize;
            let mut near: Vec<(u8, u64, u32)> = self.links[i as usize].iter().map(|l| (255 - l.idle, pair(self, Why::Trim, i, l.to), l.to)).collect();
            near.sort_unstable();
            for x in &near { beside[x.2 as usize] = i; }
            for &(_, _, x) in &near {
                if !over(self) { break; }
                if self.neighbours(x).any(|c| beside[c as usize] == i) { beside[x as usize] = u32::MAX; self.cut_between(i, x); }
            }
            if !over(self) { continue; }
            let room = |w: &World, y: u32| w.tokens[y as usize] as i64 - w.degree(y) as i64;
            let Some(y) = self.neighbours(i).max_by_key(|&y| (room(self, y), self.name(y))) else { continue };
            for (_, _, x) in near {
                if !over(self) || room(self, y) <= 0 { break; }
                if x != y && beside[x as usize] == i { self.link_instead(y, y, x, (i, x)); }
            }
        }
    }

    /// So many links an agent has too many, where such links end.
    fn too_many(&self, i: u32) -> usize {
        let l = &self.law;
        let most = if !l.crowded.ends() || l.room == Room::Free { usize::MAX } else { self.tokens[i as usize] as usize }.min(if l.most_links == 0 { usize::MAX } else { l.most_links as usize });
        self.degree(i).saturating_sub(most)
    }
    /// Links that are too many end, the least liked first where minds say so, then the longest unused, else by chance.
    fn give_up(&mut self, looks: Option<Looks>) {
        let who: Vec<u32> = self.live.iter().copied().filter(|&i| self.too_many(i) > 0).collect();
        let said = Said::new(self, looks, self.law.crowded == Crowded::Mind);
        let worst = |w: &World, i: u32| -> Vec<(u64, u64)> {
            let likes = |j: u32| if w.law.crowded == Crowded::Mind { said.about(w, i, j, To2::Keep) } else { 0.0 };
            let mut all: Vec<(f64, (u8, u64, u64))> = w.links[i as usize].iter().map(|l| (likes(l.to), (255 - l.idle, pair(w, Why::Trim, i, l.to), w.name(l.to)))).collect();
            all.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            all[..w.too_many(i)].iter().map(|x| (w.name(i).min(x.1 .2), w.name(i).max(x.1 .2))).collect()
        };
        let cut = |w: &mut World, gone: Vec<(u64, u64)>| for (a, b) in gone { let (i, j) = (w.at[&a], w.at[&b]); w.cut_between(i, j); };
        if self.law.trim_turns == Turns::Together {
            let mut gone: Vec<(u64, u64)> = who.into_iter().flat_map(|i| worst(self, i)).collect();
            gone.sort_unstable();
            gone.dedup();
            cut(self, gone);
        } else {
            for i in in_turn(self, who, self.law.trim_turns) {
                let gone = worst(self, i);
                if !gone.is_empty() { self.tell(Event::Turn); cut(self, gone); }
            }
        }
    }

    // ---------------------------- agents

    fn settle_at(&mut self, id: u64, tokens: u32, mind: Mind, parents: [u64; 2]) -> u32 {
        let now = self.step as u32;
        let i = self.free.pop().unwrap_or(self.id.len() as u32);
        if i as usize == self.id.len() {
            self.id.push(id); self.tokens.push(tokens); self.ground.push(0); self.born.push(now); self.since.push(now); self.mind.push(mind); self.parents.push(parents);
            self.bred.push(0); self.gain.push(0); self.taker.push(id); self.way.push(NOBODY); self.springs.push(0); self.links.push(vec![]); self.words.push(vec![]); self.spot.push(0);
        } else {
            let u = i as usize;
            (self.id[u], self.tokens[u], self.ground[u], self.born[u], self.since[u], self.mind[u], self.parents[u]) = (id, tokens, 0, now, now, mind, parents);
            (self.bred[u], self.gain[u], self.taker[u], self.way[u], self.springs[u]) = (0, 0, id, NOBODY, 0);
        }
        self.spot[i as usize] = self.live.len() as u32;
        self.live.push(i);
        self.at.insert(id, i);
        i
    }

    /// A child, still without links. Its tokens were taken from its parent (or its parents) before.
    pub fn spawn(&mut self, parent: u32, mate: Option<u32>, tokens: u32, mind: Mind) -> u32 {
        let (p, now) = (self.name(parent), self.step as u32);
        let id = self.luck(Why::Birth, p, 0) | 1;
        let i = self.settle_at(id, tokens, mind, [p, mate.map_or(NOBODY, |m| self.name(m))]);
        self.bred[parent as usize] = now + 1;
        self.counts.births += 1;
        self.tell(Event::Born { child: id, parent: p });
        i
    }

    /// These are about to die, all at the same moment. If their minds have a say in what comes after them, they speak now.
    pub fn last_words(&mut self, who: &[u32]) {
        if self.law.gap != Gap::Mind && !self.law.to_liked() { return; }
        let looks = self.look();
        for &i in who {
            let (near, will) = self.neighbours(i).enumerate().map(|(k, j)| (self.name(j), looks.each(i, k, To2::Gift))).unzip();
            self.graves.insert(self.name(i), Grave { near, parents: self.parents[i as usize], will });
        }
    }
    /// The same for one who dies alone. `said` was asked before others died.
    pub fn last_word(&mut self, i: u32, said: &Said) {
        if self.law.gap != Gap::Mind && !self.law.to_liked() { return; }
        let (near, will) = self.neighbours(i).map(|j| (self.name(j), said.about(self, i, j, To2::Gift))).unzip();
        self.graves.insert(self.name(i), Grave { near, parents: self.parents[i as usize], will });
    }
    /// How much a dead one liked somebody who was its neighbour.
    pub fn liked(&self, dead: u64, j: u32) -> f64 { self.graves.get(&dead).and_then(|g| g.near.iter().position(|&n| n == self.name(j)).map(|k| g.will[k])).unwrap_or(f64::NEG_INFINITY) }

    /// An agent goes. Its links end, a spring at its place goes to its richest neighbour, and its tokens go where the law says.
    pub fn bury(&mut self, i: u32) {
        let u = i as usize;
        let id = self.name(i);
        let near: Vec<u64> = self.neighbours(i).map(|j| self.name(j)).collect();
        if self.springs[u] > 0 {
            match self.neighbours(i).max_by_key(|&j| (self.tokens[j as usize], self.luck(Why::Settle, id, self.name(j)))) {
                Some(j) => self.springs[j as usize] += self.springs[u],
                None => self.homeless += self.springs[u],
            }
        }
        while let Some(k) = self.degree(i).checked_sub(1) { self.cut(i, k); }
        let (left, lay) = (std::mem::take(&mut self.tokens[u]), std::mem::take(&mut self.ground[u]));
        let parents = self.parents[u];
        self.graves.entry(id).or_insert(Grave { near, parents, will: vec![] });
        self.owe(left, id, self.law.dead_to, NOBODY);
        self.owe(lay, id, To::Ground, NOBODY);
        self.id[u] = NOBODY;
        self.springs[u] = 0;
        self.at.remove(&id);
        self.free.push(i);
        let at = self.spot[u] as usize;
        self.live.swap_remove(at);
        if let Some(&moved) = self.live.get(at) { self.spot[moved as usize] = at as u32; }
        self.counts.deaths += 1;
        self.tell(Event::Died(id));
    }

    /// Another mind moves in, a copy of the one of `from`.
    pub fn move_in(&mut self, i: u32, mind: Mind, from: u64) {
        if self.mind[i as usize].name == mind.name { return; }
        self.mind[i as usize] = mind;
        self.since[i as usize] = self.step as u32;
        self.counts.changed += 1;
        let of = self.name(i);
        self.tell(Event::Mind { of, from });
    }

    // ---------------------------- for those who watch

    #[inline(always)]
    pub fn tell(&mut self, e: Event) { if let Some(s) = &mut self.story { s.push(e); } }
    /// A part of a phase is over: so the world stands now.
    pub fn scene(&mut self, scene: Scene) { self.scene_with(scene, |_, _| {}); }
    /// As `scene`, where tokens lie as stakes that the state itself does not know. Nothing is asked if nobody watches.
    pub fn scene_with(&mut self, scene: Scene, add: impl FnOnce(&World, &mut State)) {
        if self.story.is_none() { return; }
        let mut state = State::of(self);
        add(self, &mut state);
        self.tell(Event::Scene(scene, Box::new(state)));
    }
    /// Tokens on their way, and who had them.
    pub fn on_the_way(&self) -> Vec<(u64, u32)> {
        let mut all: Vec<(u64, u32)> = self.dues.iter().map(|d| (d.from, d.n)).collect();
        all.sort_unstable();
        all.dedup_by(|b, a| { let same = a.0 == b.0; if same { a.1 += b.1; } same });
        all
    }

    // ---------------------------- checks

    /// All tokens there are, wherever they are. This never changes, except for `made`.
    pub fn total(&self) -> u64 {
        let here = self.live.iter().map(|&i| i as usize).map(|i| self.tokens[i] as u64 + self.ground[i] as u64 + self.links[i].iter().map(|l| l.held as u64).sum::<u64>()).sum::<u64>();
        here + self.reserve + self.dues.iter().map(|d| d.n as u64).sum::<u64>()
    }

    /// What must always hold. The tests ask after every step.
    pub fn check(&self) -> Result<(), String> {
        let bad = |why: String| Err(format!("step {}: {why}", self.step));
        if self.total() != self.law.tokens as u64 + self.made { return bad(format!("{} tokens in place of {}", self.total(), self.law.tokens as u64 + self.made)); }
        let mut ends = 0;
        for &i in &self.live {
            if self.id[i as usize] == NOBODY || self.at.get(&self.name(i)) != Some(&i) { return bad(format!("place {i} has no name")); }
            if self.words[i as usize].len() != self.degree(i) * self.law.says() { return bad(format!("the words that place {i} heard do not fit its links")); }
            let mut seen = std::collections::HashSet::new();
            for (k, l) in self.links[i as usize].iter().enumerate() {
                ends += 1;
                let back = self.links[l.to as usize].get(l.rev as usize);
                if l.to == i || !seen.insert(l.to) || back.is_none_or(|b| b.to != i || b.rev as usize != k || b.idle != l.idle || b.width != l.width) { return bad(format!("a link of place {i} is broken")); }
            }
        }
        if ends != 2 * self.link_count || self.live.len() != self.at.len() || self.live.len() + self.free.len() != self.id.len() { return bad("the counts are wrong".into()); }
        Ok(())
    }

    /// The whole state in one number that does not hang on places in memory.
    pub fn fingerprint(&self) -> u64 {
        let mut all = self.reserve ^ self.made << 32;
        for &i in &self.live {
            let u = i as usize;
            let mut h = [self.tokens[u] as u64, self.ground[u] as u64, self.mind[u].name, self.born[u] as u64, self.springs[u] as u64, self.way[u]].into_iter().fold(self.name(i), mix2);
            let m = self.law.says();
            for (k, l) in self.links[u].iter().enumerate() {
                let words = self.words[u][k * m..(k + 1) * m].iter().map(|&x| x as u64);
                h = h.wrapping_add([l.held as u64, l.did as u64, l.staked as u64, l.gave as u64, l.idle as u64, l.width as u64].into_iter().chain(words).fold(self.name(l.to), mix2));
            }
            all = all.wrapping_add(mix2(h, 0xF1));
        }
        self.debts.iter().fold(all, |h, d| h.wrapping_add(mix2(mix2(d.by, d.to), mix2(d.n as u64, d.due))))
    }

    /// The same world, with everybody at another place in memory, and all lists in another order.
    pub fn shuffled(&self, luck: u64) -> World {
        let mut w = self.clone();
        let n = self.id.len();
        let order = |n: usize, salt: u64| { let mut v: Vec<u32> = (0..n as u32).collect(); v.sort_by_key(|&k| mix2(luck ^ salt, k as u64)); v };
        // Place `i` moves to `to[i]`.
        let to = order(n, 1);
        let lists: Vec<Vec<u32>> = (0..n).map(|i| order(self.links[i].len(), 2 + i as u64)).collect();
        for i in 0..n {
            let j = to[i] as usize;
            (w.id[j], w.tokens[j], w.ground[j], w.born[j], w.since[j], w.mind[j], w.parents[j]) = (self.id[i], self.tokens[i], self.ground[i], self.born[i], self.since[i], self.mind[i].clone(), self.parents[i]);
            (w.bred[j], w.gain[j], w.taker[j], w.way[j], w.springs[j]) = (self.bred[i], self.gain[i], self.taker[i], self.way[i], self.springs[i]);
            w.links[j] = vec![Link { to: 0, rev: 0, held: 0, did: 0, staked: 0, gave: 0, idle: 0, width: 1 }; self.links[i].len()];
            for (k, l) in self.links[i].iter().enumerate() { w.links[j][lists[i][k] as usize] = Link { to: to[l.to as usize], rev: lists[l.to as usize][l.rev as usize], ..*l }; }
            let m = self.law.says();
            w.words[j] = vec![0; self.words[i].len()];
            if m > 0 { for (k, words) in self.words[i].chunks_exact(m).enumerate() { w.words[j][lists[i][k] as usize * m..][..m].copy_from_slice(words); } }
            if self.id[i] != NOBODY { w.at.insert(self.id[i], j as u32); }
        }
        let mixed = |v: &[u32], salt: u64| order(v.len(), salt).into_iter().map(|k| to[v[k as usize] as usize]).collect();
        (w.live, w.free) = (mixed(&self.live, 1 << 40), mixed(&self.free, 1 << 41));
        for (k, &i) in w.live.iter().enumerate() { w.spot[i as usize] = k as u32; }
        w.debts = order(self.debts.len(), 1 << 42).into_iter().map(|k| self.debts[k as usize]).collect();
        w
    }
}

/// How often this one stands in the list before: a spring may stand twice at one agent.
fn twin(who: &[u32], k: usize) -> u64 { who[..k].iter().rev().take_while(|&&x| x == who[k]).count() as u64 }

fn related(a: u64, pa: [u64; 2], b: u64, pb: [u64; 2]) -> bool { pb.contains(&a) || pa.contains(&b) || pa.iter().any(|&p| p != NOBODY && pb.contains(&p)) }

/// A number between 0 and 1.
#[inline(always)]
pub fn unit(luck: u64) -> f64 { (luck >> 11) as f64 / (1u64 << 53) as f64 }

/// Luck of a link: the same from both ends.
pub fn pair(w: &World, why: Why, i: u32, j: u32) -> u64 { let (a, b) = (w.name(i), w.name(j)); w.luck(why, a.min(b), a.max(b)) }

/// Shares out `n` whole tokens by weights. What does not divide goes by the largest rest, and by luck where rests are alike.
/// `tie` must hang on names only. Without any weight all of it goes to the first best by luck.
pub fn apportion(weights: &[f64], n: u32, tie: impl Fn(usize) -> u64, out: &mut Vec<u32>) {
    out.clear();
    out.resize(weights.len(), 0);
    if weights.is_empty() || n == 0 { return; }
    // This runs for every agent in every step, and most have few neighbours: then no memory is asked for.
    const FEW: usize = 24;
    let (mut few, mut many) = ([(0.0, 0usize); FEW], vec![]);
    let some: &mut [(f64, usize)] = if weights.len() > FEW { many.resize(weights.len(), (0.0, 0)); &mut many } else { &mut few };
    let mut m = 0;
    for (k, &w) in weights.iter().enumerate() { if w > 0.0 { some[m] = (w, k); m += 1; } }
    let some = &mut some[..m];
    match some {
        [] => { out[(0..weights.len()).min_by_key(|&k| tie(k)).unwrap()] = n; return; }
        [one] => { out[one.1] = n; return; }
        _ => {}
    }
    some.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let sum: f64 = some.iter().map(|s| s.0).sum();
    let mut left = n;
    for s in some.iter_mut() {
        let (part, k) = (s.0 / sum * n as f64, s.1);
        out[k] = (part.floor() as u32).min(left);
        left -= out[k];
        s.0 = out[k] as f64 - part;
    }
    // Luck is asked only where two rests are alike.
    if left > 0 && (left as usize) < m { some.select_nth_unstable_by(left as usize, |a, b| a.0.total_cmp(&b.0).then_with(|| tie(a.1).cmp(&tie(b.1)))); }
    for s in some.iter().take(left as usize) { out[s.1] += 1; }
}

/// Draws one by weight. `tie` must hang on names only.
pub fn drawn(weights: impl Iterator<Item = (u32, u64)>) -> Option<usize> {
    weights.enumerate().filter(|(_, (w, _))| *w > 0).map(|(k, (w, luck))| (race(luck, w), luck, k)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|x| x.2)
}
