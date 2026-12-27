//! One string says which world is played, whatever its rules are.
//!
//! It begins with a start: `B1`, `B2` or `gol-1` of the first Graph of Life, or
//! one of our laws (`321213222`, with or without its letters behind it). Then
//! come settings, each `name=value`: `B2,contested=food,seed=3`.
//!
//! Six parts of a world can be played by the rules of either project: `round`,
//! `contested`, `births`, `links`, `deaths` and `minds`. Every setting of the
//! first Graph of Life is here under the name and with the values it had there,
//! and ours stand beside them (`OURS`). Where two rules are only alike, both
//! are here, under different names. A world that is purely one of our laws has
//! its short address (`law.rs`), so no world has two names.

use crate::law::{self, Law, Spec};

/// A value of a setting, as it is written. Where only some values are allowed, `ALL` names them.
pub trait Says {
    const ALL: &'static [&'static str] = &[];
    fn say(&self) -> String;
}
impl Says for bool { const ALL: &'static [&'static str] = &["off", "on"]; fn say(&self) -> String { Self::ALL[*self as usize].into() } }
impl Says for u32 { fn say(&self) -> String { self.to_string() } }
impl Says for u64 { fn say(&self) -> String { self.to_string() } }
impl Says for usize { fn say(&self) -> String { self.to_string() } }
impl Says for f64 { fn say(&self) -> String { self.to_string() } }
impl Says for Vec<usize> { fn say(&self) -> String { self.iter().map(usize::to_string).collect::<Vec<_>>().join("-") } }

/// An option with a name for each of its values.
macro_rules! choices {
    ($($(#[$doc:meta])* $name:ident { $($value:ident = $text:literal),+ $(,)? })+) => { $(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($value),+ }
        impl Says for $name {
            const ALL: &'static [&'static str] = &[$($text),+];
            fn say(&self) -> String { match self { $($name::$value => $text),+ }.into() }
        }
        impl $name {
            fn parse(text: &str) -> Option<$name> { match text { $($text => Some($name::$value),)+ _ => None } }
        }
    )+ };
}

choices! {
    Kind { Float = "float", Half = "float16", Binary = "binary" }
    Curve { Sigmoid = "sigmoid", Tanh = "tanh" }
    /// Who takes a place: the largest stake or a coalition against it, or whom chance picks by the stakes.
    Contest { Largest = "largest", Lottery = "lottery" }
    /// All tokens at once, or token by token with the poorest or the richest first.
    Allocation { Full = "full", Weakest = "weakest_first", Strongest = "strongest_first" }
    RevoltTokens { Both = "both", Separate = "separate" }
    WealthGuard { Off = "off", Heads = "heads", Limit = "limit", Level = "level" }
    Cull { Largest = "largest", Off = "off" }
    Source { Off = "off", Node = "node" }
    Sink { Off = "off", Agents = "agents" }
    Network { Free = "free", Fixed = "fixed" }
    Pool { Off = "off", Genotype = "genotype", Family = "family" }
    PruneAfter { Game = "blotto", Birth = "reproduction", Both = "both", Never = "never" }
    Window { Phase = "phase", Iteration = "iteration" }
    /// Who gets what the dead held.
    Heirs { Uniform = "uniform", ByTokens = "by_tokens", Poorest = "poorest", Newborns = "newborns", Parents = "parents", Children = "children", Local = "local" }
    ChildFloor { Fixed = "fixed", Neighbours = "neighbours" }
    Mates { Any = "any", Parents = "parents" }
    SelfMessage { Own = "own", Largest = "largest" }
    Search { Off = "off", Jump = "jump", Walk = "walk", Reach = "reach" }
    Steering { Random = "random", Looking = "looking" }
    Consent { Mutual = "mutual", Forced = "forced" }
    Upkeep { Off = "off", PaidOrUsed = "paid_or_used", PaidOnly = "paid_only" }
    UpkeepTo { End = "end", Estate = "estate" }
    LinkCut { Off = "off", Either = "either", Both = "both" }
    IslandBirths { Joined = "joined", Mutant = "mutant", Always = "always" }
    IslandStakes { Summed = "summed", Alone = "alone" }
    IslandTokens { Node = "node", Island = "island" }
    IslandKeeps { Nodes = "nodes", Tokens = "tokens" }
    IslandSplit { Changed = "changed", Chance = "chance" }
    IslandMutation { Island = "island", Node = "node", Births = "births", Split = "split" }
}

