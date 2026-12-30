//! Who puts how many tokens where. Nothing moves yet.

use crate::life::phases::flow::weight;
use crate::life::phases::in_turn;
use crate::life::story::{Scene, State};
use crate::life::table::*;
use crate::life::world::{apportion, Why, World};
use std::collections::BinaryHeap;

/// All stakes in flat lists. The links of the agent at place `i` in memory stand from `from[i]` on, in their order.
pub struct Stakes {
    pub from: Vec<u32>,
    /// What this end staked at the other one, and what the other end staked here.
    pub out: Vec<u32>,
    pub on: Vec<u32>,
    /// What everybody staked at home, by place in memory.
    pub home: Vec<u32>,
}

impl Stakes {
    pub fn none(w: &World) -> Stakes {
        let mut from = vec![0; w.id.len()];
        let mut ends = 0;
        for &i in &w.live { from[i as usize] = ends; ends += w.degree(i) as u32; }
        Stakes { from, out: vec![0; ends as usize], on: vec![0; ends as usize], home: vec![0; w.id.len()] }
    }
    /// Agent `i` stakes so much at its neighbour `k`.
    pub fn lay(&mut self, w: &World, i: u32, k: usize, n: u32) {
        let l = &w.links[i as usize][k];
        self.out[self.from[i as usize] as usize + k] = n;
        self.on[(self.from[l.to as usize] + l.rev) as usize] = n;
    }
    /// For those who watch: so the stakes lie at the places of others, or on links.
    pub fn show(&self, w: &mut World) { w.scene_with(Scene::Stake, |w, state| self.lie(w, state)); }
    pub fn lie(&self, w: &World, state: &mut State) {
        for &i in &w.live { for (k, l) in w.links[i as usize].iter().enumerate() {
            let n = self.out[self.from[i as usize] as usize + k];
            if n > 0 { state.lay(w.name(i), w.name(l.to), n); }
        } }
    }
    /// Writes on every link what was staked, for minds and for the end of links. `most(at, to)` is the largest stake where this link leads to.
    pub fn note(&self, w: &mut World, most: impl Fn(usize, u32) -> f64) {
        for a in 0..w.live.len() {
            let i = w.live[a];
            let from = self.from[i as usize] as usize;
            for k in 0..w.degree(i) {
                let l = &mut w.links[i as usize][k];
                let n = self.out[from + k];
                (l.staked, l.did) = (n, if n == 0 { 1 } else if (n as f64) < most(from + k, l.to) { 2 } else { 3 });
                // The same as `use_link`, but each end sees both stakes and sets its own half: a walk to the other end costs more than all the rest.
                if n > 0 || self.on[from + k] > 0 { l.idle = 0; }
            }
        }
    }
}

/// Tokens that an agent may stake.
fn free(w: &World, i: u32) -> u32 { w.tokens[i as usize].saturating_sub(if w.law.room == Room::Bound { w.degree(i) as u32 } else { 0 }) }

/// What must stay at home whatever the mind says.
pub fn kept(share: f64, free: u32) -> u32 { if share > 0.0 && free > 0 { ((share * free as f64).ceil() as u32).clamp(1, free) } else { 0 } }

/// How minds and rules want tokens to be staked: how much an agent likes to stake at home, how much at its neighbour `k`,
/// and whether it stakes on several.
pub struct Wishes<H, A, S> { pub home: H, pub away: A, pub spreads: S }

impl<H: Fn(u32) -> f64, A: Fn(u32, usize) -> f64, S: Fn(u32) -> bool> Wishes<H, A, S> {
    /// How the tokens of one agent are parted between home, which comes first, and its neighbours. Nothing if it stakes nothing.
    fn weights(&self, w: &World, i: u32, out: &mut Vec<f64>) {
        let law = &w.law;
        let even = law.split == Split::Even;
        // On links the weight of home is that of staking nothing. A yes or no for each link needs no such thing.
        let at_home = !(even && law.contest == Fight::Links);
        let weight = |x: f64| if x > 0.0 { if even { 1.0 } else { x } } else { 0.0 };
        out.clear();
        out.push(if at_home { weight((self.home)(i)) } else { 0.0 });
        out.extend((0..w.degree(i)).map(|k| weight((self.away)(i, k))));
        if out.iter().all(|&x| x == 0.0) {
            // Who says yes to nothing stakes nothing. Who only says how much it likes each likes all alike.
            if even || law.split == Split::Best { return out.clear(); }
            out.fill(1.0);
        }
        if law.split == Split::Best {
            let most = out.iter().copied().fold(0.0, f64::max);
            for x in out { *x = (*x == most) as u8 as f64; }
        } else if law.split == Split::Either && !(self.spreads)(i) {
            let best = (0..out.len()).reduce(|a, b| if out[a] > out[b] || out[a] == out[b] && tie(w, i, a) < tie(w, i, b) { a } else { b }).unwrap();
            for (k, x) in out.iter_mut().enumerate() { *x = (k == best) as u8 as f64; }
        }
    }

