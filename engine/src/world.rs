//! A world: agents with tokens and minds, joined by links, under the rules that one string names (`rules.rs`).
//!
//! Six parts of a step can be played by our rules or by those of the first
//! Graph of Life, in any mix. Both work on the same agents and links. The
//! folder `world/` has a file for each question, with the rules of both.
//!
//! With ours one step is: look, contest (or eat, let food run, wear off), pay, pass on, breed, move links, cut links,
//! bury the dead, make room, and (under one option) drop all but the largest
//! piece. Each part visits every agent and link a constant number of times.
//!
//! Every change to the network is made in the order of a hash of who is
//! concerned, never in the order of memory. So what happens in one place does
//! not depend on what happens far away, and `tests/` checks that.
//!
//! The large rules (`rules.rs`) draw their luck from one stream, in the
//! order in which agents were born. `Luck` can be read from a tape: the old
//! program writes down every number it draws, and then this one must give the
//! same world, link for link. `lab/same.py luck` checks that.

mod births;
mod brain;
mod chance;
mod contest;
mod deaths;
mod food;
pub mod hand;
mod islands;
mod links;
mod look;
mod rounds;

pub use brain::Brain;
pub use chance::Luck;

use crate::games::{self, Game};
use crate::law::{self, Law, Spec};
use crate::mind::{self, Mind, Use};
use crate::rng::{below, mix, mix2, race};
use crate::rules::*;
use crate::trace::{self, Frame, Trace};
use hand::Hand;
use look::{Look, Offers, Post, View};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

pub const NONE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub to: u32,
    /// Where the same link stands in the other agent's list.
    pub rev: u32,
    /// Tokens put on this link's far end (or on the link) in this step.
    pub stake: u32,
    /// What I did to this neighbour last.
    pub did: u8,
    next: u8,
    /// Whether tokens passed from my side in this step.
    used: bool,
    /// With veins: how many tokens of food it can carry in a step, and whether it was full.
    pub width: u8,
    full: bool,
    idle: bool,
    /// For the large rules: the phase in which something last went over it, or in which it was made; and when it was last paid for.
    active: i32,
    paid: i32,
}

/// What happened in one step.
#[derive(Clone, Copy, Debug, Default)]
pub struct Events {
    pub births: u32,
    pub deaths: u32,
    pub conquests: u32,
    /// Tokens that changed place.
    pub moved: u32,
    pub made: u32,
    pub cut: u32,
    /// Tokens of agents that were dropped with a smaller piece.
    pub culled: u32,
    /// Asked for a link with a child, or for one to buy, and said yes: by whether the other is poorer, as rich or richer.
    pub asked: [[u32; 3]; 2],
    pub yes: [[u32; 3]; 2],
}

impl Events {
    pub fn any(&self) -> bool {
        self.births | self.deaths | self.conquests | self.moved | self.made | self.cut != 0
    }
}

#[derive(Clone, Copy)]
struct Best {
    amount: u32,
    who: u32,
    tie: u64,
}

const NOBODY: Best = Best { amount: 0, who: NONE, tie: 0 };

impl Best {
    #[inline(always)]
    fn offer(&mut self, amount: u32, who: u32, tie: u64) {
        if amount > self.amount || (amount == self.amount && amount > 0 && tie > self.tie) {
            *self = Best { amount, who, tie };
        }
    }
}

#[derive(Clone, Copy)]
struct Stake {
    from: u32,
    on: u32,
    amount: u32,
}

/// Room kept between steps, so that a step allocates nothing.
#[derive(Clone, Default)]
struct Scratch {
    gain: Vec<u32>,
    dams: Vec<bool>,
    start: Vec<u32>,
    top: Vec<Best>,
    lead: Vec<Best>,
    joined: Vec<u32>,
    ticket: Vec<f64>,
    worst: Vec<Best>,
    conquered: Vec<bool>,
    stamp: Vec<u32>,
    place: Vec<u32>,
    stakes: Vec<Stake>,
    ones: Vec<(u32, u32, u64)>,
    count: Vec<u32>,
    targets: Vec<(u64, u32)>,
    order: Vec<(u64, u32)>,
    pairs: Vec<(u64, u32, u32)>,
}

/// What only the large rules ask of an agent.
#[derive(Clone, Default)]
struct More {
    /// The number of its parent.
    parent: u32,
    /// To whom it wrote last: itself, then its neighbours of then, in order; and what.
    told: Vec<u32>,
    words: Vec<f64>,
    dead: bool,
    island: u32,
    /// Where the scout of this agent stands, if it is out.
    scout: u32,
    /// How many links it has walked, where walking is free.
    walked: u32,
    /// Of the last game, for brains that remember it: tokens before it, who took this place, who staked how much here.
    before: u32,
    taker: u32,
    staked: Vec<(u32, u32)>,
    /// Who gave how much in the last reproduction.
    gifts: Vec<(u32, u32)>,
}

/// What happened since the counts were last taken. Everything is a sum.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Counts {
    pub steps: u64, pub agents: u64, pub players: u64, pub births: u64, pub given: f64, pub child_links: u64, pub handed: u64, pub starved: u64, pub aged: u64, pub cut_off: u64, pub won: u64,
    pub revolts: u64, pub spreads: u64, pub home: u64, pub staked: u64, pub links_cut: u64, pub gifts: u64, pub strangers: u64,
}

/// What only the large rules ask of a world.
#[derive(Clone)]
struct First {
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
    next_brain: u32,
    next_island: u32,
    /// How everybody looked when the phase began, where our rules ask brains one by one.
    seen: Option<Arc<View>>,
}

/// One name for a link, whichever end is named first.
fn key(a: u32, b: u32) -> (u32, u32) { (a.min(b), a.max(b)) }

fn amount_of(list: &[(u32, u32)], who: u32) -> u32 { list.iter().find(|x| x.0 == who).map_or(0, |x| x.1) }

#[derive(Clone)]
pub struct World {
    pub r: Rules,
    pub chance: Luck,
    /// Whether agents have numbers, given out in the order of birth. Then their links stand in the order of the neighbours' numbers.
    named: bool,
    pub number: Vec<u32>,
    /// Where the agent with this number lives.
    at: Vec<u32>,
    more: Vec<More>,
    first: First,
    /// What a birth is dated with.
    clock: u32,
    pub spec: Spec,
    pub law: Law,
    pub usage: Use,
    game: Game,
    pub step: u64,
    pub id: Vec<u64>,
    pub tokens: Vec<u32>,
    pub ground: Vec<u32>,
    /// With two trades: which one, 0 or 1, and how much of the food on the
    /// ground is of the second kind. Trade 0 eats the first kind, trade 1 the second.
    pub trade: Vec<u8>,
    pub second: Vec<u32>,
    /// How many springs come up at this place; and those whose place is gone.
    pub springs: Vec<u8>,
    homeless: u32,
    pub minds: Vec<Mind>,
    pub signal: Vec<u8>,
    /// The step at which this place got its agent, and its mind.
    pub born: Vec<u32>,
    pub since: Vec<u32>,
    pub parent: Vec<u64>,
    pub links: Vec<Vec<Link>>,
    pub live: Vec<u32>,
    free: Vec<u32>,
    pub link_count: u32,
    pub events: Events,
    /// The size of every piece dropped in this step, and its tokens.
    pub dropped: Vec<(u32, u32)>,
    /// Who went into a neighbour and is still in `live`.
    merged: Vec<u32>,
    /// Every link cut in this step; kept only for trials.
    cuts: Vec<(u32, u32)>,
    luck: u64,
    /// There only while a step is shown in slow motion.
    pub(crate) trace: Option<Box<Trace>>,
    s: Scratch,
}

/// How many tokens an agent has for its places: too few for one on each,
/// enough for one, enough for two.
#[inline(always)]
fn means(tokens: u32, degree: usize) -> usize {
    let places = degree as u32 + 1;
    (tokens >= places) as usize + (tokens >= 2 * places) as usize
}

/// True once in 2^wear cases: how tokens wear off and unused links wither where food runs.
#[inline(always)]
fn rare(luck: u64, wear: u8) -> bool { mix(luck) >> (64 - wear) == 0 }

#[inline(always)]
fn compare(mine: u32, theirs: u32) -> usize {
    (theirs >= mine) as usize + (theirs > mine) as usize
}

/// In a forest where `of` names what is above each, the top above this one.
fn root(of: &mut [u32], mut i: u32) -> u32 {
    while of[i as usize] != i {
        of[i as usize] = of[of[i as usize] as usize];
        i = of[i as usize];
    }
    i
}

impl World {
    /// Founders stand on a ring with four tokens each and minds drawn at
    /// random: one token for each place around them, and one to spare. If the
    /// address names a number of founders, these share all tokens.
    pub fn new(spec: Spec) -> World { World::of(Rules::law(spec)) }

    pub fn of(r: Rules) -> World {
        if r.parts.round { return World::small_world(r); }
        let spec = r.spec;
        Self::ring(r, if spec.founders > 0 { spec.founders } else { (spec.tokens / 4).max(3) })
    }

    pub fn on_ring(spec: Spec, founders: u32) -> World { World::ring(Rules::law(spec), founders) }