/// `settings!` writes the fields and their reading once, so that no setting can be known in one place and not in the other.
macro_rules! settings {
    ($($name:ident: $type:ty = $value:expr, $read:expr;)+) => {
        #[derive(Clone, Debug)]
        pub struct Rules {
            /// Who plays each part, and the settings that are ours.
            pub parts: Parts,
            pub spec: Spec,
            $(pub $name: $type,)+
        }
        impl Rules {
            /// `gol-1`: the first project's frozen defaults.
            fn frozen() -> Rules { Rules { parts: Parts::FIRST, spec: { let mut s = Spec::plain(); s.law.pass = 0; s }, $($name: $value,)+ } }
            /// Every setting: its name, the values it may take (none: any number), and what it is here.
            pub fn all(&self) -> Vec<(&'static str, &'static [&'static str], String)> { vec![$((stringify!($name), <$type as Says>::ALL, self.$name.say())),+] }
            fn known(name: &str) -> bool { [$(stringify!($name)),+].contains(&name) }
            fn set(&mut self, name: &str, value: &str) -> Option<()> {
                match name { $(stringify!($name) => { let read: fn(&str) -> Option<$type> = $read; self.$name = read(value)?; })+ _ => return None }
                Some(())
            }
        }
    };
}

fn number<T: std::str::FromStr>(v: &str) -> Option<T> { v.parse().ok() }
fn yes(v: &str) -> Option<bool> { match v { "on" | "true" => Some(true), "off" | "false" => Some(false), _ => None } }
fn list(v: &str) -> Option<Vec<usize>> { v.split('-').map(|x| x.parse().ok()).collect() }

settings! {
    brain_kind: Kind = Kind::Float, Kind::parse;
    exchange_messages: bool = true, yes;
    message_prepass: bool = true, yes;
    allow_handover: bool = true, yes;
    allow_revolutions: bool = true, yes;
    random_decisions: bool = false, yes;
    tokens_created_per_phase: u32 = 0, number;
    allow_gifting: bool = false, yes;
    prune_after: PruneAfter = PruneAfter::Game, PruneAfter::parse;
    inactive_window: Window = Window::Phase, Window::parse;
    redistribution: Heirs = Heirs::Uniform, Heirs::parse;
    mutate_on_replication: bool = false, yes;
    inherited_step: bool = false, yes;
    incumbency: f64 = 1.0, number;
    birth_links: usize = 0, number;
    mend_on_death: bool = false, yes;
    prune_needs: usize = 0, number;
    valence: usize = 0, number;
    keep_home: f64 = 0.0, number;
    max_age: u32 = 0, number;
    min_child: u32 = 1, number;
    child_floor: ChildFloor = ChildFloor::Fixed, ChildFloor::parse;
    mix_at_birth: bool = false, yes;
    mix_mates: Mates = Mates::Any, Mates::parse;
    buy_life: bool = false, yes;
    self_message: SelfMessage = SelfMessage::Own, SelfMessage::parse;
    link_search: Search = Search::Off, Search::parse;
    link_steering: Steering = Steering::Random, Steering::parse;
    link_consent: Consent = Consent::Mutual, Consent::parse;
    hidden_activation: Curve = Curve::Sigmoid, Curve::parse;
    contest: Contest = Contest::Largest, Contest::parse;
    mate_pays: bool = false, yes;
    link_token: bool = false, yes;
    link_upkeep: Upkeep = Upkeep::Off, Upkeep::parse;
    upkeep_to: UpkeepTo = UpkeepTo::End, UpkeepTo::parse;
    allocation: Allocation = Allocation::Full, Allocation::parse;
    revolt_tokens: RevoltTokens = RevoltTokens::Both, RevoltTokens::parse;
    wealth_guard: WealthGuard = WealthGuard::Off, WealthGuard::parse;
    cull: Cull = Cull::Largest, Cull::parse;
    source: Source = Source::Off, Source::parse;
    sink: Sink = Sink::Off, Sink::parse;
    sense_time: bool = false, yes;
    sense_last_game: bool = false, yes;
    sense_gifts: bool = false, yes;
    locks: bool = false, yes;
    network: Network = Network::Free, Network::parse;
    pool: Pool = Pool::Off, Pool::parse;
    islands: bool = false, yes;
    islands_births: IslandBirths = IslandBirths::Joined, IslandBirths::parse;
    islands_stakes: IslandStakes = IslandStakes::Summed, IslandStakes::parse;
    islands_tokens: IslandTokens = IslandTokens::Node, IslandTokens::parse;
    islands_keeps: IslandKeeps = IslandKeeps::Nodes, IslandKeeps::parse;
    islands_split: IslandSplit = IslandSplit::Changed, IslandSplit::parse;
    islands_mutation: IslandMutation = IslandMutation::Island, IslandMutation::parse;
    game: bool = true, yes;
    link_cut: LinkCut = LinkCut::Off, LinkCut::parse;
    total_tokens: u32 = 10_000, number;
    n_nodes: usize = 0, number;
    k_neighbors: usize = 0, number;
    rewire_p: f64 = 0.2, number;
    hidden_layers: Vec<usize> = vec![50, 45, 40, 35, 30], list;
    brain_bits: usize = 16, number;
    message_amount: usize = 5, number;
    random_input_amount: usize = 5, number;
    mutation_probability: f64 = 0.5, number;
    mutation_noise_std: f64 = 0.2, number;
    mutation_sparsity: f64 = 0.1, number;
    mutation_numbers: usize = 0, number;
    tag_rate: f64 = 0.0, number;
    extinction_threshold: usize = 20, number;
    seed: u64 = 1, number;
}

const B1: &str = "brain_kind=float16 message_amount=30 mutation_probability=0.2";
const B2: &str = "hidden_layers=16 message_amount=8 message_prepass=off allow_handover=off mutate_on_replication=on incumbency=1.5 birth_links=2 \
                  mend_on_death=on prune_needs=2 valence=8 keep_home=0.3 max_age=100 min_child=10";

/// Which parts are played by the rules of the first Graph of Life. The others are played by ours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parts {
    /// Births, then the contest, each with its deaths. Ours: contest, births, links, deaths.
    pub round: bool,
    /// Everybody divides its tokens as it likes between its own place and its neighbours'.
    pub contested: bool,
    /// Everybody gives a child as many tokens as it likes, and says whom it is linked to.
    pub births: bool,
    /// Links over which nothing went lapse; and links that are paid for, cut or searched for.
    pub links: bool,
    /// Ages, gaps closed by a ring, one piece kept, and heirs of many kinds.
    pub deaths: bool,
    /// Neural nets with numbers, in place of our small minds.
    pub minds: bool,
}

impl Parts {
    pub const FIRST: Parts = Parts { round: true, contested: true, births: true, links: true, deaths: true, minds: true };
    pub const OURS: Parts = Parts { round: false, contested: false, births: false, links: false, deaths: false, minds: false };
    /// Whether agents need what only the rules of the first project use.
    pub fn any(&self) -> bool { *self != Parts::OURS }
}

/// One of our settings: its name, the words for its values, the letter of the
/// short address or the digit of the law, and the parts that read it.
pub struct Ours { pub name: &'static str, pub words: &'static [&'static str], letter: &'static str, pub read_by: &'static [&'static str] }

const fn ours(name: &'static str, words: &'static [&'static str], letter: &'static str, read_by: &'static [&'static str]) -> Ours { Ours { name, words, letter, read_by } }

/// The first word of a part is always the rule of the first Graph of Life.
/// Where there are no words, the value is a number.
pub const OURS: [Ours; 31] = [
    ours("round", &["births_first", "contest_first"], "", &[]),
    ours("contested", &["shares", "nothing", "moves", "links", "places", "food"], "C", &[]),
    ours("births", &["shares", "enough", "choice", "win"], "B", &[]),
    ours("links", &["lapse", "stay", "step_on", "cut", "step_on_and_cut", "buy", "buy_and_step_on", "buy_and_cut", "buy_step_on_and_cut"], "L", &[]),
    ours("deaths", &["estate", "join_hands", "one_heir", "largest_piece", "no_passage"], "X", &[]),
    ours("minds", &["brain", "0", "1", "2", "3", "4", "5", "6", "7"], "m", &[]),
    ours("winner", &["larger", "lottery", "coalition"], "D", &["contested"]),
    ours("lost", &["back", "winner", "ground", "neighbours"], "F", &["contested"]),
    ours("passes", &["nothing", "tokens", "signals", "both"], "P", &["contested"]),
    ours("child_links", &["parent", "handed_over", "one_more", "many", "chosen"], "H", &["births"]),
    ours("link_cost", &["room", "locked", "nothing"], "K", &["contested", "births", "links", "deaths"]),
    ours("game_of_moves", &[], "g", &["contested"]),
    ours("mistakes", &[], "u", &["minds"]),
    ours("rival", &[], "r", &["minds"]),
    ours("founders", &[], "f", &["round"]),
    ours("ring_links", &[], "q", &["round"]),
    ours("ring_moved", &[], "p", &["round"]),
    ours("wear", &[], "w", &["contested"]),
    ours("springs", &[], "e", &["contested"]),
    ours("veins", &[], "v", &["contested"]),
    ours("trades", &[], "y", &["contested"]),
    ours("home_counts", &[], "h", &["contested"]),
    ours("heads_count", &[], "n", &["contested"]),
    ours("catch_minds", &[], "i", &["contested"]),
    ours("living_minds", &[], "l", &["contested"]),
    ours("two_parents", &[], "b", &["births"]),
    ours("least_child", &[], "c", &["births"]),
    ours("die_by_chance", &[], "a", &["deaths"]),
    ours("trial", &[], "d", &["deaths", "births", "links"]),
    ours("strangers_meet", &[], "j", &["deaths"]),
    ours("crumbs", &[], "k", &["deaths"]),
];

/// Which parts of the first project read its settings. A setting no part reads is refused: it would only give a world a second name.
const READ_BY: [(&[&str], &[&str]); 8] = [
    (&["brain_kind", "exchange_messages", "message_prepass", "hidden_activation", "hidden_layers", "brain_bits", "message_amount", "random_input_amount", "random_decisions", "mutation_probability", "mutation_noise_std",
       "mutation_sparsity", "mutation_numbers", "inherited_step", "self_message", "sense_time", "sense_last_game", "tag_rate"], &["minds"]),
    (&["locks", "allow_revolutions", "incumbency", "contest", "allocation", "revolt_tokens", "wealth_guard", "pool", "game"], &["contested"]),
    (&["allow_handover", "allow_gifting", "sense_gifts", "birth_links", "min_child", "child_floor", "mix_at_birth", "mix_mates", "mate_pays"], &["births"]),
    (&["prune_after", "inactive_window", "prune_needs", "link_upkeep", "upkeep_to", "link_cut", "link_search", "link_steering", "link_consent"], &["links"]),
    (&["redistribution", "mend_on_death", "cull", "max_age", "buy_life", "source", "tokens_created_per_phase"], &["deaths"]),
    (&["n_nodes", "k_neighbors", "rewire_p", "sink", "extinction_threshold"], &["round"]),
    (&["mutate_on_replication"], &["births", "contested"]),
    (&["valence", "keep_home"], &["births", "contested", "links"]),
];

/// These can be added to any world.
const ALWAYS: [&str; 5] = ["passes", "living_minds", "rival", "total_tokens", "seed"];

const DIGITS: &str = "CDFPBHXLK";

/// The four digits of the law that name a part, and the value that stands for the rule of the first Graph of Life there.
const THEIRS: [(char, &str, u8); 4] = [('C', "contested", 5), ('B', "births", 3), ('X', "deaths", 4), ('L', "links", 8)];

/// The settings of the first Graph of Life in the number of a world, in blocks:
/// a capital letter, then one digit for each setting that has a list of values
/// (the place in that list, from 0), then a small letter and a value for each
/// that takes a number. `-C0100i1.5` is a contest with other values for the
/// second digit and for the incumbency. What is as in `gol-1` is left out: digits at the
/// end, numbers, whole blocks. New settings go to the end of a block, so that
/// every number keeps its meaning.
type Block = (char, &'static [&'static str], &'static [(char, &'static str)]);
const BLOCKS: [Block; 7] = [
    ('S', &["sink", "network"], &[('n', "n_nodes"), ('k', "k_neighbors"), ('r', "rewire_p"), ('e', "extinction_threshold")]),
    ('C', &["contest", "allow_revolutions", "revolt_tokens", "wealth_guard", "allocation", "pool", "locks", "game"], &[('i', "incumbency"), ('k', "keep_home"), ('t', "tag_rate")]),
    ('B', &["allow_handover", "mutate_on_replication", "child_floor", "mix_at_birth", "mix_mates", "mate_pays", "allow_gifting"], &[('l', "birth_links"), ('c', "min_child")]),
    ('X', &["mend_on_death", "cull", "redistribution", "buy_life", "source"], &[('a', "max_age"), ('n', "tokens_created_per_phase")]),
    ('L', &["prune_after", "inactive_window", "link_cut", "link_search", "link_steering", "link_consent", "link_upkeep", "upkeep_to", "link_token"], &[('n', "prune_needs"), ('v', "valence")]),
    ('M', &["brain_kind", "exchange_messages", "message_prepass", "hidden_activation", "self_message", "sense_time", "sense_last_game", "sense_gifts", "inherited_step", "random_decisions"],
          &[('h', "hidden_layers"), ('w', "message_amount"), ('r', "random_input_amount"), ('p', "mutation_probability"), ('s', "mutation_sparsity"), ('d', "mutation_noise_std"), ('n', "mutation_numbers"), ('b', "brain_bits")]),
    ('I', &["islands", "islands_births", "islands_stakes", "islands_tokens", "islands_keeps", "islands_split", "islands_mutation"], &[]),
];

