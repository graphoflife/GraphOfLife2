//! A world: agents with tokens and minds, joined by links, under one law.
//!
//! One step is: look, contest (or eat, let food run, wear off), pay, pass on, breed, move links, cut links,
//! bury the dead, make room, and (under one option) drop all but the largest
//! piece. Each part visits every agent and link a constant number of times.
//!
//! Every change to the network is made in the order of a hash of who is
//! concerned, never in the order of memory. So what happens in one place does
//! not depend on what happens far away, and `tests/` checks that.

use crate::games::{self, Game};
use crate::law::{self, Law, Spec};
use crate::mind::{self, Mind, Use};
use crate::rng::{below, mix, mix2, race};
use crate::trace::{self, Frame, Trace};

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

#[derive(Clone)]
pub struct World {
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
    pub fn new(spec: Spec) -> World {
        Self::on_ring(spec, if spec.founders > 0 { spec.founders } else { (spec.tokens / 4).max(3) })
    }

    pub fn on_ring(spec: Spec, founders: u32) -> World {
        let game = games::all()[spec.game as usize];
        let usage = mind::usage(&spec.law, spec.mind.max(spec.rival.unwrap_or(0)), game.moves);
        // A trial of another rule for the dying stands in for that digit.
        let mut law = spec.law;
        if (law::IN_PLACE + 1..law::BLIND).contains(&spec.trial) { law.death = 10 + spec.trial; }
        let mut w = World {
            spec, law, usage, game, step: 0,
            id: vec![], tokens: vec![], ground: vec![], trade: vec![], second: vec![], springs: vec![], homeless: 0, minds: vec![], signal: vec![], born: vec![],
            since: vec![], parent: vec![], links: vec![], live: vec![], free: vec![], link_count: 0,
            events: Events::default(), dropped: vec![], merged: vec![], cuts: vec![], luck: mix(spec.seed), trace: None, s: Scratch::default(),
        };
        for i in 0..founders {
            let id = mix2(spec.seed, i as u64);
            let share = spec.tokens / founders + (i < spec.tokens % founders) as u32;
            let kind = if i % 2 == 1 { spec.rival.unwrap_or(spec.mind) } else { spec.mind };
            let mind = Mind::founder(kind, mix2(id, 1), &w.usage);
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
        let step = self.step as u32;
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
        slot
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
        let new = Link { to: b, rev: rb, stake: 0, did: 0, next: 0, used: true, width: 1, full: false, idle: false };
        self.links[a as usize].push(new);
        self.links[b as usize].push(Link { to: a, rev: ra, ..new });
        self.link_count += 1;
        self.events.made += 1;
    }

    fn drop_end(&mut self, a: u32, k: usize) {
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
        self.step += 1;
        self.luck = mix2(self.spec.seed, self.step);
        self.events = Events::default();
        self.dropped.clear();
        self.cuts.clear();
        let slots = self.id.len();
        let mut s = std::mem::take(&mut self.s);
        s.gain.clear();
        s.gain.resize(slots, 0);
        s.worst.clear();
        s.worst.resize(slots, NOBODY);
        s.conquered.clear();
        s.conquered.resize(slots, false);
        s.start.clone_from(&self.tokens);

        self.look();
        self.show("look");
        match self.law.contest {
            law::NOTHING => {}
            law::FLOW => {
                self.eat(&mut s);
                self.show("gather");
                self.run_downhill(&mut s);
                self.show("flow");
                self.wear_off(&mut s);
                self.show("wear");
            }
            law::LINK_MOVES => {
                self.play_moves(&mut s);
                self.show_gain(&s);
            }
            law::LINK_STAKES => {
                self.place_stakes(&mut s);
                self.show("stake");
                self.settle_links(&mut s);
                self.show_gain(&s);
            }
            _ => {
                self.place_stakes(&mut s);
                self.show("stake");
                self.settle_places(&mut s);
                self.show_gain(&s);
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
        if self.spec.has(law::CATCH) { self.catch(&s); self.show("catch"); }
        if self.spec.has(law::LIVING) { self.change_minds(); self.show("change"); }
        if self.law.gives() { self.pass_on(&mut s); self.show("pass"); }
        self.breed(&mut s);
        self.show("breed");
        if self.law.steps() { self.step_on(&mut s); self.show("step"); }
        if self.law.buys() { self.buy(&mut s); self.show("buy"); }
        if self.law.cuts() { self.cut_unused(&mut s); self.show("cut"); }
        if self.spec.has(law::AGE) { self.grow_old(&mut s); self.show("age"); }
        self.bury(&mut s);
        self.show("bury");
        if self.law.cost != law::FREE { self.make_room(&mut s); self.show("room"); }
        match self.law.death {
            law::LARGEST_PIECE if self.spec.trial == law::PIECES => {
                self.crumbs_die(&mut s);
                self.meet();
            }
            law::LARGEST_PIECE if self.spec.trial == law::STRANGERS => self.meet_strangers(),
            law::LARGEST_PIECE => self.keep_largest(&mut s),
            law::TWO_LINKS => self.take_in(&mut s),
            law::NO_PASSAGE => {
                self.close_passages(&mut s);
                self.take_in(&mut s);
            }
            law::TRIANGLE | law::TRIANGLE_SHARED => self.hold_by_triangles(&mut s),
            _ => {}
        }
        if self.law.death >= law::LARGEST_PIECE { self.show("drop"); }
        // A spring nobody was left to inherit comes up anywhere.
        while self.homeless > 0 && !self.live.is_empty() {
            self.homeless -= 1;
            let at = below(mix2(self.luck ^ 0x5F, self.homeless as u64), self.live.len() as u32);
            self.springs[self.live[at as usize] as usize] += 1;
        }
        self.s = s;
        self.events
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

    /// Everyone sees its neighbours as they were, and settles what to do to each.
    fn look(&mut self) {
        let listens = self.law.signals();
        if listens {
            for &i in &self.live {
                let i = i as usize;
                self.signal[i] = self.minds[i].table[mind::SIGNAL + means(self.tokens[i], self.links[i].len())];
            }
        }
        let rivals = self.spec.rival.is_some();
        let contest = self.law.fights();
        for &i in &self.live {
            let i = i as usize;
            let mine = self.tokens[i];
            let kind = if rivals { self.minds[i].kind } else { self.spec.mind };
            for k in 0..self.links[i].len() {
                let l = self.links[i][k];
                let j = l.to as usize;
                let next = if contest {
                    let did = if kind >= mind::REMEMBER { self.links[j][l.rev as usize].did as usize } else { 0 };
                    let signal = if listens { self.signal[j] as usize } else { 0 };
                    if kind == mind::RULES {
                        let look = self.look_of(j);
                        self.minds[i].rules.as_ref().unwrap().towards(mine, compare(mine, self.tokens[j]), did, look)
                    } else if kind == mind::WIDE {
                        let me = mind::Side { tokens: mine, links: self.links[i].len() as u32, did: l.did as usize };
                        let other = mind::Side { tokens: self.tokens[j], links: self.links[j].len() as u32, did };
                        self.minds[i].net.as_ref().unwrap().towards(0, me, other, signal, self.usage.answers[mind::TOWARDS])
                    } else {
                        self.minds[i].table[mind::towards(kind, compare(mine, self.tokens[j]), did, signal)]
                    }
                } else { 0 };
                let l = &mut self.links[i][k];
                l.next = next;
                l.used = false;
                l.stake = 0;
            }
        }
        for &i in &self.live {
            for l in &mut self.links[i as usize] { l.did = l.next; }
        }
    }

    /// How an agent looks to minds made of rules. Who has none looks like nothing.
    pub fn look_of(&self, i: usize) -> u128 {
        match &self.minds[i].rules { Some(r) if self.spec.trial != law::PLAIN => r.look(self.tokens[i]), _ => 1 }
    }

    /// Each link is a round of the game; the loser owes one token.
    fn play_moves(&mut self, s: &mut Scratch) {
        s.ones.clear();
        for &i in &self.live {
            for k in 0..self.links[i as usize].len() {
                let l = self.links[i as usize][k];
                if self.id[i as usize] > self.id[l.to as usize] { continue; }
                let theirs = self.links[l.to as usize][l.rev as usize].did;
                match self.game.beats[l.did as usize][theirs as usize] {
                    0 => {}
                    v => {
                        let (winner, loser) = if v > 0 { (i, l.to) } else { (l.to, i) };
                        self.links[i as usize][k].used = true;
                        s.ones.push((loser, winner, 0));
                    }
                }
            }
        }
        self.pay_ones(s, self.law.lost);
    }

    /// Pays one token for each loss. Who owes more than it has pays what it
    /// has, to the creditors that chance picks.
    fn pay_ones(&mut self, s: &mut Scratch, to: u8) {
        s.count.clear();
        s.count.resize(self.id.len(), 0);
        for &(loser, _, _) in &s.ones { s.count[loser as usize] += 1; }
        let short = |w: &World, s: &Scratch, i: u32| s.count[i as usize] > w.tokens[i as usize];
        let mut late: Vec<(u32, u64, u32)> = vec![];
        let ones = std::mem::take(&mut s.ones);
        for &(loser, winner, _) in &ones {
            let tie = mix2(self.luck ^ self.id[loser as usize], self.id[winner as usize]);
            s.worst[loser as usize].offer(1, winner, tie);
            if short(self, s, loser) { late.push((loser, tie, winner)); }
        }
        for &(loser, winner, _) in &ones {
            if !short(self, s, loser) { self.pay(s, loser, winner, 1, to); }
        }
        late.sort_unstable();
        let mut last = (NONE, 0);
        for (loser, _, winner) in late {
            if last.0 != loser { last = (loser, self.tokens[loser as usize]); }
            if last.1 > 0 {
                last.1 -= 1;
                self.pay(s, loser, winner, 1, to);
            }
        }
        s.ones = ones;
    }

    fn pay(&mut self, s: &mut Scratch, loser: u32, winner: u32, amount: u32, to: u8) {
        if amount == 0 { return; }
        self.tokens[loser as usize] -= amount;
        self.events.moved += amount;
        match to {
            law::GROUND => {
                self.ground[loser as usize] += amount;
                self.moved(loser, loser, amount, trace::TO_GROUND);
            }
            law::AROUND => self.spread(s, loser, amount),
            _ => {
                s.gain[winner as usize] += amount;
                self.moved(loser, winner, amount, trace::PAID);
            }
        }
    }

    /// Hands tokens out evenly to the neighbours of a place.
    fn spread(&mut self, s: &mut Scratch, place: u32, amount: u32) {
        let links = &self.links[place as usize];
        let n = links.len() as u32;
        if n == 0 {
            s.gain[place as usize] += amount;
            return;
        }
        let each = amount / n;
        if each > 0 {
            for l in links { s.gain[l.to as usize] += each; }
        }
        let first = below(mix2(self.luck ^ 0x51, self.id[place as usize] ^ amount as u64), n);
        for k in 0..amount % n {
            s.gain[links[((first + k) % n) as usize].to as usize] += 1;
        }
        if let Some(t) = &mut self.trace {
            for k in 0..n {
                let one = each + ((k + n - first) % n < amount % n) as u32;
                if one > 0 { t.moves.push((place, self.links[place as usize][k as usize].to, one, trace::PAID)); }
            }
        }
    }

    /// Everyone puts down all its free tokens at once: evenly on what it
    /// marked 2, else on what it marked 1, else on its own place.
    fn place_stakes(&mut self, s: &mut Scratch) {
        s.stakes.clear();
        for a in 0..self.live.len() {
            let i = self.live[a];
            let u = i as usize;
            let degree = self.links[u].len();
            let budget = match self.law.cost {
                law::LOCKED => self.tokens[u].saturating_sub(degree as u32),
                _ => self.tokens[u],
            };
            if budget == 0 { continue; }
            let home = self.minds[u].table[mind::HOME + means(self.tokens[u], degree)];
            let (mut twos, mut ones) = (0, 0);
            for l in &self.links[u] {
                twos += (l.did == 2) as u32;
                ones += (l.did == 1) as u32;
            }
            let mark = if twos > 0 || home == 2 { 2 } else { 1 };
            let at_home = home == mark || (mark == 1 && ones == 0);
            // Where home counts more, three tenths stay there before the rest is dealt.
            let kept = if self.spec.has(law::HOMELY) { (3 * budget).div_ceil(10) } else { 0 };
            let all = budget;
            let budget = budget - kept;
            let targets = if mark == 2 { twos } else { ones } + at_home as u32;
            let each = budget / targets;
            let mut spare = budget % targets;
            // Spare tokens go to targets in the order of chance.
            let mut bar = u64::MAX;
            if spare > 0 {
                let own = self.luck ^ self.id[u];
                s.targets.clear();
                if at_home { s.targets.push((mix2(own, 3), NONE)); }
                for l in &self.links[u] {
                    if l.did == mark { s.targets.push((mix2(own, self.id[l.to as usize]), l.to)); }
                }
                bar = s.targets.select_nth_unstable(spare as usize - 1).1 .0;
                spare = 1;
            }
            let own = self.luck ^ self.id[u];
            if at_home || kept > 0 {
                let amount = kept + if at_home { each + (spare > 0 && mix2(own, 3) <= bar) as u32 } else { 0 };
                if amount > 0 {
                    s.stakes.push(Stake { from: i, on: i, amount });
                    self.moved(i, i, amount, trace::STAKED);
                }
            }
            for k in 0..degree {
                let l = self.links[u][k];
                if l.did != mark { continue; }
                let amount = each + (spare > 0 && mix2(own, self.id[l.to as usize]) <= bar) as u32;
                if amount > 0 {
                    s.stakes.push(Stake { from: i, on: l.to, amount });
                    self.links[u][k].stake = amount;
                    self.links[u][k].used = true;
                    self.moved(i, l.to, amount, trace::STAKED);
                }
            }
            self.tokens[u] -= all;
        }
    }

    /// Stakes meet on links.
    fn settle_links(&mut self, s: &mut Scratch) {
        for k in &s.stakes { s.gain[k.from as usize] += k.amount; }
        for &i in &self.live { self.tokens[i as usize] += std::mem::take(&mut s.gain[i as usize]); }
        s.ones.clear();
        for a in 0..self.live.len() {
            let i = self.live[a];
            for k in 0..self.links[i as usize].len() {
                let l = self.links[i as usize][k];
                if self.id[i as usize] > self.id[l.to as usize] { continue; }
                let theirs = self.links[l.to as usize][l.rev as usize].stake;
                if l.stake == theirs && (theirs == 0 || self.law.decide != law::LOTTERY) { continue; }
                let mine_wins = if self.law.decide == law::LOTTERY && l.stake > 0 && theirs > 0 {
                    let h = mix2(self.luck ^ self.id[i as usize], self.id[l.to as usize]);
                    race(mix(h), l.stake) < race(mix(h ^ 1), theirs)
                } else {
                    l.stake > theirs
                };
                let (winner, loser, lost) = if mine_wins { (i, l.to, theirs) } else { (l.to, i, l.stake) };
                if self.law.lost == law::BACK {
                    s.ones.push((loser, winner, 0));
                } else if lost > 0 {
                    let tie = mix2(self.luck ^ self.id[loser as usize], self.id[winner as usize]);
                    s.worst[loser as usize].offer(lost, winner, tie);
                    self.pay(s, loser, winner, lost, self.law.lost);
                }
            }
        }
        if self.law.lost == law::BACK { self.pay_ones(s, law::WINNER); }
    }

    /// Stakes meet on places. The winner's mind moves in.
    fn settle_places(&mut self, s: &mut Scratch) {
        let slots = self.id.len();
        s.top.clear();
        s.top.resize(slots, NOBODY);
        let lottery = self.law.decide == law::LOTTERY;
        let coalition = self.law.decide == law::COALITION;
        let heads = self.spec.has(law::HEADS);
        if lottery {
            s.ticket.clear();
            s.ticket.resize(slots, f64::INFINITY);
        }
        if coalition {
            s.lead.clear();
            s.lead.resize(slots, NOBODY);
            s.joined.clear();
            s.joined.resize(slots, 0);
        }
        for k in &s.stakes {
            let on = k.on as usize;
            let tie = mix2(self.luck ^ self.id[on], self.id[k.from as usize]);
            // Where home counts more: three for each token at home, two for each from outside.
            let amount = if !self.spec.has(law::HOMELY) { k.amount } else if on == k.from as usize { 3 * k.amount } else { 2 * k.amount };
            if lottery {
                let ticket = race(tie, amount);
                if ticket < s.ticket[on] {
                    s.ticket[on] = ticket;
                    s.top[on] = Best { amount, who: k.from, tie };
                }
            } else {
                s.top[on].offer(amount, k.from, tie);
                if coalition && k.on != k.from {
                    let c = compare(s.start[k.from as usize], s.start[on]);
                    if self.minds[k.from as usize].table[mind::JOIN + c] == 1 {
                        s.joined[on] += if heads { 1 } else { amount };
                        s.lead[on].offer(amount, k.from, tie);
                    }
                }
            }
        }
        if coalition {
            for &i in &self.live {
                let i = i as usize;
                if s.joined[i] > if heads { 1 } else { s.top[i].amount } { s.top[i] = s.lead[i]; }
            }
        }
        let stakes = std::mem::take(&mut s.stakes);
        for k in &stakes {
            let on = k.on as usize;
            let winner = s.top[on].who;
            if winner == k.from || self.law.lost == law::WINNER {
                s.gain[on] += k.amount;
                if k.on != k.from { self.events.moved += k.amount; }
            } else {
                match self.law.lost {
                    law::BACK => {
                        s.gain[k.from as usize] += k.amount;
                        self.moved(k.on, k.from, k.amount, trace::PAID);
                    }
                    law::GROUND => {
                        self.ground[on] += k.amount;
                        self.moved(k.on, k.on, k.amount, trace::TO_GROUND);
                        self.events.moved += k.amount;
                    }
                    _ => {
                        self.spread(s, k.on, k.amount);
                        self.events.moved += k.amount;
                    }
                }
            }
            if winner != k.from && k.on != k.from {
                let tie = mix2(self.luck ^ self.id[k.from as usize], self.id[on]);
                s.worst[k.from as usize].offer(k.amount, k.on, tie);
            }
        }
        s.stakes = stakes;
        let mut moving: Vec<(u32, Mind)> = vec![];
        for &j in &self.live {
            let w = s.top[j as usize].who;
            if w != NONE && w != j {
                let luck = mix2(self.luck ^ 0xC0, self.id[j as usize]);
                moving.push((j, self.minds[w as usize].copy(self.spec.mu, luck, &self.usage)));
            }
        }
        for (j, mind) in moving {
            self.minds[j as usize] = mind;
            self.since[j as usize] = self.step as u32;
            s.conquered[j as usize] = true;
            self.events.conquests += 1;
            self.moved(s.top[j as usize].who, j, 0, trace::MIND);
        }
    }

    /// Who lost takes over the mind of the one it lost most to, now and then.
    /// All at once, so a mind goes one link far in a step.
    fn catch(&mut self, s: &Scratch) {
        let mut moving: Vec<(u32, u32, Mind)> = vec![];
        for &i in &self.live {
            let from = s.worst[i as usize].who;
            let luck = mix2(self.luck ^ 0xCA, self.id[i as usize]);
            if from == NONE || !rare(luck, self.spec.more[law::CATCH]) { continue; }
            moving.push((i, from, self.minds[from as usize].copy(self.spec.mu, mix2(luck, 1), &self.usage)));
        }
        for (i, from, mind) in moving {
            self.minds[i as usize] = mind;
            self.since[i as usize] = self.step as u32;
            self.events.conquests += 1;
            self.moved(from, i, 0, trace::MIND);
        }
    }

    fn change_minds(&mut self) {
        for &i in &self.live {
            let luck = mix2(self.luck ^ 0x11F, self.id[i as usize]);
            if rare(luck, self.spec.more[law::LIVING]) { self.minds[i as usize] = self.minds[i as usize].copy(0, mix2(luck, 1), &self.usage); }
        }
    }

    /// Chance says who dies of old age. The neighbours share what it held, all
    /// at the same moment. So of two neighbours that die at once each inherits
    /// from the other. With nobody around there are no heirs, and it lives on.
    fn grow_old(&mut self, s: &mut Scratch) {
        s.gain.clear();
        s.gain.resize(self.id.len(), 0);
        for a in 0..self.live.len() {
            let i = self.live[a];
            let u = i as usize;
            if !rare(mix2(self.luck ^ 0xA6E, self.id[u]), self.spec.more[law::AGE]) || self.links[u].is_empty() { continue; }
            // Where food runs, the food stays food: the richest neighbour gets it, as always.
            let all = if self.law.flows() { std::mem::take(&mut self.tokens[u]) } else { self.empty(i) };
            self.events.moved += all;
            self.spread(s, i, all);
        }
        for &i in &self.live { self.tokens[i as usize] += s.gain[i as usize]; }
    }

    /// Everybody eats one token of the food at its place, or dams the place.
    fn eat(&mut self, s: &mut Scratch) {
        s.dams.clear();
        s.dams.resize(self.id.len(), false);
        for a in 0..self.live.len() {
            let i = self.live[a] as usize;
            if self.minds[i].table[mind::HOME + means(self.tokens[i], self.links[i].len())] == mind::DAM {
                s.dams[i] = true;
            } else if self.food(i, self.trade[i]) > 0 {
                self.add_food(i, self.trade[i], -1);
                self.tokens[i] += 1;
            }
        }
    }

    /// The food of one kind at a place. Where there is only one, it is kind 0, and everybody asks for that.
    #[inline(always)]
    fn food(&self, i: usize, kind: u8) -> u32 {
        if !self.spec.two_foods() { self.ground[i] } else if kind == 0 { self.ground[i] - self.second[i] } else { self.second[i] }
    }

    #[inline(always)]
    fn add_food(&mut self, i: usize, kind: u8, n: i32) {
        self.ground[i] = self.ground[i].wrapping_add_signed(n);
        if kind == 1 && self.spec.two_foods() { self.second[i] = self.second[i].wrapping_add_signed(n); }
    }

    /// Takes everything from a place, and leaves no food there.
    fn empty(&mut self, i: u32) -> u32 {
        self.second[i as usize] = 0;
        std::mem::take(&mut self.tokens[i as usize]) + std::mem::take(&mut self.ground[i as usize])
    }

    /// Each place without a dam passes one token of food to the neighbour with
    /// the least food, if that has less. All look before the first token moves.
    /// Two kinds of food run each by itself.
    fn run_downhill(&mut self, s: &mut Scratch) {
        for kind in 0..1 + self.spec.two_foods() as u8 { self.run_kind(s, kind); }
        if self.spec.has(law::VEINS) { self.fit_veins(); }
    }

    /// A link that was full gets wider by one. One that was not gets narrower
    /// by one, with the chance with which tokens wear off.
    fn fit_veins(&mut self) {
        for a in 0..self.live.len() {
            let i = self.live[a];
            for k in 0..self.links[i as usize].len() {
                let l = self.links[i as usize][k];
                if i > l.to { continue; }
                let (u, back) = (l.to as usize, l.rev as usize);
                let full = l.full || self.links[u][back].full;
                let key = mix2(self.luck ^ 0x7E1, self.id[i as usize].wrapping_add(self.id[u]));
                let width = if full { l.width.saturating_add(1) } else if l.width > 1 && rare(key, self.spec.wear) { l.width - 1 } else { l.width };
                for (at, end) in [(i as usize, k), (u, back)] {
                    let l = &mut self.links[at][end];
                    (l.width, l.full) = (width, false);
                }
            }
        }
    }

    fn run_kind(&mut self, s: &mut Scratch, kind: u8) {
        let mut has = std::mem::take(&mut s.count);
        has.clear();
        has.extend((0..self.id.len()).map(|i| self.food(i, kind)));
        s.pairs.clear();
        for a in 0..self.live.len() {
            let i = self.live[a];
            let u = i as usize;
            if has[u] == 0 || s.dams[u] { continue; }
            if self.spec.has(law::VEINS) {
                // Over every link that leads down, the lowest first: as much as
                // it is wide, but at most half of the difference.
                s.order.clear();
                for (k, l) in self.links[u].iter().enumerate().filter(|(_, l)| has[l.to as usize] < has[u]) {
                    s.order.push(((has[l.to as usize] as u64) << 32 | mix2(self.luck ^ self.id[u], self.id[l.to as usize] ^ 0xF1 ^ kind as u64) >> 32, k as u32));
                }
                s.order.sort_unstable();
                let mut left = has[u];
                for &(_, k) in &s.order {
                    let l = &mut self.links[u][k as usize];
                    let amount = (l.width as u32).min((has[u] - has[l.to as usize]).div_ceil(2)).min(left);
                    if amount == 0 { break; }
                    left -= amount;
                    l.used = true;
                    l.full |= amount == l.width as u32;
                    s.pairs.push((amount as u64, i, l.to));
                }
                continue;
            }
            let Some(k) = self.lowest(i, &has, has[u] - 1, 0xF1 ^ kind as u64) else { continue };
            self.links[u][k].used = true;
            s.pairs.push((1, i, self.links[u][k].to));
        }
        for at in 0..s.pairs.len() {
            let (n, from, to) = s.pairs[at];
            self.add_food(from as usize, kind, -(n as i32));
            self.add_food(to as usize, kind, n as i32);
            self.moved(from, to, n as u32, trace::FOOD);
            self.events.moved += n as u32;
        }
        s.count = has;
    }

    /// Each token an agent holds falls off with a small chance (`rare`) and is
    /// food from then on: at its own place, or at its neighbours', one token
    /// each, beginning with the one that has the least food.
    /// With two trades it is food for the other one.
    fn wear_off(&mut self, s: &mut Scratch) {
        s.gain.fill(0);
        // What falls of the second kind; `gain` holds all of it.
        s.count.clear();
        s.count.resize(self.id.len(), 0);
        // With springs, all comes up there: dealt round them, beginning with one drawn by chance.
        let mut springs: Vec<u32> = if self.spec.has(law::SPRINGS) { self.live.iter().flat_map(|&i| (0..self.springs[i as usize]).map(move |_| i)).collect() } else { vec![] };
        springs.sort_by_key(|&i| self.id[i as usize]);
        let mut next = [0, 1].map(|kind| below(mix2(self.luck ^ 0x5E0, kind), springs.len().max(1) as u32) as usize);
        for a in 0..self.live.len() {
            let i = self.live[a];
            let u = i as usize;
            let own = self.luck ^ self.id[u];
            let luck = mix2(own, 0xEA);
            let fallen = (0..self.tokens[u] as u64).filter(|&k| rare(luck.wrapping_add(k), self.spec.wear)).count() as u32;
            if fallen == 0 { continue; }
            self.tokens[u] -= fallen;
            self.events.moved += fallen;
            let degree = self.links[u].len();
            let kind = 1 - self.trade[u].min(1);
            let second = (self.spec.two_foods() && kind == 1) as u32;
            if !springs.is_empty() {
                for _ in 0..fallen {
                    let at = &mut next[second as usize];
                    let to = springs[*at];
                    *at = (*at + 1) % springs.len();
                    s.gain[to as usize] += 1;
                    s.count[to as usize] += second;
                    self.moved(i, to, 1, trace::FOOD);
                }
                continue;
            }
            if self.law.lost != law::AROUND || degree == 0 {
                s.gain[u] += fallen;
                s.count[u] += fallen * second;
                self.moved(i, i, fallen, trace::TO_GROUND);
                continue;
            }
            s.order.clear();
            for (k, l) in self.links[u].iter().enumerate() {
                let tie = mix2(own, self.id[l.to as usize] ^ 0xF3);
                s.order.push(((self.food(l.to as usize, kind) as u64) << 32 | tie >> 32, k as u32));
            }
            s.order.sort_unstable();
            for n in 0..fallen as usize {
                let l = &mut self.links[u][s.order[n % degree].1 as usize];
                l.used = true;
                let to = l.to;
                s.gain[to as usize] += 1;
                s.count[to as usize] += second;
                self.moved(i, to, 1, trace::FOOD);
            }
        }
        for &i in &self.live {
            self.ground[i as usize] += s.gain[i as usize];
            self.second[i as usize] += s.count[i as usize];
        }
    }

    /// Which link leads to the neighbour that has the least, if that is at most
    /// `limit`. Between equals chance decides.
    #[inline(always)]
    fn lowest(&self, i: u32, has: &[u32], limit: u32, salt: u64) -> Option<usize> {
        let mut best = (limit, 0u64, None);
        for (k, l) in self.links[i as usize].iter().enumerate() {
            let theirs = has[l.to as usize];
            if theirs > best.0 { continue; }
            let tie = mix2(self.luck ^ self.id[i as usize], self.id[l.to as usize] ^ salt);
            if theirs < best.0 || best.2.is_none() || tie > best.1 { best = (theirs, tie, Some(k)); }
        }
        best.2
    }

    /// Everyone passes one token to its poorest neighbour, if that makes the two more equal.
    fn pass_on(&mut self, s: &mut Scratch) {
        for &i in &self.live { s.gain[i as usize] = 0; }
        s.count.clear();
        s.count.resize(self.id.len(), 0);
        for a in 0..self.live.len() {
            let i = self.live[a] as usize;
            let mine = self.tokens[i];
            if mine < 2 { continue; }
            if let Some(k) = self.lowest(i as u32, &self.tokens, mine - 2, 0x9) {
                let l = &mut self.links[i][k];
                l.used = true;
                s.gain[l.to as usize] += 1;
                s.count[i] = 1;
                self.events.moved += 1;
                let to = l.to;
                self.moved(i as u32, to, 1, trace::PAID);
            }
        }
        for &i in &self.live {
            let i = i as usize;
            self.tokens[i] = self.tokens[i] + s.gain[i] - s.count[i];
        }
    }

    /// A copy of the parent's mind, or of a mix with that of one of its neighbours.
    fn child_mind(&self, i: u32, id: u64) -> Mind {
        let (u, luck) = (i as usize, mix2(id, 7));
        let around = &self.links[u];
        let other = match self.spec.more[law::MIX] {
            _ if around.is_empty() => None,
            0 => None,
            1 => Some(around[below(mix2(id, 9), around.len() as u32) as usize].to),
            _ => around.iter().map(|l| l.to).max_by_key(|&x| (self.tokens[x as usize], mix2(id ^ 9, self.id[x as usize]))),
        };
        match other {
            Some(x) => self.minds[u].mixed(&self.minds[x as usize], mix2(id, 10), &self.usage).copy(self.spec.mu, luck, &self.usage),
            None => self.minds[u].copy(self.spec.mu, luck, &self.usage),
        }
    }

    fn breed(&mut self, s: &mut Scratch) {
        s.order.clear();
        for &i in &self.live {
            let u = i as usize;
            let t = self.tokens[u];
            if t < 2 { continue; }
            let degree = self.links[u].len();
            let given = match self.law.birth {
                0 if means(t, degree) == 2 => t / 2,
                1 => match self.minds[u].table[mind::BREED + means(t, degree)] {
                    0 => 0,
                    1 => 1,
                    _ => t / 2,
                },
                2 if t > s.start[u] => (t - s.start[u]).div_ceil(2).min(t - 1),
                _ => 0,
            };
            let least = self.spec.more[law::LEAST] as u32;
            let given = if given == 0 || t <= least { 0 } else { given.max(least) };
            // The parent must have room for its child as well.
            if given == 0 || (self.law.cost != law::FREE && degree as u32 + 1 > t - given) { continue; }
            s.count.resize(self.id.len().max(s.count.len()), 0);
            s.count[u] = given;
            s.order.push((mix2(self.luck ^ 0xB1, self.id[u]), i));
        }
        s.order.sort_unstable();
        for at in 0..s.order.len() {
            let i = s.order[at].1;
            let u = i as usize;
            let given = s.count[u];
            let id = mix2(self.id[u], self.luck ^ 0xB2);
            let mind = self.child_mind(i, id);
            self.tokens[u] -= given;
            let before = self.links[u].len();
            let child = self.settle(id, given, mind, self.id[u]);
            if self.spec.trades > 0 {
                let other = self.spec.trades < 63 && rare(mix2(id, 8), self.spec.trades);
                self.trade[child as usize] = self.trade[u] ^ other as u8;
            }
            self.join(i, child);
            self.events.births += 1;
            self.moved(i, child, given, trace::BIRTH);
            let spare = (given as usize - 1).min(before);
            if spare == 0 || self.law.child == 0 { continue; }
            match self.law.child {
                1 => {
                    // Each other link is handed over or not, each as likely.
                    let mut k = 0;
                    let mut handed = 0;
                    let mut tries = before;
                    while tries > 0 && handed < spare {
                        tries -= 1;
                        let l = self.links[u][k];
                        if l.to != child && mix2(id, self.id[l.to as usize]) & 1 == 1 {
                            self.part(i, k);
                            self.join(child, l.to);
                            self.events.cut -= 1;
                            self.events.made -= 1;
                            handed += 1;
                        } else {
                            k += 1;
                        }
                    }
                }
                law::CHOSEN => {
                    let holds = self.tokens[u] + given;
                    let first = below(mix(id), before as u32) as usize;
                    s.targets.clear();
                    let mut yes = 0;
                    for k in 0..before {
                        let l = self.links[u][(first + k) % before];
                        if !self.room(l.to) { continue; }
                        let did = self.links[l.to as usize][l.rev as usize].did;
                        // By chance: as many as it says yes to, whoever they are.
                        s.targets.push((mix2(id ^ 0xB3, self.id[l.to as usize]), l.to));
                        if self.says_yes(mind::CHILD, i, holds, before as u32, l.did, l.to, did) {
                            yes += 1;
                            if self.spec.trial != law::BLIND && yes <= spare { self.join(child, l.to); }
                        }
                    }
                    if self.spec.trial == law::BLIND {
                        s.targets.sort_unstable();
                        for &(_, x) in s.targets.iter().take(yes.min(spare)) { self.join(child, x); }
                    }
                }
                n => {
                    let wanted = if n == 2 { 1 } else { spare };
                    let first = below(mix(id), before as u32) as usize;
                    let mut got = 0;
                    for k in 0..before {
                        if got == wanted { break; }
                        let x = self.links[u][(first + k) % before].to;
                        if self.room(x) {
                            self.join(child, x);
                            got += 1;
                        }
                    }
                }
            }
        }
    }

    /// A loser lets go of the neighbour it lost most to, and takes one of that
    /// neighbour's neighbours instead. With nothing to lose, everyone moves one
    /// link a step.
    /// What a mind answers when asked for a link with `to`.
    #[allow(clippy::too_many_arguments)]
    fn says_yes(&mut self, which: usize, i: u32, tokens: u32, links: u32, mine: u8, to: u32, did: u8) -> bool {
        let (mind, x) = (&self.minds[i as usize], to as usize);
        let signal = if self.law.signals() { self.signal[x] as usize } else { 0 };
        let c = compare(tokens, self.tokens[x]);
        let yes = if mind.kind == mind::WIDE {
            let me = mind::Side { tokens, links, did: mine as usize };
            let other = mind::Side { tokens: self.tokens[x], links: self.links[x].len() as u32, did: did as usize };
            mind.net.as_ref().unwrap().towards(5 + which, me, other, signal, 2) == 1
        } else {
            mind.yes[which] >> mind::towards(mind.kind, c, if mind.kind >= mind::REMEMBER { did as usize } else { 0 }, signal) & 1 == 1
        };
        self.events.asked[which][c] += 1;
        self.events.yes[which][c] += yes as u32;
        yes
    }

    /// Everybody meets a neighbour of a neighbour, by chance, and may pay it a
    /// token for a link. The token is the room the other needs for it, so only
    /// the buyer must have room. All decide before the first pays.
    fn buy(&mut self, s: &mut Scratch) {
        s.pairs.clear();
        for at in 0..self.live.len() {
            let i = self.live[at];
            let (t, d) = (self.tokens[i as usize], self.links[i as usize].len() as u32);
            if d == 0 || t < 2 || (self.law.cost != law::FREE && t < d + 2) { continue; }
            let key = mix2(self.luck ^ 0x5B, self.id[i as usize]);
            let Some(met) = self.stranger(i, key) else { continue };
            // By chance: the answer is for one, the link goes to another.
            let from = if self.spec.trial == law::BLIND {
                let Some(other) = self.stranger(i, mix2(key, 8)) else { continue };
                other
            } else { met };
            if self.says_yes(mind::BUY, i, t, d, 0, met, 0) { s.pairs.push((key, i, from)); }
        }
        s.pairs.sort_unstable();
        for at in 0..s.pairs.len() {
            let (_, i, x) = s.pairs[at];
            if self.find(i, x).is_some() { continue; }
            self.tokens[i as usize] -= 1;
            self.tokens[x as usize] += 1;
            self.events.moved += 1;
            self.moved(i, x, 1, trace::PAID);
            self.join(i, x);
        }
    }

    /// A neighbour's neighbour drawn by chance, if it is a stranger and alive.
    fn stranger(&self, i: u32, key: u64) -> Option<u32> {
        let near = &self.links[i as usize];
        let there = &self.links[near[below(mix(key), near.len() as u32) as usize].to as usize];
        let x = there[below(mix(key ^ 1), there.len() as u32) as usize].to;
        (x != i && self.tokens[x as usize] > 0 && self.find(i, x).is_none()).then_some(x)
    }

    fn step_on(&mut self, s: &mut Scratch) {
        s.pairs.clear();
        for &i in &self.live {
            let u = i as usize;
            if u >= s.worst.len() { continue; }
            let key = mix2(self.luck ^ 0x57, self.id[u]);
            if !self.law.fights() {
                let d = self.links[u].len() as u32;
                if d > 0 { s.pairs.push((key, i, self.links[u][below(mix(key), d) as usize].to)); }
            } else if s.worst[u].who != NONE && !s.conquered[u] {
                s.pairs.push((key, i, s.worst[u].who));
            }
        }
        s.pairs.sort_unstable();
        for at in 0..s.pairs.len() {
            let (key, i, j) = s.pairs[at];
            let Some(k) = self.find(i, j) else { continue };
            let there = &self.links[j as usize];
            let x = there[below(mix(key ^ 1), there.len() as u32) as usize].to;
            if x == i || !self.room(x) || self.find(i, x).is_some() { continue; }
            self.part(i, k);
            self.join(i, x);
        }
    }

    /// An agent with two links, to two that are not linked, only passes between
    /// them. If it is poorer than both it goes, and they are linked instead: no
    /// agent has more links than before. Its tokens are halved between them.
    fn close_passages(&mut self, s: &mut Scratch) {
        s.pairs.clear();
        for &i in &self.live {
            let [a, b] = self.links[i as usize][..] else { continue };
            let rank = |i: u32| (self.tokens[i as usize], mix2(self.luck ^ 0x71, self.id[i as usize]));
            if rank(i) < rank(a.to) && rank(i) < rank(b.to) { s.pairs.push((mix2(self.luck ^ 0x72, self.id[i as usize]), i, a.to)); }
        }
        s.pairs.sort_unstable();
        for at in 0..s.pairs.len() {
            let (key, i, a) = s.pairs[at];
            let b = self.links[i as usize].iter().map(|l| l.to).find(|&x| x != a).unwrap();
            if self.find(a, b).is_some() { continue; }
            let all = self.empty(i);
            let (more, less) = if (mix(key) & 1 == 1) == (self.id[a as usize] < self.id[b as usize]) { (a, b) } else { (b, a) };
            self.moved(i, more, all.div_ceil(2), trace::TAKEN_IN);
            self.moved(i, less, all / 2, trace::TAKEN_IN);
            self.tokens[more as usize] += all.div_ceil(2);
            self.tokens[less as usize] += all / 2;
            self.events.moved += all;
            self.springs[more as usize] += std::mem::take(&mut self.springs[i as usize]);
            self.remove(i);
            self.merged.push(i);
            self.join(a, b);
        }
        self.forget_merged();
    }

    /// Whoever stands in no triangle and is poorer than all its neighbours goes.
    /// No two neighbours are the poorest at once, so this is one step of news.
    fn hold_by_triangles(&mut self, s: &mut Scratch) {
        s.order.clear();
        for &i in &self.live {
            let links = &self.links[i as usize];
            let rank = |i: u32| (self.tokens[i as usize], mix2(self.luck ^ 0x71, self.id[i as usize]));
            if links.is_empty() || links.iter().any(|l| rank(l.to) < rank(i)) { continue; }
            if links.iter().any(|l| self.share(i, l.to)) { continue; }
            s.order.push((mix2(self.luck ^ 0x72, self.id[i as usize]), i));
        }
        s.order.sort_unstable();
        for at in 0..s.order.len() {
            let i = s.order[at].1;
            let mut around: Vec<u32> = self.links[i as usize].iter().map(|l| l.to).collect();
            if self.law.death == law::TRIANGLE {
                let into = around.iter().copied().max_by_key(|&x| (self.tokens[x as usize], mix2(self.luck ^ 0x73, self.id[x as usize])));
                self.merge(i, into.unwrap());
                continue;
            }
            // The tokens go round, one by one, in an order that is chance; what lay on the ground too.
            around.sort_by_cached_key(|&x| mix2(self.luck ^ 0x74 ^ self.id[i as usize], self.id[x as usize]));
            let all = self.empty(i);
            let n = around.len() as u32;
            for (k, &x) in around.iter().enumerate() {
                self.tokens[x as usize] += all / n + ((k as u32) < all % n) as u32;
            }
            self.events.moved += all;
            self.remove(i);
            self.merged.push(i);
            for pair in around.windows(2) {
                if self.find(pair[0], pair[1]).is_none() { self.join(pair[0], pair[1]); }
            }
        }
        self.forget_merged();
    }

    fn cut_unused(&mut self, s: &mut Scratch) {
        s.pairs.clear();
        for a in 0..self.live.len() {
            let i = self.live[a] as usize;
            for k in 0..self.links[i].len() {
                let l = self.links[i][k];
                self.links[i][k].idle = !l.used && !self.links[l.to as usize][l.rev as usize].used;
            }
        }
        let key = |w: &World, a: u32, b: u32| mix2(w.luck ^ 0xCC, w.id[a as usize].wrapping_add(w.id[b as usize]));
        // Where food runs, links age like tokens: only some of the unused go in each step.
        let stays = |w: &World, a: u32, b: u32| w.law.flows() && !rare(mix(key(w, a, b)), w.spec.wear);
        if matches!(self.law.death, law::LARGEST_PIECE | law::MERGE) {
            for &i in &self.live {
                for l in &self.links[i as usize] {
                    if l.idle && self.id[i as usize] < self.id[l.to as usize] {
                        if !stays(self, i, l.to) { s.pairs.push((key(self, i, l.to), i, l.to)); }
                    }
                }
            }
        } else {
            // A link may go only if its ends stay joined through a common
            // neighbour. Of a triangle that is idle all round only the side
            // with the highest key goes, so the network never falls apart.
            s.stamp.clear();
            s.stamp.resize(self.id.len(), NONE);
            s.place.resize(self.id.len(), 0);
            for &i in &self.live {
                let mine = &self.links[i as usize];
                let owns = |l: &Link| {
                    let d = self.links[l.to as usize].len();
                    l.idle && (mine.len(), self.id[i as usize]) > (d, self.id[l.to as usize])
                };
                if !mine.iter().any(owns) { continue; }
                for (k, l) in mine.iter().enumerate() {
                    s.stamp[l.to as usize] = i;
                    s.place[l.to as usize] = k as u32;
                }
                for l in mine.iter().filter(|l| owns(l)) {
                    let own = key(self, i, l.to);
                    let safe = self.links[l.to as usize].iter().any(|c| {
                        s.stamp[c.to as usize] == i
                            && (!c.idle || key(self, l.to, c.to) < own)
                            && (!mine[s.place[c.to as usize] as usize].idle || key(self, i, c.to) < own)
                    });
                    if safe && !stays(self, i, l.to) { s.pairs.push((own, i, l.to)); }
                }
            }
        }
        s.pairs.sort_unstable();
        for at in 0..s.pairs.len() {
            let (_, i, j) = s.pairs[at];
            let Some(k) = self.find(i, j) else { continue };
            if self.law.death == law::MERGE { self.part_or_merge(i, k); } else { self.part(i, k); }
        }
        if self.law.death == law::MERGE { self.forget_merged(); }
    }

    /// Whether two agents have a neighbour in common.
    fn share(&self, a: u32, b: u32) -> bool {
        let (few, other) = if self.degree(a) <= self.degree(b) { (a, b) } else { (b, a) };
        self.links[few as usize].iter().any(|l| l.to != other && self.find(l.to, other).is_some())
    }

    /// Cuts a link if its ends stay joined through a common neighbour. If not,
    /// the poorer end goes into the richer, so the network never falls apart.
    fn part_or_merge(&mut self, a: u32, k: usize) {
        let b = self.links[a as usize][k].to;
        if self.share(a, b) { return self.part(a, k); }
        let rank = |i: u32| (self.tokens[i as usize], mix2(self.luck ^ 0x3E, self.id[i as usize]));
        if rank(a) < rank(b) { self.merge(a, b) } else { self.merge(b, a) }
    }

    /// One agent goes into a neighbour, with its tokens and its links. It stays
    /// in `live` until `forget_merged`.
    fn merge(&mut self, gone: u32, into: u32) {
        let around: Vec<u32> = self.links[gone as usize].iter().map(|l| l.to).collect();
        let (g, i) = (gone as usize, into as usize);
        self.moved(gone, into, self.tokens[g] + self.ground[g], trace::TAKEN_IN);
        self.events.moved += self.tokens[g];
        self.tokens[i] += std::mem::take(&mut self.tokens[g]);
        self.ground[i] += std::mem::take(&mut self.ground[g]);
        self.second[i] += std::mem::take(&mut self.second[g]);
        self.springs[i] += std::mem::take(&mut self.springs[g]);
        self.remove(gone);
        self.merged.push(gone);
        for x in around {
            if x != into && self.find(x, into).is_none() { self.join(into, x); }
        }
    }

    fn forget_merged(&mut self) {
        if self.merged.is_empty() { return; }
        let gone: std::collections::HashSet<u32> = self.merged.drain(..).collect();
        self.live.retain(|i| !gone.contains(i));
    }

    /// Who hangs on a single link is taken in by that neighbour. Who comes to
    /// hang on one only now waits for the next step.
    fn take_in(&mut self, s: &mut Scratch) {
        s.order.clear();
        for &i in &self.live {
            if self.degree(i) == 1 { s.order.push((mix2(self.luck ^ 0x2F, self.id[i as usize]), i)); }
        }
        s.order.sort_unstable();
        for at in 0..s.order.len() {
            let i = s.order[at].1;
            if self.degree(i) == 1 { self.merge(i, self.links[i as usize][0].to); }
        }
        self.forget_merged();
    }

    fn remove(&mut self, i: u32) {
        while let Some(k) = self.links[i as usize].len().checked_sub(1) { self.part(i, k); }
        self.free.push(i);
        self.homeless += std::mem::take(&mut self.springs[i as usize]) as u32;
        self.events.deaths += 1;
    }

    fn bury(&mut self, s: &mut Scratch) {
        s.order.clear();
        // Where food runs, who has worn off is dead, whatever lies at its place.
        let flows = self.law.flows();
        for &i in &self.live {
            if self.tokens[i as usize] == 0 && (flows || self.ground[i as usize] == 0) {
                s.order.push((mix2(self.luck ^ 0xDE, self.id[i as usize]), i));
            }
        }
        if s.order.is_empty() { return; }
        s.order.sort_unstable();
        s.conquered.clear();
        s.conquered.resize(self.id.len(), false);
        for at in 0..s.order.len() {
            let i = s.order[at].1;
            let around: Vec<u32> = self.links[i as usize].iter().map(|l| l.to).collect();
            let heir = |w: &World| around.iter().copied().max_by_key(|&x| {
                (w.tokens[x as usize], mix2(w.luck ^ w.id[i as usize], w.id[x as usize]))
            });
            let food = self.ground[i as usize];
            if food > 0 {
                // The richest neighbour gets the food. With nobody around it stays, and so does the agent.
                let Some(h) = heir(self) else { continue };
                self.ground[i as usize] = 0;
                self.ground[h as usize] += food;
                self.second[h as usize] += std::mem::take(&mut self.second[i as usize]);
                self.events.moved += food;
                self.moved(i, h, food, trace::FOOD);
            }
            s.conquered[i as usize] = true;
            if self.springs[i as usize] > 0 {
                if let Some(h) = heir(self) { self.springs[h as usize] += std::mem::take(&mut self.springs[i as usize]); }
            }
            self.remove(i);
            match self.law.death {
                law::JOIN_HANDS | law::TRIANGLE_SHARED => {
                    for pair in around.windows(2) {
                        if self.find(pair[0], pair[1]).is_none() { self.join(pair[0], pair[1]); }
                    }
                }
                law::ONE_HEIR | law::MERGE | law::TWO_LINKS | law::TRIANGLE | law::NO_PASSAGE => {
                    let heir = heir(self);
                    for &x in &around {
                        let h = heir.unwrap();
                        if x != h && self.find(x, h).is_none() { self.join(h, x); }
                    }
                }
                _ => {}
            }
        }
        let gone = &s.conquered;
        self.live.retain(|&i| !gone[i as usize]);
    }

    /// Who has more links than tokens lets go of the extra ones, or hands them
    /// to a neighbour with room.
    fn make_room(&mut self, s: &mut Scratch) {
        s.order.clear();
        for &i in &self.live {
            if self.links[i as usize].len() as u32 > self.tokens[i as usize] {
                s.order.push((mix2(self.luck ^ 0x40, self.id[i as usize]), i));
            }
        }
        if s.order.is_empty() { return; }
        s.order.sort_unstable();
        s.stamp.clear();
        s.stamp.resize(self.id.len(), NONE);
        for at in 0..s.order.len() {
            let (key, i) = s.order[at];
            let u = i as usize;
            let mut extra = (self.links[u].len() as u32).saturating_sub(self.tokens[u]);
            if self.law.death == law::LARGEST_PIECE {
                while extra > 0 {
                    extra -= 1;
                    let d = self.links[u].len() as u32;
                    self.part(i, below(mix2(key, extra as u64), d) as usize);
                }
                continue;
            }
            if self.law.death == law::MERGE {
                // Which links go is chance, among those that stood here before.
                s.targets.clear();
                s.targets.extend(self.links[u].iter().map(|l| (mix2(key, self.id[l.to as usize]), l.to)));
                s.targets.sort_unstable();
                for &(_, x) in s.targets.iter().take(extra as usize) {
                    if let Some(k) = self.find(i, x) { self.part_or_merge(i, k); }
                }
                continue;
            }
            if extra == 0 { continue; }
            for l in &self.links[u] { s.stamp[l.to as usize] = i; }
            let mut k = below(key, self.links[u].len() as u32) as usize;
            let mut tries = self.links[u].len();
            while extra > 0 && tries > 0 {
                tries -= 1;
                k %= self.links[u].len();
                let x = self.links[u][k].to;
                if self.links[x as usize].iter().any(|c| s.stamp[c.to as usize] == i) {
                    s.stamp[x as usize] = NONE;
                    self.part(i, k);
                    extra -= 1;
                } else {
                    k += 1;
                }
            }
            if extra == 0 { continue; }
            // No link left that may go. The neighbour with the most room takes some.
            let Some(y) = self.links[u].iter().map(|l| l.to).max_by_key(|&y| {
                (self.tokens[y as usize] as i64 - self.links[y as usize].len() as i64, self.id[y as usize])
            }) else { continue };
            let mut k = 0;
            while extra > 0 && k < self.links[u].len() && self.room(y) {
                let x = self.links[u][k].to;
                if x == y {
                    k += 1;
                    continue;
                }
                self.part(i, k);
                if self.find(x, y).is_none() { self.join(y, x); }
                extra -= 1;
            }
        }
        self.forget_merged();
    }

    /// Who has no link left is linked to one of all the others, by chance.
    fn meet_strangers(&mut self) {
        let n = self.live.len() as u32;
        if n < 2 { return; }
        for a in 0..n {
            let i = self.live[a as usize];
            if !self.links[i as usize].is_empty() { continue; }
            let other = below(mix2(self.luck ^ 0x57, self.id[i as usize]), n - 1);
            self.join(i, self.live[(other + (other >= a) as u32) as usize]);
        }
    }

    /// Pieces drift about and touch. Now and then an agent meets one other out
    /// of all, by chance. If both have room, the two are linked. Neither knows
    /// whether the other belongs to the same piece (tree K2).
    fn meet(&mut self) {
        let n = self.live.len() as u32;
        if n < 2 || self.spec.meet == 0 { return; }
        for a in 0..n {
            let i = self.live[a as usize];
            let id = self.id[i as usize];
            if below(mix2(self.luck ^ 0x58, id), 1 << 16) >= self.spec.meet || !self.room(i) { continue; }
            let other = below(mix2(self.luck ^ 0x59, id), n - 1);
            let j = self.live[(other + (other >= a) as u32) as usize];
            if self.room(j) && self.find(i, j).is_none() { self.join(i, j); }
        }
    }

    /// Says in `place` which piece every agent is in, by one of its agents, and
    /// tells of each piece: that agent, its size and its lowest name.
    fn mark_pieces(&self, s: &mut Scratch, mut tell: impl FnMut(u32, usize, u64)) {
        s.place.clear();
        s.place.resize(self.id.len(), NONE);
        let mut stack: Vec<u32> = vec![];
        for &root in &self.live {
            if s.place[root as usize] != NONE { continue; }
            let (mut size, mut least) = (0usize, u64::MAX);
            s.place[root as usize] = root;
            stack.push(root);
            while let Some(i) = stack.pop() {
                size += 1;
                least = least.min(self.id[i as usize]);
                for l in &self.links[i as usize] {
                    if s.place[l.to as usize] == NONE {
                        s.place[l.to as usize] = root;
                        stack.push(l.to);
                    }
                }
            }
            tell(root, size, least);
        }
    }

    /// Trial: small pieces that break off die (tree I10). Of what was one
    /// network at the start of a step, the largest piece lives on, and so does
    /// every other with more than `crumb` agents. The tokens of a piece that
    /// dies go to those it broke off from. If `crumb` is small, its members can
    /// see all of it, so this rule needs no view of the whole network.
    fn crumbs_die(&mut self, s: &mut Scratch) {
        if self.spec.crumb == 0 || self.cuts.is_empty() || self.live.is_empty() { return; }
        let mut size = vec![(0usize, 0u64); self.id.len()];
        let mut count = 0;
        self.mark_pieces(s, |root, n, least| { size[root as usize] = (n, least); count += 1; });
        if count == 1 { return; }
        // What hung together before the cuts of this step; the dead count too.
        let mut of: Vec<u32> = (0..self.id.len() as u32).map(|i| if s.place[i as usize] == NONE { i } else { s.place[i as usize] }).collect();
        for &(a, b) in &self.cuts {
            let (a, b) = (root(&mut of, a), root(&mut of, b));
            of[a as usize] = b;
        }
        let mut best = vec![NONE; self.id.len()];
        for &i in self.live.iter().filter(|&&i| s.place[i as usize] == i) {
            let b = &mut best[root(&mut of, i) as usize];
            let ((n, least), old) = (size[i as usize], if *b == NONE { (0, 0) } else { size[*b as usize] });
            if n > old.0 || (n == old.0 && least < old.1) { *b = i; }
        }
        let stays: Vec<bool> = (0..self.id.len() as u32).map(|i| {
            s.place[i as usize] == i && (size[i as usize].0 > self.spec.crumb as usize || best[root(&mut of, i) as usize] == i)
        }).collect();
        let falls_to = self.beside(s, |piece| stays[piece as usize]);
        let live = std::mem::take(&mut self.live);
        let mut lost = std::collections::BTreeMap::new();
        for &i in &live {
            let piece = s.place[i as usize];
            if stays[piece as usize] { continue; }
            let has = self.tokens[i as usize] + self.ground[i as usize];
            let all: &mut (u32, u32) = lost.entry(piece).or_default();
            *all = (all.0 + 1, all.1 + has);
            self.events.culled += has;
            self.empty(i);
            self.remove(i);
        }
        self.live = live;
        self.live.retain(|&i| stays[s.place[i as usize] as usize]);
        self.dropped.extend(lost.values());
        for (piece, (_, tokens)) in lost { self.tokens[falls_to[piece as usize] as usize] += tokens; }
    }

    /// The original rule, and the one that is not local: only the largest
    /// piece lives on. The tokens of the others fall to survivors at random.
    fn keep_largest(&mut self, s: &mut Scratch) {
        if self.events.cut == 0 && self.events.deaths == 0 || self.live.is_empty() { return; }
        let mut best = (0usize, 0u64, NONE);
        self.mark_pieces(s, |root, size, least| if size > best.0 || (size == best.0 && least < best.1) { best = (size, least, root); });
        if best.0 == self.live.len() { return; }
        if self.spec.trial == law::SEWN { return self.sew(s); }
        let falls_to = if self.spec.trial == law::IN_PLACE { self.beside(s, |piece| piece == best.2) } else { vec![] };
        let mut pool = 0;
        let live = std::mem::take(&mut self.live);
        let mut sizes = std::collections::BTreeMap::new();
        for &i in live.iter().filter(|&&i| s.place[i as usize] != best.2) {
            let piece: &mut (u32, u32) = sizes.entry(s.place[i as usize]).or_default();
            piece.0 += 1;
            piece.1 += self.tokens[i as usize] + self.ground[i as usize];
        }
        self.dropped.extend(sizes.values());
        for &i in &live {
            if s.place[i as usize] == best.2 { continue; }
            pool += self.empty(i);
            self.remove(i);
        }
        self.live = live;
        self.live.retain(|&i| s.place[i as usize] == best.2);
        self.events.culled += pool;
        if self.spec.trial == law::IN_PLACE {
            for (piece, (_, tokens)) in sizes { self.tokens[falls_to[piece as usize] as usize] += tokens; }
            return;
        }
        let n = self.live.len() as u32;
        for k in 0..pool {
            let i = self.live[below(mix2(self.luck ^ 0xC1, k as u64), n) as usize];
            self.tokens[i as usize] += 1;
            self.moved(NONE, i, 1, trace::RAIN);
        }
    }

    /// Trial: ties pieces together again where they broke apart. `place` holds
    /// the piece of every agent. A dead agent is stood in for by a link
    /// between those who were around it.
    fn sew(&mut self, s: &mut Scratch) {
        let mut of: Vec<u32> = (0..self.id.len() as u32).map(|i| if s.place[i as usize] == NONE { i } else { s.place[i as usize] }).collect();
        let alive = |i: u32| s.place[i as usize] != NONE;
        let cuts = std::mem::take(&mut self.cuts);
        // The dead who stood together leave one gap.
        for &(a, b) in cuts.iter().filter(|c| !alive(c.0) && !alive(c.1)) {
            let (a, b) = (root(&mut of, a), root(&mut of, b));
            of[a as usize] = b;
        }
        let mut gaps: std::collections::HashMap<u32, Vec<(u64, u32)>> = Default::default();
        let mut ties = vec![];
        for &(a, b) in &cuts {
            match (alive(a), alive(b)) {
                (true, true) => ties.push((a, b)),
                (true, false) => gaps.entry(root(&mut of, b)).or_default().push((self.id[a as usize], a)),
                (false, true) => gaps.entry(root(&mut of, a)).or_default().push((self.id[b as usize], b)),
                _ => {}
            }
        }
        for around in gaps.values_mut() {
            around.sort_unstable();
            ties.extend(around.windows(2).map(|p| (p[0].1, p[1].1)));
        }
        let key = |w: &World, (a, b): (u32, u32)| mix2(w.luck ^ 0x5E, w.id[a as usize].wrapping_add(w.id[b as usize]));
        ties.sort_by_cached_key(|&t| key(self, t));
        for (a, b) in ties {
            let (ra, rb) = (root(&mut of, a), root(&mut of, b));
            if ra != rb {
                of[ra as usize] = rb;
                self.join(a, b);
            }
        }
        self.cuts = cuts;
    }

    /// Trial: for every piece that goes, the agent of one that stays which it broke off from.
    /// A piece that hung on another one is handed on with it.
    fn beside(&self, s: &Scratch, stays: impl Fn(u32) -> bool) -> Vec<u32> {
        let piece = |i: u32| if s.place[i as usize] == NONE { i } else { s.place[i as usize] };
        let mut cuts: Vec<(u32, u32)> = self.cuts.iter().flat_map(|&(a, b)| [(a, b), (b, a)]).collect();
        cuts.sort_by_cached_key(|&(a, b)| mix2(self.luck ^ 0xFA ^ self.id[a as usize], self.id[b as usize]));
        let mut to = vec![NONE; self.id.len()];
        loop {
            let mut more = false;
            for &(a, b) in &cuts {
                let from = if stays(piece(a)) { a } else { to[piece(a) as usize] };
                let b = piece(b);
                if from != NONE && !stays(b) && to[b as usize] == NONE {
                    to[b as usize] = from;
                    more = true;
                }
            }
            if !more { return to; }
        }
    }

    /// One number for the whole state, whatever the order in memory.
    pub fn fingerprint(&self) -> u64 {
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
        if total != self.spec.tokens as u64 { return Err(format!("{total} tokens, not {}", self.spec.tokens)); }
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
        if !self.spec.apart() && self.pieces() != 1 { return Err(format!("{} pieces", self.pieces())); }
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
        Spec { law, game: (i % games::COUNT as u64) as u16, mind: (i % (mind::LAST as u64 + 1)) as u8, mu: 3, tokens: 600, seed: i, trial: 0, founders: if i % 4 == 3 { 3 } else { 0 }, rival: if i % 6 == 5 { Some((i / 6 % 7) as u8) } else { None }, wear: 4 + (i % 3) as u8, meet: 0, crumb: 0, trades: 0, more: some_rules(i) }.canonical()
    }

    /// The laws in which food runs downhill are few beside all others, so they are tested on their own too.
    fn flow_laws(every: usize) -> Vec<Law> {
        all_laws().into_iter().filter(Law::flows).step_by(every).collect()
    }

    /// The start of the first Graph of Life: 100 tokens and 4 links for a founder, and every fifth link moved.
    #[test]
    fn starts_like_the_first_graph_of_life() {
        let start = |end: &str| World::new(Spec::parse(&format!("321213222-m2-t100000-f1000{end}")).unwrap());
        let far = |w: &World| (0..1000u32).map(|i| w.links[i as usize].iter().filter(|l| { let d = i.abs_diff(l.to); d.min(1000 - d) > 2 }).count()).sum::<usize>() / 2;
        for (end, links, low, high) in [("", 1000, 0, 0), ("-q4", 2000, 0, 0), ("-q4-p20", 2000, 330, 470), ("-q4-p100", 2000, 1950, 2000)] {
            let w = start(end);
            w.check().unwrap();
            assert_eq!(w.link_count, links, "{end}");
            assert!((low..=high).contains(&far(&w)), "{end}: {} far links", far(&w));
        }
        // Everybody keeps the half of its links that it holds itself, and the same address gives the same start.
        let (a, b) = (start("-q4-p20"), start("-q4-p20"));
        for i in 0..1000 {
            assert!(a.links[i].len() >= 2);
            assert_eq!(a.links[i].iter().map(|l| l.to).collect::<Vec<_>>(), b.links[i].iter().map(|l| l.to).collect::<Vec<_>>());
        }
        // With few tokens or few founders too.
        for end in ["-t64-q4-p20", "-t64-f3-q4-p20", "-t4096-q4-p50", "-t400-f5-q4-p20", "-t4000-f40-q30-p20"] {
            World::new(Spec::parse(&format!("321213222-m2{end}")).unwrap()).check().unwrap();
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
        let mut w = World::on_ring(Spec { tokens: sum, ..Spec::parse(&format!("{law}-m2-u63-s3")).unwrap() }, 5);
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
        let mut w = five("403100100", [4; 5], [6, 1, 3, 2, 0]);
        w.eat(&mut s);
        assert_eq!((&w.tokens[..], &w.ground[..]), (&[5, 5, 5, 5, 4][..], &[5, 0, 2, 1, 0][..]));
        w.run_downhill(&mut s);
        // 0 has the choice of 1 and 4, both empty. 2 goes to 1, and 3 to 4.
        let one = w.ground[1] == 2;
        assert_eq!(w.ground, if one { [4, 2, 1, 0, 1] } else { [4, 1, 1, 0, 2] });
        assert_eq!([used(&w, 0, 1), used(&w, 1, 2), used(&w, 2, 3), used(&w, 3, 4), used(&w, 4, 0)], [one, true, false, true, !one]);
        w.check().unwrap();
        // Who dams neither eats nor lets go, but still gets.
        let mut w = five("403100100", [4; 5], [6, 1, 3, 2, 0]);
        w.minds[2].table[mind::HOME..mind::BREED].fill(mind::DAM);
        w.eat(&mut s);
        w.run_downhill(&mut s);
        assert_eq!((w.tokens[2], w.ground[2]), (4, 3));
        assert!(!used(&w, 1, 2) && !used(&w, 2, 3));
        // Level ground: nothing runs.
        let mut w = five("403100100", [4; 5], [2; 5]);
        s.dams.fill(false);
        w.run_downhill(&mut s);
        assert_eq!(w.ground, [2; 5]);
    }

    /// Tokens wear off at the rate that was meant, and fall where the law says.
    #[test]
    fn tokens_wear_off() {
        for (law, falls, wear) in [("402100100", 0, 5), ("403100100", 1, 5), ("402100100", 0, 4), ("403100100", 1, 6)] {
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
            let mut w = five(&format!("403100{x}00"), [0, 5, 3, 3, 4], [6, 1, 0, 0, 0]);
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
        let mut w = five("403100100-y63", [4; 5], [3, 2, 4, 1, 0]);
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
            let mut w = five("403100100-y63-w1", tokens, [1; 5]);
            s.gain.resize(5, 0);
            w.wear_off(&mut s);
            let fallen = 64 - w.tokens[who];
            assert!(fallen > 10);
            assert_eq!(w.second.iter().sum::<u32>(), fallen * kind);
            w.check().unwrap();
        }
        // The food of the dead goes on as what it is.
        let mut w = five("403100100-y63", [0, 5, 3, 3, 4], [6, 1, 0, 0, 0]);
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
        let mut w = five("402100100-v1-w1", [4; 5], [40, 0, 0, 0, 0]);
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
        let mut w = World::on_ring(Spec::parse("402100100-e2-w1-t500-m2").unwrap(), 5);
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
        let mut w = World::new(Spec::parse("101103001-g8-t40000-a4").unwrap());
        w.grow_old(&mut s);
        w.bury(&mut s);
        assert!((500..750).contains(&w.events.deaths), "{}", w.events.deaths);
        w.check().unwrap();
    }

    /// By hand: home keeps three tenths, and a token there counts for one and a half.
    #[test]
    fn home_counts_more() {
        for (own, holds) in [(5, true), (4, false)] {
            let mut w = five("300100000-h1", [10, 10, 1, 10, 10], [0, 0, 0, 0, 0]);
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
        for (more, joining, taken) in [("", 2, false), ("-n1", 2, true), ("-n1", 1, false), ("-n1", 0, false)] {
            let mut w = five(&format!("320100000{more}"), [9, 10, 10, 10, 10], [0, 0, 0, 0, 0]);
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
        let (with, without) = (kinds("101103001-g8-t4096-u63-i1"), kinds("101103001-g8-t4096-u63"));
        assert!(with * 2 < without, "{with} and {without}");
    }

    /// By hand: two pairs and one alone. Under trial 9 they stay apart and all
    /// live on. Under trial 10 the one alone has a link after the step.
    #[test]
    fn pieces_live_on() {
        for (trial, pieces) in [(law::PIECES, 3), (law::STRANGERS, 2)] {
            let mut w = five("403103200", [4; 5], [0; 5]);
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
        for law in ["402103220", "403103240", "402303240"] {
            for trial in [law::PIECES, law::STRANGERS] {
                let mut w = World::new(Spec::parse(&format!("{law}-m2-t2048-s5-d{trial}")).unwrap());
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
            let mut w = five("403103200", [4, 5, 6, 7, 8], [1; 5]);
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
        for law in ["402103220", "403103240", "402303240", "101103201", "321303221"] {
            let world = |end: &str| World::new(Spec::parse(&format!("{law}-g8-m2-t2048-s5{end}")).unwrap());
            let (mut a, mut b, mut c) = (world("-d2"), world("-d9-k2048"), world("-d9-k8-j64"));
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
            let mut w = five("403103200", [4; 5], [0; 5]);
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
        let mut w = World::new(Spec::parse("402103200-m2-t4096-s3-d9-j4096").unwrap());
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
        for law in ["403103200", "403103240"] {
            let largest = |meet: u32| {
                let mut w = World::new(Spec::parse(&format!("{law}-m2-t4096-s5-d9-j{meet}")).unwrap());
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
}
