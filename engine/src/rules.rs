//! What the rules of a world are, inside the engine. `names.rs` gives every
//! setting its name and its place in the number of a world.
//!
//! Six parts of a step can each be played in a large or in a small way
//! (`Parts`). The large way came from the first Graph of Life, whose settings
//! stand here (`settings!`); the small way is a law and its letters (`law.rs`).
//! Nobody who sets a world needs to know which is which.

use crate::law::{self, Spec};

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
    PruneAfter { Game = "contest", Birth = "births", Both = "both", Never = "never" }
    Window { Phase = "phase", Iteration = "iteration" }
    /// Who gets what the dead held.
    Heirs { Uniform = "uniform", ByTokens = "by_tokens", Poorest = "poorest", Newborns = "newborns", Parents = "parents", Children = "children", Local = "local" }
    ChildFloor { Fixed = "fixed", Neighbours = "neighbours" }
    Mates { Any = "any", Parents = "parents" }
    SelfMessage { Own = "own", Largest = "largest" }
    Search { Off = "off", Jump = "jump", Walk = "walk", Reach = "reach", Roam = "roam", Explore = "explore", ExploreFree = "explore_free" }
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
            /// Before anything is set.
            pub(crate) fn frozen() -> Rules { Rules { parts: Parts::FIRST, spec: { let mut s = Spec::plain(); s.law.pass = 0; s }, $($name: $value,)+ } }
            /// Every setting: its name, the values it may take (none: any number), and what it is here.
            pub fn all(&self) -> Vec<(&'static str, &'static [&'static str], String)> { vec![$((stringify!($name), <$type as Says>::ALL, self.$name.say())),+] }
            /// What one of them is here, as it is written.
            pub(crate) fn is(&self, name: &str) -> String { match name { $(stringify!($name) => self.$name.say(),)+ _ => String::new() } }
            pub(crate) fn set(&mut self, name: &str, value: &str) -> Option<()> {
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
    parent_keeps: bool = false, yes;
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

/// Which parts are played in the large way. The others are played in the small one.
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
    /// Whether agents need what only the large rules use.
    pub fn any(&self) -> bool { *self != Parts::OURS }
}

/// Which other parts read a setting that is not among those above.
const OTHERS: [(&[&str], &[&str]); 5] = [
    (&["winner", "lost", "game_of_moves", "wear", "springs", "veins", "trades", "heads_count", "catch_minds"], &["contested"]),
    (&["child_links"], &["births"]),
    (&["link_cost"], &["contested", "births", "links", "deaths"]),
    (&["mistakes"], &["minds"]),
    (&["die_by_chance", "strangers_meet", "crumbs"], &["deaths"]),
];

/// Which parts read the large settings. A setting no part reads is refused: it would only give a world a second name.
const READ_BY: [(&[&str], &[&str]); 9] = [
    (&["brain_kind", "exchange_messages", "message_prepass", "hidden_activation", "hidden_layers", "brain_bits", "message_amount", "random_input_amount", "random_decisions", "mutation_probability", "mutation_noise_std",
       "mutation_sparsity", "mutation_numbers", "inherited_step", "self_message", "sense_time", "sense_last_game", "tag_rate"], &["minds"]),
    (&["locks", "allow_revolutions", "incumbency", "contest", "allocation", "revolt_tokens", "wealth_guard", "pool", "game"], &["contested"]),
    (&["allow_handover", "allow_gifting", "sense_gifts", "birth_links", "parent_keeps", "min_child", "child_floor", "mix_at_birth", "mix_mates", "mate_pays"], &["births"]),
    (&["prune_after", "inactive_window", "prune_needs", "link_upkeep", "upkeep_to", "link_cut", "link_search", "link_steering", "link_consent"], &["links"]),
    (&["redistribution", "mend_on_death", "cull", "max_age", "buy_life", "source", "tokens_created_per_phase"], &["deaths"]),
    (&["n_nodes", "k_neighbors", "rewire_p", "sink", "extinction_threshold"], &["round"]),
    (&["mutate_on_replication"], &["births", "contested"]),
    (&["valence"], &["births", "contested", "links"]),
    (&["keep_home"], &["contested"]),
];

/// These can be added to any world.
const ALWAYS: [&str; 5] = ["passes", "living_minds", "rival", "total_tokens", "seed"];

impl Rules {
    /// One of our laws, as a world like any other.
    pub fn law(spec: Spec) -> Rules {
        let mut r = Rules::frozen();
        (r.parts, r.spec) = (Parts::OURS, spec);
        (r.total_tokens, r.seed) = (spec.tokens, spec.seed);
        r
    }

    /// What follows from the settings by itself, or why they make no world.
    pub(crate) fn settled(mut self) -> Result<Rules, String> {
        let r = &mut self;
        if !r.parts.any() { return Ok(Rules::law(r.spec.checked()?)); }
        // Only where births come first do these say how many founders there are.
        // Without a contest nothing is cut after it.
        if !r.game { r.prune_after = match r.prune_after { PruneAfter::Game => PruneAfter::Never, PruneAfter::Both => PruneAfter::Birth, after => after }; }
        if !r.parts.round { (r.n_nodes, r.k_neighbors) = (3, 2); }
        if let Some(why) = r.wrong().or_else(|| r.unlike()) { return Err(why.into()); }
        r.quiet();
        r.fold();
        // Links may cost nothing where something cuts the unused ones. That is so too where the moving of links is set by itself, unless they are never cut.
        // Where food runs, unused links go too slowly for that.
        let p = r.parts;
        let free = r.spec.law.cost == law::FREE && p.links && !(p.contested && p.births && p.deaths) && r.prune_after != PruneAfter::Never && !r.spec.law.flows();
        // Between the parts of one project nothing of ours is asked for.
        if r.parts != Parts::FIRST { let mind = r.spec.mind; if r.parts.minds { r.spec.mind = if r.spec.rival == Some(2) { 4 } else { 2 }; } r.spec = r.spec.checked()?; if r.parts.minds { r.spec.mind = mind; } if free { r.spec.law.cost = law::FREE; } }
        Ok(self)
    }

    /// What nothing in this world asks for has its usual value. So it can change nothing, and the number of the world need not name it.
    pub(crate) fn quiet(&mut self) {
        for (name, _, usual) in Rules::frozen().all() {
            if !self.matters(name) { self.set(name, &usual); }
        }
        // Here the usual value is a question. Where nobody asks it, it is off.
        if !self.matters("allow_handover") { self.allow_handover = false; }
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
            "heads_count" => c && l.contest == law::PLACE_STAKES && l.decide == law::COALITION,
            "catch_minds" => c && matches!(l.contest, law::LINK_MOVES | law::LINK_STAKES),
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

    /// Whether this part is played in the large way.
    fn old(&self, name: &str) -> bool { let p = self.parts; match name { "round" => p.round, "contested" => p.contested, "births" => p.births, "links" => p.links, "deaths" => p.deaths, "minds" => p.minds, _ => unreachable!("{name} is no part") } }

    /// Whether any part of this world looks at a setting.
    pub fn reads(&self, name: &str) -> bool {
        if ALWAYS.contains(&name) { return true; }
        if let Some(o) = OTHERS.iter().find(|o| o.0.contains(&name)) { return o.1.iter().any(|p| !self.old(p)); }
        if name == "trial" { return ["deaths", "births", "links"].iter().any(|p| !self.old(p)); }
        READ_BY.iter().find(|g| g.0.contains(&name)).map_or(self.parts.any(), |g| g.1.iter().any(|p| self.old(p)))
    }

    /// Where a part is played in the large way, the digits of the law say what they ask of a mind. So small minds know what they are asked.
    fn fold(&mut self) {
        let (p, l) = (self.parts, &mut self.spec.law);
        if p == Parts::FIRST { return; }
        if p.contested && !self.game { (l.contest, l.decide, l.lost) = (law::NOTHING, 0, 0); } else if p.contested { l.contest = law::PLACE_STAKES; l.decide = if self.allow_revolutions { law::COALITION } else { law::LARGER }; l.lost = law::WINNER; }
        if p.births { l.birth = 1; l.child = law::CHOSEN; }
        if p.links { l.links = 0; }
        if p.deaths { l.death = law::JOIN_HANDS; }
        if p.minds { self.spec.mind = crate::mind::BRAIN; }
    }

    /// Why parts of both projects do not go together, if they do not.
    fn unlike(&self) -> Option<&'static str> {
        let (r, p) = (self, self.parts);
        if p == Parts::FIRST { return None; }
        let all = p.contested && p.births && p.links && p.deaths && p.round;
        let asks = [(r.allow_gifting, "allow_gifting"), (r.link_search != Search::Off, "link_search"), (r.link_upkeep != Upkeep::Off, "link_upkeep"), (r.link_cut != LinkCut::Off, "link_cut")];
        [
            (r.islands && !all, "islands need round=births_first, contested=shares, births=shares, links=lapse and deaths=estate"),
            (r.link_token && !all, "link_cost=held needs round=births_first, contested=shares, births=shares, links=lapse and deaths=estate"),
            (r.network == Network::Fixed && !all, "network=fixed needs round=births_first, contested=shares, births=shares, links=lapse and deaths=estate"),
            (!r.game && !all, "round=births_only needs births=shares, links=lapse and deaths=estate"),
            ((r.locks || r.pool != Pool::Off) && (!p.minds || r.spec.rival.is_some()), "locks and pools need minds=brain"),
            (r.allocation != Allocation::Full && (!p.minds || r.spec.rival.is_some()), "allocation token by token needs minds=brain"),
            (p.births && r.allow_handover && !p.minds, "only a brain is asked whether a link is handed over: allow_handover=off"),
            (p.births && asks.iter().any(|a| a.0) && !p.minds, "only a brain is asked about gifts, upkeep, cuts or searches"),
            (p.links && !p.births && asks[1..].iter().any(|a| a.0), "link_upkeep, link_cut and link_search are asked when children are born: births=shares"),
            (r.source == Source::Node && !p.round, "source=node needs round=births_first"),
            (r.spec.rival.is_some_and(|m| m >= crate::mind::BRAIN), "the rival is a small mind, 0 to 7"),
            (r.spec.mind == crate::mind::RULES && !p.minds && p.contested && r.game, "minds made of rules do not say where to stake by shares"),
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
            (r.mix_mates != Mates::Any && !r.mix_at_birth, "two_parents=parents needs births=shares"),
            (r.buy_life && r.max_age == 0, "buy_life needs max_age"),
            (r.mate_pays && !r.mix_at_birth, "mate_pays needs two parents"),
            ((r.pool == Pool::Family) != (r.tag_rate > 0.0) || r.tag_rate > 1.0, "pool=family and a tag_rate above 0 go together"),
            (r.pool != Pool::Off && !full, "pool needs allocation=full"),
            (islands && (!full || r.pool != Pool::Off), "islands need allocation=full and pool=off"),
            (islands && r.mutate_on_replication, "islands need mutate_on_replication=off"),
            (islands && r.islands_births == IslandBirths::Joined && (r.islands_mutation == IslandMutation::Births || r.mix_at_birth), "with islands_births=joined no brain changes or mixes at a birth"),
            (!r.game && !matches!(r.prune_after, PruneAfter::Birth | PruneAfter::Never), "round=births_only needs prune_after=births or never"),
            (!r.game && (!full || r.pool != Pool::Off || islands || r.wealth_guard != WealthGuard::Off || r.source != Source::Off || r.sink != Sink::Off), "round=births_only knows no rule of the contest"),
            (!r.allow_revolutions && (r.revolt_tokens != RevoltTokens::Both || r.wealth_guard == WealthGuard::Heads), "revolt_tokens and wealth_guard=heads need winner=coalition"),
            (r.wealth_guard != WealthGuard::Off && !full, "wealth_guard needs allocation=full"),
            (r.network == Network::Fixed && (!r.game || r.prune_after != PruneAfter::Never || r.link_cut != LinkCut::Off || r.link_search != Search::Off || r.link_upkeep != Upkeep::Off || r.link_token
                || islands || r.max_age > 0 || r.allow_gifting || r.mix_at_birth || r.source != Source::Off || r.sink != Sink::Off || r.tokens_created_per_phase > 0), "network=fixed is the game alone: prune_after=never, and no rule that makes or ends links, agents or tokens"),
            (r.sense_gifts && !r.allow_gifting, "sense_gifts needs allow_gifting"),
            (r.locks && (!r.game || islands || !full), "locks need the game, allocation=full and no islands"),
            (r.contest == Contest::Lottery && r.allow_revolutions, "a lottery knows no coalition"),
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