    /// Nobody yet.
    fn empty_world(r: Rules, chance: Luck) -> World {
        let spec = r.spec;
        let game = games::all()[spec.game as usize];
        let usage = mind::usage(&spec.law, spec.mind.max(spec.rival.unwrap_or(0)), game.moves);
        // A trial of another rule for the dying stands in for that digit.
        let mut law = spec.law;
        if (law::IN_PLACE + 1..law::BLIND).contains(&spec.trial) { law.death = 10 + spec.trial; }
        World {
            named: r.parts.any(), number: vec![], at: vec![], more: vec![], clock: 0, chance,
            first: First { phase: 0, in_game: false, source: NONE, lapsed: vec![], upkeep_pool: 0, life_paid: NONE, parents: (-1, HashSet::new()), counts: Counts::default(), heads: Heads::of(&r), next_brain: 1, next_island: 0, seen: None },
            r, spec, law, usage, game, step: 0,
            id: vec![], tokens: vec![], ground: vec![], trade: vec![], second: vec![], springs: vec![], homeless: 0, minds: vec![], signal: vec![], born: vec![],
            since: vec![], parent: vec![], links: vec![], live: vec![], free: vec![], link_count: 0,
            events: Events::default(), dropped: vec![], merged: vec![], cuts: vec![], luck: mix(spec.seed), trace: None, s: Scratch::default(),
        }
    }

    fn ring(r: Rules, founders: u32) -> World {
        let (spec, luck) = (r.spec, Luck::Own(mix(r.spec.seed)));
        let mut w = World::empty_world(r, luck);
        for i in 0..founders {
            let id = mix2(spec.seed, i as u64);
            let share = spec.tokens / founders + (i < spec.tokens % founders) as u32;
            let kind = if i % 2 == 1 { spec.rival.unwrap_or(spec.mind) } else { spec.mind };
            let mind = if kind == mind::BRAIN { w.new_brain() } else { Mind::founder(kind, mix2(id, 1), &w.usage) };
            let a = w.settle(id, share, mind, 0);
            if spec.trades > 0 { w.trade[a as usize] = (i % 2) as u8; }
        }
        // Springs come up at even distances along the ring.
        let springs = spec.more[law::SPRINGS] as u64;
        for k in 0..springs { w.springs[(k * founders as u64 / springs) as usize] += 1; }
        for i in 0..founders {
            w.join(i, (i + 1) % founders);
        }
        if spec.has(law::NEAREST) {
            w.widen(founders);
            w.cuts.clear();
        }
        w.events = Events::default();
        w
    }

    /// The start of the first Graph of Life, a small world of Watts and
    /// Strogatz: more links to the nearest on the ring, then some of all
    /// links let go of their far end and lead to a founder drawn by chance.
    fn widen(&mut self, founders: u32) {
        let reach = self.spec.more[law::NEAREST] as u32 / 2;
        for far in 2..=reach {
            for i in 0..founders {
                // Where the ring is short, the far side has linked back already.
                if self.find(i, (i + far) % founders).is_none() { self.join(i, (i + far) % founders); }
            }
        }
        for far in 1..=reach {
            for i in 0..founders {
                let luck = mix2(self.luck ^ 0x5A, (far as u64) << 32 | i as u64);
                if below(luck, 100) >= self.spec.more[law::MOVED] as u32 { continue; }
                let Some(k) = self.find(i, (i + far) % founders) else { continue };
                // Who has no token left for another link is asked in vain. After some tries the link stays.
                let Some(to) = (0..32).map(|n| below(mix2(luck, 1 + n), founders))
                    .find(|&x| x != i && self.find(i, x).is_none() && self.room(x)) else { continue };
                self.part(i, k);
                self.join(i, to);
            }
        }
        // Everybody keeps half of its links, so this hardly ever happens: what broke off is tied to the first founder's piece.
        let mut of: Vec<u32> = (0..founders).collect();
        for i in 0..founders {
            for k in 0..self.links[i as usize].len() {
                let (a, b) = (root(&mut of, i), root(&mut of, self.links[i as usize][k].to));
                of[a.max(b) as usize] = a.min(b);
            }
        }
        for i in 1..founders {
            if root(&mut of, i) != i { continue; }
            of[i as usize] = 0;
            self.join(0, i);
        }
    }

    pub fn agents(&self) -> usize { self.live.len() }

    #[inline(always)]
    pub fn degree(&self, i: u32) -> usize { self.links[i as usize].len() }

    fn settle(&mut self, id: u64, tokens: u32, mind: Mind, parent: u64) -> u32 {
        let step = self.clock;
        let slot = match self.free.pop() {
            Some(s) => {
                let i = s as usize;
                self.id[i] = id;
                self.tokens[i] = tokens;
                self.ground[i] = 0;
                (self.trade[i], self.second[i], self.springs[i]) = (0, 0, 0);
                self.minds[i] = mind;
                self.signal[i] = 0;
                self.born[i] = step;
                self.since[i] = step;
                self.parent[i] = parent;
                s
            }
            None => {
                self.id.push(id);
                self.tokens.push(tokens);
                self.ground.push(0);
                self.trade.push(0);
                self.second.push(0);
                self.springs.push(0);
                self.minds.push(mind);
                self.signal.push(0);
                self.born.push(step);
                self.since.push(step);
                self.parent.push(parent);
                self.links.push(Vec::new());
                (self.id.len() - 1) as u32
            }
        };
        self.live.push(slot);
        if self.named {
            let u = slot as usize;
            if self.more.len() < self.id.len() { self.more.resize(self.id.len(), More::default()); self.number.resize(self.id.len(), NONE); }
            self.number[u] = self.at.len() as u32;
            self.at.push(slot);
            self.more[u] = More { parent: NONE, island: NONE, scout: NONE, taker: NONE, ..More::default() };
        }
        slot
    }

    /// Someone new under the large rules: tokens, mind, the number of its parent, and its island.
    fn register(&mut self, tokens: u32, mind: Mind, parent: u32, island: u32) -> u32 {
        let number = self.at.len() as u32;
        let from = if parent == NONE { 0 } else { self.id[self.spot(parent)] };
        let slot = self.settle(mix2(self.spec.seed ^ 0xF1, number as u64), tokens, mind, from) as usize;
        (self.more[slot].parent, self.more[slot].island) = (parent, island);
        number
    }

    fn new_brain(&mut self) -> Mind {
        let brain = Brain::founder(self.first.next_brain, self.first.heads.all, &self.r, &mut self.chance);
        self.first.next_brain += 1;
        Mind::of_brain(Arc::new(brain))
    }

    /// A mind for a founder, or for the one that begins again where all have died.
    fn new_mind(&mut self) -> Mind {
        if self.r.parts.minds && !(self.spec.rival.is_some() && self.at.len() % 2 == 1) { return self.new_brain(); }
        let kind = if self.at.len() % 2 == 1 { self.spec.rival.unwrap_or(self.spec.mind) } else { self.spec.mind };
        Mind::founder(kind, mix2(mix2(self.spec.seed, self.at.len() as u64), 1), &self.usage)
    }

    /// The start of the first project is a small world of Watts and Strogatz.
    fn small_world(r: Rules) -> World {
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
        World::with(r, &links, luck)
    }

    /// The founders stand in this network, and draw their minds from this luck.
    pub fn with(r: Rules, links: &[(u32, u32)], luck: Luck) -> World {
        let mut w = World::empty_world(r, luck);
        let n = w.r.n_nodes;
        let mut founding: Vec<Option<(u32, Mind)>> = vec![None; n];
        if w.r.islands {
            let mut near = vec![BTreeSet::new(); n];
            for &(a, b) in links { near[a as usize].insert(b as usize); near[b as usize].insert(a as usize); }
            for u in w.chance.order(n) {
                if founding[u].is_some() { continue; }
                let one = (w.new_island(), w.new_mind());
                for &v in &near[u] { if founding[v].is_none() { founding[v] = Some(one.clone()); } }
                founding[u] = Some(one);
            }
        }
        let share = w.r.total_tokens / n as u32;
        for f in founding {
            let (island, mind) = match f { Some(f) => f, None => (NONE, w.new_mind()) };
            let a = w.register(share, mind, NONE, island);
            if w.spec.trades > 0 { w.trade[a as usize] = (a % 2) as u8; }
        }
        for &(a, b) in links { w.tie(a, b); }
        // A link nobody could use yet is not judged in the first phase.
        for t in w.links.iter_mut().flatten() { t.active = 1; }
        let rest = w.r.total_tokens - share * n as u32;
        if rest > 0 { w.deal_to_all(rest); }
        if w.r.link_token {
            for (a, b) in w.ties().collect::<Vec<_>>() {
                let ends: Vec<u32> = [a, b].into_iter().filter(|&x| w.held(x) > 0).collect();
                // A link nobody can pay for is not made.
                if ends.is_empty() { w.untie(a, b); continue; }
                let end = ends[w.chance.pick(ends.len())];
                *w.purse(end) -= 1;
            }
        }
        if w.r.source == Source::Node { w.first.source = 0; }
        let springs = w.spec.more[law::SPRINGS] as u64;
        for k in 0..springs { w.springs[(k * n as u64 / springs) as usize] += 1; }
        w.events = Events::default();
        w
    }

    /// Every agent gets a rule written by hand in place of its brain. `order` says who gets the first, who the second, and so on round the list. An island shares one.
    pub fn deal(&mut self, rules: &[Hand], order: Option<Vec<usize>>) {
        let units: Vec<Vec<usize>> = if self.r.islands { self.islands().into_values().collect() } else { self.live.iter().map(|&i| vec![i as usize]).collect() };
        let order = order.unwrap_or_else(|| self.chance.order(units.len()));
        for (k, unit) in order.into_iter().enumerate() {
            let mind = Mind::of_brain(Arc::new(Brain::by_hand(rules[k % rules.len()])));
            for &i in &units[unit] { self.minds[i] = mind.clone(); }
        }
    }