    /// Everybody stakes at once, as `split` says.
    pub fn put(&self, w: &World) -> Stakes {
        let law = &w.law;
        let mut s = Stakes::none(w);
        match law.split {
            Split::PoorestFirst => rounds(w, &self.home, &self.away, Turns::Poorest, &mut s),
            Split::RichestFirst => rounds(w, &self.home, &self.away, Turns::Richest, &mut s),
            _ => {
                let (mut weights, mut parts) = (vec![], vec![]);
                for &i in &w.live {
                    let all = free(w, i);
                    if all == 0 { continue; }
                    let kept = kept(law.keep_home, all);
                    s.home[i as usize] = kept;
                    self.weights(w, i, &mut weights);
                    if weights.is_empty() { continue; }
                    apportion(&weights, all - kept, |k| tie(w, i, k), &mut parts);
                    s.home[i as usize] += parts[0];
                    for k in 1..parts.len() { if parts[k] > 0 { s.lay(w, i, k - 1, parts[k]); } }
                }
            }
        }
        // At a contested place all counts that lies there, also what nobody put there on purpose.
        if law.contest == Fight::Places {
            for &i in &w.live {
                let from = s.from[i as usize] as usize;
                s.home[i as usize] = free(w, i) - s.out[from..from + w.degree(i)].iter().sum::<u32>();
            }
        }
        s
    }
}

/// Luck between home, which is 0, and the neighbours of an agent.
fn tie(w: &World, i: u32, k: usize) -> u64 { w.luck(Why::Stake, w.name(i), if k == 0 { w.name(i) } else { w.name(w.links[i as usize][k - 1].to) }) }

/// Where places or links are decided one after another: how gladly everybody stakes where nothing is decided yet.
/// The weights are whole numbers, so that it does not matter in which order they are added up.
pub struct Open {
    from: Vec<u32>,
    each: Vec<u64>,
    home: Vec<u64>,
    sum: Vec<u64>,
    /// Tokens that were staked and are still with their agent. They are not staked again.
    laid: Vec<u32>,
    /// Tokens that must stay at home, as long as home is open.
    kept: Vec<u32>,
}

impl Open {
    pub fn new<H: Fn(u32) -> f64, A: Fn(u32, usize) -> f64, S: Fn(u32) -> bool>(w: &World, wishes: &Wishes<H, A, S>) -> Open {
        let (n, mut all) = (w.id.len(), vec![]);
        let mut o = Open { from: vec![0; n], each: vec![], home: vec![0; n], sum: vec![0; n], laid: vec![0; n], kept: vec![0; n] };
        for &i in &w.live {
            wishes.weights(w, i, &mut all);
            all.resize(w.degree(i) + 1, 0.0);
            let u = i as usize;
            (o.from[u], o.home[u], o.kept[u]) = (o.each.len() as u32, weight(all[0]), kept(w.law.keep_home, free(w, i)));
            o.each.extend(all[1..].iter().map(|&x| weight(x)));
            o.sum[u] = o.home[u] + o.each[o.from[u] as usize..].iter().sum::<u64>();
        }
        o
    }
    fn loose(&self, w: &World, i: u32) -> u32 { free(w, i).saturating_sub(self.laid[i as usize]) }
    /// What `i` stakes now at its neighbour `k`: of all that it has not staked yet, the part that this one has among those that are still open.
    pub fn away(&mut self, w: &World, i: u32, k: usize) -> u32 {
        let x = std::mem::take(&mut self.each[self.from[i as usize] as usize + k]);
        let n = self.part(w, i, k + 1, x);
        self.laid[i as usize] += n;
        n
    }
    /// The same at home. At a contested place all counts that lies there and is not to be staked elsewhere.
    pub fn home(&mut self, w: &World, i: u32) -> u32 {
        let u = i as usize;
        let x = std::mem::take(&mut self.home[u]);
        let part = self.part(w, i, 0, x);
        let all = self.loose(w, i);
        let n = if w.law.contest == Fight::Places && self.sum[u] == 0 { all } else { self.kept[u].min(all) + part };
        self.kept[u] = 0;
        self.laid[u] += n;
        n
    }
    fn part(&mut self, w: &World, i: u32, k: usize, x: u64) -> u32 {
        let sum = self.sum[i as usize];
        self.sum[i as usize] -= x;
        if x == 0 { return 0; }
        let shift = tie(w, i, k) as u128 * sum as u128 >> 64;
        ((self.loose(w, i).saturating_sub(self.kept[i as usize]) as u128 * x as u128 + shift) / sum as u128) as u32
    }
    /// These tokens were staked, and now another one has them.
    pub fn gone(&mut self, i: u32, n: u32) { self.laid[i as usize] -= n; }
}

/// Who has the largest stake at a place or on a link while the game goes on.
#[derive(Clone, Copy)]
struct Lead { spot: u32, turn: u32, claim: f64, alone: bool }
const NONE: u32 = u32::MAX;

