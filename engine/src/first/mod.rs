//! The algorithm of the first Graph of Life itself, not a likeness of it.
//!
//! The laws of `law.rs` cannot give it: there everybody acts once in a step and
//! chooses out of three answers. Here a step has two phases, birth and game,
//! and each agent asks a neural net with numbers about itself and every
//! neighbour. Every setting that the program of that project plays is here,
//! under its old name (`rules.rs`), in every combination it allows.
//!
//! `Luck` can be read from a tape: the old program writes down every number it
//! draws, and then this one must give the same world, link for link.
//! `lab/same.py luck` checks that. `hand.rs` has the rules that project wrote by
//! hand to take the place of brains; `deal` hands them out.

mod brain;
pub mod hand;
mod luck;
mod rounds;
mod rules;

pub use luck::Luck;
pub use rules::Rules;

use crate::layout::{Alive, Near};
use crate::rng::{mix, mix2};
use crate::structure::{self, Net, Reading};
use brain::Brain;
use hand::Hand;
use rules::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

const NONE: u32 = u32::MAX;

fn share_of_first(a: f64, b: f64) -> f64 {
    let (a, b) = (a.max(0.0), b.max(0.0));
    if a + b > 0.0 { a / (a + b) } else { 0.5 }
}

/// Yes or no. The brain says too whether its answer is a chance or a plain "more".
fn says_yes(y: &[f64], at: usize, mode: usize, luck: &mut Luck) -> bool {
    let (yes, no) = (y[at], y[at + 1]);
    if y[mode] > y[mode + 1] { return luck.unit() < share_of_first(yes, no); }
    if yes == no { return luck.unit() < 0.5; }
    yes > no
}

/// Adds in the order in which the old program's library adds, since the last digit can decide who gets a token.
fn sum_up(n: usize, v: &dyn Fn(usize) -> f64) -> f64 {
    if n < 8 { return (0..n).fold(0.0, |s, k| s + v(k)); }
    if n > 128 {
        let half = n / 2 - n / 2 % 8;
        return sum_up(half, v) + sum_up(n - half, &|k| v(half + k));
    }
    let whole = n - n % 8;
    let s: [f64; 8] = std::array::from_fn(|lane| (lane + 8..whole).step_by(8).fold(v(lane), |s, k| s + v(k)));
    (whole..n).fold(((s[0] + s[1]) + (s[2] + s[3])) + ((s[4] + s[5]) + (s[6] + s[7])), |s, k| s + v(k))
}

/// Splits tokens by weights: the whole parts first, then one each to the largest rests.
fn apportion(weights: &[f64], total: u32) -> Vec<u32> {
    let sum = sum_up(weights.len(), &|k| weights[k].max(0.0));
    let raw: Vec<f64> = weights.iter().map(|w| if sum > 0.0 { w.max(0.0) / sum } else { 1.0 / weights.len() as f64 } * total as f64).collect();
    let mut got: Vec<u32> = raw.iter().map(|x| x.floor() as u32).collect();
    let left = total.saturating_sub(got.iter().sum()) as usize;
    let mut order: Vec<usize> = (0..raw.len()).collect();
    order.sort_by(|&a, &b| (raw[b] - raw[b].floor()).total_cmp(&(raw[a] - raw[a].floor())));
    for &k in order.iter().take(left) { got[k] += 1; }
    got
}

fn first_best(v: &[f64]) -> usize {
    let mut best = 0;
    for k in 1..v.len() { if v[k] > v[best] { best = k; } }
    best
}

/// Six numbers for a sorted list: the least, the greatest, and four between.
fn six(v: &[f64]) -> [f64; 6] {
    if v.is_empty() { return [0.0; 6]; }
    [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|q| {
        let x = (v.len() - 1) as f64 * q;
        let (a, b) = (x.floor() as usize, x.ceil() as usize);
        let w = x - a as f64;
        if a == b { v[a] } else { (1.0 - w) * v[a] + w * v[b] }
    })
}

/// One name for a link, whichever end is named first.
fn key(a: u32, b: u32) -> (u32, u32) { (a.min(b), a.max(b)) }

fn amount_of(list: &[(u32, u32)], who: u32) -> u32 { list.iter().find(|x| x.0 == who).map_or(0, |x| x.1) }

#[derive(Clone, Copy)]
struct Tie {
    to: u32,
    /// The phase in which something last went over it, or in which it was made.
    active: i32,
    /// The iteration it was last paid for, or made in.
    paid: i32,
}

struct Agent {
    id: u32,
    tokens: u32,
    born: u32,
    parent: u32,
    brain: Arc<Brain>,
    /// The iteration in which this brain came here.
    since: u32,
    /// Links, in the order of the neighbours' names.
    ties: Vec<Tie>,
    /// To whom it wrote last: itself, then its neighbours of then, in order; and what.
    told: Vec<u32>,
    words: Vec<f64>,
    dead: bool,
    island: u32,
    /// Where the scout of this agent stands, if it is out.
    scout: u32,
    /// Of the last game, for brains that remember it: tokens before it, who took this place, who staked how much here.
    before: u32,
    taker: u32,
    staked: Vec<(u32, u32)>,
    /// Who gave how much in the last reproduction.
    gifts: Vec<(u32, u32)>,
}

impl Agent {
    fn wrote(&self, to: u32, m: usize) -> Option<&[f64]> {
        let k = if self.told.first() == Some(&to) { 0 } else { 1 + self.told.get(1..)?.binary_search(&to).ok()? };
        Some(&self.words[k * m..(k + 1) * m])
    }
    fn tie(&self, to: u32) -> Result<usize, usize> { self.ties.binary_search_by_key(&to, |t| t.to) }
    fn near(&self) -> impl Iterator<Item = u32> + '_ { self.ties.iter().map(|t| t.to) }
}

/// What everybody can see of an agent, as it was when the phase began.
struct Seen { tokens: f64, links: f64, around: [f64; 12] }

struct View {
    each: Vec<Seen>,
    /// Links that end soon if nothing goes over them. Only looked for where gifts can save them.
    risk: HashSet<(u32, u32)>,
    islands: HashMap<u32, [f64; 4]>,
}

/// What happened since the counts were last taken. Everything is a sum.
#[derive(Clone, Copy, Debug, Default)]
struct Counts {
    steps: u64,
    agents: u64,
    players: u64,
    births: u64,
    given: f64,
    child_links: u64,
    handed: u64,
    starved: u64,
    aged: u64,
    cut_off: u64,
    won: u64,
    revolts: u64,
    spreads: u64,
    home: u64,
    staked: u64,
    links_cut: u64,
    gifts: u64,
    strangers: u64,
}

pub struct First {
    pub r: Rules,
    pub luck: Luck,
    pub iteration: u32,
    agents: Vec<Agent>,
    /// Where the agent of this name stands in `agents`.
    at: Vec<u32>,
    next_brain: u32,
    next_island: u32,
    phase: i32,
    in_game: bool,
    source: u32,
    /// Links let go in this phase: what the dead held may still go over them.
    lapsed: Vec<(u32, u32)>,
    upkeep_pool: u32,
    life_paid: u32,
    /// Agents with a living child, and the phase this was found out in.
    parents: (i32, HashSet<u32>),
    counts: Counts,
    heads: Heads,
}

/// One look of one agent: its candidates by name, itself first, and the answers about each.
#[derive(Default)]
struct Look { who: Vec<u32>, said: Vec<f64>, noise: Vec<f64>, x: Vec<f64>, z: Vec<f64> }

impl Look {
    fn about(&self, k: usize, all: usize) -> &[f64] { &self.said[k * all..(k + 1) * all] }
    fn mean(&self, answer: usize, all: usize) -> f64 { sum_up(self.who.len(), &|k| self.said[k * all + answer]) / self.who.len() as f64 }
}

type Post = Vec<(usize, Vec<u32>, Vec<f64>)>;
/// Who staked how much on a place, in the order in which the stakes were made.
type Offers = Vec<Vec<(u32, u32)>>;

