//! Minds. Whatever a mind is made of, all rules ask it the same way: once at the
//! start of a phase everybody looks at itself and its neighbours (`look`), and
//! the answers to all questions stand in `Looks`. Every kind of mind answers
//! every question, so no rule needs a certain kind.
//!
//! An answer above 0 means yes. Where a rule asks how much, answers are weights.
//!
//! There are three makes of minds: a table of answers (`small.rs`), a list of
//! rules (`rules.rs`) and a neural net (`net.rs`). This file says what they are
//! asked and what they see. The first two see the same `Case`, and a net sees more.

mod net;
mod rules;
mod small;
#[cfg(test)]
mod tests;

use super::order::Phase;
use super::table::*;
use super::world::*;
use crate::rng::{below, mix2};
use net::{Between, Desk, Net, FACE, LOUD};
pub(in crate::life) use net::{output, Shape};
use rules::Rules;
use small::Table;
use std::cmp::Ordering;
use std::sync::Arc;

/// Questions about another agent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To2 { /** The move in a small game: 0, 1, 2 or 3. */ Move, /** How much to stake there. */ Stake, /** Whether to join the smaller ones against the largest at its place. */ Join,
    /** Whether to link a child with it. */ Child, /** Whether to hand the own link over to the child. */ Hand, /** How much to give it, whatever the reason. */ Gift, /** Whether to pay for the link, and how gladly to keep it. */ Keep, /** Whether to cut the link. */ Cut,
    /** Whether to be linked with it, asked about strangers; and how gladly to walk there. */ Meet,
    /** How much runs there of what runs along links. */ Run, /** Whether its stake at the other one's place counts for that one. */ Side, /** Whether to have a child with it, and how gladly. */ Mate, /** Whether to take over its mind, and how gladly. */ Learn }
pub const TOWARDS: usize = 13;
/// The questions that stood here first. The others came later, and nets only have units for them in a world that asks one of them.
const FIRST: usize = To2::Run as usize;

/// Questions about itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Own { /** How much to stake at home. */ Home, /** Whether to have a child. */ Breed, /** Which part of its tokens the child gets: weights for giving and for keeping. */ Give, Hold,
    /** Which part it gives away as gifts. */ Gifts, /** Whether to pick up what lies on the ground. */ Eat, /** Whether to look for new neighbours. */ Seek, /** Whether to spread stakes, or to put all on one. */ Spread,
    /** Whether to give a token for living. */ Pay, /** Which part of what it has runs along links. */ Send, /** Whether to pay for the links of its child. */ Treat, /** Whether to be linked with its child. */ Bind, /** Whether to pay to live on. */ Live }
pub const OWN: usize = 13;

/// Inside this module all questions have one number: those about others, those about itself, and at last which sign to show.
pub(in crate::life) const SIGN: usize = TOWARDS + OWN;
pub(in crate::life) const QUESTIONS: usize = SIGN + 1;
/// The number by which luck and nets know a question. It never changes: so a new question changes no world that does not ask it.
pub(in crate::life) const TICKET: [usize; QUESTIONS] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 18, 19, 20, 21, 9, 10, 11, 12, 13, 14, 15, 16, 22, 23, 24, 25, 26, 17];
/// How many different signs there are.
const SIGNS: usize = 3;

impl Law {
    /// How many numbers a brain writes to each neighbour. 0 in a world without brains.
    #[inline(always)]
    pub fn says(&self) -> usize { if self.minds == Kind::Brain || self.rival == Rival::Brain { self.message as usize } else { 0 } }

    /// Whether any rule asks a mind.
    pub fn asks(&self) -> bool { self.asked().contains(&true) }

    /// Whether a question about others is asked that is none of the `FIRST`.
    fn asks_more(&self) -> bool {
        let has = |p| self.order.has(p);
        has(Phase::Flow) && self.flow == Runs::Mind || has(Phase::Contest) && self.contest == Fight::Places && self.side == Side::Mind || has(Phase::Births) && self.second_parent == Mate::Mind || self.learns()
    }
    fn learns(&self) -> bool { self.order.has(Phase::Minds) && self.living > 0.0 && self.change == Change::Mind }

