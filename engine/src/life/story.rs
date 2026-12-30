//! One step in slow motion, for the page Learn: pictures of a small world, one
//! after each part of a phase that a person can follow, and what moved between
//! two of them. Also what each part means, in words.
//!
//! The world tells `Event`s while somebody watches (`World::story`). A
//! `Scene` closes a part: it holds the whole state at that moment. Watching
//! changes nothing. What a phase does not tell follows from the two states, and
//! the tests ask that every token which moved is explained.

use super::menu::GROUPS;
use super::order::Phase;
use super::table::*;
use super::world::{World, NOBODY};
use std::collections::{BTreeMap, HashMap};

/// What happens in a step. Agents stand here by name.
#[derive(Clone, Debug)]
pub enum Event {
    /// A phase begins: its place in the order of a step, or `BEGIN` or `END`.
    Beat(usize),
    /// Where agents act one after another: the next one's turn, or the next link on the way of tokens that run.
    Turn,
    /// `NOBODY` stands for the ground, for what lies outside of the world, or for what others had.
    Tokens { from: u64, to: u64, n: u32 },
    /// What lies on the ground runs on, or falls.
    Ground { from: u64, to: u64, n: u32 },
    Linked(u64, u64),
    Cut(u64, u64),
    Born { child: u64, parent: u64 },
    Died(u64),
    Mind { of: u64, from: u64 },
    /// Somebody won a place, or won over a neighbour.
    Won { over: u64, by: u64 },
    /// One step of somebody who looks for a new neighbour.
    Walked { who: u64, from: u64, to: u64 },
    /// A part is over, and so the world stands now.
    Scene(Scene, Box<State>),
}

/// The beats that belong to no phase. Luck knows them by the same numbers.
pub const BEGIN: usize = 30;
pub const END: usize = 31;

macro_rules! scenes {
    ($($name:ident $word:literal $title:literal $says:literal [$($rule:literal)*];)+) => {
        /// The parts of all phases.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Scene { $($name),+ }
        /// Each part: its word, its title, what happens in it, and the settings that say how.
        const SCENES: &[(&str, &str, &str, &[&str])] = &[$(($word, $title, $says, &[$($rule),*])),+];
    };
}