    /// Agents of each of these rules.
    pub fn share_of(&self, rules: &[Hand]) -> Vec<usize> {
        let mut many = vec![0; rules.len()];
        for &i in &self.live { if let Some(k) = rules.iter().position(|h| h.name as u64 == self.minds[i as usize].name) { many[k] += 1; } }
        many
    }

    // The large rules name agents by their numbers. A number is
    // never given twice, so it can also stand for somebody who is dead.

    #[inline(always)]
    fn spot(&self, number: u32) -> usize { self.at[number as usize] as usize }
    fn held(&self, number: u32) -> u32 { self.tokens[self.spot(number)] }
    fn purse(&mut self, number: u32) -> &mut u32 { let i = self.spot(number); &mut self.tokens[i] }
    fn lives(&self, number: u32) -> bool { number != NONE && self.at[number as usize] != NONE && !self.more[self.spot(number)].dead }
    /// The numbers of the neighbours of who lives here, in order.
    fn near(&self, slot: usize) -> impl Iterator<Item = u32> + '_ { self.links[slot].iter().map(|l| self.number[l.to as usize]) }
    fn near_of(&self, number: u32) -> impl Iterator<Item = u32> + '_ { self.near(self.spot(number)) }
    /// Where the link to this neighbour stands, or where it would stand.
    fn tie_of(&self, slot: usize, to: u32) -> Result<usize, usize> { self.links[slot].binary_search_by_key(&to, |l| self.number[l.to as usize]) }
    fn linked(&self, a: u32, b: u32) -> bool { self.tie_of(self.spot(a), b).is_ok() }
    fn links_of(&self, a: u32) -> usize { self.links[self.spot(a)].len() }
    fn full(&self, a: u32) -> bool { self.r.valence > 0 && self.links_of(a) >= self.r.valence }

    /// Makes a link, or marks it as made now if it is there.
    fn tie(&mut self, a: u32, b: u32) {
        if a == b { return; }
        let (i, j) = (self.spot(a), self.spot(b));
        if let Ok(k) = self.tie_of(i, b) {
            let (now, paid, back) = (self.first.phase, self.clock as i32, self.links[i][k].rev as usize);
            for l in [(i, k), (j, back)] { let l = &mut self.links[l.0][l.1]; (l.active, l.paid) = (now, paid); }
        } else { self.join(i as u32, j as u32); }
    }

    fn untie(&mut self, a: u32, b: u32) {
        let i = self.spot(a);
        if let Ok(k) = self.tie_of(i, b) { self.part(i as u32, k); }
    }

    /// Something went over this link.
    fn mark(&mut self, a: u32, b: u32) {
        let i = self.spot(a);
        let Ok(k) = self.tie_of(i, b) else { return };
        let (j, back, now) = (self.links[i][k].to as usize, self.links[i][k].rev as usize, self.first.phase);
        for l in [(i, k), (j, back)] { let l = &mut self.links[l.0][l.1]; (l.active, l.used) = (now, true); }
    }

    /// Links by number, each once, in order.
    pub fn ties(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.live.iter().flat_map(|&i| { let a = self.number[i as usize]; self.near(i as usize).filter(move |&b| a < b).map(move |b| (a, b)) })
    }

    fn find(&self, a: u32, b: u32) -> Option<usize> {
        let (la, lb) = (&self.links[a as usize], &self.links[b as usize]);
        if la.len() <= lb.len() {
            la.iter().position(|l| l.to == b)
        } else {
            lb.iter().find(|l| l.to == a).map(|l| l.rev as usize)
        }
    }

    pub(crate) fn join(&mut self, a: u32, b: u32) {
        let (ra, rb) = (self.links[a as usize].len() as u32, self.links[b as usize].len() as u32);
        let new = Link { to: b, rev: rb, stake: 0, did: 0, next: 0, used: true, width: 1, full: false, idle: false, active: self.first.phase, paid: self.clock as i32 };
        self.link_count += 1;
        self.events.made += 1;
        if self.named {
            // Each end stands where the number of the other one belongs.
            let (i, j) = (a as usize, b as usize);
            let place = |w: &World, at: usize, to: usize| w.links[at].partition_point(|l| w.number[l.to as usize] < w.number[to]);
            let (ka, kb) = (place(self, i, j), place(self, j, i));
            self.links[i].insert(ka, Link { rev: kb as u32, ..new });
            self.links[j].insert(kb, Link { to: a, rev: ka as u32, ..new });
            self.count_ends(i, ka + 1);
            self.count_ends(j, kb + 1);
            return;
        }
        self.links[a as usize].push(new);
        self.links[b as usize].push(Link { to: a, rev: ra, ..new });
    }

    /// Tells the far ends of all links from this one on where they stand now.
    fn count_ends(&mut self, i: usize, from: usize) {
        for k in from..self.links[i].len() {
            let l = self.links[i][k];
            self.links[l.to as usize][l.rev as usize].rev = k as u32;
        }
    }

    fn drop_end(&mut self, a: u32, k: usize) {
        if self.named {
            self.links[a as usize].remove(k);
            return self.count_ends(a as usize, k);
        }
        self.links[a as usize].swap_remove(k);
        if let Some(moved) = self.links[a as usize].get(k).copied() {
            self.links[moved.to as usize][moved.rev as usize].rev = k as u32;
        }
    }

    pub(crate) fn part(&mut self, a: u32, k: usize) {
        let l = self.links[a as usize][k];
        self.drop_end(a, k);
        self.drop_end(l.to, l.rev as usize);
        self.link_count -= 1;
        self.events.cut += 1;
        if self.spec.trial > 0 { self.cuts.push((a, l.to)); }
    }

    /// Whether an agent can hold one more link.
    #[inline(always)]
    fn room(&self, i: u32) -> bool {
        self.law.cost == law::FREE || self.degree(i) < self.tokens[i as usize] as usize
    }

    pub fn step(&mut self) -> Events {
        let two = self.r.parts.round;
        self.clock = self.step as u32 + !two as u32;
        self.step += 1;
        self.luck = mix2(self.spec.seed, self.step);
        self.events = Events::default();
        self.dropped.clear();
        self.cuts.clear();
        let mut s = std::mem::take(&mut self.s);
        self.first.counts.agents += self.live.len() as u64;
        if two {
            self.begin(false);
            self.births(&mut s);
            if self.r.islands { self.settle_islands(); }
            self.first.counts.players += self.live.len() as u64;
            self.luck = mix2(self.luck, 2);
            self.begin(true);
            self.contest(&mut s);
            self.pass_and_change(&mut s);
            self.move_links(&mut s, true);
            if self.r.sink == Sink::Agents { for &i in &self.live { let t = &mut self.tokens[i as usize]; *t = t.saturating_sub(1); } }
            self.deaths(&mut s);
            self.after_the_game();
        } else {
            if self.named { self.begin(true); }
            self.contest(&mut s);
            self.pass_and_change(&mut s);
            self.births(&mut s);
            self.move_links(&mut s, true);
            self.deaths(&mut s);
            if self.named { self.after_the_game(); }
        }
        // A spring nobody was left to inherit comes up anywhere.
        while self.homeless > 0 && !self.live.is_empty() {
            self.homeless -= 1;
            let at = below(mix2(self.luck ^ 0x5F, self.homeless as u64), self.live.len() as u32);
            self.springs[self.live[at as usize] as usize] += 1;
        }
        self.s = s;
        self.first.counts.steps += 1;
        self.events
    }

    /// Who wins what from whom.
    fn contest(&mut self, s: &mut Scratch) {
        let slots = self.id.len();
        s.gain.clear();
        s.gain.resize(slots, 0);
        s.worst.clear();
        s.worst.resize(slots, NOBODY);
        s.conquered.clear();
        s.conquered.resize(slots, false);
        s.start.clone_from(&self.tokens);
        if self.r.parts.contested { return self.contest_by_shares(s); }
        self.look();
        self.show("look");
        match self.law.contest {
            law::NOTHING => {}
            law::FLOW => {
                self.eat(s);
                self.show("gather");
                self.run_downhill(s);
                self.show("flow");
                self.wear_off(s);
                self.show("wear");
            }
            law::LINK_MOVES => {
                self.play_moves(s);
                self.show_gain(s);
            }
            law::LINK_STAKES => {
                self.place_stakes(s);
                self.show("stake");
                self.settle_links(s);
                self.show_gain(s);
            }
            _ => {
                self.place_stakes(s);
                self.show("stake");
                self.settle_places(s);
                self.show_gain(s);
            }
        }
        if !self.law.flows() {
            for &i in &self.live {
                let i = i as usize;
                self.tokens[i] += s.gain[i];
                if self.ground[i] > 0 {
                    self.ground[i] -= 1;
                    self.tokens[i] += 1;
                }
            }
            if self.law.lost == law::GROUND { self.show("gather"); }
        }
        // For links that lapse by the other rule.
        if self.named {
            let now = self.first.phase;
            for a in 0..self.live.len() {
                let i = self.live[a] as usize;
                for k in 0..self.links[i].len() {
                    let l = self.links[i][k];
                    if l.used { self.links[i][k].active = now; self.links[l.to as usize][l.rev as usize].active = now; }
                }
            }
        }
    }

    fn pass_and_change(&mut self, s: &mut Scratch) {
        if self.spec.has(law::CATCH) { self.catch(s); self.show("catch"); }
        if self.spec.has(law::LIVING) { self.change_minds(); self.show("change"); }
        if self.law.gives() { self.pass_on(s); self.show("pass"); }
    }