    /// The questions that some rule of this world asks. Mistakes only touch answers to these, so that they are as frequent as the law says.
    /// A new rule that asks a mind must be named here. If it is not, the tests break down where it asks.
    pub(in crate::life) fn asked(&self) -> [bool; QUESTIONS] {
        let mut on = [false; QUESTIONS];
        let has = |p| self.order.has(p);
        let (stakes, births, search, ends) = (has(Phase::Contest) && self.contest != Fight::Moves, has(Phase::Births), has(Phase::Search), has(Phase::Ends));
        let gives = matches!(self.dowry, Dowry::Any | Dowry::Either);
        let gifts = has(Phase::Gifts) && self.gifts == Gives::Mind;
        let (flow, deaths, two) = (has(Phase::Flow), has(Phase::Deaths), births && self.second_parent != Mate::No);
        let sends = flow && self.flow_amount == Sent::Mind;
        let stands_by = births && self.offers() && !self.splits();
        for (q, yes) in [
            (To2::Move, has(Phase::Contest) && self.contest == Fight::Moves), (To2::Stake, stakes), (To2::Join, stakes && self.contest == Fight::Places && self.union != Union::No),
            (To2::Child, births && self.offered == Offered::Mind), (To2::Hand, stands_by && self.given == Given::Mind), (To2::Gift, gifts || two && self.mate_pays == If::Mind || deaths && self.gap == Gap::Mind || self.to_liked()),
            (To2::Keep, ends && matches!(self.ends, Ends::Unpaid | Ends::Both) || self.room != Room::Free && self.crowded == Crowded::Mind),
            (To2::Cut, ends && self.minds_cut != Cuts::No || search && self.instead == If::Mind && !self.meets_anybody()),
            (To2::Meet, search && (self.consent != Agree::Nobody || self.finds == Finds::Steer)),
            (To2::Run, flow && self.flow == Runs::Mind), (To2::Side, stakes && self.contest == Fight::Places && self.side == Side::Mind), (To2::Mate, two && self.second_parent == Mate::Mind), (To2::Learn, self.learns()),
        ] { on[q as usize] = yes; }
        for (q, yes) in [
            (Own::Home, stakes), (Own::Breed, births && self.births == When::Mind), (Own::Give, births && gives), (Own::Hold, births && gives || gifts || sends || flow && self.flow == Runs::Mind && self.flow_self),
            (Own::Gifts, gifts), (Own::Eat, self.bite == Bite::Mind && self.to_ground()), (Own::Seek, search && self.seekers == Seeks::Mind), (Own::Spread, stakes && self.split == Split::Either),
            (Own::Pay, has(Phase::Income) && self.tax == Tax::Mind), (Own::Send, sends), (Own::Treat, births && self.birth_payer == Pays::Mind && self.price > 0), (Own::Bind, births && self.offers() && self.with_parent == If::Mind), (Own::Live, deaths && (self.oldest > 0 && self.buys_life == If::Mind || self.by_chance > 0.0 && self.struck == Struck::Mind)),
        ] { on[TOWARDS + q as usize] = yes; }
        on
    }
}

impl Rival { pub fn kind(self) -> Option<Kind> { [None, Some(Kind::Fixed), Some(Kind::Compares), Some(Kind::Remembers), Some(Kind::Listens), Some(Kind::Rules), Some(Kind::Net), Some(Kind::Brain)][self as usize] } }

/// What there is to see and to answer in a world.
#[derive(Clone, Copy)]
pub(in crate::life) struct Sight {
    /// How many different things another one can have done last: nothing, or one of its moves; or nothing, no stake, some, the most.
    pub(in crate::life) deeds: usize,
    /// How many different results of the last contest there are: less, as much, more.
    pub(in crate::life) lucks: usize,
    pub(in crate::life) moves: usize,
}