scenes! {
    Eat "eat" "Picking up" "Agents pick up what lies at their place." ["bite"];
    Regrow "regrow" "The field grows" "Tokens on the ground bring more out of what has left the world." ["regrow"];
    Tax "tax" "Living costs" "Tokens are taken from the agents. They wait beside them until all have paid." ["tax" "wear" "tax_to"];
    New "new" "New tokens" "New tokens come into the world." ["new_tokens" "income_to"];
    Deal "deal" "Tokens arrive" "What was on its way is dealt out, to all at the same moment." ["tax_to" "income_to" "lost_to" "price_to" "upkeep_to" "dead_to" "fare" "springs"];
    Flow "flow" "Tokens run" "Tokens run along links." ["flow" "flow_of" "flow_amount" "must" "reach" "toll" "veins" "flow_turns"];
    Repay "repay" "Loans come back" "Whoever got a gift some time ago pays it back." ["loan" "gift_turns"];
    Give "give" "Gifts" "Agents give tokens to neighbours." ["gifts" "gift_turns"];
    Choose "choose" "Everybody chooses" "Each agent chooses a move for each of its neighbours. The small numbers are the moves." ["game"];
    Stake "stake" "Tokens are put down" "Agents put tokens down as stakes. Nothing is decided yet." ["split" "keep_home"];
    Decide "decide" "Who wins" "It is decided who wins, everywhere at the same moment. Stakes that are not lost go back or stay with who won." ["contest" "winner" "home_weight" "union" "side" "lost_to"];
    MoveIn "move_in" "Minds move in" "The loser goes on with a copy of the winner's mind." ["moves_in" "mistakes"];
    Pot "pot" "Into the pot" "At each place all stakes go into one pot. Each brings one token from the ground with it, as long as some lie there." ["contest"];
    Share "share" "The pot is shared" "Everybody around a pot gets the same share of it." ["contest"];
    DecideInTurn "decide_in_turn" "One after another it is decided" "A place or a link has its turn. All stake there by what they have then, it is decided who wins, and the winner's mind moves in. Then the next one has its turn." ["contest" "split" "keep_home" "winner" "home_weight" "union" "side" "lost_to" "moves_in" "mistakes" "contest_turns"];
    PotInTurn "pot_in_turn" "One pot after another" "At a place all stakes go into one pot. Each brings one token from the ground with it, as long as some lie there. All around the pot get the same share, before the next one is filled." ["contest" "split" "keep_home" "contest_turns"];
    Born "born" "Children are born" "Each child gets tokens and a copy of a mind." ["births" "dowry" "least_child" "parent_keeps" "second_parent" "mate_pays" "mistakes"];
    Bind "bind" "Children are linked" "The children get their links." ["with_parent" "offered" "by_chance_too" "given" "birth_payer" "price" "price_to" "room" "most_links"];
    BornInTurn "born_in_turn" "Children are born" "One after another, agents have a child. It gets tokens, a copy of a mind and its links, before the next one is born." ["births" "dowry" "least_child" "parent_keeps" "second_parent" "mate_pays" "mistakes" "with_parent" "offered" "by_chance_too" "given" "birth_payer" "price" "price_to" "room" "most_links" "birth_turns"];
    Walk "walk" "Looking around" "Agents look for somebody new. The rings show how far they go." ["seekers" "seek_rate" "finds" "way" "fare"];
    Meet "meet" "New links" "Whoever found somebody is linked with it now." ["consent" "instead" "price" "price_to" "room" "most_links"];
    MeetInTurn "meet_in_turn" "New links" "One after another, agents look for somebody new and are linked with whom they found." ["seekers" "seek_rate" "finds" "way" "fare" "consent" "instead" "price" "price_to" "room" "most_links" "search_turns"];
    Upkeep "upkeep" "Links are paid for" "Agents pay for the links they want to keep." ["ends" "upkeep_to" "upkeep_turns"];
    Cut "cut" "Links end" "Some links go." ["ends" "unused_for" "needs_shared" "minds_cut" "end_turns"];
    Die "die" "Agents die" "Who has nothing left dies. If the rules say so, age, chance or a disaster takes others. Their links go with them." ["by_chance" "oldest" "buys_life" "disaster" "radius" "dead_to"];
    Hang "hang" "Those who only hang on die" "Then it is asked who hardly belongs to the network." ["hangers" "dead_to"];
    DieInTurn "die_in_turn" "One after another they die" "Who has nothing left, is too old or has bad luck dies, and its gap closes before the next one is asked." ["by_chance" "oldest" "buys_life" "disaster" "radius" "dead_to" "gap" "price" "price_to" "room" "most_links" "death_turns"];
    HangInTurn "hang_in_turn" "Those who only hang on die" "Then one after another is asked whether it hardly belongs to the network. Its gap closes before the next one is asked." ["hangers" "dead_to" "gap" "price" "price_to" "room" "most_links" "death_turns"];
    Break "break" "Pieces die" "Then it is asked which pieces are not linked with the rest." ["pieces" "small" "dead_to"];
    Close "close" "Gaps close" "The neighbours of the dead make new links." ["gap" "price" "price_to" "room" "most_links"];
    Change "change" "Minds change" "Some living minds change." ["living" "change" "mind_turns"];
    Nothing "nothing" "Nothing happens" "There is nothing to do here in this step." [];
    Trim "trim" "Too many links" "Who has more links than it may have must let go of some." ["room" "crowded" "most_links" "trim_turns"];
}