impl First {
    /// The start is a small world of Watts and Strogatz.
    pub fn new(r: Rules) -> First {
        let mut at = Luck::Own(mix(r.seed ^ 0x57A7));
        let n = r.n_nodes;
        let mut near: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); n];
        let join = |near: &mut Vec<BTreeSet<u32>>, a: usize, b: usize| { near[a].insert(b as u32); near[b].insert(a as u32); };
        for far in 1..=r.k_neighbors / 2 { for a in 0..n { join(&mut near, a, (a + far) % n); } }
        for far in 1..=r.k_neighbors / 2 {
            for a in 0..n {
                let b = (a + far) % n;
                if at.unit() >= r.rewire_p || near[a].len() >= n - 1 { continue; }
                let to = loop {
                    let to = at.pick(n);
                    if to != a && !near[a].contains(&(to as u32)) { break to; }
                };
                near[a].remove(&(b as u32));
                near[b].remove(&(a as u32));
                join(&mut near, a, to);
            }
        }
        let links: Vec<(u32, u32)> = near.iter().enumerate().flat_map(|(a, s)| s.iter().map(move |&b| (a as u32, b))).filter(|(a, b)| a < b).collect();
        let luck = Luck::Own(mix(r.seed));
        First::with(r, &links, luck)
    }

    /// The founders stand in this network, and draw their brains from this luck.
    pub fn with(r: Rules, links: &[(u32, u32)], luck: Luck) -> First {
        let mut w = First {
            luck, iteration: 0, agents: vec![], at: vec![], next_brain: 1, next_island: 0, phase: 0, in_game: false, source: NONE, lapsed: vec![], upkeep_pool: 0,
            life_paid: NONE, parents: (-1, HashSet::new()), counts: Counts::default(), heads: Heads::of(&r), r,
        };
        let n = w.r.n_nodes;
        let mut founding: Vec<Option<(u32, Arc<Brain>)>> = vec![None; n];
        if w.r.islands {
            let mut near = vec![BTreeSet::new(); n];
            for &(a, b) in links { near[a as usize].insert(b as usize); near[b as usize].insert(a as usize); }
            for u in w.luck.order(n) {
                if founding[u].is_some() { continue; }
                let one = (w.new_island(), w.new_brain());
                for &v in &near[u] { if founding[v].is_none() { founding[v] = Some(one.clone()); } }
                founding[u] = Some(one);
            }
        }
        let share = w.r.total_tokens / n as u32;
        for f in founding {
            let (island, brain) = f.unwrap_or_else(|| (NONE, w.new_brain()));
            w.register(share, brain, NONE, island);
        }
        for &(a, b) in links { w.join(a, b); }
        // A link nobody could use yet is not judged in the first phase.
        for t in w.agents.iter_mut().flat_map(|a| &mut a.ties) { t.active = 1; }
        let rest = w.r.total_tokens - share * n as u32;
        if rest > 0 { w.deal_to_all(rest); }
        if w.r.link_token {
            for (a, b) in w.links().collect::<Vec<_>>() {
                let ends: Vec<u32> = [a, b].into_iter().filter(|&x| w.of(x).tokens > 0).collect();
                assert!(!ends.is_empty(), "too few tokens to pay for the links of the start");
                let end = ends[w.luck.pick(ends.len())];
                w.of_mut(end).tokens -= 1;
            }
        }
        if w.r.source == Source::Node { w.source = 0; }
        w
    }

    // ------------------------------------------------------- names and links

    fn new_brain(&mut self) -> Arc<Brain> {
        let brain = Brain::founder(self.next_brain, self.heads.all, &self.r, &mut self.luck);
        self.next_brain += 1;
        Arc::new(brain)
    }

    /// Every agent gets a rule written by hand in place of its brain. `order` says who gets the first, who the second, and so on round the list. An island shares one.
    pub fn deal(&mut self, rules: &[Hand], order: Option<Vec<usize>>) {
        let units: Vec<Vec<usize>> = if self.r.islands { self.islands().into_values().collect() } else { (0..self.agents.len()).map(|i| vec![i]).collect() };
        let order = order.unwrap_or_else(|| self.luck.order(units.len()));
        for (k, unit) in order.into_iter().enumerate() {
            let brain = Arc::new(Brain::by_hand(rules[k % rules.len()]));
            for &i in &units[unit] { self.agents[i].brain = brain.clone(); }
        }
    }

    /// Agents of each of these rules.
    pub fn share_of(&self, rules: &[Hand]) -> Vec<usize> {
        let mut many = vec![0; rules.len()];
        for a in &self.agents { if let Some(k) = rules.iter().position(|h| h.name == a.brain.name) { many[k] += 1; } }
        many
    }

    fn new_island(&mut self) -> u32 { self.next_island += 1; self.next_island - 1 }

    fn register(&mut self, tokens: u32, brain: Arc<Brain>, parent: u32, island: u32) -> u32 {
        let id = self.at.len() as u32;
        self.at.push(self.agents.len() as u32);
        self.agents.push(Agent {
            id, tokens, born: self.iteration, parent, brain, since: self.iteration, ties: vec![], told: vec![], words: vec![], dead: false, island, scout: NONE, before: 0, taker: NONE,
            staked: vec![], gifts: vec![],
        });
        id
    }

    #[inline(always)]
    fn spot(&self, id: u32) -> usize { self.at[id as usize] as usize }
    #[inline(always)]
    fn of(&self, id: u32) -> &Agent { &self.agents[self.at[id as usize] as usize] }
    #[inline(always)]
    fn of_mut(&mut self, id: u32) -> &mut Agent { &mut self.agents[self.at[id as usize] as usize] }
    fn lives(&self, id: u32) -> bool { id != NONE && self.at[id as usize] != NONE && !self.of(id).dead }
    fn linked(&self, a: u32, b: u32) -> bool { self.of(a).tie(b).is_ok() }
    fn links_of(&self, a: u32) -> usize { self.of(a).ties.len() }
    fn full(&self, a: u32) -> bool { self.r.valence > 0 && self.links_of(a) >= self.r.valence }

    /// Makes a link, or marks it as made now if it is there.
    fn join(&mut self, a: u32, b: u32) {
        if a == b { return; }
        for (a, b) in [(a, b), (b, a)] {
            let new = Tie { to: b, active: self.phase, paid: self.iteration as i32 };
            let ties = &mut self.of_mut(a).ties;
            match ties.binary_search_by_key(&b, |t| t.to) { Ok(k) => ties[k] = new, Err(k) => ties.insert(k, new) }
        }
    }

    fn part(&mut self, a: u32, b: u32) {
        for (a, b) in [(a, b), (b, a)] {
            let ties = &mut self.of_mut(a).ties;
            if let Ok(k) = ties.binary_search_by_key(&b, |t| t.to) { ties.remove(k); }
        }
    }

    fn mark(&mut self, a: u32, b: u32) {
        let phase = self.phase;
        for (a, b) in [(a, b), (b, a)] {
            let a = self.of_mut(a);
            if let Ok(k) = a.tie(b) { a.ties[k].active = phase; }
        }
    }

    /// A link made in play. Where links hold a token its maker pays it, and without one there is no link.
    fn make_link(&mut self, maker: u32, other: u32) -> bool {
        if self.r.link_token && maker != other && !self.linked(maker, other) {
            if self.of(maker).tokens < 1 { return false; }
            self.of_mut(maker).tokens -= 1;
        }
        self.join(maker, other);
        true
    }

    /// Links over which nothing went for too long, in order.
    fn stale(&self) -> Vec<(u32, u32)> {
        let oldest = self.phase + 1 - if self.r.inactive_window == Window::Phase { 1 } else { 2 };
        let now = self.iteration as i32;
        let is = |t: &Tie| match self.r.link_upkeep {
            Upkeep::PaidOnly => t.paid < now,
            Upkeep::PaidOrUsed => t.active < oldest && t.paid < now,
            Upkeep::Off => t.active < oldest,
        };
        let need = self.r.prune_needs;
        let mut gone: Vec<Vec<bool>> = if need > 0 { self.agents.iter().map(|a| vec![false; a.ties.len()]).collect() } else { vec![] };
        let mut out = vec![];
        for (i, a) in self.agents.iter().enumerate() {
            for (k, t) in a.ties.iter().enumerate() {
                if t.to < a.id || !is(t) { continue; }
                if need > 0 {
                    // Only if both ends share so many neighbours, over links that stay.
                    let j = self.spot(t.to);
                    let other = &self.agents[j].ties;
                    let (mut x, mut y, mut shared) = (0, 0, 0);
                    while x < a.ties.len() && y < other.len() {
                        match a.ties[x].to.cmp(&other[y].to) {
                            std::cmp::Ordering::Less => x += 1,
                            std::cmp::Ordering::Greater => y += 1,
                            std::cmp::Ordering::Equal => { shared += (!gone[i][x] && !gone[j][y]) as usize; x += 1; y += 1; }
                        }
                    }
                    if shared < need { continue; }
                    gone[i][k] = true;
                    gone[j][self.agents[j].tie(a.id).unwrap()] = true;
                }
                out.push((a.id, t.to));
            }
        }
        out
    }

    /// Lets links go. The token a link held goes to one of its ends.
    fn lapse(&mut self, mut links: Vec<(u32, u32)>) {
        links.sort_unstable();
        if self.r.link_token {
            for &(a, b) in &links { let end = if self.luck.pick(2) == 0 { a } else { b }; self.of_mut(end).tokens += 1; }
        }
        for &(a, b) in &links { self.part(a, b); }
        self.lapsed.extend(links);
    }

    // --------------------------------------------------------------- brains

    /// Now and then, or for certain, a brain comes out changed, as a new kind.
    fn mutated(&mut self, from: &Arc<Brain>, certain: bool) -> Arc<Brain> {
        if from.hand.is_some() || !certain && self.luck.unit() > self.r.mutation_probability { return from.clone(); }
        let mut brain = (**from).clone();
        if !brain.change(&self.r, &mut self.luck) { return from.clone(); }
        brain.name = self.next_brain;
        self.next_brain += 1;
        if self.r.pool == Pool::Family && self.luck.unit() < self.r.tag_rate { brain.family = brain.name; }
        if self.r.locks { brain.refit(&mut self.luck); }
        Arc::new(brain)
    }

    /// What a newborn's brain begins as: its parent's, or that mixed with a neighbour's. Also who the mate was.
    fn inherited(&mut self, parent: u32, near: &[u32]) -> (Arc<Brain>, u32) {
        let own = self.of(parent).brain.clone();
        if !self.r.mix_at_birth { return (own, NONE); }
        let mut mates = near.to_vec();
        if self.r.mix_mates == Mates::Parents {
            if self.parents.0 != self.phase { self.parents = (self.phase, self.agents.iter().map(|a| a.parent).filter(|&p| p != NONE).collect()); }
            mates.retain(|m| self.parents.1.contains(m));
            self.parents.1.insert(parent);
        }
        if mates.is_empty() { return (own, NONE); }
        let mate = mates[self.luck.pick(mates.len())];
        let other = self.of(mate).brain.clone();
        let mut child = own.mixed(&other, &mut self.luck);
        if child.same(&own) { return (own, mate); }
        child.name = self.next_brain;
        self.next_brain += 1;
        (Arc::new(child), mate)
    }

    // -------------------------------------------------------------- looking

    fn view(&self) -> View {
        let mut each: Vec<Seen> = self.agents.iter()
            .map(|a| Seen { tokens: (a.tokens as f64).ln_1p(), links: (a.ties.len() as f64).ln_1p(), around: [0.0; 12] }).collect();
        let mut v = vec![];
        for (i, a) in self.agents.iter().enumerate() {
            for part in 0..2 {
                v.clear();
                v.extend(a.near().map(|n| { let s = &each[self.spot(n)]; if part == 0 { s.tokens } else { s.links } }));
                v.sort_by(f64::total_cmp);
                each[i].around[6 * part..6 * part + 6].copy_from_slice(&six(&v));
            }
        }
        let risk = if self.r.allow_gifting { self.stale().into_iter().collect() } else { HashSet::new() };
        let mut islands = HashMap::new();
        if self.r.islands {
            let mut all: HashMap<u32, (u64, u32, HashSet<u32>, HashSet<u32>)> = HashMap::new();
            for a in &self.agents {
                let e = all.entry(a.island).or_default();
                e.0 += a.tokens as u64;
                e.1 += 1;
                for v in a.near() {
                    let other = self.of(v).island;
                    if other != a.island { e.2.insert(other); e.3.insert(v); }
                }
            }
            islands = all.into_iter().map(|(k, e)| (k, [e.0 as f64, e.1 as f64, e.2.len() as f64, e.3.len() as f64].map(f64::ln_1p))).collect();
        }
        View { each, risk, islands }
    }

    /// Agent `i` looks at everybody in `l.who`, itself first. `board` gives rows of the game as it stands.
    fn look(&mut self, i: usize, view: &View, l: &mut Look, board: Option<&[[f64; BOARD]]>) {
        let (m, all, n) = (self.r.message_amount, self.heads.all, l.who.len());
        l.said.clear();
        if self.r.random_decisions {
            let drawn = self.luck.normals(all * n, 1.0);
            l.said.extend((0..n * all).map(|k| drawn[(k % all) * n + k / all]));
            return;
        }
        if self.r.brain_kind == Kind::Binary { self.luck.coins(&mut l.noise, n * self.r.random_input_amount) } else { self.luck.noise(&mut l.noise, n * self.r.random_input_amount) }
        let (r, me) = (&self.r, &self.agents[i]);
        let (own, silent) = (&view.each[i], vec![0.0; m]);
        let flag = |b: bool| b as u32 as f64;
        let size = |t: u32| (t as f64).ln_1p();
        if let Some(rule) = &me.brain.hand {
            // A rule sees the same rows as a brain, so it reads the sizes back out of them.
            let back = |t: u32| size(t).exp_m1();
            let cols: Vec<hand::Col> = l.who.iter().map(|&v| {
                let (it, other) = (self.of(v), v != me.id);
                hand::Col {
                    me: !other, tokens: view.each[self.spot(v)].tokens.exp_m1(),
                    mate: other && if hand::by_words(r) { hand::signed(it.wrote(me.id, m)) } else { hand::by_side(r) && self.side(me) == self.side(it) },
                    hit_me: if r.sense_last_game { back(amount_of(&me.staked, v)) } else { 0.0 }, hit_it: if r.sense_last_game { back(amount_of(&it.staked, me.id)) } else { 0.0 },
                    took_me: other && me.taker == v,
                }
            }).collect();
            rule.answer(r, &self.heads, own.tokens.exp_m1(), back(me.before), &cols, &mut l.said);
            return;
        }
        for (c, &v) in l.who.iter().enumerate() {
            let j = self.at[v as usize] as usize;
            let (it, its, other) = (&self.agents[j], &view.each[j], v != me.id);
            let x = &mut l.x;
            x.clear();
            x.push(flag(!other));
            if r.allow_gifting { x.push(flag(other && view.risk.contains(&key(me.id, v)))); }
            if r.islands { x.push(flag(other && it.island == me.island)); }
            if r.sense_time { x.push(flag(self.in_game)); }
            if r.sense_last_game { x.extend([flag(other && me.taker == v), flag(other && it.taker == me.id)]); }
            if r.locks { x.extend([flag(!other || me.brain.opens(&it.brain)), flag(!other || it.brain.opens(&me.brain))]); }
            x.extend([own.tokens, its.tokens, own.links, its.links]);
            x.extend_from_slice(&own.around[..6]);
            x.extend_from_slice(&its.around[..6]);
            x.extend_from_slice(&own.around[6..]);
            x.extend_from_slice(&its.around[6..]);
            if r.islands { x.extend(view.islands[&me.island]); x.extend(view.islands[&it.island]); }
            if r.sense_time { x.push(size(self.iteration - me.born)); }
            if r.sense_last_game { x.extend([size(me.before), size(amount_of(&me.staked, v)), size(amount_of(&it.staked, me.id))]); }
            if r.sense_gifts { x.extend([size(amount_of(&me.gifts, v)), size(amount_of(&it.gifts, me.id))]); }
            if r.allocation != Allocation::Full { x.extend(board.map_or([0.0; BOARD], |b| b[c])); }
            for (from, to) in [(me, me.id), (me, v), (it, me.id), (it, v)] { x.extend_from_slice(from.wrote(to, m).unwrap_or(&silent)); }
            x.extend_from_slice(&l.noise[c * r.random_input_amount..(c + 1) * r.random_input_amount]);
            if r.pool != Pool::Off { x.push(flag(other && self.side(me) == self.side(it))); }
            me.brain.think(r, x, &mut l.z);
            l.said.extend_from_slice(x);
        }
    }

    /// Whose stakes count together with this agent's.
    fn side(&self, a: &Agent) -> u32 { if self.r.pool == Pool::Family { a.brain.family } else { a.brain.name } }

    /// What the last look wrote to each candidate.
    fn write(&self, i: usize, l: &Look, post: &mut Post) {
        let m = self.r.message_amount;
        if !self.r.exchange_messages || m == 0 { return; }
        let binary = self.r.brain_kind == Kind::Binary;
        let mut words: Vec<f64> = l.said.chunks_exact(self.heads.all)
            .flat_map(|y| y[self.heads.says..].iter().map(|&v| if binary { (v > 0.0) as u32 as f64 } else { v.tanh() })).collect();
        if self.r.self_message == SelfMessage::Largest { for k in 0..m { words[k] = words[k..].iter().step_by(m).copied().fold(f64::MIN, f64::max); } }
        post.push((i, l.who.clone(), words));
    }

    fn candidates(&self, i: usize, l: &mut Look) {
        l.who.clear();
        l.who.push(self.agents[i].id);
        l.who.extend(self.agents[i].near());
    }

    /// Nobody reads what was written before everybody has written.
    fn deliver(&mut self, post: Post) { for (i, to, words) in post { (self.agents[i].told, self.agents[i].words) = (to, words); } }

    /// A look in which everybody only writes.
    fn talk(&mut self, view: &View, l: &mut Look) {
        if !self.r.message_prepass || self.r.message_amount == 0 { return; }
        let mut post = vec![];
        for i in 0..self.agents.len() {
            self.candidates(i, l);
            self.look(i, view, l, None);
            self.write(i, l, &mut post);
        }
        self.deliver(post);
    }

    /// Words to who is no neighbour any more are forgotten.
    fn forget_words(&mut self) {
        let m = self.r.message_amount;
        for a in &mut self.agents {
            let mut to = 0;
            for k in 0..a.told.len() {
                if k > 0 && a.tie(a.told[k]).is_err() { continue; }
                a.told[to] = a.told[k];
                a.words.copy_within(k * m..(k + 1) * m, to * m);
                to += 1;
            }
            a.told.truncate(to);
            a.words.truncate(to * m);
        }
    }

    fn begin(&mut self, game: bool) {
        self.phase += 1;
        self.lapsed.clear();
        if self.r.game { self.in_game = game; }
        if self.source != NONE { let s = self.source; self.of_mut(s).tokens += self.r.tokens_created_per_phase; }
    }

    // ------------------------------------------------------ phase 1: births

    fn births(&mut self) {
        self.counts.agents += self.agents.len() as u64;
        self.begin(false);
        if self.r.network == Network::Fixed {
            self.clean_up();
            self.forget_words();
            return;
        }
        let l = &mut Look::default();
        let view = self.view();
        let all = self.heads.all;
        self.talk(&view, l);
        // Whom each saw when the phase began: births do not change it.
        let near: Vec<Vec<u32>> = self.agents.iter().map(|a| a.near().collect()).collect();
        let (mut post, mut hand_over, mut gifts, mut upkeep, mut cuts, mut searches, mut dues) = (vec![], vec![], vec![], vec![], vec![], BTreeMap::new(), vec![]);
        for (i, near) in near.into_iter().enumerate() {
            let (me, tokens) = (self.agents[i].id, self.agents[i].tokens);
            if tokens == 0 { continue; }
            l.who.clear();
            l.who.push(me);
            l.who.extend(&near);
            self.look(i, &view, l, None);
            self.write(i, l, &mut post);

            let wanted = (share_of_first(l.mean(GIVE, all), l.mean(GIVE + 1, all)) * tokens as f64).floor() as u32;
            let given = self.endowment(i, wanted.min(tokens));
            if given > 0 {
                let (child, mate) = self.spawn(i, given, l, &near);
                if self.r.mate_pays && mate != NONE { dues.push((mate, child, given)); }
                if self.r.allow_handover {
                    for (k, &v) in near.iter().enumerate() {
                        if says_yes(l.about(k + 1, all), self.heads.hand, self.heads.hand + 2, &mut self.luck) { hand_over.push((me, v, child)); }
                    }
                }
            }
            self.choose_gifts(me, tokens - given, l, &mut gifts);
            for (k, &v) in near.iter().enumerate() {
                if self.r.link_upkeep == Upkeep::Off { break; }
                let y = l.about(k + 1, all);
                if says_yes(y, self.heads.upkeep, LINK_MODE, &mut self.luck) { upkeep.push((me, y[self.heads.upkeep + 1] - y[self.heads.upkeep], v)); }
            }
            for (k, &v) in near.iter().enumerate() {
                if self.r.link_cut == LinkCut::Off { break; }
                if says_yes(l.about(k + 1, all), self.heads.cut, LINK_MODE, &mut self.luck) { cuts.push((key(me, v), me)); }
            }
            if self.r.link_search != Search::Off && tokens > given {
                let purse = tokens - given;
                let mut steps = (share_of_first(l.mean(self.heads.seek, all), l.mean(self.heads.seek + 1, all)) * purse as f64).floor() as u32;
                if self.r.link_search == Search::Walk { steps = steps.min(1); }
                if steps > 0 { searches.insert(me, steps.min(purse)); }
            }
        }
        self.counts.handed += hand_over.len() as u64;
        for (parent, v, child) in hand_over {
            if !self.linked(parent, v) { continue; }
            let merged = self.linked(child, v);
            self.join(child, v);
            self.part(parent, v);
            if merged && self.r.link_token { self.of_mut(child).tokens += 1; }
        }
        self.pay_gifts(gifts);
        for (mate, child, wanted) in dues {
            let amount = wanted.min(self.of(mate).tokens.saturating_sub(1));
            self.of_mut(mate).tokens -= amount;
            self.of_mut(child).tokens += amount;
        }
        self.pay_upkeep(upkeep);
        if self.r.link_search != Search::Off { self.search(searches, l); }
        let mut votes: BTreeMap<(u32, u32), BTreeSet<u32>> = BTreeMap::new();
        for (link, who) in cuts { votes.entry(link).or_default().insert(who); }
        let need = if self.r.link_cut == LinkCut::Both { 2 } else { 1 };
        let cut: Vec<_> = votes.into_iter().filter(|(e, who)| who.len() >= need && self.linked(e.0, e.1)).map(|v| v.0).collect();
        self.lapse(cut);
        if matches!(self.r.prune_after, PruneAfter::Birth | PruneAfter::Both) { let stale = self.stale(); self.lapse(stale); }
        self.deliver(post);
        self.clean_up();
        if self.r.islands { self.settle_islands(); }
    }

    /// What a birth may take from who wants to give this much. 0: no child.
    fn endowment(&self, i: usize, wanted: u32) -> u32 {
        let (r, a) = (&self.r, &self.agents[i]);
        let wanted = if r.keep_home > 0.0 { wanted.min(a.tokens - 1) } else { wanted };
        if wanted < r.min_child || self.full(a.id) { return 0; }
        if r.child_floor == ChildFloor::Neighbours && !a.ties.is_empty() {
            let mut held: Vec<u32> = a.near().map(|v| self.of(v).tokens).collect();
            held.sort_unstable();
            let n = held.len();
            if 2 * wanted < held[(n - 1) / 2] + held[n / 2] { return 0; }
        }
        wanted
    }

    fn spawn(&mut self, i: usize, given: u32, l: &Look, near: &[u32]) -> (u32, u32) {
        let (me, own) = (self.agents[i].id, self.agents[i].brain.clone());
        let (mut brain, mut mate, mut island) = (own.clone(), NONE, self.agents[i].island);
        if !self.r.islands || self.r.islands_births != IslandBirths::Joined {
            (brain, mate) = self.inherited(me, near);
            if !self.r.islands || self.r.islands_mutation != IslandMutation::Split { brain = self.mutated(&brain, false); }
            if self.r.islands {
                if self.r.islands_births == IslandBirths::Always || brain.name != own.name { island = self.new_island(); } else { brain = own; }
            }
        }
        self.counts.births += 1;
        self.counts.given += given as f64 / self.agents[i].tokens as f64;
        let child = self.register(given, brain, me, island);
        self.agents[i].tokens -= given;
        let mut linked = vec![];
        if self.r.birth_links > 0 {
            if self.make_link(child, me) { linked.push(me); }
            if !near.is_empty() {
                for k in self.luck.order(near.len()).into_iter().take(self.r.birth_links) { if self.make_link(child, near[k]) { linked.push(near[k]); } }
            }
        }
        for (k, &v) in l.who.iter().enumerate() {
            if linked.contains(&v) || self.full(child) || self.full(v) { continue; }
            if says_yes(l.about(k, self.heads.all), LINK, LINK_MODE, &mut self.luck) && self.make_link(child, v) { linked.push(v); }
        }
        self.counts.child_links += linked.len() as u64;
        (child, mate)
    }

    fn choose_gifts(&mut self, me: u32, purse: u32, l: &Look, gifts: &mut Vec<(u32, u32, u32)>) {
        let (h, all) = (self.heads.gift, self.heads.all);
        if !self.r.allow_gifting || purse < 1 || l.who.len() < 2 { return; }
        let budget = ((share_of_first(l.mean(h, all), l.mean(h + 1, all)) * purse as f64).floor() as u32).min(purse);
        if budget < 1 { return; }
        let to: Vec<usize> = (1..l.who.len()).filter(|&k| says_yes(l.about(k, all), h + 2, h + 4, &mut self.luck)).collect();
        if to.is_empty() { return; }
        let liking: Vec<f64> = to.iter().map(|&k| { let y = l.about(k, all); y[h + 2] - y[h + 3] }).collect();
        gifts.extend(to.iter().zip(apportion(&liking, budget)).filter(|x| x.1 > 0).map(|(&k, n)| (me, l.who[k], n)));
    }

    fn pay_gifts(&mut self, gifts: Vec<(u32, u32, u32)>) {
        for a in &mut self.agents { a.gifts.clear(); }
        for (giver, taker, amount) in gifts {
            let amount = amount.min(self.of(giver).tokens);
            if amount == 0 || !self.linked(giver, taker) { continue; }
            self.of_mut(giver).tokens -= amount;
            let to = self.of_mut(taker);
            to.tokens += amount;
            match to.gifts.iter_mut().find(|g| g.0 == giver) { Some(g) => g.1 += amount, None => to.gifts.push((giver, amount)) }
            self.mark(giver, taker);
            self.counts.gifts += amount as u64;
        }
    }

    /// A token a link, the one it wants most first, and never the last token.
    fn pay_upkeep(&mut self, mut wanted: Vec<(u32, f64, u32)>) {
        wanted.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
        let now = self.iteration as i32;
        for (payer, _, other) in wanted {
            if !self.linked(payer, other) || self.of(payer).tokens < 2 { continue; }
            self.of_mut(payer).tokens -= 1;
            if self.r.upkeep_to == UpkeepTo::End { self.of_mut(other).tokens += 1; } else { self.upkeep_pool += 1; }
            for (a, b) in [(payer, other), (other, payer)] { let a = self.of_mut(a); let k = a.tie(b).unwrap(); a.ties[k].paid = now; }
        }
    }

    // ----------------------------------------------------- links to strangers

    fn search(&mut self, mut searches: BTreeMap<u32, u32>, l: &mut Look) {
        let walk = self.r.link_search == Search::Walk;
        if walk { for a in &self.agents { if a.scout != NONE { searches.entry(a.id).or_insert(0); } } }
        if searches.is_empty() { return; }
        let view = self.view();
        let pays = self.r.link_search != Search::Reach;
        for (u, steps) in searches {
            let mut here = if walk && self.lives(self.of(u).scout) { self.of(u).scout } else { u };
            let steps = if pays { steps.min(self.of(u).tokens.saturating_sub(1)) } else { steps };
            for _ in 0..steps {
                let Some(next) = self.search_step(u, here, &view, l) else { break };
                here = next;
                if pays { self.of_mut(u).tokens -= 1; self.of_mut(here).tokens += 1; }
            }
            self.of_mut(u).scout = NONE;
            if here == u || self.linked(u, here) || !self.would_link(u, here, &view, l) {
                if walk && here != u { self.of_mut(u).scout = here; }
                continue;
            }
            let agreed = self.r.link_consent == Consent::Forced || self.would_link(here, u, &view, l);
            if agreed && !self.full(u) && !self.full(here) { self.make_link(u, here); }
            self.counts.strangers += self.linked(u, here) as u64;
        }
    }

    fn search_step(&mut self, u: u32, here: u32, view: &View, l: &mut Look) -> Option<u32> {
        let options: Vec<u32> = self.of(here).near().collect();
        if options.is_empty() { return None; }
        if self.r.link_steering == Steering::Random { return Some(options[self.luck.pick(options.len())]); }
        l.who.clear();
        l.who.push(u);
        l.who.extend(&options);
        self.look(self.spot(u), view, l, None);
        let at = self.heads.seek + 2;
        let liking: Vec<f64> = l.said.chunks_exact(self.heads.all).skip(1).map(|y| y[at] - y[at + 1]).collect();
        let most = liking.iter().copied().fold(f64::MIN, f64::max);
        let best: Vec<usize> = (0..liking.len()).filter(|&k| liking[k] == most).collect();
        Some(options[best[self.luck.pick(best.len())]])
    }

    fn would_link(&mut self, u: u32, w: u32, view: &View, l: &mut Look) -> bool {
        l.who.clear();
        l.who.extend([u, w]);
        self.look(self.spot(u), view, l, None);
        says_yes(l.about(1, self.heads.all), self.heads.seek + 2, LINK_MODE, &mut self.luck)
    }

    // -------------------------------------------------------- phase 2: game

    fn kept(&self, tokens: u32) -> u32 { if self.r.keep_home > 0.0 && tokens > 0 { ((self.r.keep_home * tokens as f64).ceil() as u32).max(1) } else { 0 } }

    fn game(&mut self) {
        self.counts.players += self.agents.len() as u64;
        self.begin(true);
        if !self.r.game {
            self.clean_up();
            self.forget_words();
            return;
        }
        let l = &mut Look::default();
        let view = self.view();
        let n = self.agents.len();
        self.talk(&view, l);
        let mut post = vec![];
        let (mut offers, mut revolts): (Offers, Offers) = (vec![vec![]; n], vec![vec![]; n]);
        if self.r.allocation == Allocation::Full {
            // Whole islands may stake as one: then an agent's stakes wait until all of its island have said what they want.
            type Waiting = (usize, Vec<u32>, Vec<f64>, Vec<f64>, bool);
            let mut waiting: BTreeMap<u32, Vec<Waiting>> = BTreeMap::new();
            for i in 0..n {
                self.candidates(i, l);
                self.look(i, &view, l, None);
                self.write(i, l, &mut post);
                let tokens = self.agents[i].tokens;
                if tokens == 0 { continue; }
                let scores: Vec<f64> = l.said.chunks_exact(self.heads.all).map(|y| y[STAKE]).collect();
                let spread = l.mean(STAKE_MODE, self.heads.all) > l.mean(STAKE_MODE + 1, self.heads.all);
                let flags = if self.r.allow_revolutions { l.said.chunks_exact(self.heads.all).map(|y| share_of_first(y[self.heads.revolt], y[self.heads.revolt + 1])).collect() } else { vec![0.0; l.who.len()] };
                self.counts.spreads += spread as u64;
                if self.r.islands && self.r.islands_tokens == IslandTokens::Island {
                    waiting.entry(self.agents[i].island).or_default().push((i, l.who.clone(), scores, flags, spread));
                    continue;
                }
                let stake = tokens - self.kept(tokens);
                let stakes = if spread { apportion(&scores, stake) } else { let mut all = vec![0; scores.len()]; all[first_best(&scores)] = stake; all };
                self.place(i, &l.who, stakes, &flags, &mut offers, &mut revolts);
            }
            for all in waiting.into_values() {
                let mut weights = vec![];
                for (_, _, scores, _, spread) in &all {
                    let mut w: Vec<f64> = scores.iter().map(|s| s.max(0.0)).collect();
                    if !spread { let sum = w.iter().sum(); w.fill(0.0); w[first_best(scores)] = sum; }
                    weights.extend(w);
                }
                let pile = all.iter().map(|w| { let t = self.agents[w.0].tokens; t - self.kept(t) }).sum();
                let (dealt, mut from) = (apportion(&weights, pile), 0);
                for (i, who, _, flags, _) in &all {
                    self.place(*i, who, dealt[from..from + who.len()].to_vec(), flags, &mut offers, &mut revolts);
                    from += who.len();
                }
            }
        } else {
            self.place_in_rounds(&view, l, &mut post, &mut offers, &mut revolts);
        }

        let mut next: Vec<(Arc<Brain>, u32)> = self.agents.iter().map(|a| (a.brain.clone(), a.island)).collect();
        let mut takers = vec![NONE; n];
        for i in 0..n {
            if offers[i].is_empty() { continue; }
            let me = self.agents[i].id;
            let (winner, by_revolt, island) = if self.r.islands { self.island_winner(me, &offers[i], &revolts[i]) } else {
                let (w, by) = self.winner(me, &offers[i], &revolts[i]);
                (w, by, NONE)
            };
            takers[i] = winner;
            self.counts.won += (winner != me) as u64;
            self.counts.revolts += by_revolt as u64;
            let brain = self.of(winner).brain.clone();
            if self.r.islands {
                if island != self.agents[i].island { next[i] = (brain, island); }
            } else if winner != me {
                next[i].0 = if self.r.mutate_on_replication { self.mutated(&brain, false) } else { brain };
            }
        }
        for (i, (brain, island)) in next.into_iter().enumerate() {
            let (now, a) = (self.iteration, &mut self.agents[i]);
            if a.brain.name != brain.name { a.since = now; }
            (a.before, a.taker) = (a.tokens, takers[i]);
            (a.tokens, a.brain, a.island) = (offers[i].iter().map(|o| o.1).sum(), brain, island);
            if self.r.sense_last_game { a.staked = std::mem::take(&mut offers[i]); }
        }

        if matches!(self.r.prune_after, PruneAfter::Game | PruneAfter::Both) {
            let stale = self.stale();
            self.counts.links_cut += stale.len() as u64;
            self.lapse(stale);
        }
        self.deliver(post);
        if self.r.sink == Sink::Agents { for a in &mut self.agents { a.tokens = a.tokens.saturating_sub(1); } }
        self.clean_up();
        if self.r.islands { self.settle_islands(); }
        if self.r.wealth_guard == WealthGuard::Level { self.level(); }
        if self.r.islands {
            match self.r.islands_mutation {
                IslandMutation::Island => for members in self.islands().into_values() {
                    let brain = self.agents[members[0]].brain.clone();
                    let brain = self.mutated(&brain, false);
                    for i in members { self.agents[i].brain = brain.clone(); }
                },
                IslandMutation::Node => { self.leave(); self.settle_islands(); }
                _ => {}
            }
        } else if !self.r.mutate_on_replication {
            for i in 0..self.agents.len() {
                let brain = self.agents[i].brain.clone();
                self.agents[i].brain = self.mutated(&brain, false);
            }
        }
        self.forget_words();
    }

    /// Puts an agent's stakes down, with what it keeps at home.
    fn place(&mut self, i: usize, who: &[u32], mut stakes: Vec<u32>, flags: &[f64], offers: &mut Offers, revolts: &mut Offers) {
        let tokens = self.agents[i].tokens;
        for c in 1..who.len() {
            let (me, it) = (&self.agents[i], self.of(who[c]));
            let most = if self.r.locks && !me.brain.opens(&it.brain) { 0 }
                else if self.r.wealth_guard == WealthGuard::Limit && !(self.r.islands && me.island == it.island) { it.tokens } else { u32::MAX };
            let over = stakes[c].saturating_sub(most);
            stakes[c] -= over;
            stakes[0] += over;
        }
        stakes[0] += self.kept(tokens);
        self.counts.home += stakes[0] as u64;
        self.counts.staked += tokens as u64;
        for (c, &v) in who.iter().enumerate() {
            if stakes[c] == 0 { continue; }
            let j = self.spot(v);
            offers[j].push((who[0], stakes[c]));
            let flagged = (flags[c] * stakes[c] as f64).floor() as u32;
            if flagged > 0 { revolts[j].push((who[0], flagged)); }
            if c > 0 { self.mark(who[0], v); }
        }
    }

    /// Who takes a place, out of the stakes on it, and whether by a revolt.
    fn winner(&mut self, place: u32, offers: &[(u32, u32)], revolts: &[(u32, u32)]) -> (u32, bool) {
        let separate = self.r.revolt_tokens == RevoltTokens::Separate;
        let mut claims: Vec<(u32, f64)> = offers.iter().map(|&(u, n)| (u, (n - if separate { amount_of(revolts, u) } else { 0 }) as f64 * if u == place { self.r.incumbency } else { 1.0 })).collect();
        if self.r.pool != Pool::Off && claims.len() > 1 { claims = self.pooled(place, claims); }
        self.settle(claims, revolts)
    }

    fn settle(&mut self, mut claims: Vec<(u32, f64)>, revolts: &[(u32, u32)]) -> (u32, bool) {
        if self.r.contest == Contest::Lottery {
            claims.sort_by_key(|c| c.0);
            let weights: Vec<f64> = claims.iter().map(|c| c.1).collect();
            return (claims[self.luck.weighted(&weights)].0, false);
        }
        let most = claims.iter().map(|c| c.1).fold(f64::MIN, f64::max);
        let top: Vec<u32> = claims.iter().filter(|c| c.1 == most).map(|c| c.0).collect();
        let hegemon = top[self.luck.pick(top.len())];
        let mut mob: Vec<(u32, u32)> = revolts.iter().filter(|r| r.0 != hegemon).copied().collect();
        mob.sort_by_key(|m| m.1);
        let heads = self.r.wealth_guard == WealthGuard::Heads;
        let weight = |n: u32| if heads { 1.0 } else { n as f64 };
        let all: f64 = mob.iter().map(|m| weight(m.1)).sum();
        let (mut lower, mut k) = (0.0, 0);
        while k < mob.len() {
            let from = k;
            while k < mob.len() && mob[k].1 == mob[from].1 { lower += weight(mob[k].1); k += 1; }
            if lower > all - lower + if heads { 1.0 } else { most } { return (mob[from + self.luck.pick(k - from)].0, true); }
        }
        (hegemon, false)
    }

    /// Stakes of one side as one offer, made by the owner of the place or else by the side's largest staker.
    fn pooled(&self, place: u32, mut claims: Vec<(u32, f64)>) -> Vec<(u32, f64)> {
        claims.sort_by_key(|c| c.0);
        let own = self.side(self.of(place));
        let mut sides: Vec<(u32, u32, f64, f64)> = vec![];
        for (u, n) in claims {
            let side = self.side(self.of(u));
            match sides.iter_mut().find(|s| s.0 == side) {
                Some(s) => { s.3 += n; if side != own && n > s.2 { (s.1, s.2) = (u, n); } }
                None => sides.push((side, if side == own { place } else { u }, n, n)),
            }
        }
        sides.into_iter().map(|s| (s.1, s.3)).collect()
    }

    /// Token for token across each link from the richer to the poorer.
    fn level(&mut self) {
        let links: Vec<_> = self.links().collect();
        for k in self.luck.order(links.len()) {
            let (a, b) = links[k];
            let (x, y) = (self.of(a).tokens, self.of(b).tokens);
            if x.abs_diff(y) < 2 { continue; }
            let (rich, poor) = if x > y { (a, b) } else { (b, a) };
            self.of_mut(rich).tokens -= 1;
            self.of_mut(poor).tokens += 1;
        }
    }

    // -------------------------------------------------------------- islands

    /// The places of each island's agents.
    fn islands(&self) -> BTreeMap<u32, Vec<usize>> {
        let mut all: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (i, a) in self.agents.iter().enumerate() { all.entry(a.island).or_default().push(i); }
        all
    }

    /// Who takes a place where islands play: an agent to name, whether by a revolt, and the island.
    fn island_winner(&mut self, place: u32, offers: &[(u32, u32)], revolts: &[(u32, u32)]) -> (u32, bool, u32) {
        let own = self.of(place).island;
        if self.r.islands_stakes == IslandStakes::Alone {
            let (winner, by) = self.winner(place, offers, revolts);
            let island = self.of(winner).island;
            return (if island == own { place } else { winner }, by, island);
        }
        let mut sorted = offers.to_vec();
        sorted.sort_unstable_by_key(|o| o.0);
        // Island, what it stakes, and its largest staker with his stake.
        let mut stakes: Vec<(u32, u32, (u32, u32))> = vec![];
        for (u, n) in sorted {
            let island = self.of(u).island;
            match stakes.iter_mut().find(|s| s.0 == island) {
                Some(s) => { s.1 += n; if n > s.2 .1 { s.2 = (u, n); } }
                None => stakes.push((island, n, (u, n))),
            }
        }
        if stakes.len() == 1 && stakes[0].0 == own { return (place, false, own); }
        let mut sorted = revolts.to_vec();
        sorted.sort_unstable_by_key(|o| o.0);
        let mut flagged: Vec<(u32, u32)> = vec![];
        for (u, n) in sorted {
            let island = self.of(u).island;
            match flagged.iter_mut().find(|s| s.0 == island) { Some(s) => s.1 += n, None => flagged.push((island, n)) }
        }
        let separate = self.r.revolt_tokens == RevoltTokens::Separate;
        let claims = stakes.iter().map(|s| (s.0, (s.1 - if separate { amount_of(&flagged, s.0) } else { 0 }) as f64 * if s.0 == own { self.r.incumbency } else { 1.0 })).collect();
        let (island, by) = self.settle(claims, &flagged);
        (if island == own { place } else { stakes.iter().find(|s| s.0 == island).unwrap().2 .0 }, by, island)
    }

    /// An island in several parts falls apart: one part stays, every other becomes an island with a copy of the brain.
    fn settle_islands(&mut self) {
        for (island, members) in self.islands() {
            if members.len() < 2 { continue; }
            let mut seen = HashSet::new();
            let mut parts: Vec<Vec<usize>> = vec![];
            for &start in &members {
                if !seen.insert(start) { continue; }
                let (mut part, mut todo) = (vec![start], vec![start]);
                while let Some(i) = todo.pop() {
                    for v in self.agents[i].near() {
                        let j = self.spot(v);
                        if self.agents[j].island == island && seen.insert(j) { part.push(j); todo.push(j); }
                    }
                }
                part.sort_unstable();
                parts.push(part);
            }
            if parts.len() < 2 { continue; }
            let weight: Vec<(u64, u64)> = parts.iter().map(|p| {
                let (size, held) = (p.len() as u64, p.iter().map(|&i| self.agents[i].tokens as u64).sum());
                if self.r.islands_keeps == IslandKeeps::Tokens { (held, size) } else { (size, held) }
            }).collect();
            let best = weight.iter().max().unwrap();
            let tied: Vec<usize> = (0..parts.len()).filter(|&k| weight[k] == *best).collect();
            let keeps = if tied.len() > 1 { tied[self.luck.pick(tied.len())] } else { tied[0] };
            let brain = self.agents[members[0]].brain.clone();
            for (k, part) in parts.into_iter().enumerate() {
                if k == keeps { continue; }
                let copy = self.mutated(&brain, self.r.islands_split == IslandSplit::Changed);
                let fresh = self.new_island();
                for i in part { (self.agents[i].island, self.agents[i].brain) = (fresh, copy.clone()); }
            }
        }
    }

    /// After a game each place's copy of its island's brain may change, and then it leaves.
    fn leave(&mut self) {
        for members in self.islands().into_values() {
            let brain = self.agents[members[0]].brain.clone();
            let alone = members.len() == 1;
            for i in members {
                let copy = self.mutated(&brain, false);
                if copy.name == brain.name { continue; }
                if !alone { self.agents[i].island = self.new_island(); }
                self.agents[i].brain = copy;
            }
        }
    }

    // ------------------------------------------------------------- clean-up

    /// The poor and the old die, pieces that broke off too, and what the dead held goes to the living.
    fn clean_up(&mut self) {
        let fixed = self.r.network == Network::Fixed;
        let (limit, now) = (self.r.max_age, self.iteration);
        let mut dying: Vec<u32> = self.agents.iter().filter(|a| a.tokens == 0 && !fixed).map(|a| a.id).collect();
        let mut aged: Vec<u32> = self.agents.iter().filter(|a| a.tokens > 0 && limit > 0 && now - a.born >= limit).map(|a| a.id).collect();
        let mut pool = if self.r.source == Source::Node { 0 } else { self.r.tokens_created_per_phase } + std::mem::take(&mut self.upkeep_pool);
        if !aged.is_empty() && self.r.buy_life {
            // A life past its end is bought, a token an iteration.
            if self.life_paid == now { aged.clear(); } else {
                self.life_paid = now;
                aged.retain(|&u| {
                    let a = &mut self.agents[self.at[u as usize] as usize];
                    let pays = a.tokens >= 2;
                    if pays { a.tokens -= 1; pool += 1; }
                    !pays
                });
            }
        }
        self.counts.starved += dying.len() as u64;
        self.counts.aged += aged.len() as u64;
        dying.extend(aged);
        dying.sort_unstable();
        let local = self.r.redistribution == Heirs::Local;
        let mut estates: BTreeMap<u32, u32> = BTreeMap::new();
        let mut heirs_of_source: Option<Vec<(u32, u32)>> = None;
        if self.r.mend_on_death {
            // One after another, each gap closed before the next.
            let mut pending: BTreeSet<u32> = dying.iter().copied().collect();
            for &u in &dying {
                self.release(&BTreeSet::from([u]));
                let held = self.of(u).tokens;
                if local { pool += self.flow(&BTreeMap::from([(u, held)]), &pending); } else { estates.insert(u, held); pool += held; }
                pending.remove(&u);
                if u == self.source {
                    heirs_of_source = Some(self.of(u).near().filter(|v| !pending.contains(v)).map(|v| (v, self.of(v).tokens)).collect());
                    self.source = NONE;
                }
                let near = self.unlink(u);
                self.close(near);
            }
            dying.clear();
        }
        let mut doomed: BTreeSet<u32> = dying.into_iter().collect();
        if self.r.cull == Cull::Largest && !fixed {
            let off = self.cut_off(&doomed);
            self.counts.cut_off += off.len() as u64;
            if let Some(h) = &mut heirs_of_source { h.retain(|h| !off.contains(&h.0)); }
            doomed.extend(off);
        }
        if let Some(h) = heirs_of_source { self.source = self.heir(h); }
        self.release(&doomed);
        if local {
            let held = doomed.iter().map(|&u| (u, self.of(u).tokens)).collect();
            pool += self.flow(&held, &doomed);
        } else {
            for &u in &doomed { let held = self.of(u).tokens; estates.insert(u, held); pool += held; }
        }
        if doomed.contains(&self.source) {
            let heirs = self.of(self.source).near().filter(|v| !doomed.contains(v)).map(|v| (v, self.of(v).tokens)).collect();
            self.source = self.heir(heirs);
        }
        for &u in &doomed { self.unlink(u); }

        let at = &mut self.at;
        self.agents.retain(|a| { if a.dead { at[a.id as usize] = NONE; } !a.dead });
        for (k, a) in self.agents.iter().enumerate() { self.at[a.id as usize] = k as u32; }
        if self.agents.is_empty() {
            let brain = self.new_brain();
            let island = if self.r.islands { self.new_island() } else { NONE };
            let one = self.register(self.r.total_tokens, brain, NONE, island);
            if self.r.source == Source::Node { self.source = one; }
        } else if pool > 0 { self.share_out(pool, &estates); }
    }

    /// Takes an agent out of the network. Says who its neighbours were.
    fn unlink(&mut self, u: u32) -> Vec<u32> {
        let a = self.of_mut(u);
        a.dead = true;
        let near: Vec<u32> = std::mem::take(&mut a.ties).into_iter().map(|t| t.to).collect();
        for &v in &near { let v = self.of_mut(v); if let Ok(k) = v.tie(u) { v.ties.remove(k); } }
        near
    }

    /// Everybody outside the first of the largest pieces, once the doomed are gone.
    fn cut_off(&self, doomed: &BTreeSet<u32>) -> Vec<u32> {
        let mut piece: Vec<u32> = vec![NONE; self.agents.len()];
        let out: Vec<bool> = self.agents.iter().map(|a| a.dead || doomed.contains(&a.id)).collect();
        let (mut best, mut pieces, mut todo) = ((0, NONE), 0, vec![]);
        for i in 0..self.agents.len() {
            if out[i] || piece[i] != NONE { continue; }
            let mut size = 0;
            piece[i] = pieces;
            todo.push(i);
            while let Some(a) = todo.pop() {
                size += 1;
                for v in self.agents[a].near() {
                    let j = self.spot(v);
                    if !out[j] && piece[j] == NONE { piece[j] = pieces; todo.push(j); }
                }
            }
            if size > best.0 { best = (size, pieces); }
            pieces += 1;
        }
        (0..piece.len()).filter(|&i| !out[i] && piece[i] != best.1).map(|i| self.agents[i].id).collect()
    }

    /// Where links hold a token: it goes to the end that lives on, or between two doomed to one of them.
    fn release(&mut self, doomed: &BTreeSet<u32>) {
        if !self.r.link_token { return; }
        let links: BTreeSet<(u32, u32)> = doomed.iter().flat_map(|&u| self.of(u).near().map(move |v| key(u, v))).collect();
        for (a, b) in links {
            let end = if doomed.contains(&a) && doomed.contains(&b) { if self.luck.pick(2) == 0 { a } else { b } } else if doomed.contains(&a) { b } else { a };
            self.of_mut(end).tokens += 1;
        }
    }

    /// The richest of these gets the source.
    fn heir(&mut self, of: Vec<(u32, u32)>) -> u32 {
        let most = of.iter().map(|h| h.1).max().unwrap_or(0);
        let mut tied: Vec<u32> = of.into_iter().filter(|h| h.1 == most).map(|h| h.0).collect();
        tied.sort_unstable();
        match tied.len() { 0 => NONE, 1 => tied[0], n => tied[self.luck.pick(n)] }
    }

    /// The neighbours of a dead agent close in a ring round the gap: each group of
    /// them that is linked already gets a link to the next, at the one with the fewest links.
    fn close(&mut self, near: Vec<u32>) {
        let mut groups: Vec<Vec<u32>> = vec![];
        for x in near {
            let a = self.of(x);
            let mut touched: Vec<usize> = (0..groups.len()).filter(|&g| groups[g].iter().any(|&y| a.tie(y).is_ok())).collect();
            if touched.is_empty() { groups.push(vec![x]); continue; }
            let keep = touched.remove(0);
            groups[keep].push(x);
            for g in touched { let more = std::mem::take(&mut groups[g]); groups[keep].extend(more); }
        }
        groups.retain(|g| !g.is_empty());
        let n = groups.len();
        for k in 0..if n >= 3 { n } else { n.saturating_sub(1) } {
            let least = |g: &[u32]| *g.iter().min_by_key(|&&z| (self.links_of(z), z)).unwrap();
            let (a, b) = (least(&groups[k]), least(&groups[(k + 1) % n]));
            self.make_link(a, b);
        }
    }

    /// What the doomed held runs to the nearest of the living, also over links lost in this phase. Says what found no way.
    fn flow(&mut self, estates: &BTreeMap<u32, u32>, doomed: &BTreeSet<u32>) -> u32 {
        let mut extra: HashMap<u32, Vec<u32>> = HashMap::new();
        for &(a, b) in &self.lapsed {
            if self.lives(a) && self.lives(b) { extra.entry(a).or_default().push(b); extra.entry(b).or_default().push(a); }
        }
        let around = |w: &First, u: u32| -> BTreeSet<u32> { w.of(u).near().chain(extra.get(&u).into_iter().flatten().copied()).collect() };
        let mut region = BTreeSet::new();
        let mut todo: Vec<u32> = estates.iter().filter(|e| *e.1 > 0).map(|e| *e.0).collect();
        while let Some(u) = todo.pop() { if region.insert(u) { todo.extend(around(self, u).into_iter().filter(|v| doomed.contains(v) && !region.contains(v))); } }
        let mut far: BTreeMap<u32, u32> = BTreeMap::new();
        let mut wave: Vec<u32> = region.iter().copied().filter(|&u| around(self, u).iter().any(|v| !doomed.contains(v))).collect();
        for &u in &wave { far.insert(u, 1); }
        while !wave.is_empty() {
            let mut next = vec![];
            for u in wave {
                for v in around(self, u) { if region.contains(&v) && !far.contains_key(&v) { far.insert(v, far[&u] + 1); next.push(v); } }
            }
            wave = next;
        }
        let mut carry: BTreeMap<u32, u32> = estates.iter().filter(|e| *e.1 > 0).map(|e| (*e.0, *e.1)).collect();
        for &u in estates.keys() { self.of_mut(u).tokens = 0; }
        let mut order: Vec<(u32, u32)> = far.iter().map(|(&u, &d)| (u, d)).collect();
        order.sort_by_key(|&(u, d)| (std::cmp::Reverse(d), u));
        for (u, d) in order {
            let Some(amount) = carry.remove(&u).filter(|&n| n > 0) else { continue };
            let onward: Vec<u32> = around(self, u).into_iter().filter(|v| if d == 1 { !doomed.contains(v) } else { far.get(v) == Some(&(d - 1)) }).collect();
            let n = onward.len() as u32;
            let (share, left) = (amount / n, (amount % n) as usize);
            let lucky: Vec<usize> = if left > 0 { self.luck.order(onward.len()).into_iter().take(left).collect() } else { vec![] };
            for (k, v) in onward.into_iter().enumerate() {
                let n = share + lucky.contains(&k) as u32;
                if n == 0 { continue; }
                if doomed.contains(&v) { *carry.entry(v).or_insert(0) += n; } else { self.of_mut(v).tokens += n; }
            }
        }
        let mut rest = 0;
        for (u, amount) in carry {
            let parent = self.of(u).parent;
            if !doomed.contains(&parent) && self.lives(parent) { self.of_mut(parent).tokens += amount; } else { rest += amount; }
        }
        rest
    }

    fn deal_to_all(&mut self, pool: u32) {
        let got = self.luck.deal(pool, self.agents.len());
        for (a, extra) in self.agents.iter_mut().zip(got) { a.tokens += extra; }
    }

    /// What the dead held, by the rule of the world.
    fn share_out(&mut self, mut pool: u32, estates: &BTreeMap<u32, u32>) {
        let (n, now) = (self.agents.len(), self.iteration);
        let weights: Vec<f64> = match self.r.redistribution {
            Heirs::Uniform | Heirs::Local => return self.deal_to_all(pool),
            Heirs::Poorest => return self.fill_from_below(pool),
            Heirs::ByTokens => self.agents.iter().map(|a| a.tokens as f64).collect(),
            Heirs::Newborns => self.agents.iter().map(|a| (a.born == now && a.parent != NONE) as u32 as f64).collect(),
            Heirs::Parents => {
                let mut w = vec![0.0; n];
                for a in &self.agents { if a.born == now && self.lives(a.parent) { w[self.spot(a.parent)] += 1.0; } }
                w
            }
            Heirs::Children => {
                let mut heirs: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
                for (i, a) in self.agents.iter().enumerate() { if estates.contains_key(&a.parent) { heirs.entry(a.parent).or_default().push(i); } }
                for (dead, kids) in heirs {
                    let estate = estates[&dead];
                    if estate == 0 { continue; }
                    let got = self.luck.deal(estate, kids.len());
                    for (i, extra) in kids.into_iter().zip(got) { self.agents[i].tokens += extra; }
                    pool -= estate;
                }
                if pool > 0 { self.deal_to_all(pool); }
                return;
            }
        };
        let heirs: Vec<usize> = (0..n).filter(|&i| weights[i] > 0.0 || self.r.redistribution == Heirs::ByTokens).collect();
        if weights.iter().all(|&w| w == 0.0) { return self.deal_to_all(pool); }
        let weights: Vec<f64> = heirs.iter().map(|&i| weights[i]).collect();
        let got = self.luck.deal_by(pool, &weights);
        for (i, extra) in heirs.into_iter().zip(got) { self.agents[i].tokens += extra; }
    }

    /// Raises the poorest to one level, as high as the pool reaches.
    fn fill_from_below(&mut self, pool: u32) {
        let held: Vec<u64> = self.agents.iter().map(|a| a.tokens as u64).collect();
        let least = *held.iter().min().unwrap();
        let (mut low, mut high) = (least, least + pool as u64);
        let cost = |level: u64| held.iter().map(|&h| level.saturating_sub(h)).sum::<u64>();
        while low < high {
            let level = (low + high).div_ceil(2);
            if cost(level) <= pool as u64 { low = level; } else { high = level - 1; }
        }
        let rest = (pool as u64 - cost(low)) as usize;
        for (a, &h) in self.agents.iter_mut().zip(&held) { a.tokens += low.saturating_sub(h) as u32; }
        if rest > 0 {
            let level: Vec<usize> = (0..held.len()).filter(|&i| held[i] <= low).collect();
            for i in self.luck.take(rest, &level) { self.agents[i].tokens += 1; }
        }
    }

    // -------------------------------------------------------------- outside

    pub fn step(&mut self) {
        self.births();
        self.game();
        self.iteration += 1;
        self.counts.steps += 1;
    }

    pub fn size(&self) -> usize { self.agents.len() }
    pub fn extinct(&self) -> bool { self.agents.len() <= self.r.extinction_threshold }

    /// Name and tokens of everybody.
    pub fn holdings(&self) -> impl Iterator<Item = (u32, u32)> + '_ { self.agents.iter().map(|a| (a.id, a.tokens)) }

    /// Links by name, each once, in order.
    pub fn links(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.agents.iter().flat_map(|a| a.near().filter(move |&b| a.id < b).map(move |b| (a.id, b)))
    }

    /// Links by place, for `structure.rs`.
    pub fn places(&self) -> Vec<(u32, u32)> { self.links().map(|(a, b)| (self.at[a as usize], self.at[b as usize])).collect() }

    pub fn net(&self) -> Net { Net::from_edges(self.size(), &self.places()) }

    /// Everything there is to read: the network, its random twin, and how the agents live.
    pub fn read_all(&mut self) -> Vec<(String, f64)> {
        let net = self.net();
        let mut r: Reading = structure::read(&net, 1);
        r.extend(structure::read(&net.twin(1), 1).into_iter().map(|(k, v)| (format!("twin.{k}"), v)));
        r.extend(self.readings().into_iter().map(|(k, v)| (format!("life.{k}"), v)));
        r
    }

    /// Everybody in the order of places: tokens, age, age of its brain, links, a number for its brain (0 to 1), and its name.
    pub fn portraits(&self) -> impl Iterator<Item = [f32; 6]> + '_ {
        self.agents.iter().map(|a| {
            let brain = (mix(a.brain.name as u64) >> 40) as f32 / (1u64 << 24) as f32;
            [a.tokens as f32, (self.iteration - a.born) as f32, (self.iteration - a.since) as f32, a.ties.len() as f32, brain, a.id as f32]
        })
    }

    pub fn fingerprint(&self) -> u64 {
        let all = self.holdings().fold(mix(self.iteration as u64), |h, (a, t)| mix2(h, (a as u64) << 32 | t as u64));
        self.links().fold(all, |h, (a, b)| mix2(h, (a as u64) << 32 | b as u64))
    }

    /// How many agents each piece of the network has.
    fn pieces(&self) -> Vec<usize> {
        let (mut seen, mut all, mut next) = (vec![false; self.size()], vec![], vec![]);
        for i in 0..self.size() {
            if std::mem::replace(&mut seen[i], true) { continue; }
            next.push(i);
            let mut size = 0;
            while let Some(k) = next.pop() {
                size += 1;
                for v in self.agents[k].near() { if !std::mem::replace(&mut seen[self.spot(v)], true) { next.push(self.spot(v)); } }
            }
            all.push(size);
        }
        all
    }

    /// How the agents live: shares over the steps since the counts were last taken, and the state now.
    pub fn readings(&mut self) -> Vec<(String, f64)> {
        let c = std::mem::take(&mut self.counts);
        let n = self.agents.len().max(1) as f64;
        let part = |a: f64, b: u64| a / b.max(1) as f64;
        let mut held: Vec<u32> = self.agents.iter().map(|a| a.tokens).collect();
        held.sort_unstable();
        let total: f64 = held.iter().map(|&t| t as f64).sum();
        let uneven: f64 = held.iter().enumerate().map(|(i, &t)| (2.0 * i as f64 - n + 1.0) * t as f64).sum();
        let mut ages: Vec<u32> = self.agents.iter().map(|a| self.iteration - a.born).collect();
        ages.sort_unstable();
        let mut kinds: Vec<u32> = self.agents.iter().map(|a| a.brain.name).collect();
        kinds.sort_unstable();
        let common = kinds.chunk_by(|a, b| a == b).map(<[u32]>::len).max().unwrap_or(0);
        kinds.dedup();
        let pieces = self.pieces();
        [
            ("births", part(c.births as f64, c.agents)), ("given", part(c.given, c.births)), ("child_links", part(c.child_links as f64, c.births)),
            ("handed", part(c.handed as f64, c.births)), ("starved", part(c.starved as f64, c.agents)), ("aged", part(c.aged as f64, c.agents)),
            ("cut_off", part(c.cut_off as f64, c.agents)), ("won", part(c.won as f64, c.players)), ("revolts", part(c.revolts as f64, c.players)),
            ("spreads", part(c.spreads as f64, c.players)), ("home", part(c.home as f64, c.staked)), ("links_cut", part(c.links_cut as f64, c.players)),
            ("gifts", part(c.gifts as f64, c.agents)), ("strangers", part(c.strangers as f64, c.agents)),
            ("gini", uneven / (n * total)), ("richest", *held.last().unwrap_or(&0) as f64 / total), ("age", ages[ages.len() / 2] as f64),
            ("kinds", kinds.len() as f64 / n), ("commonest", common as f64 / n),
            ("most_links", self.agents.iter().map(|a| a.ties.len()).max().unwrap_or(0) as f64),
            ("size", part(c.agents as f64, c.steps)), ("single", held.iter().filter(|&&t| t == 1).count() as f64 / n), ("alone", self.agents.iter().filter(|a| a.ties.is_empty()).count() as f64 / n),
            ("pieces", pieces.len() as f64), ("largest_piece", pieces.iter().max().map_or(0.0, |&p| p as f64) / n),
        ].map(|(k, v)| (k.to_string(), v)).to_vec()
    }
}