impl Sight {
    pub(in crate::life) fn of(law: &Law) -> Sight {
        let contest = law.order.has(Phase::Contest);
        let moves = if law.contest == Fight::Moves { crate::games::all()[law.game as usize].moves as usize } else { 4 };
        Sight { deeds: if !contest { 1 } else if law.contest == Fight::Moves { moves + 1 } else { 4 }, lucks: if contest { 3 } else { 1 }, moves }
    }
    /// How many different answers a small mind or a rule has to a question. The answers are 0, 1, 2 and so on: 0 is no.
    pub(in crate::life) fn answers(&self, q: usize) -> u32 {
        const ABOUT_OTHERS: [u32; TOWARDS] = [4, 4, 2, 2, 2, 4, 4, 2, 4, 4, 2, 4, 4];
        const ABOUT_ITSELF: [u32; OWN] = [4, 2, 4, 4, 4, 2, 2, 2, 2, 4, 2, 2, 2];
        if q == To2::Move as usize { self.moves as u32 } else if q < TOWARDS { ABOUT_OTHERS[q] } else if q < SIGN { ABOUT_ITSELF[q - TOWARDS] } else { SIGNS as u32 }
    }
    /// How many different things can have happened last, for a question about another one or about itself.
    pub(in crate::life) fn lasts(&self, q: usize) -> u32 { if q < TOWARDS { self.deeds as u32 } else { self.lucks as u32 } }
}

/// Another one of `of` answers, each as likely.
fn other(now: u8, of: u32, luck: u64) -> u8 { ((now as u32 + 1 + below(luck, of - 1)) % of) as u8 }

/// All that small minds and rules see of somebody.
#[derive(Clone, Copy, Debug)]
struct Case {
    /// 0: the other one is poorer, 1: as rich, 2: richer. For a question about itself: whether it has less than one token for itself and each of its links, at least one, or at least two.
    rich: u8,
    /// What the other one did last. For a question about itself: whether it lost, neither, or won in the last contest.
    last: u8,
    /// The sign the other one shows.
    sign: u8,
    /// Which rules the other one has, or itself. 0 where a mind has none.
    looks: u128,
}

fn compare(me: u32, other: u32) -> u8 { match other.cmp(&me) { Ordering::Less => 0, Ordering::Equal => 1, Ordering::Greater => 2 } }

#[derive(Clone, Debug)]
pub struct Mind {
    pub kind: Kind,
    /// A copy keeps it, a change replaces it. Two minds with one name answer alike.
    pub name: u64,
    make: Make,
}

/// Copies share what they are made of, so a copy costs nothing.
#[derive(Clone, Debug)]
enum Make { Table(Arc<Table>), Rules(Arc<Rules>), Net(Arc<Net>) }

impl Mind {
    /// The mind of a founder, drawn by chance.
    pub fn founder(law: &Law, kind: Kind, luck: u64) -> Mind {
        let sight = Sight::of(law);
        let make = match kind {
            Kind::Fixed | Kind::Compares | Kind::Remembers | Kind::Listens => Make::Table(Arc::new(Table::founder(&sight, kind, luck))),
            Kind::Rules => Make::Rules(Arc::new(Rules::founder(&sight, &questions(law, kind), luck))),
            Kind::Net | Kind::Brain => Make::Net(Arc::new(Net::founder(&Shape::of(law, kind, &sight), luck))),
        };
        Mind { kind, name: luck, make }
    }

    /// A copy, now and then with a mistake.
    pub fn copy(&self, law: &Law, luck: u64) -> Mind { if unit(luck) < law.mistakes { self.changed(law, mix2(luck, 1)) } else { self.clone() } }