/// How a world stands at one moment. Every token is in exactly one place of it.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub agents: Vec<Being>,
    pub links: Vec<Tie>,
    /// Tokens on their way, and who had them.
    pub air: Vec<(u64, u32)>,
    /// Tokens that lie somewhere as a stake: whose, at whose place, how many. They are not counted at their agent.
    pub laid: Vec<(u64, u64, u32)>,
    /// Tokens in a pot at a place.
    pub pots: Vec<(u64, u32)>,
    /// The move that somebody chose towards a neighbour.
    pub moves: Vec<(u64, u64, u8)>,
    /// Tokens that left the world, less those that were made anew.
    pub outside: i64,
}
#[derive(Clone, Copy, Debug)]
pub struct Being { pub id: u64, pub tokens: u32, pub ground: u32, pub mind: u64, pub way: u64 }
/// A link, with the tokens that each end has bound in it.
#[derive(Clone, Copy, Debug)]
pub struct Tie { pub a: u64, pub b: u64, pub held: [u32; 2], pub width: u8 }

impl State {
    pub fn of(w: &World) -> State {
        let river = w.law.has(Phase::Flow) && w.law.flow == Runs::River;
        let who = w.in_order();
        let agents = who.iter().map(|&i| { let u = i as usize; Being { id: w.id[u], tokens: w.tokens[u], ground: w.ground[u], mind: w.mind[u].name, way: if river { w.way[u] } else { NOBODY } } }).collect();
        let mut links: Vec<Tie> = who.iter().flat_map(|&i| w.links[i as usize].iter().filter(move |l| w.name(i) < w.name(l.to)).map(move |l| Tie { a: w.name(i), b: w.name(l.to), held: [l.held as u32, w.links[l.to as usize][l.rev as usize].held as u32], width: l.width })).collect();
        links.sort_unstable_by_key(|l| (l.a, l.b));
        State { agents, links, air: w.on_the_way(), outside: w.reserve as i64 - w.made as i64, ..State::default() }
    }
    fn being(&mut self, id: u64) -> &mut Being { let k = self.agents.binary_search_by_key(&id, |a| a.id).expect("nobody has this name"); &mut self.agents[k] }
    /// Somebody puts tokens down at a neighbour.
    pub fn lay(&mut self, who: u64, at: u64, n: u32) { self.being(who).tokens -= n; self.laid.push((who, at, n)); }
    /// What lies at a place and what its own agent stakes there go into one pot. Each token lifts one from the ground.
    pub fn pool(&mut self, at: u64, own: u32) {
        let staked = own + self.laid.iter().filter(|l| l.1 == at).map(|l| l.2).sum::<u32>();
        self.laid.retain(|l| l.1 != at);
        let b = self.being(at);
        let lifted = staked.min(b.ground);
        b.tokens -= own;
        b.ground -= lifted;
        if staked > 0 { self.pots.push((at, staked + lifted)); }
    }

    /// All tokens, wherever they are. This is always as many as the world began with.
    pub fn total(&self) -> i64 { self.purses().values().sum() }

    fn purses(&self) -> BTreeMap<Spot, i64> {
        let mut all = BTreeMap::from([(Spot::Outside, self.outside)]);
        let mut put = |s: Spot, n: u32| if n > 0 { *all.entry(s).or_insert(0) += n as i64; };
        for a in &self.agents { put(Spot::Agent(a.id), a.tokens); put(Spot::Ground(a.id), a.ground); }
        for l in &self.links { put(Spot::Held(l.a, l.b), l.held[0]); put(Spot::Held(l.b, l.a), l.held[1]); }
        for &(a, n) in &self.air { put(Spot::Air(a), n); }
        for &(a, at, n) in &self.laid { put(Spot::Laid(a, at), n); }
        for &(a, n) in &self.pots { put(Spot::Pot(a), n); }
        all
    }
}