impl Rules {
    /// One of our laws, as a world like any other.
    pub fn law(spec: Spec) -> Rules {
        let mut r = Rules::frozen();
        (r.parts, r.spec) = (Parts::OURS, spec);
        (r.total_tokens, r.seed) = (spec.tokens, spec.seed);
        r
    }

    /// A start, then settings by their names: `B2 valence=0 seed=3` or `321213222,contested=shares,seed=3`.
    pub fn parse(text: &str) -> Result<Rules, String> {
        let mut words = text.split([' ', ',']).filter(|w| !w.is_empty());
        let mut changed: Vec<&str> = vec![];
        let base = words.next().unwrap_or("");
        let mut r = Rules::frozen();
        let given = match base {
            "gol-1" => String::new(),
            "B1" => B1.into(),
            "B2" => format!("{B1} {B2}"),
            _ if Rules::beyond(base) => { r = Rules::from_number(base)?; String::new() }
            _ if base.starts_with(|c: char| c.is_ascii_digit()) => { r = Rules::law(Spec::parse(base)?); String::new() }
            _ => return Err(format!("a world begins with its number or with gol-1, B1 or B2, not {base:?}")),
        };
        for word in given.split_whitespace() { let (name, value) = word.split_once('=').unwrap(); r.set(name, value).unwrap(); }
        for word in words {
            let (name, value) = word.split_once('=').ok_or(format!("{word:?} is no setting=value"))?;
            let bad = || format!("{name:?} is no setting here, or {value:?} does not fit it");
            if Rules::known(name) { r.set(name, value).ok_or_else(bad)?; } else { r.set_ours(name, value).ok_or_else(bad)?; }
            if name.starts_with("islands_") { r.islands = true; }
            changed.push(name);
        }
        for name in &changed {
            if !r.reads(name) { return Err(format!("nothing in this world reads {name}: it belongs to a part that is played by the other rules")); }
        }
        // Small minds are not asked whether a link is handed over to a child.
        if !r.parts.minds && !changed.contains(&"allow_handover") { r.allow_handover = false; }
        (r.spec.tokens, r.spec.seed) = (r.total_tokens, r.seed);
        if !r.parts.any() { return Ok(Rules::law(r.spec.checked()?)); }
        if r.n_nodes == 0 { r.n_nodes = (r.total_tokens / 100) as usize; }
        if r.k_neighbors == 0 { r.k_neighbors = (r.n_nodes / 100).max(5); }
        if let Some(why) = r.wrong().or_else(|| r.unlike()) { return Err(why.into()); }
        r.quiet();
        r.fold();
        // Between the parts of one project nothing of ours is asked for.
        if r.parts != Parts::FIRST { let mind = r.spec.mind; if r.parts.minds { r.spec.mind = if r.spec.rival == Some(2) { 4 } else { 2 }; } r.spec = r.spec.checked()?; if r.parts.minds { r.spec.mind = mind; } }
        Ok(r)
    }