    /// Changed for certain.
    pub fn changed(&self, law: &Law, luck: u64) -> Mind {
        let sight = Sight::of(law);
        let make = match &self.make {
            Make::Table(t) => Make::Table(Arc::new(t.changed(&sight, &questions(law, self.kind), luck))),
            Make::Rules(r) => Make::Rules(Arc::new(r.changed(&sight, &questions(law, self.kind), luck))),
            Make::Net(n) => Make::Net(Arc::new(n.changed(&Shape::of(law, self.kind, &sight), luck))),
        };
        Mind { kind: self.kind, name: mix2(self.name, luck), make }
    }

    /// Each part from one of two parents. Where the two are made of different things, all of it comes from one of them.
    pub fn mixed(&self, other: &Mind, law: &Law, luck: u64) -> Mind {
        if self.name == other.name { return self.clone(); }
        let (one, two) = if luck & 1 == 0 { (self, other) } else { (other, self) };
        let luck = mix2(luck, 1);
        let make = match (&one.make, &two.make) {
            (Make::Table(a), Make::Table(b)) => Make::Table(Arc::new(a.mixed(b, luck))),
            (Make::Rules(a), Make::Rules(b)) => Make::Rules(Arc::new(a.mixed(b, luck))),
            (Make::Net(a), Make::Net(b)) if one.kind == two.kind => Make::Net(Arc::new(a.mixed(b, &Shape::of(law, one.kind, &Sight::of(law)), luck))),
            _ => return one.clone(),
        };
        Mind { kind: one.kind, name: mix2(mix2(one.name, two.name), luck), make }
    }

    fn looks(&self) -> u128 { if let Make::Rules(r) = &self.make { r.looks } else { 0 } }
}

/// The questions that a mind of this kind is asked in this world. The sign it shows counts where its own kind reads it.
fn questions(law: &Law, kind: Kind) -> Vec<usize> {
    let mut on = law.asked();
    on[SIGN] = kind == Kind::Listens;
    let some: Vec<usize> = (0..QUESTIONS).filter(|&q| on[q]).collect();
    if some.is_empty() { (0..SIGN).collect() } else { some }
}

/// What everybody answers, by place in memory. `each(i, k, …)` is about the neighbour at `links[i][k]`.
pub struct Looks {
    from: Vec<u32>, own: Vec<[f32; OWN]>, each: Vec<[f32; TOWARDS]>,
    /// What brains write, for each entry of `each`.
    words: Vec<i8>,
    #[cfg(test)]
    asked: [bool; QUESTIONS],
}

impl Looks {
    #[inline(always)]
    pub fn own(&self, i: u32, q: Own) -> f64 {
        #[cfg(test)]
        assert!(self.asked[TOWARDS + q as usize], "a rule asks {q:?}, but `Law::asked` in mind.rs does not know of it, so mistakes would never touch it");
        self.own[i as usize][q as usize] as f64
    }
    /// All answers about a neighbour, also to questions that nobody asks here.
    pub fn all(&self, i: u32, k: usize) -> [f32; TOWARDS] { self.each[self.from[i as usize] as usize + k] }
    #[inline(always)]
    pub fn each(&self, i: u32, k: usize, q: To2) -> f64 {
        #[cfg(test)]
        assert!(self.asked[q as usize], "a rule asks {q:?}, but `Law::asked` in mind.rs does not know of it, so mistakes would never touch it");
        self.each[self.from[i as usize] as usize + k][q as usize] as f64
    }
}

/// How an agent stands, in whole numbers: these can be added up in any order.
#[derive(Clone, Copy, Default)]
struct Face {
    tokens: u32, links: u32,
    /// As in `Case`, about itself.
    rich: u8, last: u8,
    poorest: u32, richest: u32, tokens_around: u64, links_around: u64,
    ground: u32, age: u32, gain: i64,
}

/// Somebody, as another one sees it.
struct Seen<'a> { j: u32, case: Case, /** For nets only. */ between: Between<'a> }