/// Where tokens can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Spot { Outside, Agent(u64), Ground(u64), Air(u64), Laid(u64, u64), Held(u64, u64), Pot(u64) }
impl Spot {
    /// To whom they belong there, or at whose place they are.
    fn owner(self) -> u64 { match self { Spot::Outside => NOBODY, Spot::Agent(a) | Spot::Ground(a) | Spot::Air(a) | Spot::Laid(a, _) | Spot::Held(a, _) | Spot::Pot(a) => a } }
    fn json(self) -> String {
        let (kind, a, b) = match self { Spot::Outside => (0, 0, 0), Spot::Agent(a) => (1, a, 0), Spot::Ground(a) => (2, a, 0), Spot::Air(a) => (3, a, 0), Spot::Laid(a, b) => (4, a, b), Spot::Held(a, b) => (5, a, b), Spot::Pot(a) => (6, a, 0) };
        format!("{kind},{},{}", short(a), short(b))
    }
}

/// Tokens that went from one spot to another. `turn` says when, within the picture.
#[derive(Clone, Copy, Debug)]
pub struct Move { pub from: Spot, pub to: Spot, pub n: u32, pub turn: u32 }

/// One picture: how the world stands after a part of a phase, and what happened since the one before.
#[derive(Clone, Debug)]
pub struct Picture { pub beat: usize, pub scene: Scene, pub state: State, pub moves: Vec<Move>, pub events: Vec<(u32, Event)>, pub turns: u32, /** Tokens whose way nobody told. There should be none. */ pub unexplained: u32 }

impl Picture {
    fn new(beat: usize, scene: Scene, before: &State, state: State, told: Vec<Event>) -> Picture {
        let (mut turn, mut events) = (0, vec![]);
        for e in told { if matches!(e, Event::Turn) { turn += 1; } else { events.push((u32::max(turn, 1) - 1, e)); } }
        let (moves, unexplained) = explain(scene, before, &state, &events);
        Picture { beat, scene, state, moves, events, turns: turn.max(1), unexplained }
    }
    /// Whether there is nothing to see.
    fn empty(&self) -> bool { self.moves.is_empty() && self.events.is_empty() && self.state.moves.is_empty() }
}

/// The way of every token between two states. First what was told. The rest stays with one owner, for example what it
/// has bound in a new link, or comes from outside or goes there.
fn explain(scene: Scene, before: &State, after: &State, events: &[(u32, Event)]) -> (Vec<Move>, u32) {
    let (mut has, goal) = (before.purses(), after.purses());
    let mut moves = vec![];
    // When each agent had its turn, for what is not told.
    let mut turns: HashMap<u64, u32> = HashMap::new();
    let told = |e: &Event| match *e { Event::Tokens { from, to, n } => Some((from, Spot::Agent(to), n)), Event::Ground { from, to, n } => Some((from, Spot::Ground(to), n)), _ => None };
    for (turn, e) in events {
        match *e { Event::Born { child, parent } => { turns.insert(child, *turn); turns.insert(parent, *turn); } Event::Linked(a, b) | Event::Cut(a, b) => for x in [a, b] { turns.entry(x).or_insert(*turn); }, Event::Walked { who, .. } => { turns.entry(who).or_insert(*turn); } _ => {} }
    }
    // Those with a name come first: what they had must not be taken for that of others.
    for named in [true, false] { for (turn, e) in events {
        let Some((from, to, mut left)) = told(e).filter(|t| (t.0 != NOBODY) == named) else { continue };
        let at = to.owner();
        let ground = matches!(e, Event::Ground { .. });
        let mut sources: Vec<Spot> = if named { vec![Spot::Laid(from, at), Spot::Pot(from), Spot::Air(from)] } else if scene == Scene::Eat { vec![Spot::Ground(at)] } else { has.keys().copied().filter(|s| matches!(s, Spot::Air(_))).collect() };
        sources.push(match named { true if ground => Spot::Ground(from), true => Spot::Agent(from), false => Spot::Outside });
        let last = sources.len() - 1;
        for (k, s) in sources.into_iter().enumerate() {
            let there = has.get(&s).copied().unwrap_or(0);
            let n = if k == last { left } else { (left as i64).min(there.max(0)) as u32 };
            if n == 0 { continue; }
            has.insert(s, there - n as i64);
            *has.entry(to).or_insert(0) += n as i64;
            moves.push(Move { from: s, to, n, turn: *turn });
            left -= n;
        }
    } }
    let spots: Vec<Spot> = has.keys().chain(goal.keys()).copied().collect();
    let mut open: Vec<(Spot, i64)> = spots.into_iter().map(|s| (s, goal.get(&s).unwrap_or(&0) - has.get(&s).unwrap_or(&0))).filter(|x| x.1 != 0).collect();
    open.sort_unstable();
    open.dedup();
    let mut unexplained = 0;
    // Stakes go into the pot where they lie. Then what stays with one owner, then what comes from outside or goes there. Nothing else should be left.
    for round in 0..4 {
        for a in 0..open.len() { for b in 0..open.len() {
            let ((s, less), (t, more)) = (open[a], open[b]);
            let fits = match round { 0 => matches!((s, t), (Spot::Laid(_, at), Spot::Pot(p)) if at == p), 1 => s.owner() == t.owner(), 2 => s == Spot::Outside || t == Spot::Outside, _ => true };
            if less >= 0 || more <= 0 || !fits { continue; }
            let n = more.min(-less);
            open[a].1 += n;
            open[b].1 -= n;
            if round == 3 { unexplained += n as u32; }
            let turn = [s, t].iter().filter_map(|x| turns.get(&x.owner())).copied().max().unwrap_or(0);
            moves.push(Move { from: s, to: t, n: n as u32, turn });
        } }
    }
    (moves, unexplained)
}