/// One token after the other. In each round everybody puts one down, in the same order. It goes where the weight, divided
/// by one more than what already lies there from the same agent, is highest, but not where it leads alone already: such a spot
/// waits until somebody draws level. Who leads wherever it likes waits too, and comes again in the round after that.
fn rounds(w: &World, likes_home: &impl Fn(u32) -> f64, likes: &impl Fn(u32, usize) -> f64, turns: Turns, s: &mut Stakes) {
    let (law, ends) = (&w.law, s.out.len());
    let who = in_turn(w, w.live.clone(), turns);
    // A spot is where one agent may stake: one for each end of a link, then one for each home.
    let mut put = vec![0u32; ends + w.id.len()];
    let mut waits = vec![false; put.len()];
    let mut leads = vec![Lead { spot: NONE, turn: 0, claim: 0.0, alone: false }; if law.contest == Fight::Links { ends } else { w.id.len() }];
    // Where stakes meet: on the link, which has the smaller number of its two ends, or at the place. Nobody is met at home where links are contested.
    let from = s.from.clone();
    let meet = |i: u32, spot: u32| -> Option<usize> {
        let link = |k: u32| w.links[i as usize][(k - from[i as usize]) as usize];
        match (law.contest == Fight::Links, spot as usize >= ends) {
            (true, true) => None,
            (true, false) => { let l = link(spot); Some(spot.min(from[l.to as usize] + l.rev) as usize) }
            (false, true) => Some(i as usize),
            (false, false) => Some(link(spot).to as usize),
        }
    };
    let home = |i: u32| ends as u32 + i;
    // How much an agent likes to put its next token on a spot. Bits of positive numbers have the order of the numbers.
    let wish = |i: u32, spot: u32, there: u32| -> Option<(u64, u64, u32)> {
        let (x, other) = if spot == home(i) { (likes_home(i), i) } else { let k = (spot - from[i as usize]) as usize; (likes(i, k), w.links[i as usize][k].to) };
        (x > 0.0).then(|| ((x / (there as f64 + 1.0)).to_bits(), w.luck(Why::Stake, w.name(i), w.name(other)), spot))
    };
    let claim = |i: u32, spot: u32, there: u32| there as f64 * if spot == home(i) { law.home_weight } else { 1.0 };

    let mut left: Vec<u32> = vec![];
    let mut wishes: Vec<BinaryHeap<(u64, u64, u32)>> = vec![];
    for (turn, &i) in who.iter().enumerate() {
        let (all, h) = (free(w, i), home(i));
        let kept = kept(law.keep_home, all);
        put[h as usize] = kept;
        if kept > 0 { leads[i as usize] = Lead { spot: h, turn: turn as u32, claim: claim(i, h, kept), alone: true }; }
        left.push(all - kept);
        let spots = from[i as usize]..from[i as usize] + w.degree(i) as u32;
        wishes.push(if all > kept { spots.chain([h]).filter_map(|x| wish(i, x, put[x as usize])).collect() } else { BinaryHeap::new() });
    }

    let mut asleep = vec![false; who.len()];
    let mut now: Vec<u32> = (0..who.len() as u32).filter(|&t| left[t as usize] > 0).collect();
    let mut next: Vec<u32> = vec![];
    while !now.is_empty() {
        for &turn in &now {
            let t = turn as usize;
            let i = who[t];
            let spot = loop {
                let Some((_, _, spot)) = wishes[t].pop() else { break NONE };
                if !meet(i, spot).is_some_and(|m| leads[m].spot == spot && leads[m].alone) { break spot; }
                waits[spot as usize] = true;
            };
            if spot == NONE { asleep[t] = true; continue; }
            let there = &mut put[spot as usize];
            *there += 1;
            let there = *there;
            left[t] -= 1;
            if left[t] > 0 { next.push(turn); }
            wishes[t].extend(wish(i, spot, there));
            let Some(m) = meet(i, spot) else { continue };
            let (claim, lead) = (claim(i, spot, there), leads[m]);
            if lead.spot != spot && claim < lead.claim { continue; }
            if lead.spot != spot && lead.spot != NONE && std::mem::take(&mut waits[lead.spot as usize]) {
                let o = lead.turn as usize;
                wishes[o].extend(wish(who[o], lead.spot, put[lead.spot as usize]));
                if std::mem::take(&mut asleep[o]) && left[o] > 0 { next.push(lead.turn); }
            }
            if lead.spot != spot && claim == lead.claim { leads[m].alone = false; } else { leads[m] = Lead { spot, turn, claim, alone: true }; }
        }
        next.sort();
        std::mem::swap(&mut now, &mut next);
        next.clear();
    }

    for &i in &who {
        s.home[i as usize] = put[home(i) as usize];
        for k in 0..w.degree(i) { let n = put[from[i as usize] as usize + k]; if n > 0 { s.lay(w, i, k, n); } }
    }
}