    /// What nothing in this world asks for has its usual value. So it can change nothing, and the number of the world need not name it.
    fn quiet(&mut self) {
        for (name, _, usual) in Rules::frozen().all() {
            if !self.matters(name) { self.set(name, &usual); }
        }
        // Here the usual value is a question. Where nobody asks it, it is off.
        if !self.matters("allow_handover") { self.allow_handover = false; }
    }

    /// Like `parse`, for menus: what follows a `;` is wished for, and what does
    /// not fit it any more is left out. `B2,prune_needs=0;links=stay` is `B2,links=stay`.
    pub fn fitted(text: &str) -> Result<Rules, String> {
        let Some((old, wishes)) = text.split_once(';') else { return Rules::parse(text) };
        // A long number holds everything at once. In words one thing can be left out.
        let old = &match Rules::parse(old) { Ok(r) if r.parts.any() => r.words(), _ => old.to_string() };
        let mut words: Vec<&str> = old.split([' ', ',']).filter(|w| !w.is_empty()).collect();
        let new: Vec<&str> = wishes.split([' ', ',']).filter(|w| !w.is_empty()).collect();
        let start = words.first().copied().unwrap_or("").to_string();
        // One of our laws carries letters. Those too may have lost their meaning.
        let (law, letters) = start.split_once('-').map_or((start.as_str(), vec![]), |(l, r)| (l, r.split('-').collect()));
        let build = |letters: &[&str], words: &[&str]| {
            let tail: String = letters.iter().map(|l| format!("-{l}")).collect();
            Rules::parse(&[&[format!("{law}{tail}")], &words.iter().chain(&new).map(|w| w.to_string()).collect::<Vec<_>>()[..]].concat().join(","))
        };
        words.remove(0);
        let mut letters = if start.starts_with("gol") { vec!["1"] } else { letters };
        let mut why = match build(&letters, &words) { Ok(r) => return Ok(r), Err(why) => why };
        // First what nothing reads, then one thing at a time.
        let Ok(mut parts) = Rules::parse(&start) else { return Err(why) };
        for w in words.iter().chain(&new) { if let Some((n, v)) = w.split_once('=') { if parts.part(n).is_some() { parts.set_ours(n, v); } } }
        words.retain(|w| w.split_once('=').is_none_or(|(n, _)| parts.reads(n)));
        match build(&letters, &words) { Ok(r) => return Ok(r), Err(now) => why = now }
        for k in 0..words.len() { let mut less = words.clone(); less.remove(k); if let Ok(r) = build(&letters, &less) { return Ok(r); } }
        if !start.starts_with("gol") {
            for k in 0..letters.len() { let mut less = letters.clone(); less.remove(k); if let Ok(r) = build(&less, &words) { return Ok(r); } }
            letters.retain(|l| l.starts_with(['g', 'm', 'u', 't', 's']));
            if let Ok(r) = build(&letters, &words) { return Ok(r); }
        }
        Err(why)
    }

    /// Whether a setting makes a difference in this world as it is.
    pub fn matters(&self, name: &str) -> bool {
        if !self.reads(name) { return false; }
        let (p, l) = (self.parts, self.spec.law);
        let (c, food) = (!p.contested, l.flows());
        let first = Parts { minds: true, ..p } == Parts::FIRST;
        match name {
            "game_of_moves" => c && l.contest == law::LINK_MOVES,
            "winner" => c && matches!(l.contest, law::LINK_STAKES | law::PLACE_STAKES),
            "lost" => c && l.contest != law::NOTHING,
            "wear" | "springs" | "veins" | "trades" => c && food,
            "home_counts" => c && l.contest == law::PLACE_STAKES,
            "heads_count" => c && l.contest == law::PLACE_STAKES && l.decide == law::COALITION,
            "catch_minds" => c && matches!(l.contest, law::LINK_MOVES | law::LINK_STAKES),
            "ring_moved" => self.spec.get("q") > 0,
            "trial" | "strangers_meet" | "crumbs" => !p.deaths,
            // A brain is asked more than a small mind, and only where children are born by shares.
            "allocation" | "pool" | "tag_rate" | "locks" => p.minds && p.contested && self.spec.rival.is_none(),
            "allow_gifting" | "sense_gifts" | "link_search" | "link_steering" | "link_consent" | "link_upkeep" | "upkeep_to" | "link_cut" | "allow_handover" => p.minds && p.births,
            "islands" | "link_token" | "network" => first,
            "source" => p.round,
            n if n.starts_with("islands_") => self.islands,
            _ => true,
        }
    }