impl Near for First {
    fn everyone(&self) -> Vec<u32> { (0..self.size() as u32).collect() }
    fn degree(&self, i: u32) -> usize { self.agents[i as usize].ties.len() }
    fn each(&self, i: u32, mut f: impl FnMut(u32)) { for v in self.agents[i as usize].near() { f(self.at[v as usize]); } }
}

impl Alive for First {
    fn places(&self) -> usize { self.size() }
    fn name(&self, i: u32) -> u64 { self.agents[i as usize].id as u64 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_kept_and_nobody_breaks_the_rules() {
        for text in ["B1 total_tokens=1500 n_nodes=40", "B2 total_tokens=3000", "B2 total_tokens=3000 valence=0 prune_needs=0", "B1 total_tokens=2000 n_nodes=40 max_age=9 mend_on_death=on",
                     "B2 total_tokens=3000 redistribution=local mend_on_death=off", "B2 total_tokens=3000 redistribution=children allow_gifting=on link_search=walk", "B2 total_tokens=3000 redistribution=poorest wealth_guard=level locks=on"] {
            let mut w = First::new(Rules::parse(text).unwrap());
            for _ in 0..40 {
                w.step();
                assert_eq!(w.holdings().map(|h| h.1).sum::<u32>(), w.r.total_tokens, "{text}");
                assert!(w.links().all(|(a, b)| w.linked(b, a)));
                if w.r.max_age > 0 { assert!(w.agents.iter().all(|a| w.iteration - a.born <= w.r.max_age)); }
            }
        }
    }

    #[test]
    fn unknown_settings_are_refused() {
        for text in ["B3", "B1 islands_births=on", "B2 valence=many", "", "B2 contest=lottery", "B2 islands=on", "B1 game=off"] { assert!(Rules::parse(text).is_err(), "{text}"); }
    }
}