    fn births(&mut self, s: &mut Scratch) {
        if self.r.parts.births { self.births_by_shares(); } else { self.breed(s); }
        self.show("breed");
        // Where births are a phase of their own, it ends like the other.
        if self.r.parts.round { self.move_links(s, false); self.deaths(s); }
    }

    /// Which links go and come. `game` is false after births that are a phase of their own.
    fn move_links(&mut self, s: &mut Scratch, game: bool) {
        if self.r.parts.links {
            let due = match self.r.prune_after { PruneAfter::Both => true, PruneAfter::Never => false, PruneAfter::Game => game, PruneAfter::Birth => !game || !self.r.parts.round };
            if due {
                let stale = self.stale();
                if game { self.first.counts.links_cut += stale.len() as u64; }
                self.lapse(stale);
            }
            self.show("cut");
        } else if game {
            if self.law.steps() { self.step_on(s); self.show("step"); }
            if self.law.buys() { self.buy(s); self.show("buy"); }
            if self.law.cuts() { self.cut_unused(s); self.show("cut"); }
        }
    }

    /// Who goes, and what becomes of what it leaves.
    fn deaths(&mut self, s: &mut Scratch) {
        if self.r.parts.deaths {
            self.clean_up();
            self.show("bury");
            return;
        }
        if self.spec.has(law::AGE) { self.grow_old(s); self.show("age"); }
        self.bury(s);
        self.show("bury");
        if self.law.cost != law::FREE { self.make_room(s); self.show("room"); }
        match self.law.death {
            law::LARGEST_PIECE if self.spec.trial == law::PIECES => {
                self.crumbs_die(s);
                self.meet();
            }
            law::LARGEST_PIECE if self.spec.trial == law::STRANGERS => self.meet_strangers(),
            law::LARGEST_PIECE => self.keep_largest(s),
            law::TWO_LINKS => self.take_in(s),
            law::NO_PASSAGE => {
                self.close_passages(s);
                self.take_in(s);
            }
            law::TRIANGLE | law::TRIANGLE_SHARED => self.hold_by_triangles(s),
            _ => {}
        }
        if self.law.death >= law::LARGEST_PIECE { self.show("drop"); }
    }

    #[inline(always)]
    fn moved(&mut self, from: u32, to: u32, amount: u32, what: u8) {
        if let Some(t) = &mut self.trace { t.moves.push((from, to, amount, what)); }
    }

    /// Slow motion: a picture of the world as it is now.
    fn show(&mut self, part: &'static str) {
        if self.trace.is_some() { self.picture(part, None); }
    }

    /// The same after a contest, when what was won is not handed over yet.
    fn show_gain(&mut self, s: &Scratch) {
        if self.trace.is_some() { self.picture("settle", Some(&s.gain)); }
    }

    fn picture(&mut self, part: &'static str, gain: Option<&[u32]>) {
        let name = |i: u32| if i == NONE { 0 } else { trace::short(self.id[i as usize]) };
        let agents = self.live.iter().map(|&i| {
            let u = i as usize;
            let t = &self.minds[u].table;
            let kind = self.usage.name(&self.minds[u], 7);
            let home = if self.usage.read[mind::HOME] { t[mind::HOME + means(self.tokens[u], self.links[u].len())] } else { 0 };
            (name(i), self.tokens[u] + gain.map_or(0, |g| g[u]), self.ground[u], self.signal[u], home, trace::short(kind))
        }).collect();
        let links = self.live.iter().flat_map(|&i| self.links[i as usize].iter().filter(move |l| i < l.to).map(move |l| (i, l)))
            .map(|(i, l)| (name(i), name(l.to), l.did, self.links[l.to as usize][l.rev as usize].did)).collect();
        let moves = std::mem::take(&mut self.trace.as_mut().unwrap().moves);
        let moves = moves.iter().map(|&(a, b, n, what)| (name(a), name(b), n, what)).collect();
        self.trace.as_mut().unwrap().frames.push(Frame { part, agents, links, moves });
    }

    pub(crate) fn take_counts(&mut self) -> Counts { std::mem::take(&mut self.first.counts) }

    /// Whether nothing more can come: the first project ended a world that has so few agents left.
    pub fn over(&self) -> bool { if self.r.parts.round { self.live.len() <= self.r.extinction_threshold } else { self.live.len() < 8 } }

    /// Whether the network may lie in several pieces.
    pub fn may_part(&self) -> bool { 
        // A child under the large rules may be linked to nobody, and its links lapse whatever they hold together.
        if self.r.parts.deaths { self.r.cull == Cull::Off } else { self.spec.apart() || (self.r.parts.links || self.r.parts.births) && self.law.death != law::LARGEST_PIECE }
    }

    /// Number and tokens of everybody.
    pub fn holdings(&self) -> impl Iterator<Item = (u32, u32)> + '_ { self.live.iter().map(|&i| (self.number[i as usize], self.tokens[i as usize])) }

    /// One number for the whole state, whatever the order in memory.
    pub fn fingerprint(&self) -> u64 {
        if self.r.parts == Parts::FIRST && !self.law.gives() && self.spec.rival.is_none() {
            let all = self.holdings().fold(mix(self.step), |h, (a, t)| mix2(h, (a as u64) << 32 | t as u64));
            return self.ties().fold(all, |h, (a, b)| mix2(h, (a as u64) << 32 | b as u64));
        }
        let mut sum = mix(self.step);
        for &i in &self.live {
            let u = i as usize;
            let mut h = mix2(self.id[u], (self.tokens[u] as u64) << 32 | self.ground[u] as u64);
            for c in self.minds[u].table.chunks(8) {
                h = mix2(h, u64::from_le_bytes(c.try_into().unwrap()));
            }
            if self.law.chooses() { h = mix2(h, mix2(self.minds[u].yes[0], self.minds[u].yes[1])); }
            // The table of a wide net is not the whole of it.
            if self.minds[u].kind == mind::WIDE || self.minds[u].kind == mind::RULES { h = mix2(h, self.minds[u].name); }
            if self.spec.trades > 0 { h = mix2(h, (self.second[u] as u64) << 1 | self.trade[u] as u64); }
            if self.springs[u] > 0 { h = mix2(h, self.springs[u] as u64); }
            sum = sum.wrapping_add(h);
            for l in &self.links[u] {
                if l.width > 1 { sum = sum.wrapping_add(mix2(self.id[u] ^ self.id[l.to as usize], l.width as u64)); }
                sum = sum.wrapping_add(mix2(mix(self.id[u]), self.id[l.to as usize] ^ l.did as u64));
            }
        }
        sum
    }

    /// Checks everything that must always hold; says what does not.
    pub fn check(&self) -> Result<(), String> {
        let total: u64 = self.live.iter().map(|&i| self.tokens[i as usize] as u64 + self.ground[i as usize] as u64).sum();
        let locked = if self.r.link_token { self.link_count as u64 } else { 0 };
        let fixed = !self.named || self.r.tokens_created_per_phase == 0 && self.r.sink == Sink::Off;
        let total = total + locked;
        if fixed && total != self.spec.tokens as u64 { return Err(format!("{total} tokens, not {}", self.spec.tokens)); }
        let mut ends = 0;
        for &i in &self.live {
            if self.tokens[i as usize] + self.ground[i as usize] == 0 { return Err(format!("{i} has nothing and lives")); }
            if self.second[i as usize] > self.ground[i as usize] || (!self.spec.two_foods() && self.second[i as usize] > 0) { return Err(format!("{i} has more of one food than of all")); }
            let mut seen = std::collections::HashSet::new();
            for (k, l) in self.links[i as usize].iter().enumerate() {
                ends += 1;
                let back = self.links[l.to as usize].get(l.rev as usize).ok_or("a link with one end")?;
                if back.width != l.width { return Err("a link of two widths".into()); }
                if back.to != i || back.rev as usize != k { return Err("a link whose ends disagree".into()); }
                if l.to == i || !seen.insert(l.to) { return Err("a loop or a double link".into()); }
            }
        }
        let springs = self.homeless + self.live.iter().map(|&i| self.springs[i as usize] as u32).sum::<u32>();
        if springs != self.spec.more[law::SPRINGS] as u32 { return Err(format!("{springs} springs")); }
        if ends != 2 * self.link_count { return Err(format!("{ends} ends of {} links", self.link_count)); }
        if !self.may_part() && self.pieces() != 1 { return Err(format!("{} pieces", self.pieces())); }
        Ok(())
    }

    pub fn pieces(&self) -> usize {
        let mut seen = vec![false; self.id.len()];
        let mut pieces = 0;
        for &root in &self.live {
            if std::mem::replace(&mut seen[root as usize], true) { continue; }
            pieces += 1;
            let mut stack = vec![root];
            while let Some(i) = stack.pop() {
                for l in &self.links[i as usize] {
                    if !std::mem::replace(&mut seen[l.to as usize], true) { stack.push(l.to); }
                }
            }
        }
        pieces
    }
}