/// A step, picture by picture.
pub struct Slow { pub step: u64, pub before: State, pub pictures: Vec<Picture>, /** The state after it in one number: the same as without anybody watching. */ pub after: u64 }

impl World {
    /// Plays one step and keeps a picture of every part of it. Every phase of it has at least one.
    pub fn slow_step(&mut self) -> Slow {
        let (step, before) = (self.step, State::of(self));
        self.story = Some(vec![]);
        self.step();
        let (mut pictures, mut told, mut beat): (Vec<Picture>, Vec<Event>, usize) = (vec![], vec![], BEGIN);
        // The end of the step closes the last phase.
        for e in self.story.take().unwrap().into_iter().chain([Event::Beat(END)]) {
            let last = pictures.last().map_or(&before, |p: &Picture| &p.state);
            match e {
                Event::Beat(next) => {
                    assert!(told.is_empty(), "something happened that no picture shows: {told:?}");
                    if beat < BEGIN && pictures.last().is_none_or(|p| p.beat != beat) { let still = Picture::new(beat, Scene::Nothing, last, last.clone(), vec![]); pictures.push(still); }
                    beat = next;
                }
                Event::Scene(scene, state) => { let p = Picture::new(beat, scene, last, *state, std::mem::take(&mut told)); pictures.push(p); }
                e => told.push(e),
            }
        }
        // Parts in which nothing happened are left out, unless the whole phase did nothing.
        let busy: Vec<usize> = pictures.iter().filter(|p| !p.empty()).map(|p| p.beat).collect();
        let mut quiet = vec![];
        pictures.retain(|p| !p.empty() || !busy.contains(&p.beat) && !quiet.contains(&p.beat) && { quiet.push(p.beat); true });
        Slow { step, before, pictures, after: self.fingerprint() }
    }
}

// ---------------------------- for the page

/// A name short enough for JavaScript to read it as a whole number.
pub fn short(id: u64) -> u64 { id >> 12 }

fn list(all: impl IntoIterator<Item = String>) -> String { format!("[{}]", all.into_iter().collect::<Vec<_>>().join(",")) }