/// The world as minds see it.
struct Eyes<'a> { w: &'a World, sight: Sight, /** What nets see, and what brains see. */ nets: [Shape<'a>; 2], /** Whether anybody needs to know how the neighbours of others stand. */ far: bool }

fn is_net(kind: Kind) -> bool { matches!(kind, Kind::Net | Kind::Brain) }
/// The kinds that see signs. Brains write messages in their place.
const READ_SIGNS: [Kind; 2] = [Kind::Listens, Kind::Net];

impl<'a> Eyes<'a> {
    fn of(w: &'a World) -> Eyes<'a> {
        let sight = Sight::of(&w.law);
        Eyes { w, sight, nets: [Kind::Net, Kind::Brain].map(|kind| Shape::of(&w.law, kind, &sight)), far: Eyes::has(w, Kind::Brain) }
    }
    fn has(w: &World, kind: Kind) -> bool { w.law.minds == kind || w.law.rival.kind() == Some(kind) }
    #[inline(always)]
    fn shape(&self, kind: Kind) -> &Shape<'a> { &self.nets[(kind == Kind::Brain) as usize] }

    fn face(&self, i: u32) -> Face {
        let (w, u) = (self.w, i as usize);
        let (tokens, gain) = (w.tokens[u], w.gain[u]);
        let mut f = Face { tokens, links: w.degree(i) as u32, last: if self.sight.lucks == 1 { 0 } else { (gain.signum() + 1) as u8 }, poorest: u32::MAX, ground: w.ground[u], age: w.step as u32 - w.born[u], gain, ..Face::default() };
        for j in w.neighbours(i) {
            let t = w.tokens[j as usize];
            f.poorest = f.poorest.min(t);
            f.richest = f.richest.max(t);
            f.tokens_around += t as u64;
            if self.far { f.links_around += w.degree(j) as u64; }
        }
        if f.links == 0 { f.poorest = 0; }
        f.rich = (tokens / (f.links + 1)).min(2) as u8;
        f
    }

    /// If agent `i` has a net it takes its place at the desk.
    #[inline(always)]
    fn sit(&self, i: u32, mine: &[f32], desk: &mut Desk) {
        let mind = &self.w.mind[i as usize];
        if let Make::Net(n) = &mind.make { n.sit(self.shape(mind.kind), mine, desk); }
    }

    /// What it answers about itself, and which sign it shows.
    fn itself(&self, i: u32, f: &Face, desk: &mut Desk) -> ([f32; OWN], u8) {
        let mind = &self.w.mind[i as usize];
        let case = Case { rich: f.rich, last: f.last, sign: 0, looks: mind.looks() };
        let mut out = [0.0; OWN + 1];
        match &mind.make {
            Make::Table(t) => t.say(true, &case, &mut out),
            Make::Rules(r) => r.say(true, &case, &mut out),
            Make::Net(n) => {
                let s = self.shape(mind.kind);
                // About itself it hears what all say together.
                let mut heard = [0i8; 64];
                if s.says > 0 && f.links > 0 {
                    let mut sums = [0i32; 64];
                    for words in self.w.words[i as usize].chunks_exact(s.says) { for (sum, &x) in sums.iter_mut().zip(words) { *sum += x as i32; } }
                    for (h, sum) in heard.iter_mut().zip(sums) { *h = if s.whole { sum.signum() * LOUD as i32 } else { sum / f.links as i32 } as i8; }
                }
                let me = self.w.name(i);
                return n.itself(s, &case, &Between { heard: &heard[..s.says], ..Between::default() }, |k| self.w.luck(Why::Input, me, mix2(me, k)), desk);
            }
        }
        (std::array::from_fn(|q| out[q]), out[OWN] as u8)
    }

    /// What `i` sees of `j`. `k` is the place of their link in the list of `i`, if they are linked.
    #[inline(always)]
    fn see(&self, i: u32, j: u32, sign: u8, k: Option<usize>) -> Seen<'a> {
        let (w, u, v) = (self.w, i as usize, j as usize);
        let mind = &w.mind[u];
        let mut it = Seen { j, case: Case { rich: compare(w.tokens[u], w.tokens[v]), last: 0, sign, looks: 0 }, between: Between::default() };
        if let Make::Rules(_) = mind.make { it.case.looks = w.mind[v].looks(); }
        // A stranger has done nothing yet, and simple minds do not see what somebody did.
        let Some(k) = k.filter(|_| !matches!(mind.kind, Kind::Fixed | Kind::Compares)) else { return it };
        let l = &w.links[u][k];
        let back = &w.links[v][l.rev as usize];
        it.case.last = back.did;
        if let Make::Net(_) = mind.make {
            let (took, says) = ((w.taker[u] == w.name(j)) as i32 - (w.taker[v] == w.name(i)) as i32, self.shape(mind.kind).says);
            it.between = Between { its_deed: back.did, my_deed: l.did, took: took as f32, it_staked: back.staked, i_staked: l.staked, it_gave: back.gave, i_gave: l.gave, idle: l.idle as u32, heard: &w.words[u][k * says..(k + 1) * says] };
        }
        it
    }

    /// What `i` answers about somebody it sees, and writes to it. `face` is how that one looks to a net of this kind.
    #[inline(always)]
    fn about(&self, i: u32, it: &Seen, face: &[f32], desk: &mut Desk, out: &mut [f32; TOWARDS], says: &mut [i8]) {
        let mind = &self.w.mind[i as usize];
        match &mind.make {
            Make::Table(t) => t.say(false, &it.case, out),
            Make::Rules(r) => r.say(false, &it.case, out),
            Make::Net(n) => {
                let (me, other) = (self.w.name(i), self.w.name(it.j));
                n.other(self.shape(mind.kind), face, &it.case, &it.between, |k| self.w.luck(Why::Input, me, mix2(other, k)), self.sight.moves, desk, out, says);
            }
        }
    }

    /// Where minds answer by chance: all answers of a small mind, each as likely. `from` is where in the list of questions to begin.
    fn by_chance(&self, i: u32, j: u32, from: usize, out: &mut [f32]) {
        let luck = self.w.luck(Why::Dice, self.w.name(i), self.w.name(j));
        for (q, o) in out.iter_mut().enumerate() { *o = below(mix2(luck, TICKET[from + q] as u64), self.sight.answers(from + q)) as f32; }
    }
}

impl World {
    /// Everybody looks. What brains write to each other is read in the next look, so this changes nothing yet: hand the looks to `heard`.
    pub fn look(&self) -> Looks {
        let (n, eyes, m) = (self.id.len(), Eyes::of(self), self.law.says());
        // By place in memory, because that is faster than in the order of `live`. The answers do not hang on it.
        let all: Vec<u32> = (0..n as u32).filter(|&i| self.name(i) != NOBODY).collect();
        let (mut from, mut ends) = (vec![0; n], 0);
        for &i in &all { from[i as usize] = ends as u32; ends += self.degree(i); }
        let mut l = Looks { from, own: vec![[0.0; OWN]; n], each: vec![[0.0; TOWARDS]; ends], words: vec![0; ends * m], #[cfg(test)] asked: self.law.asked() };
        if self.law.at_random {
            for &i in &all {
                eyes.by_chance(i, i, TOWARDS, &mut l.own[i as usize]);
                for (t, out) in self.links[i as usize].iter().zip(&mut l.each[l.from[i as usize] as usize..]) { eyes.by_chance(i, t.to, 0, out); }
            }
            return l;
        }
        let mut faces = vec![Face::default(); n];
        for &i in &all { faces[i as usize] = eyes.face(i); }
        // How everybody looks to nets, and to brains.
        let drawn = eyes.nets.map(|s| {
            if !Eyes::has(self, s.kind()) { return vec![]; }
            let mut out = vec![0.0; n * s.face];
            for &i in &all { s.draw_face(&faces[i as usize], &mut out[i as usize * s.face..][..s.face]); }
            out
        });
        let drawn_as = |i: u32, kind: Kind| -> &[f32] { if is_net(kind) { let s = eyes.shape(kind); &drawn[(kind == Kind::Brain) as usize][i as usize * s.face..][..s.face] } else { &[] } };
        // Where signs are read, all are shown first. Else each agent thinks about itself and the others in one go, because fetching a brain takes time.
        let signs_first = READ_SIGNS.into_iter().any(|kind| Eyes::has(self, kind));
        let (mut signs, desk) = (vec![0; n], &mut Desk::new());
        if signs_first { for &i in &all {
            eyes.sit(i, drawn_as(i, self.mind[i as usize].kind), desk);
            (l.own[i as usize], signs[i as usize]) = eyes.itself(i, &faces[i as usize], desk);
        } }
        let mut seen = vec![];
        for &i in &all {
            let (u, kind, at) = (i as usize, self.mind[i as usize].kind, l.from[i as usize] as usize);
            eyes.sit(i, drawn_as(i, kind), desk);
            if !signs_first { l.own[u] = eyes.itself(i, &faces[u], desk).0; }
            let see = |(k, t): (usize, &Link)| eyes.see(i, t.to, signs[t.to as usize], Some(k));
            if let Make::Net(_) = self.mind[u].make {
                // First it sees them all, then it thinks: so the machine can fetch several of them at once.
                seen.clear();
                seen.extend(self.links[u].iter().enumerate().map(see));
                for (k, it) in seen.iter().enumerate() { eyes.about(i, it, drawn_as(it.j, kind), desk, &mut l.each[at + k], &mut l.words[(at + k) * m..(at + k + 1) * m]); }
            } else {
                for (k, t) in self.links[u].iter().enumerate() { eyes.about(i, &see((k, t)), &[], desk, &mut l.each[at + k], &mut []); }
            }
        }
        l
    }

    /// What an agent would answer about somebody, also about a stranger, as the world stands now.
    pub fn meet(&self, i: u32, j: u32) -> [f32; TOWARDS] {
        let (eyes, mut out, kind) = (Eyes::of(self), [0.0; TOWARDS], self.mind[i as usize].kind);
        if self.law.at_random { eyes.by_chance(i, j, 0, &mut out); return out; }
        let (net, desk) = (is_net(kind), &mut Desk::new());
        let drawn = |i: u32, kind: Kind| { let mut d = [0.0; FACE]; eyes.shape(kind).draw_face(&eyes.face(i), &mut d); d };
        let mut sign = 0;
        if READ_SIGNS.contains(&kind) {
            let its = self.mind[j as usize].kind;
            if is_net(its) { eyes.sit(j, &drawn(j, its)[..eyes.shape(its).face], desk); }
            sign = eyes.itself(j, &eyes.face(j), desk).1;
        }
        let wide = if net { eyes.shape(kind).face } else { 0 };
        let mut its = [0.0; FACE];
        if net { eyes.sit(i, &drawn(i, kind)[..wide], desk); its = drawn(j, kind); }
        eyes.about(i, &eyes.see(i, j, sign, self.between(i, j)), &its[..wide], desk, &mut out, &mut [0; 64][..self.law.says()]);
        out
    }

    /// What brains wrote in this look arrives. Links must still be as they were then.
    pub fn heard(&mut self, l: &Looks) {
        let m = self.law.says();
        if m == 0 { return; }
        for &i in &self.live {
            for (t, words) in self.links[i as usize].iter().zip(l.words[l.from[i as usize] as usize * m..].chunks_exact(m)) {
                self.words[t.to as usize][t.rev as usize * m..][..m].copy_from_slice(words);
            }
        }
    }
}

/// The part of the first of two answers. Half, if it likes neither.
pub fn share(a: f64, b: f64) -> f64 { let (a, b) = (a.max(0.0), b.max(0.0)); if a + b > 0.0 { a / (a + b) } else { 0.5 } }