    /// Every setting of the first project as it is written. How many founders and
    /// links there are follows from the number of tokens, as long as nobody says otherwise: 0.
    fn said(&self) -> Vec<(&'static str, &'static [&'static str], String)> {
        let nodes = (self.total_tokens / 100) as usize;
        let mut all = self.all();
        for s in &mut all {
            if s.0 == "n_nodes" && self.n_nodes == nodes || s.0 == "k_neighbors" && self.k_neighbors == (self.n_nodes / 100).max(5) { s.2 = "0".into(); }
        }
        all
    }

    /// The start this world is closest to, and what is different from it.
    fn closest(&self) -> (String, Vec<(&'static str, String)>) {
        let own = self.number();
        let plain = Spec::plain();
        // One of our laws with all that is ours in this world.
        let mut law: String = self.spec.law.digits().into_iter().enumerate().map(|(k, d)| {
            let o = OURS.iter().find(|o| o.letter == &DIGITS[k..k + 1]).unwrap();
            let ours = if o.read_by.is_empty() { !self.old(o.name) } else { self.matters(o.name) };
            if ours { d.to_string() } else { plain.law.digits()[k].to_string() }
        }).collect();
        for o in OURS.iter().filter(|o| !o.letter.is_empty() && !DIGITS.contains(o.letter)) {
            let own = if o.name == "minds" { !self.parts.minds } else { self.matters(o.name) };
            let (now, then) = (self.spec.get(o.letter), plain.get(o.letter));
            if own && (now != then || "gmu".contains(o.letter)) && now != u64::MAX { law += &format!("-{}{now}", o.letter); }
        }
        let mut best: Option<(String, Vec<(&'static str, String)>)> = None;
        for start in ["B2", "B1", "gol-1", &law] {
            let size = format!("total_tokens={},seed={}", self.total_tokens, self.seed);
            let Ok(from) = Rules::parse(&format!("{start},{size}")) else { continue };
            let mut other: Vec<(&'static str, String)> = OURS.iter().map(|o| (o.name, self.say_ours(o), from.say_ours(o))).filter(|x| x.1 != x.2).map(|x| (x.0, x.1)).collect();
            other.extend(self.said().into_iter().zip(from.said()).filter(|(now, then)| now.2 != then.2).map(|(now, _)| (now.0, now.2)));
            other.retain(|x| self.matters(x.0) && !["seed", "total_tokens"].contains(&x.0));
            if best.as_ref().is_some_and(|b| b.1.len() <= other.len()) { continue; }
            // Only words that really give this world.
            let words: String = other.iter().map(|(n, v)| format!(",{n}={v}")).collect();
            if Rules::parse(&format!("{start}{words},{size}")).is_ok_and(|r| r.number() == own) { best = Some((start.to_string(), other)); }
        }
        let Some((start, mut other)) = best else { return (own, vec![]) };
        // What follows from the rest by itself is not said.
        for k in (0..other.len()).rev() {
            let words: String = other.iter().enumerate().filter(|x| x.0 != k).map(|(_, (n, v))| format!(",{n}={v}")).collect();
            if Rules::parse(&format!("{start}{words},total_tokens={},seed={}", self.total_tokens, self.seed)).is_ok_and(|r| r.number() == own) { other.remove(k); }
        }
        (start, other)
    }

    /// This world in words: a start, and what is different from it.
    pub fn words(&self) -> String {
        let (start, other) = self.closest();
        if start.contains("-t") { return start; }
        let other: String = other.iter().map(|(n, v)| format!(",{n}={v}")).collect();
        format!("{start}{other},total_tokens={},seed={}", self.total_tokens, self.seed)
    }

    /// Every setting with its value, whether it matters here, whether it differs from the closest start, and where it stands in the number, as JSON.
    pub fn told(&self) -> String {
        let (start, other) = if self.parts.any() { self.closest() } else { (self.text(), vec![]) };
        let mut all: Vec<(&str, String)> = OURS.iter().map(|o| (o.name, self.say_ours(o))).collect();
        all.extend(self.said().into_iter().map(|s| (s.0, s.2)));
        format!("{{\"start\":{start:?},\"ours\":{},\"is\":{{{}}}}}", !self.parts.any(),
            all.iter().map(|(n, v)| format!("\"{n}\":[{v:?},{},{},{:?}]", self.matters(n), other.iter().any(|x| x.0 == *n), Rules::place(n, v))).collect::<Vec<_>>().join(","))
    }

    /// Where a value of a setting stands in the number of a world.
    pub fn place(name: &str, value: &str) -> String {
        if let Some(o) = OURS.iter().find(|o| o.name == name) {
            let at = o.words.iter().position(|w| *w == value);
            if name == "round" { return if at == Some(0) { "-o1".into() } else { "nothing: it is the usual order".into() }; }
            if name == "minds" { return format!("-m{}", if at == Some(0) { 8 } else { at.unwrap_or(1) - 1 }); }
            if o.words.is_empty() { return if value == "none" { "nothing".into() } else { format!("-{}{value}", o.letter) }; }
            let at = at.unwrap_or(0);
            let digit = match THEIRS.iter().find(|x| x.1 == name) { Some(x) if at == 0 => x.2 as usize, Some(_) => at - 1, None => at };
            return format!("the digit {} is {digit}", o.letter);
        }
        if name == "total_tokens" { return format!("-t{value}"); }
        if name == "seed" { return format!("-s{value}"); }
        for (block, digits, numbers) in BLOCKS {
            if let Some(k) = digits.iter().position(|n| *n == name) {
                let values = Rules::frozen().all().into_iter().find(|s| s.0 == name).unwrap().1;
                return format!("behind -{block} the digit number {} is {}", k + 1, values.iter().position(|v| *v == value).unwrap_or(0));
            }
            if let Some((letter, _)) = numbers.iter().find(|n| n.1 == name) { return format!("behind -{block} {letter}{}", value.replace('-', ".")); }
        }
        String::new()
    }

    /// Whether a number holds more than one of our laws.
    fn beyond(text: &str) -> bool {
        let (law, tail) = text.split_once('-').unwrap_or((text, ""));
        law.len() == DIGITS.len() && law.bytes().all(|b| b.is_ascii_digit())
            && (THEIRS.iter().any(|x| law.as_bytes()[DIGITS.find(x.0).unwrap()] == b'0' + x.2) || tail.split('-').any(|p| p == "m8" || p == "o1" || p.starts_with(|c: char| c.is_ascii_uppercase())))
    }

    /// The number of a world with any rules of the first Graph of Life.
    fn from_number(text: &str) -> Result<Rules, String> {
        let mut r = Rules::frozen();
        (r.parts, r.spec) = (Parts::OURS, Spec::plain());
        let mut parts = text.split('-');
        let mut digits = r.spec.law.digits();
        for ((k, letter), d) in DIGITS.char_indices().zip(parts.next().unwrap_or("").bytes()) {
            match THEIRS.iter().find(|x| x.0 == letter && x.2 == d - b'0') { Some(x) => *r.part(x.1).unwrap() = true, None => digits[k] = d - b'0' }
        }
        r.spec.law = Law::from_digits(digits).ok_or("a digit is too large")?;
        let list = Rules::frozen().all();
        for part in parts {
            let wrong = || format!("not understood: -{part}");
            let letter = part.chars().next().ok_or_else(wrong)?;
            let value = &part[letter.len_utf8()..];
            match part {
                "m8" => r.parts.minds = true,
                "o1" => r.parts.round = true,
                _ if !letter.is_ascii_uppercase() => r.spec.set(&part[..letter.len_utf8()], value.parse().map_err(|_| wrong())?)?,
                _ => {
                    let (_, digits, numbers) = BLOCKS.iter().find(|b| b.0 == letter).ok_or_else(wrong)?;
                    let from = value.find(|c: char| !c.is_ascii_digit()).unwrap_or(value.len());
                    if from > digits.len() { return Err(wrong()); }
                    for (name, d) in digits.iter().zip(value[..from].bytes()) {
                        let values = list.iter().find(|s| s.0 == *name).unwrap().1;
                        r.set(name, values.get((d - b'0') as usize).ok_or_else(wrong)?).ok_or_else(wrong)?;
                    }
                    let mut rest = &value[from..];
                    while let Some(letter) = rest.chars().next() {
                        let name = numbers.iter().find(|n| n.0 == letter).ok_or_else(wrong)?.1;
                        let end = rest[1..].find(|c: char| c.is_ascii_alphabetic()).map_or(rest.len(), |k| k + 1);
                        let number = if name == "hidden_layers" { rest[1..end].replace('.', "-") } else { rest[1..end].to_string() };
                        r.set(name, &number).ok_or_else(wrong)?;
                        rest = &rest[end..];
                    }
                }
            }
        }
        (r.total_tokens, r.seed) = (r.spec.tokens, r.spec.seed);
        Ok(r)
    }

    /// The number of this world. It names every setting that matters here and is not the usual one.
    fn number(&self) -> String {
        if !self.parts.any() { return self.spec.text(); }
        let mut text: String = DIGITS.char_indices().map(|(k, letter)| {
            let o = OURS.iter().find(|o| o.letter == &DIGITS[k..k + 1]).unwrap();
            let theirs = THEIRS.iter().find(|x| x.0 == letter && self.old(x.1));
            (b'0' + theirs.map_or(if self.matters(o.name) { self.spec.law.digits()[k] } else { 0 }, |x| x.2)) as char
        }).collect();
        // The letters stand in the order of the short number.
        let plain = Spec::plain();
        for letter in ["g", "m", "u", "t", "s", "d", "f", "r", "w", "j", "k", "y", "a", "b", "c", "e", "h", "i", "l", "n", "v", "q", "p"] {
            let now = if letter == "m" && self.parts.minds { crate::mind::BRAIN as u64 } else { self.spec.get(letter) };
            let told = match letter { "m" | "t" | "s" => true, "g" | "u" => self.matters(OURS.iter().find(|o| o.letter == letter).unwrap().name),
                _ => now != plain.get(letter) && self.matters(OURS.iter().find(|o| o.letter == letter).unwrap().name) };
            if told { text += &format!("-{letter}{now}"); }
        }
        if self.parts.round { text += "-o1"; }
        let (now, usual) = (self.said(), Rules::frozen().said());
        let of = |name: &str| now.iter().zip(&usual).find(|(s, _)| s.0 == name).map(|(s, u)| (s.1, if self.matters(name) { s.2.clone() } else { u.2.clone() }, u.2.clone())).unwrap();
        for (block, digits, numbers) in BLOCKS {
            let all: Vec<_> = digits.iter().map(|n| of(n)).collect();
            let last = all.iter().rposition(|s| s.1 != s.2).map_or(0, |k| k + 1);
            let mut own: String = all[..last].iter().map(|s| s.0.iter().position(|v| *v == s.1).unwrap().to_string()).collect();
            for (letter, name) in numbers { let s = of(name); if s.1 != s.2 { own += &format!("{letter}{}", s.1.replace('-', ".")); } }
            if !own.is_empty() { text += &format!("-{block}{own}"); }
        }
        text
    }

    fn part(&mut self, name: &str) -> Option<&mut bool> {
        let p = &mut self.parts;
        Some(match name { "round" => &mut p.round, "contested" => &mut p.contested, "births" => &mut p.births, "links" => &mut p.links, "deaths" => &mut p.deaths, "minds" => &mut p.minds, _ => return None })
    }

    /// Whether the first project's rules play this part.
    fn old(&self, name: &str) -> bool { *self.clone().part(name).unwrap() }

    /// Whether any part of this world looks at a setting.
    pub fn reads(&self, name: &str) -> bool {
        if ALWAYS.contains(&name) { return true; }
        if let Some(o) = OURS.iter().find(|o| o.name == name) { return o.read_by.is_empty() || o.read_by.iter().any(|p| !self.old(p)); }
        READ_BY.iter().find(|g| g.0.contains(&name)).map_or(self.parts.any(), |g| g.1.iter().any(|p| self.old(p)))
    }

    fn set_ours(&mut self, name: &str, value: &str) -> Option<()> {
        let o = OURS.iter().find(|o| o.name == name)?;
        if name == "rival" && value == "none" { self.spec.rival = None; return Some(()); }
        if o.words.is_empty() { return self.spec.set(o.letter, value.parse().ok()?).ok(); }
        let mut at = o.words.iter().position(|w| *w == value)?;
        if o.read_by.is_empty() {
            *self.part(name).unwrap() = at == 0;
            if at == 0 || name == "round" { return Some(()); }
            at -= 1;
        }
        if name == "minds" { self.spec.mind = at as u8; return Some(()); }
        let mut digits = self.spec.law.digits();
        digits[DIGITS.find(o.letter)?] = at as u8;
        self.spec.law = Law::from_digits(digits)?;
        Some(())
    }

    /// What one of our settings is now, as it is written.
    pub fn say_ours(&self, o: &Ours) -> String {
        if o.words.is_empty() { let v = self.spec.get(o.letter); return if v == u64::MAX { "none".into() } else { v.to_string() }; }
        let part = o.read_by.is_empty();
        if part && self.old(o.name) { return o.words[0].into(); }
        let at = match o.name { "round" => 0, "minds" => self.spec.mind as usize, _ => self.spec.law.digits()[DIGITS.find(o.letter).unwrap()] as usize };
        o.words[at + part as usize].into()
    }

    /// Where the first project's rules play a part, the digits of the law say what they ask of a mind. So our small minds know what they are asked.
    fn fold(&mut self) {
        let (p, l) = (self.parts, &mut self.spec.law);
        if p == Parts::FIRST { return; }
        if p.contested { l.contest = law::PLACE_STAKES; l.decide = if self.allow_revolutions { law::COALITION } else { law::LARGER }; l.lost = law::WINNER; }
        if p.births { l.birth = 1; l.child = law::CHOSEN; }
        if p.links { l.links = 0; }
        if p.deaths { l.death = law::JOIN_HANDS; }
        if p.minds { self.spec.mind = crate::mind::BRAIN; }
    }

    /// The one name of this world: its number.
    pub fn text(&self) -> String { self.number() }

    /// Why parts of both projects do not go together, if they do not.
    fn unlike(&self) -> Option<&'static str> {
        let (r, p) = (self, self.parts);
        if p == Parts::FIRST { return None; }
        let all = p.contested && p.births && p.links && p.deaths && p.round;
        let asks = [(r.allow_gifting, "allow_gifting"), (r.link_search != Search::Off, "link_search"), (r.link_upkeep != Upkeep::Off, "link_upkeep"), (r.link_cut != LinkCut::Off, "link_cut")];
        [
            (r.islands && !all, "islands need the first project's round, contest, births, links and deaths"),
            (r.link_token && !all, "link_token needs the first project's round, contest, births, links and deaths; ours is link_cost=locked"),
            (r.network == Network::Fixed && !all, "network=fixed needs the first project's round, contest, births, links and deaths"),
            (!r.game && !p.contested, "without a game nothing is contested: contested=nothing"),
            ((r.locks || r.pool != Pool::Off) && (!p.minds || r.spec.rival.is_some()), "locks and pools need brains"),
            (r.allocation != Allocation::Full && (!p.minds || r.spec.rival.is_some()), "allocation token by token needs brains"),
            (p.births && r.allow_handover && !p.minds, "small minds are not asked whether a link is handed over: allow_handover=off"),
            (p.births && asks.iter().any(|a| a.0) && !p.minds, "small minds are not asked about gifts, upkeep, cuts or searches"),
            (p.links && !p.births && asks[1..].iter().any(|a| a.0), "link_upkeep, link_cut and link_search are asked when children are born: births=shares"),
            (r.source == Source::Node && !p.round, "source=node needs round=births_first"),
            (r.spec.rival.is_some_and(|m| m >= crate::mind::BRAIN), "the rival is one of our minds, 0 to 7"),
            (r.spec.mind == crate::mind::RULES && !p.minds && p.contested, "minds made of rules do not say where to stake by shares"),
        ].into_iter().find(|w| w.0).map(|w| w.1)
    }

    /// Why these settings make no world, if they do not. The first project refuses the same.
    fn wrong(&self) -> Option<&'static str> {
        let r = self;
        let full = r.allocation == Allocation::Full;
        let islands = r.islands;
        [
            (r.total_tokens < 1 || r.n_nodes < 2 || r.k_neighbors < 2 || r.k_neighbors >= r.n_nodes || (r.total_tokens as usize) < r.n_nodes, "too few tokens or founders, or too many links for each founder"),
            (r.hidden_layers.is_empty() || r.hidden_layers.contains(&0), "a brain needs a hidden layer, and each a unit"),
            (r.message_prepass && !r.exchange_messages, "message_prepass needs exchange_messages"),
            (r.link_search == Search::Off && (r.link_steering != Steering::Random || r.link_consent != Consent::Mutual), "link_steering and link_consent need link_search"),
            (r.mix_mates != Mates::Any && !r.mix_at_birth, "mix_mates needs mix_at_birth"),
            (r.buy_life && r.max_age == 0, "buy_life needs max_age"),
            (r.mate_pays && !r.mix_at_birth, "mate_pays needs mix_at_birth"),
            ((r.pool == Pool::Family) != (r.tag_rate > 0.0) || r.tag_rate > 1.0, "pool=family and a tag_rate above 0 go together"),
            (r.pool != Pool::Off && !full, "pool needs allocation=full"),
            (islands && (!full || r.pool != Pool::Off), "islands need allocation=full and pool=off"),
            (islands && r.mutate_on_replication, "islands need mutate_on_replication=off"),
            (islands && r.islands_births == IslandBirths::Joined && (r.islands_mutation == IslandMutation::Births || r.mix_at_birth), "with islands_births=joined no brain changes or mixes at a birth"),
            (!r.game && !matches!(r.prune_after, PruneAfter::Birth | PruneAfter::Never), "without a game prune_after must be reproduction or never"),
            (!r.game && (!full || r.pool != Pool::Off || islands || r.wealth_guard != WealthGuard::Off || r.source != Source::Off || r.sink != Sink::Off), "without a game there is no rule of the game"),
            (!r.allow_revolutions && (r.revolt_tokens != RevoltTokens::Both || r.wealth_guard == WealthGuard::Heads), "revolt_tokens and wealth_guard=heads need allow_revolutions"),
            (r.wealth_guard != WealthGuard::Off && !full, "wealth_guard needs allocation=full"),
            (r.network == Network::Fixed && (!r.game || r.prune_after != PruneAfter::Never || r.link_cut != LinkCut::Off || r.link_search != Search::Off || r.link_upkeep != Upkeep::Off || r.link_token
                || islands || r.max_age > 0 || r.allow_gifting || r.mix_at_birth || r.source != Source::Off || r.sink != Sink::Off || r.tokens_created_per_phase > 0), "network=fixed is the game alone: prune_after=never, and no rule that makes or ends links, agents or tokens"),
            (r.sense_gifts && !r.allow_gifting, "sense_gifts needs allow_gifting"),
            (r.locks && (!r.game || islands || !full), "locks need the game, allocation=full and no islands"),
            (r.contest == Contest::Lottery && r.allow_revolutions, "contest=lottery needs allow_revolutions=off"),
            (r.hidden_activation != Curve::Sigmoid && r.brain_kind == Kind::Binary, "a binary brain has no hidden_activation"),
            (r.upkeep_to != UpkeepTo::End && r.link_upkeep == Upkeep::Off, "upkeep_to needs link_upkeep"),
            (r.brain_kind == Kind::Binary && (r.inherited_step || r.mutation_numbers > 0) || r.inherited_step && r.mutation_numbers > 0, "inherited_step and mutation_numbers are for float brains, and one at a time"),
            (![r.rewire_p, r.mutation_probability, r.mutation_sparsity, r.keep_home].iter().all(|p| (0.0..=1.0).contains(p)), "a chance or share lies between 0 and 1"),
            (r.mutation_noise_std < 0.0 || r.incumbency.is_nan() || r.incumbency <= 0.0 || r.min_child < 1 || r.valence == 1 || !(2..=64).contains(&r.brain_bits), "a number is out of its range"),
        ].into_iter().find(|w| w.0).map(|w| w.1)
    }

    /// The kinds of rows a brain sees: yes or no, sizes, and what is a bit in a binary world.
    pub fn rows(&self) -> [usize; 3] {
        let r = self;
        let yes = |b: bool, n: usize| if b { n } else { 0 };
        [
            1 + yes(r.allow_gifting, 1) + yes(r.islands, 1) + yes(r.sense_time, 1) + yes(r.sense_last_game, 2) + yes(r.locks, 2),
            28 + yes(r.islands, 8) + yes(r.sense_time, 1) + yes(r.sense_last_game, 3) + yes(r.sense_gifts, 2) + yes(r.allocation != Allocation::Full, BOARD),
            4 * r.message_amount + r.random_input_amount + yes(r.pool != Pool::Off, 1),
        ]
    }
}

/// How many rows the game as it stands takes, where tokens are placed one by one.
pub const BOARD: usize = 24;

/// Where each answer stands in the output of a brain.
#[derive(Clone, Copy)]
pub struct Heads { pub revolt: usize, pub hand: usize, pub gift: usize, pub seek: usize, pub upkeep: usize, pub cut: usize, pub moves: usize, pub says: usize, pub all: usize }
pub const GIVE: usize = 0;
pub const LINK: usize = 2;
pub const LINK_MODE: usize = 4;
pub const STAKE: usize = 6;
pub const STAKE_MODE: usize = 7;

impl Heads {
    pub fn of(r: &Rules) -> Heads {
        let mut next = 9;
        let mut take = |on: bool, n: usize| { let at = next; if on { next += n; } at };
        let revolt = take(r.allow_revolutions, 2);
        let hand = take(r.allow_handover, 4);
        let gift = take(r.allow_gifting, 6);
        let seek = take(r.link_search != Search::Off, 4);
        let upkeep = take(r.link_upkeep != Upkeep::Off, 2);
        let cut = take(r.link_cut != LinkCut::Off, 2);
        // Where links are contested by moves a brain has an answer for each move.
        let game = if !r.parts.contested && r.spec.law.contest == law::LINK_MOVES { crate::games::all()[r.spec.game as usize].moves as usize } else { 0 };
        let moves = take(game > 0, game);
        let says = take(true, r.message_amount);
        Heads { revolt, hand, gift, seek, upkeep, cut, moves, says, all: says + r.message_amount }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_settings_are_refused() {
        for text in ["B3", "B1 islands_births=on", "B2 valence=many", "", "B2 contest=lottery", "B2 islands=on", "B1 game=off", "B2 lost=ground", "321213222 valence=8", "321213222 contested=foot", "B2 minds=9",
                     "B2 islands=on mutate_on_replication=off contested=food", "B1 minds=4 allow_handover=on"] { assert!(Rules::parse(text).is_err(), "{text}"); }
    }

    /// Two ways to write one world.
    fn alike(a: &str, b: &str) {
        let of = |t: &str| Rules::fitted(t).unwrap_or_else(|e| panic!("{t}: {e}")).text();
        assert_eq!(of(a), of(b), "{a} and {b}");
    }

    #[test]
    fn a_wish_is_fitted_in() {
        alike("B2,prune_needs=0;links=stay,seed=3", "B2,links=stay,seed=3");
        alike("B2;seed=2", "B2,seed=2");
        alike("gol-1;contested=food", "gol-1,contested=food");
        alike("400010260-g0-m4-u4-t4096-s1-y6;contested=nothing", "000010260-g0-m4-u4-t4096-s1");
        alike("321213222-g0-m4-u4-t4096-s1;contested=shares,links=lapse", "321213222-g0-m4-u4,contested=shares,links=lapse,total_tokens=4096,seed=1");
        alike("321213222-g0-m4-u4,contested=shares,incumbency=2,total_tokens=4096,seed=1;contested=places", "321213222-g0-m4-u4-t4096-s1");
    }

    #[test]
    fn a_world_has_one_name() {
        // Purely ours: the short number, however it is written.
        for text in ["321213222-g8-m4-u3-t2048-s7", "321213222 minds=4 mistakes=3 total_tokens=2048 seed=7", "300000000,winner=coalition,lost=winner,passes=signals,births=choice,child_links=many,deaths=largest_piece,links=cut,link_cost=nothing,minds=4,mistakes=3,seed=7,total_tokens=2048"] {
            assert_eq!(Rules::parse(text).unwrap().text(), "321213222-g0-m4-u3-t2048-s7", "{text}");
        }
        alike("B2,valence=8,minds=3,passes=nothing,contested=places", "B2,minds=2,contested=places");
    }

    #[test]
    fn a_number_and_its_words_say_the_same() {
        for text in ["gol-1", "B1", "B2", "B2,valence=0,seed=3", "B1,hidden_layers=16-8,mutation_probability=0.05,n_nodes=77", "B2,contested=food,wear=6", "B2,minds=4,living_minds=8", "321213222-m4-t2048,contested=shares,incumbency=1.5", "B2,round=contest_first,deaths=largest_piece"] {
            let r = Rules::parse(text).unwrap();
            for other in [r.text(), r.words()] {
                let again = Rules::parse(&other).unwrap_or_else(|e| panic!("{text} is {other}: {e}"));
                assert_eq!((again.text(), again.words()), (r.text(), r.words()), "{text} is {other}");
                assert_eq!(again.parts, r.parts, "{text} is {other}");
                let counts = |r: &Rules| -> Vec<(&str, String)> { OURS.iter().map(|o| (o.name, r.say_ours(o))).chain(r.all().into_iter().map(|s| (s.0, s.2))).filter(|s| r.matters(s.0)).collect() };
                assert_eq!(counts(&again), counts(&r), "{text} is {other}");
            }
        }
    }

    #[test]
    fn every_setting_has_its_place_in_the_number() {
        for (name, values, _) in Rules::frozen().all() {
            if ["total_tokens", "seed"].contains(&name) { continue; }
            let found: Vec<bool> = BLOCKS.iter().flat_map(|b| b.1.iter().map(|n| (*n, true)).chain(b.2.iter().map(|n| (n.1, false)))).filter(|n| n.0 == name).map(|n| n.1).collect();
            assert_eq!(found, [!values.is_empty()], "{name}");
            assert!(values.len() <= 10, "{name}");
        }
    }
}