/// Some of the rules named by a letter, others for each `i`.
#[cfg(test)]
pub(crate) fn some_rules(i: u64) -> [u8; law::MORE.len()] {
    std::array::from_fn(|k| {
        let luck = mix2(i, 0x3E + k as u64);
        if luck & 3 > 0 { 0 } else { ((1 + below(mix(luck), 5)) as u8 + if k == law::LIVING { 4 } else { 0 }).min(law::MORE[k].1) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::law::all_laws;

    /// A spread of laws, the same ones every time.
    fn some_laws(n: usize) -> Vec<Law> {
        let all = all_laws();
        (0..n).map(|i| all[below(mix(i as u64), all.len() as u32) as usize]).collect()
    }

    fn spec(law: Law, i: u64) -> Spec {
        Spec { law, game: (i % games::COUNT as u64) as u16, mind: (i % (mind::LAST as u64 + 1)) as u8, mu: 3, tokens: 600, seed: i, trial: 0, founders: if i % 4 == 3 { 3 } else { 0 }, rival: if i % 6 == 5 { Some((i / 6 % 7) as u8) } else { None }, wear: 4 + (i % 3) as u8, meet: 0, crumb: 0, trades: 0, keep: if i % 4 == 1 { 300 } else { 0 }, weigh: [1000, 1500, 1000, 4000][(i / 4 % 4) as usize], more: some_rules(i) }.canonical()
    }

    /// The laws in which food runs downhill are few beside all others, so they are tested on their own too.
    fn flow_laws(every: usize) -> Vec<Law> {
        all_laws().into_iter().filter(Law::flows).step_by(every).collect()
    }

    /// The start of the first Graph of Life: 100 tokens and 4 links for a founder, and every fifth link moved.
    #[test]
    fn starts_like_the_first_graph_of_life() {
        let start = |end: &str| World::new(Spec::parse(&format!("C3D2F1P2-B1H3-X2-L2K2-M2-R0f1:100-T100000{end}")).unwrap());
        let far = |w: &World| (0..1000u32).map(|i| w.links[i as usize].iter().filter(|l| { let d = i.abs_diff(l.to); d.min(1000 - d) > 2 }).count()).sum::<usize>() / 2;
        for (end, links, low, high) in [("", 1000, 0, 0), ("-Rl4", 2000, 0, 0), ("-Rl4p20", 2000, 330, 470), ("-Rl4p100", 2000, 1950, 2000)] {
            let w = start(end);
            w.check().unwrap();
            assert_eq!(w.link_count, links, "{end}");
            assert!((low..=high).contains(&far(&w)), "{end}: {} far links", far(&w));
        }
        // Everybody keeps the half of its links that it holds itself, and the same address gives the same start.
        let (a, b) = (start("-Rl4p20"), start("-Rl4p20"));
        for i in 0..1000 {
            assert!(a.links[i].len() >= 2);
            assert_eq!(a.links[i].iter().map(|l| l.to).collect::<Vec<_>>(), b.links[i].iter().map(|l| l.to).collect::<Vec<_>>());
        }
        // With few tokens or few founders too.
        for end in ["-Rl4p20-T64", "-Rf3l4p20-T64", "-Rl4p50-T4096", "-Rf5l4p20-T400", "-Rf40l30p20-T4000"] {
            World::new(Spec::parse(&format!("C3D2F1P2-B1H3-X2-L2K2-M2{end}")).unwrap()).check().unwrap();
        }
    }

    fn stays_whole(s: Spec) {
        let mut w = World::new(s);
        for _ in 0..40 {
            w.step();
            if let Err(e) = w.check() { panic!("{} at step {}: {e}", s.text(), w.step); }
        }
    }

    /// Four parts, so that four cores can share them.
    fn keeps_whole(part: usize) {
        for (i, law) in some_laws(3000).into_iter().enumerate().skip(part).step_by(4) { stays_whole(spec(law, i as u64)); }
    }

    #[test]
    fn laws_with_food_keep_their_tokens_and_stay_whole() {
        for (i, law) in flow_laws(3).into_iter().enumerate() {
            let s = spec(law, i as u64);
            stays_whole(s);
            stays_whole(Spec { trial: 1 + (i % law::TRIALS as usize) as u8, ..s }.canonical());
        }
    }

    /// A ring of five that hold `tokens`, on places with `food`. Nobody dams.
    fn five(law: &str, tokens: [u32; 5], food: [u32; 5]) -> World {
        let sum = tokens.iter().chain(&food).sum::<u32>();
        let mut w = World::on_ring(Spec { tokens: sum, ..Spec::parse(&format!("{law}-M2u63-S3")).unwrap() }, 5);
        w.tokens = tokens.to_vec();
        w.ground = food.to_vec();
        for m in &mut w.minds { m.table[mind::HOME..mind::BREED].fill(0); }
        for l in w.links.iter_mut().flatten() { l.used = false; }
        w.luck = 1;
        w.check().unwrap();
        w
    }

    fn used(w: &World, a: u32, b: u32) -> bool {
        let l = w.links[a as usize][w.find(a, b).unwrap()];
        l.used || w.links[b as usize][l.rev as usize].used
    }

    /// Worked out by hand: everybody eats one, then one token runs from each
    /// place to the lower neighbour, all at the same moment.
    #[test]
    fn food_runs_downhill() {
        let mut s = Scratch::default();
        let mut w = five("C4F3P1-B0H0-X1-L0K0", [4; 5], [6, 1, 3, 2, 0]);
        w.eat(&mut s);
        assert_eq!((&w.tokens[..], &w.ground[..]), (&[5, 5, 5, 5, 4][..], &[5, 0, 2, 1, 0][..]));
        w.run_downhill(&mut s);
        // 0 has the choice of 1 and 4, both empty. 2 goes to 1, and 3 to 4.
        let one = w.ground[1] == 2;
        assert_eq!(w.ground, if one { [4, 2, 1, 0, 1] } else { [4, 1, 1, 0, 2] });
        assert_eq!([used(&w, 0, 1), used(&w, 1, 2), used(&w, 2, 3), used(&w, 3, 4), used(&w, 4, 0)], [one, true, false, true, !one]);
        w.check().unwrap();
        // Who dams neither eats nor lets go, but still gets.
        let mut w = five("C4F3P1-B0H0-X1-L0K0", [4; 5], [6, 1, 3, 2, 0]);
        w.minds[2].table[mind::HOME..mind::BREED].fill(mind::DAM);
        w.eat(&mut s);
        w.run_downhill(&mut s);
        assert_eq!((w.tokens[2], w.ground[2]), (4, 3));
        assert!(!used(&w, 1, 2) && !used(&w, 2, 3));
        // Level ground: nothing runs.
        let mut w = five("C4F3P1-B0H0-X1-L0K0", [4; 5], [2; 5]);
        s.dams.fill(false);
        w.run_downhill(&mut s);
        assert_eq!(w.ground, [2; 5]);
    }

    /// Tokens wear off at the rate that was meant, and fall where the law says.
    #[test]
    fn tokens_wear_off() {
        for (law, falls, wear) in [("C4F2P1-B0H0-X1-L0K0", 0, 5), ("C4F3P1-B0H0-X1-L0K0", 1, 5), ("C4F2P1-B0H0-X1-L0K0", 0, 4), ("C4F3P1-B0H0-X1-L0K0", 1, 6)] {
            let (mut s, mut fallen) = (Scratch::default(), 0);
            for luck in 0..400 {
                let mut w = five(law, [320, 0, 0, 0, 0], [0, 7, 1, 1, 3]);
                w.luck = mix(luck);
                w.spec.wear = wear;
                s.gain.resize(5, 0);
                w.wear_off(&mut s);
                w.check().unwrap();
                let n = 320 - w.tokens[0];
                fallen += n;
                // Two neighbours take turns, the one with less food first.
                assert_eq!(w.ground, if falls == 0 { [n, 7, 1, 1, 3] } else { [0, 7 + n / 2, 1, 1, 3 + n.div_ceil(2)] });
                assert_eq!((used(&w, 0, 1), used(&w, 0, 4)), (falls == 1 && n > 1, falls == 1 && n > 0));
            }
            assert!((fallen as f64 / (400.0 * 320.0) * (1u32 << wear) as f64 - 1.0).abs() < 0.07, "{wear}: {fallen}");
        }
    }

    /// Who has worn off dies, and the richest neighbour gets the food at its place.
    #[test]
    fn who_has_worn_off_leaves_its_food() {
        for x in 0..4 {
            let mut w = five(&format!("C4F3P1-B0H0-X{x}-L0K0"), [0, 5, 3, 3, 4], [6, 1, 0, 0, 0]);
            w.bury(&mut Scratch::default());
            assert_eq!((w.agents(), &w.ground[1..]), (4, &[7, 0, 0, 0][..]));
            w.check().unwrap();
        }
    }

    /// Within whole worlds: food only ever runs to where there is less, and
    /// never away from a dam.
    #[test]
    fn food_never_runs_uphill() {
        let mut ran = 0;
        for (i, law) in flow_laws(40).into_iter().enumerate() {
            let mut w = World::new(Spec { trial: 0, rival: None, ..spec(law, i as u64) }.canonical());
            for _ in 0..40 {
                let t = w.slow_step();
                let at = |part: &str| t.frames.iter().position(|f| f.part == part).unwrap();
                let (before, after) = (&t.frames[at("gather")], &t.frames[at("flow")]);
                let food: std::collections::HashMap<u64, u32> = before.agents.iter().map(|a| (a.0, a.2)).collect();
                for &(from, to, n, what) in &after.moves {
                    assert!((n == 1 || w.spec.has(law::VEINS)) && what == trace::FOOD && food[&to] < food[&from], "{}", law.text());
                    ran += 1;
                }
            }
        }
        assert!(ran > 1000, "{ran}");
    }

    #[test]
    fn every_law_keeps_its_tokens_and_stays_whole_1() { keeps_whole(0) }
    #[test]
    fn every_law_keeps_its_tokens_and_stays_whole_2() { keeps_whole(1) }
    #[test]
    fn every_law_keeps_its_tokens_and_stays_whole_3() { keeps_whole(2) }
    #[test]
    fn every_law_keeps_its_tokens_and_stays_whole_4() { keeps_whole(3) }

    #[test]
    fn trials_keep_their_tokens_and_stay_whole() {
        for (i, law) in some_laws(900).into_iter().enumerate() {
            for trial in 1..=law::TRIALS {
                let s = Spec { trial, ..spec(law, i as u64) }.canonical();
                if s.trial == 0 { continue; }
                let mut w = World::new(s);
                for _ in 0..40 {
                    w.step();
                    if let Err(e) = w.check() { panic!("{} at step {}: {e}", s.text(), w.step); }
                    assert!(trial != law::SEWN || w.dropped.is_empty());
                }
            }
        }
    }

    /// By hand: 0, 2 and 4 have the first trade. Everybody eats only its own
    /// kind, each kind runs by itself, and what wears off feeds the other trade.
    #[test]
    fn two_trades_feed_each_other() {
        let mut s = Scratch::default();
        let mut w = five("C4y63F3P1-B0H0-X1-L0K0", [4; 5], [3, 2, 4, 1, 0]);
        assert_eq!(w.trade, [0, 1, 0, 1, 0]);
        w.second = vec![3, 1, 0, 0, 0];
        w.check().unwrap();
        w.eat(&mut s);
        // 0 stands on food it cannot eat, and so does 3.
        assert_eq!((&w.tokens[..], &w.ground[..], &w.second[..]), (&[4, 5, 5, 4, 4][..], &[3, 1, 3, 1, 0][..], &[3, 0, 0, 0, 0][..]));
        w.run_downhill(&mut s);
        // The first kind lies 0 1 3 1 0: 1 gives to 0, 2 to 1 or 3, 3 to 4. The second lies 3 0 0 0 0.
        let (a, b) = (w.second[1] == 1, w.ground[3] - w.second[3] == 1);
        assert_eq!(w.second, if a { [2, 1, 0, 0, 0] } else { [2, 0, 0, 0, 1] });
        let first: Vec<u32> = (0..5).map(|i| w.ground[i] - w.second[i]).collect();
        assert_eq!(first, if b { [1, 0, 2, 1, 1] } else { [1, 1, 2, 0, 1] });
        w.check().unwrap();
        // Half the tokens of 0 fall off, as food for 1 and 4. What 1 lets go is for 0 and 2.
        for (who, kind) in [(0, 1), (1, 0)] {
            let mut tokens = [0; 5];
            tokens[who] = 64;
            let mut w = five("C4w1y63F3P1-B0H0-X1-L0K0", tokens, [1; 5]);
            s.gain.resize(5, 0);
            w.wear_off(&mut s);
            let fallen = 64 - w.tokens[who];
            assert!(fallen > 10);
            assert_eq!(w.second.iter().sum::<u32>(), fallen * kind);
            w.check().unwrap();
        }
        // The food of the dead goes on as what it is.
        let mut w = five("C4y63F3P1-B0H0-X1-L0K0", [0, 5, 3, 3, 4], [6, 1, 0, 0, 0]);
        w.second = vec![4, 1, 0, 0, 0];
        w.bury(&mut s);
        assert_eq!((w.ground[1], w.second[1]), (7, 5));
        w.check().unwrap();
    }

    /// Whole worlds with trades keep every token. Where trades are only names,
    /// the world is the one without them, to the last token.
    #[test]
    fn worlds_with_two_trades() {
        let mut both = 0;
        for (i, law) in flow_laws(12).into_iter().enumerate() {
            let s = Spec { trial: 0, rival: None, ..spec(law, i as u64) };
            let trade = |trial, trades| World::new(Spec { trial, trades, ..s }.canonical());
            let (mut plain, mut names, mut two) = (trade(0, 0), trade(law::NAMES, 4), trade(0, 4));
            for _ in 0..60 {
                plain.step();
                names.step();
                two.step();
                for w in [&names, &two] { if let Err(e) = w.check() { panic!("{} at step {}: {e}", w.spec.text(), w.step); } }
                assert_eq!((&plain.id, &plain.tokens, &plain.ground, &plain.live), (&names.id, &names.tokens, &names.ground, &names.live), "{}", s.text());
            }
            both += (0..2).all(|t| two.live.iter().any(|&i| two.trade[i as usize] == t)) as u32;
        }
        assert!(both > 3, "{both}");
    }

    /// By hand: a link carries as much as it is wide, at most half of the
    /// difference. Full, it grows; else it shrinks now and then.
    #[test]
    fn veins_fit_what_runs_through() {
        let mut s = Scratch::default();
        s.dams.resize(5, false);
        let mut w = five("C4v1w1F2P1-B0H0-X1-L0K0", [4; 5], [40, 0, 0, 0, 0]);
        let mut widths = vec![];
        for _ in 0..3 {
            w.run_downhill(&mut s);
            widths.push(w.links[0].iter().map(|l| l.width).collect::<Vec<_>>());
        }
        // 1 to each side, then 2, then 3; so 40 - 12 stay. Each neighbour passed on 1, 1 (or 2) by then.
        assert_eq!((widths, w.ground[0]), (vec![vec![2, 2], vec![3, 3], vec![4, 4]], 28));
        w.check().unwrap();
        // Nothing runs, so all grow narrow again, down to one.
        w.ground = vec![8; 5];
        for k in 0..200 { w.luck = k; w.run_downhill(&mut s); }
        assert!(w.links.iter().flatten().all(|l| l.width == 1));
        w.check().unwrap();
    }

    /// What wears off anywhere comes up at the springs, and a spring is inherited.
    #[test]
    fn springs_hold_what_wears_off() {
        let mut s = Scratch::default();
        s.gain.resize(5, 0);
        let mut w = World::on_ring(Spec::parse("C4e2w1F2P1-B0H0-X1-L0K0-M2-T500").unwrap(), 5);
        assert_eq!(w.springs, [1, 0, 1, 0, 0]);
        w.wear_off(&mut s);
        let fallen = 500 - w.tokens.iter().sum::<u32>();
        assert!(fallen > 150 && w.ground[1] + w.ground[3] + w.ground[4] == 0 && w.ground[0].abs_diff(w.ground[2]) < 2);
        w.check().unwrap();
        w.tokens[1] += std::mem::take(&mut w.tokens[0]);
        w.bury(&mut s);
        assert_eq!(w.springs, [0, 1, 1, 0, 0]);
        w.check().unwrap();
    }

    /// Old age: about one in 2^a dies in a step, and no token is lost.
    #[test]
    fn agents_grow_old() {
        let mut s = Scratch::default();
        let mut w = World::new(Spec::parse("C1F1P1-B0H3-X0a4-L0K1-T40000").unwrap());
        w.grow_old(&mut s);
        w.bury(&mut s);
        assert!((500..750).contains(&w.events.deaths), "{}", w.events.deaths);
        w.check().unwrap();
    }

    /// By hand: home keeps three tenths, and a token there counts for one and a half.
    #[test]
    fn home_counts_more() {
        for (own, holds) in [(5, true), (4, false)] {
            let mut w = five("C3i1.5k0.3D0F0P1-B0H0-X0-L0K0", [10, 10, 1, 10, 10], [0, 0, 0, 0, 0]);
            w.luck = 5;
            let mut s = Scratch::default();
            (s.gain, s.worst, s.conquered) = (vec![0; 5], vec![NOBODY; 5], vec![false; 5]);
            // Only 1 fights: all it may, on 0.
            for l in w.links.iter_mut().flatten() { l.did = 0; }
            let k = w.find(1, 0).unwrap();
            w.links[1][k].did = 2;
            w.tokens[0] = own;
            w.tokens[3] += 10 - own;
            w.place_stakes(&mut s);
            let stake = |s: &Scratch, from, on| s.stakes.iter().filter(|k| k.from == from && k.on == on).map(|k| k.amount).sum::<u32>();
            assert_eq!((stake(&s, 1, 1), stake(&s, 1, 0), stake(&s, 0, 0)), (3, 7, own));
            w.settle_places(&mut s);
            // 7 from outside count 14; 5 at home would count 15.
            assert_eq!(s.conquered[0], !holds);
        }
    }

    /// By hand: 1 and 4 stake one token each on the place of 0, who holds 9 there.
    /// By tokens the place is safe. By heads two who join take it, but one alone does not.
    #[test]
    fn heads_count() {
        for (more, joining, taken) in [("", 2, false), ("-Dw1", 2, true), ("-Dw1", 1, false), ("-Dw1", 0, false)] {
            let mut w = five(&format!("C3D2F0P1-B0H0-X0-L0K0{more}"), [9, 10, 10, 10, 10], [0, 0, 0, 0, 0]);
            let mut s = Scratch::default();
            (s.gain, s.worst, s.conquered) = (vec![0; 5], vec![NOBODY; 5], vec![false; 5]);
            s.start = w.tokens.clone();
            for (k, i) in [1usize, 4].into_iter().enumerate() {
                for c in 0..3 { w.minds[i].table[mind::JOIN + c] = (k < joining) as u8; }
                w.tokens[i] -= 1;
                s.stakes.push(Stake { from: i as u32, on: 0, amount: 1 });
            }
            w.tokens[0] = 0;
            s.stakes.push(Stake { from: 0, on: 0, amount: 9 });
            w.settle_places(&mut s);
            assert_eq!(s.conquered[0], taken, "{more} {joining}");
        }
    }

    /// Minds catch on: with every loser taking over the winner's mind, few kinds are left soon.
    #[test]
    fn minds_catch_on() {
        let kinds = |address: &str| {
            let mut w = World::new(Spec::parse(address).unwrap());
            for _ in 0..200 { w.step(); }
            w.check().unwrap();
            w.live.iter().map(|&i| w.minds[i as usize].name).collect::<std::collections::HashSet<_>>().len()
        };
        let (with, without) = (kinds("C1c1F1P1-B0H3-X0-L0K1-M2u63-T4096"), kinds("C1F1P1-B0H3-X0-L0K1-M2u63-T4096"));
        assert!(with * 2 < without, "{with} and {without}");
    }

    /// By hand: two pairs and one alone. Under trial 9 they stay apart and all
    /// live on. Under trial 10 the one alone has a link after the step.
    #[test]
    fn pieces_live_on() {
        for (trial, pieces) in [(law::PIECES, 3), (law::STRANGERS, 2)] {
            let mut w = five("C4F3P1-B0H3-X2-L0K0", [4; 5], [0; 5]);
            w.spec.trial = trial;
            for (a, b) in [(0, 1), (2, 3), (3, 4)] {
                let k = w.find(a, b).unwrap();
                w.part(a, k);
            }
            let mut s = Scratch::default();
            assert_eq!(w.pieces(), 3);
            match trial { law::PIECES => {} , _ => w.meet_strangers() }
            assert_eq!((w.agents(), w.pieces()), (5, pieces));
            w.check().unwrap();
            // Only trial 0 drops the smaller pieces.
            w.spec.trial = 0;
            w.events.cut = 1;
            w.keep_largest(&mut s);
            assert_eq!(w.pieces(), 1);
        }
    }

    /// In a real world: pieces break off, nobody is dropped, and strangers leave nobody alone.
    #[test]
    fn worlds_in_pieces_drop_nobody() {
        for law in ["C4F2P1-B0H3-X2-L2K0", "C4F3P1-B0H3-X2-L4K0", "C4F2P3-B0H3-X2-L4K0"] {
            for trial in [law::PIECES, law::STRANGERS] {
                let mut w = World::new(Spec::parse(&format!("{law}-M2-Xt{trial}-T2048-S5")).unwrap());
                let mut most = 0;
                for _ in 0..400 {
                    w.step();
                    most = most.max(w.pieces());
                    assert!(w.dropped.is_empty() && w.events.culled == 0);
                    if trial == law::STRANGERS { assert!(w.live.iter().all(|&i| w.degree(i) > 0)); }
                }
                w.check().unwrap();
                assert!(most > 1, "{law} never fell apart");
            }
        }
    }

    /// By hand, on a ring of five cut into 0-1, 2 and 3-4. Up to one agent only
    /// 2 dies. Up to two, one pair is left: the one with the lowest name, as all
    /// hung together before. Its tokens go where it broke off.
    #[test]
    fn small_pieces_die() {
        let cut = |crumb: u32| {
            let mut w = five("C4F3P1-B0H3-X2-L0K0", [4, 5, 6, 7, 8], [1; 5]);
            w.spec.trial = law::PIECES;
            w.spec.crumb = crumb;
            for (a, b) in [(4, 0), (1, 2), (2, 3)] {
                let k = w.find(a, b).unwrap();
                w.part(a, k);
            }
            w.crumbs_die(&mut Scratch::default());
            w.check().unwrap();
            (w.agents(), w.pieces(), w.tokens, w.dropped)
        };
        assert_eq!(cut(0).0, 5);
        let (agents, pieces, tokens, dropped) = cut(1);
        assert_eq!((agents, pieces, dropped), (4, 2, vec![(1, 7)]));
        // The seven go to 1 or to 3, the two it hung on.
        assert!(tokens == [4, 12, 0, 7, 8] || tokens == [4, 5, 0, 14, 8], "{tokens:?}");
        let (agents, pieces, _, dropped) = cut(2);
        assert_eq!((agents, pieces, dropped.iter().map(|d| d.0).sum::<u32>()), (2, 1, 3));
        assert_eq!(cut(5), cut(2));
    }

    /// If every piece counts as small, only the largest lives on, and this is
    /// the older trial 2 to the last token. If not, no piece that is left alone
    /// by others ever shrinks for nothing: only small ones are dropped.
    #[test]
    fn worlds_whose_small_pieces_die() {
        for law in ["C4F2P1-B0H3-X2-L2K0", "C4F3P1-B0H3-X2-L4K0", "C4F2P3-B0H3-X2-L4K0", "C1F1P1-B0H3-X2-L0K1", "C3D2F1P3-B0H3-X2-L2K1"] {
            let world = |end: &str| World::new(Spec::parse(&format!("{law}-Cg8-M2-T2048-S5{end}")).unwrap());
            let (mut a, mut b, mut c) = (world("-Xt2"), world("-Xt9k2048"), world("-Xt9k8j64"));
            for _ in 0..300 {
                a.step();
                b.step();
                c.step();
                assert_eq!(a.fingerprint(), b.fingerprint(), "{law} at step {}", a.step);
                assert_eq!(a.dropped, b.dropped);
                assert!(c.dropped.iter().all(|&(size, _)| size <= 8));
                c.check().unwrap();
            }
        }
    }

    /// By hand: three that hold food enough for one more link meet, whoever has
    /// no room for one does not, and nobody meets where the chance is 0.
    #[test]
    fn pieces_meet() {
        let apart = |tokens: [u32; 5], meet: u32| {
            let mut w = five("C4F3P1-B0H3-X2-L0K0", [4; 5], [0; 5]);
            for (a, b) in [(0, 1), (2, 3), (3, 4)] {
                let k = w.find(a, b).unwrap();
                w.part(a, k);
            }
            w.tokens = tokens.to_vec();
            w.spec.trial = law::PIECES;
            w.spec.meet = meet;
            w.meet();
            w.link_count
        };
        assert_eq!(apart([4; 5], 0), 2);
        assert!(apart([4; 5], 1 << 16) > 2);
        // As many tokens as links: 3 has none, the others have one.
        assert_eq!(apart([1, 1, 1, 0, 1], 1 << 16), 2);
        // Over many steps the chance is what the address says: 1 in 16.
        let mut w = World::new(Spec::parse("C4F2P1-B0H3-X2j4096t9-L0K0-M2-T4096-S3").unwrap());
        let mut met = 0;
        for step in 0..200 {
            w.luck = mix2(3, step);
            for i in 0..w.links.len() { while !w.links[i].is_empty() { w.part(i as u32, 0); } }
            w.meet();
            met += w.link_count;
            w.check().unwrap();
        }
        let share = met as f64 / 200.0 / w.agents() as f64;
        assert!((0.058..0.066).contains(&share), "{share}");
    }

    /// In a real world: nobody is dropped, and if all meet in every step, one large piece holds.
    #[test]
    fn worlds_whose_pieces_meet() {
        for law in ["C4F3P1-B0H3-X2-L0K0", "C4F3P1-B0H3-X2-L4K0"] {
            let largest = |meet: u32| {
                let mut w = World::new(Spec::parse(&format!("{law}-M2-Xt9j{meet}-T4096-S5")).unwrap());
                for _ in 0..400 { w.step(); assert!(w.dropped.is_empty()); }
                w.check().unwrap();
                let (piece, sizes) = w.net().largest();
                assert_eq!(sizes.iter().sum::<usize>(), w.agents());
                piece.len() as f64 / w.agents() as f64
            };
            let (never, often) = (largest(0), largest(1 << 16));
            assert!(never < 0.1 && often > 0.4, "{law}: {never} and {often}");
        }
    }

    /// Who says yes to everybody chooses nothing: the child gets as many links
    /// as under H 3. Who says no to everybody has H 0, and never buys.
    #[test]
    fn a_mind_with_one_answer_plays_the_old_rules() {
        let at = |law: Law, i: u64, yes: u64| {
            let mut more = some_rules(i);
            more[law::LIVING] = 0;
            let mut w = World::new(Spec { mu: 63, trial: 0, rival: None, mind: (i % 4) as u8, more, ..spec(law, i) }.canonical());
            for m in &mut w.minds { m.yes = [yes; 2]; }
            for _ in 0..30 { w.step(); }
            let mut out: Vec<_> = w.live.iter().map(|&i| {
                let mut near: Vec<u64> = w.links[i as usize].iter().map(|l| w.id[l.to as usize]).collect();
                near.sort_unstable();
                (w.id[i as usize], w.tokens[i as usize], w.ground[i as usize], near)
            }).collect();
            out.sort_unstable();
            out
        };
        for (i, law) in some_laws(1200).into_iter().chain(flow_laws(13)).enumerate() {
            let i = i as u64;
            let old = |child: u8| Law { child, links: law.links & 3, ..law }.canonical();
            let new = Law { child: law::CHOSEN, ..old(0) }.canonical();
            assert_eq!(at(new, i, 0), at(old(0), i, 0), "never, {}", new.text());
            assert_eq!(at(new, i, !0), at(old(3), i, 0), "always, {}", new.text());
            let buys = Law { links: old(law.child).links | 4, ..old(law.child) }.canonical();
            if law.child != law::CHOSEN { assert_eq!(at(buys, i, 0), at(old(law.child), i, 0), "never buys, {}", buys.text()); }
        }
    }

    #[test]
    fn the_same_address_is_the_same_world() {
        for (i, law) in some_laws(100).into_iter().enumerate() {
            let s = spec(law, i as u64);
            let run = || { let mut w = World::new(s); for _ in 0..60 { w.step(); } w.fingerprint() };
            assert_eq!(run(), run());
        }
    }

    /// Two worlds that differ in one token far away stay the same here until
    /// news could have come, whatever the law (but the one that is not local).
    #[test]
    fn news_travels_only_along_links() {
        let mut tried = 0;
        for (i, law) in some_laws(900).into_iter().chain(flow_laws(13)).enumerate() {
            // Each local trial is asked as well, where its digit stands.
            let trial = if law.death == law::LARGEST_PIECE { law::PIECES } else { [0, 3, 4, 5, 6, 8][i % 6] };
            let mut s = Spec { tokens: 8000, trial, founders: 0, ..spec(law, i as u64) };
            // What springs give comes from anywhere.
            s.more[law::SPRINGS] = 0;
            let s = s.canonical();
            let (mut a, mut b) = (World::new(s), World::new(s));
            b.tokens[0] += 1;
            b.tokens[1] -= 1;
            let far = a.id[1000];
            let state = |w: &World| {
                let i = w.live.iter().copied().find(|&i| w.id[i as usize] == far)?;
                let mut around: Vec<u64> = w.links[i as usize].iter().map(|l| w.id[l.to as usize]).collect();
                around.sort_unstable();
                Some((w.tokens[i as usize], w.minds[i as usize].table, w.minds[i as usize].yes, around))
            };
            for step in 0..12 {
                a.step();
                b.step();
                assert_eq!(state(&a), state(&b), "{} at step {step}", s.text());
            }
            tried += 1;
        }
        assert!(tried > 400);
    }

    /// Every large rule next to every small one: tokens are kept, and links have two ends.
    fn mixtures(part: usize) {
        let options: [&[&str]; 6] = [
            &["", ",round=contest_first"],
            &["", ",contested=nothing", ",contested=moves,lost=winner", ",contested=links", ",contested=places,winner=coalition", ",contested=places,lost=ground", ",contested=food", ",contested=food,springs=5,trades=6", ",contested=food,veins=on"],
            &["", ",births=enough,child_links=many", ",births=choice,child_links=chosen", ",births=win,child_links=handed_over"],
            &["", ",links=stay", ",links=step_on", ",links=buy_and_cut"],
            &["", ",deaths=join_hands", ",deaths=one_heir", ",deaths=largest_piece", ",deaths=no_passage", ",deaths=largest_piece,trial=9,strangers_meet=600"],
            &["", ",minds=2", ",minds=4,passes=both", ",minds=6,passes=signals", ",rival=4", ",living_minds=5,passes=tokens"],
        ];
        let (mut played, mut refused) = (0, 0);
        for n in (part..2400).step_by(4) {
            let luck = mix(n as u64);
            let base = if luck & 1 == 0 { "B2" } else { "B1,allow_handover=off,hidden_layers=16,message_amount=4,founders=40" };
            let some: String = options.iter().enumerate().map(|(k, o)| o[below(mix2(luck, k as u64), o.len() as u32) as usize]).collect();
            let text = format!("{base}{some},total_tokens=700,seed={n}");
            let rules = match Rules::parse(&text) { Ok(r) => r, Err(why) => { refused += 1; assert!(why.contains("reads") || why.contains("minds") || why.contains("need"), "{text}: {why}"); continue } };
            assert_eq!(Rules::parse(&rules.text()).unwrap().text(), rules.text(), "{text}");
            let mut w = World::of(rules);
            played += 1;
            for _ in 0..25 {
                if w.live.len() < 3 { break; }
                w.step();
                if let Err(e) = w.check() { panic!("{text} at step {}: {e}", w.step); }
            }
        }
        assert!(played > refused, "{played} played, {refused} refused");
    }

    #[test]
    fn all_rules_go_together_1() { mixtures(0) }
    #[test]
    fn all_rules_go_together_2() { mixtures(1) }
    #[test]
    fn all_rules_go_together_3() { mixtures(2) }
    #[test]
    fn all_rules_go_together_4() { mixtures(3) }

    /// Whoever looks for strangers pays the agents on the way, or its tokens only say how far it gets.
    #[test]
    fn a_walk_costs_tokens_or_is_only_bounded_by_them() {
        for (how, pays, scouts) in [("walk", true, true), ("jump", true, false), ("reach", false, false), ("roam", false, true), ("explore", true, false), ("explore_free", false, false)] {
            let mut w = World::of(Rules::parse(&format!("B2 total_tokens=3000 link_search={how}")).unwrap());
            for _ in 0..25 { w.step(); }
            let mut moved = false;
            for _ in 0..12 {
                let before: Vec<u32> = w.live.iter().map(|&i| w.tokens[i as usize]).collect();
                let all = w.live.iter().map(|&i| (w.number[i as usize], 1)).collect();
                w.search(all, &mut Look::default());
                w.check().unwrap();
                moved |= before != w.live.iter().map(|&i| w.tokens[i as usize]).collect::<Vec<_>>();
                if how == "roam" { for &i in &w.live { assert!(w.more[i as usize].walked <= w.tokens[i as usize], "a free scout went too far"); } }
            }
            assert_eq!(moved, pays, "{how}");
            assert_eq!(w.live.iter().any(|&i| w.more[i as usize].scout != NONE), scouts, "{how}");
        }
    }

    /// A walk that looks around goes at most as far as the tokens of the agent say, ends with the first link, and only the paid one moves tokens.
    #[test]
    fn a_walk_that_looks_around_ends_with_its_tokens_or_with_a_link() {
        for (how, pays) in [("explore", true), ("explore_free", false)] {
            let (mut found, mut spent, mut longest) = (0, 0, 0);
            for seed in 1..9 {
                let mut w = World::of(Rules::parse(&format!("B2 total_tokens=3000 link_search={how} link_consent=mutual seed={seed}")).unwrap());
                for _ in 0..20 { w.step(); }
                let view = w.view();
                let all: Vec<u32> = w.live.iter().map(|&i| w.number[i as usize]).collect();
                for u in all {
                    let (had, links) = (w.held(u), w.links[w.spot(u)].len());
                    let steps = w.explore(u, &view, &mut Look::default());
                    let (has, now) = (w.held(u), w.links[w.spot(u)].len());
                    assert!(steps <= if pays { had - 1 } else { had } && has >= 1, "{how}: {steps} steps with {had} tokens");
                    // Whoever comes by its own home pays itself.
                    assert!(if pays { has <= had && had - has <= steps } else { has == had }, "{how}: {had} tokens became {has} in {steps} steps");
                    assert!(now - links <= 1, "more than one link");
                    found += now - links;
                    spent += had - has;
                    longest = longest.max(steps);
                }
                w.check().unwrap();
            }
            assert!(found > 0 && longest > 1 && (spent > 0) == pays, "{how}: {found} found, {spent} spent, {longest} steps at most");
        }
    }

    /// Where links cost nothing and all unused ones are cut, only those stay over which something went, also if the network breaks there.
    #[test]
    fn free_links_go_if_nothing_went_over_them() {
        for text in ["C5D2P0-B3h1-X4c1-L8K2-M8g1h16-R1f1:100l6p20-T3000", "C3D2F1P0-B1H3-X0-L8K2-M3-T3000", "C3D2F1P2-B1H3-X2-L8K2-M3-T3000", "C5D2P2-B1H3-X0-L8K2-M4-T3000"] {
            let mut w = World::of(Rules::parse(text).unwrap());
            assert_eq!(w.law.cost, law::FREE, "{text}");
            let mut more = false;
            for _ in 0..60 {
                if w.live.len() < 3 { break; }
                w.step();
                if let Err(e) = w.check() { panic!("{text} at step {}: {e}", w.step); }
                more |= w.live.iter().any(|&i| w.links[i as usize].len() > w.tokens[i as usize] as usize);
            }
            assert!(more, "{text}: nobody ever has more links than tokens");
        }
    }

    /// Where links hold tokens and the founders have few, only as many links are made at the start as they can pay for.
    #[test]
    fn links_of_the_start_that_nobody_can_pay_for_are_not_made() {
        let mut w = World::of(Rules::parse("B2 total_tokens=1000 founders=1:4 ring_links=20 link_cost=held").unwrap());
        assert!(w.ties().count() > 250 && w.ties().count() <= 1000);
        for _ in 0..30 { if w.live.len() < 3 { break; } w.step(); w.check().unwrap(); }
    }

    #[test]
    fn the_rules_of_the_first_project_keep_their_tokens() {
        for text in ["B1 total_tokens=1500 founders=40", "B2 total_tokens=3000", "B2 total_tokens=3000 valence=0 prune_needs=0", "B1 total_tokens=2000 founders=40 max_age=9 mend_on_death=on",
                     "B2 total_tokens=3000 redistribution=local mend_on_death=off", "B2 total_tokens=3000 redistribution=children allow_gifting=on link_search=walk", "B2 total_tokens=3000 redistribution=poorest wealth_guard=level locks=on",
                     "B2 total_tokens=3000 link_cost=held redistribution=parents", "B2 total_tokens=3000 link_search=roam", "B2 total_tokens=3000 link_cost=held link_search=roam link_consent=forced",
                     "B2 total_tokens=3000 link_search=explore link_steering=looking", "B2 total_tokens=3000 link_cost=held link_search=explore valence=0", "B2 total_tokens=3000 link_search=explore_free link_consent=forced"] {
            let mut w = World::of(Rules::parse(text).unwrap());
            for _ in 0..40 {
                w.step();
                if let Err(e) = w.check() { panic!("{text} at step {}: {e}", w.step); }
                if w.r.max_age > 0 { assert!(w.live.iter().all(|&i| w.step as u32 - w.born[i as usize] <= w.r.max_age)); }
            }
        }
    }
}