impl State {
    fn json(&self) -> String {
        let agents = list(self.agents.iter().map(|a| format!("[{},{},{},{},{}]", short(a.id), a.tokens, a.ground, a.mind >> 40, short(a.way))));
        let links = list(self.links.iter().map(|l| format!("[{},{},{},{},{}]", short(l.a), short(l.b), l.held[0], l.held[1], l.width)));
        let three = |v: &[(u64, u64, u32)]| list(v.iter().map(|x| format!("[{},{},{}]", short(x.0), short(x.1), x.2)));
        let two = |v: &[(u64, u32)]| list(v.iter().map(|x| format!("[{},{}]", short(x.0), x.1)));
        let choices: Vec<(u64, u64, u32)> = self.moves.iter().map(|m| (m.0, m.1, m.2 as u32)).collect();
        format!("\"agents\":{agents},\"links\":{links},\"air\":{},\"laid\":{},\"pots\":{},\"choices\":{},\"outside\":{}", two(&self.air), three(&self.laid), two(&self.pots), three(&choices), self.outside)
    }
}
impl Picture {
    fn json(&self) -> String {
        let of = |pick: &dyn Fn(&Event) -> Option<[u64; 3]>| list(self.events.iter().filter_map(|(turn, e)| pick(e).map(|[a, b, c]| format!("[{},{},{},{turn}]", short(a), short(b), short(c)))));
        format!("{{\"beat\":{},\"scene\":\"{}\",{},\"moves\":{},\"linked\":{},\"cut\":{},\"born\":{},\"minds\":{},\"won\":{},\"walks\":{},\"turns\":{},\"unexplained\":{}}}", self.beat, SCENES[self.scene as usize].0, self.state.json(),
            list(self.moves.iter().map(|m| format!("[{},{},{},{}]", m.from.json(), m.to.json(), m.n, m.turn))),
            of(&|e| if let Event::Linked(a, b) = *e { Some([a, b, 0]) } else { None }), of(&|e| if let Event::Cut(a, b) = *e { Some([a, b, 0]) } else { None }),
            of(&|e| if let Event::Born { child, parent } = *e { Some([child, parent, 0]) } else { None }), of(&|e| if let Event::Mind { of, from } = *e { Some([of, from, 0]) } else { None }),
            of(&|e| if let Event::Won { over, by } = *e { Some([over, by, 0]) } else { None }), of(&|e| if let Event::Walked { who, from, to } = *e { Some([who, from, to]) } else { None }), self.turns, self.unexplained)
    }
}
impl Slow {
    pub fn json(&self) -> String { format!("{{\"step\":{},\"state\":\"{:016x}\",\"before\":{{{}}},\"pictures\":{}}}", self.step, self.after, self.before.json(), list(self.pictures.iter().map(Picture::json))) }
}

/// More agents than this nobody can follow.
const CROWD: usize = 60;

/// The first steps of a world. It ends sooner if the world dies or becomes too large to follow.
pub fn film(law: &Law, steps: u64) -> Vec<Slow> {
    let (mut w, mut out) = (World::new(law.clone()), vec![]);
    while w.step < steps && !w.over() && w.live.len() <= CROWD { out.push(w.slow_step()); }
    out
}
pub fn film_json(law: &Law, steps: u64) -> String { list(film(law, steps).iter().map(Slow::json)) }

/// So many agents and tokens a world may have at its start to be shown as it is.
const FEW: (u32, u32) = (24, 600);
const STEPS: u64 = 24;

impl Law {
    /// The same rules in a world so small that one can follow every token. Of a few seeds it takes the first one in which
    /// all that can happen does happen, or else the one in which most does.
    pub fn small(&self) -> Law {
        if self.founders() <= FEW.0 && self.tokens <= FEW.1 { return self.clone(); }
        let mut l = self.clone();
        let founders = self.founders().min(12);
        l.founders = Many::Number(founders);
        // A child must be possible: who begins has enough for itself and one more.
        l.tokens = 96.max(founders * (2 * self.least_child.min(100) + 2));
        l.ring = self.ring.min(if founders > 6 { 4 } else { 2 });
        let less = |n: u32, most: u32| if n == 0 { 0 } else { ((n as u64 * l.tokens as u64).div_ceil(self.tokens as u64) as u32).clamp(1, most.max(1)) };
        (l.new_tokens, l.springs) = (less(self.new_tokens, l.tokens / 8), self.springs.min(3));
        (l.small, l.radius) = (self.small.min(2), self.radius.min(1));
        l.quiet();
        let mut best: Option<(usize, u64)> = None;
        for k in 0..12 {
            l.seed = self.seed.wrapping_add(k);
            let all = film(&l, STEPS);
            let mut seen: Vec<(usize, u8)> = all.iter().flat_map(|s| s.pictures.iter().filter(|p| !p.empty()).map(|p| (p.beat, p.scene as u8))).collect();
            seen.sort_unstable();
            seen.dedup();
            // A world that lives on counts more than one part that is missing.
            let score = 2 * seen.len() + 3 * (all.len() as u64 == STEPS) as usize;
            if best.is_none_or(|b| score > b.0) { best = Some((score, l.seed)); }
        }
        l.seed = best.unwrap().1;
        l
    }

    /// The parts of a step in this world, as JSON: for each its beat, its phase, how often it comes, its rules, and whether agents act one after another in it.
    pub fn parts(&self) -> String {
        let rules = |own: &str, more: &[&'static str]| -> String {
            let group = TABLE.iter().filter(|s| own.contains(&s.at[..1])).map(|s| s.name);
            let mut names: Vec<&str> = group.chain(more.iter().copied()).filter(|n| (find(n).unwrap().idle)(self).is_none()).collect();
            // Where a phase sends tokens to the springs, it also says how many there are.
            let to = [("lost_to", self.lost_to), ("upkeep_to", self.upkeep_to), ("price_to", self.price_to), ("dead_to", self.dead_to)];
            if !names.contains(&"springs") && to.iter().any(|(n, to)| *to == To::Springs && names.contains(n)) { names.push("springs"); }
            list(names.into_iter().map(|n| format!("{n:?}")))
        };
        let part = |beat: usize, letter: &str, title: &str, every: u32, first: u32, turn: bool, rules: String| format!("{{\"beat\":{beat},\"phase\":{letter:?},\"title\":{title:?},\"every\":{every},\"first\":{first},\"turn\":{turn},\"rules\":{rules}}}");
        let mut out = vec![];
        // In a step with the phase Income agents pick up in that phase.
        if self.to_ground() && !self.order.0.iter().any(|b| b.phase == Phase::Income && b.every == 1) { out.push(part(BEGIN, "", "The step begins", 1, 0, false, rules("", &["bite"]))); }
        let links: &[&str] = &["price", "price_to", "room", "most_links"];
        for (k, b) in self.order.0.iter().enumerate() {
            let own = GROUPS.iter().find(|g| g.phase == Some(b.phase)).map_or("", |g| g.letters);
            let more: Vec<&str> = match b.phase {
                Phase::Income => vec!["bite"],
                Phase::Flow | Phase::Gifts => vec![],
                Phase::Contest => if self.room == Room::Bound { vec!["mistakes", "room"] } else { vec!["mistakes"] },
                Phase::Births => [&["mistakes"], links].concat(),
                Phase::Search => links.to_vec(),
                Phase::Ends => vec![],
                Phase::Deaths => if self.gap == Gap::Open { vec![] } else { links.to_vec() },
                Phase::Minds => if self.change == Change::Mistake { vec!["living", "change", "mind_turns"] } else { vec!["living", "change", "mind_turns", "mistakes"] },
            };
            let turn = self.turns(b.phase.letter()) != Turns::Together || b.phase == Phase::Ends && self.upkeep_turns != Turns::Together || b.phase == Phase::Contest && self.contest != Fight::Moves && self.split.in_turn();
            out.push(part(k, &b.phase.letter().to_string(), b.phase.title(), b.every, b.first, turn, rules(own, &more)));
        }
        if self.room != Room::Free || self.most_links > 0 { out.push(part(END, "", "The step ends", 1, 0, self.crowded == Crowded::Hand && self.room != Room::Free || self.trim_turns != Turns::Together, rules("", &["room", "crowded", "trim_turns", "most_links"]))); }
        list(out)
    }

    /// The words for all scenes in this world, as JSON.
    pub fn scenes(&self) -> String {
        format!("{{{}}}", SCENES.iter().map(|(word, title, says, rules)| {
            // Which move beats which is the only thing about a game that a picture needs. In a game nothing is staked.
            let says = match *word {
                "choose" => format!("{says}{}", self.beats()),
                "decide" if self.contest == Fight::Moves => "The two moves on each link meet, everywhere at the same moment. Who loses pays a token, if it has one.".into(),
                "decide_in_turn" if self.contest == Fight::Moves => "The two moves on a link meet. Who loses pays a token, if it has one, and the winner's mind moves in. Then the next link has its turn.".into(),
                _ => says.to_string(),
            };
            // Who leaves an open gap makes no links.
            let links = !(self.gap == Gap::Open && matches!(*word, "die_in_turn" | "hang_in_turn"));
            let open = list(rules.iter().filter(|r| links || !["price", "price_to", "room", "most_links"].contains(r)).filter(|r| (find(r).unwrap().idle)(self).is_none()).map(|r| format!("{r:?}")));
            format!("\"{word}\":{{\"title\":{title:?},\"says\":{:?},\"rules\":{open}}}", says)
        }).collect::<Vec<_>>().join(","))
    }
    fn beats(&self) -> String {
        let game = &crate::games::all()[self.game as usize];
        let all: Vec<String> = (0..game.moves as usize).flat_map(|a| (0..game.moves as usize).filter(move |&b| game.beats[a][b] > 0).map(move |b| format!("{a} beats {b}"))).collect();
        if all.is_empty() { " In this game no move beats another.".into() } else { format!(" In this game {}. Otherwise nobody loses.", all.join(", ")) }
    }

    /// All that the page Learn must know before it shows a step.
    pub fn learned(&self) -> String {
        let small = self.small();
        format!("{{\"address\":{:?},\"told\":{},\"small\":{:?},\"less\":{},\"parts\":{},\"scenes\":{}}}", self.number(), self.told(), small.number(), small.told(), self.parts(), self.scenes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::number::tests::drawn;

    #[test]
    fn every_token_can_be_followed_and_watching_changes_nothing() {
        let mut seen = std::collections::HashSet::new();
        for k in 0..600 {
            let law = drawn(k);
            let (mut w, mut alone) = (World::new(law.clone()), World::new(law.clone()));
            while w.step < 10 && !w.over() {
                let slow = w.slow_step();
                alone.step();
                let number = law.number();
                assert_eq!(slow.after, alone.fingerprint(), "{number}: watching changed step {}", slow.step);
                for (b, _) in law.order.at(slow.step) { assert!(slow.pictures.iter().any(|p| p.beat == b), "{number}: phase {b} has no picture"); }
                for p in &slow.pictures {
                    assert_eq!(p.state.total(), law.tokens as i64, "{number}, step {}: tokens are missing in {:?}", slow.step, p.scene);
                    assert_eq!(p.unexplained, 0, "{number}, step {}: in {:?} tokens moved and nobody knows how: {:?}", slow.step, p.scene, p.moves);
                    if !p.empty() { seen.insert(p.scene as usize); }
                }
            }
        }
        let missing: Vec<&str> = (0..SCENES.len()).filter(|&k| !seen.contains(&k) && k != Scene::Nothing as usize).map(|k| SCENES[k].0).collect();
        assert!(missing.is_empty(), "never seen: {missing:?}");
    }

    #[test]
    fn scenes_name_settings_and_small_copies_are_whole() {
        for s in SCENES { for r in s.3 { assert!(find(r).is_some(), "{r}"); } }
        for e in crate::life::number::EXAMPLES { let l = Law::read(e.0).unwrap().small(); assert_eq!(Law::read(&l.number()).unwrap(), l); }
        for k in 0..60 { let l = drawn(k).small(); assert_eq!(Law::read(&l.number()).unwrap_or_else(|e| panic!("{e}: {}", l.number())), l); }
    }
}
