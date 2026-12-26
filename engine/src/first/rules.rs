//! Every setting of the first Graph of Life, under the name and with the values it has there.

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
            pub base: String,
            /// What was changed after the baseline, as written.
            pub changed: Vec<String>,
            $(pub $name: $type,)+
        }
        impl Rules {
            /// `gol-1`: the first project's frozen defaults.
            fn frozen() -> Rules { Rules { base: "gol-1".into(), changed: vec![], $($name: $value,)+ } }
            /// Every setting: its name, the values it may take (none: any number), and what it is here.
            pub fn all(&self) -> Vec<(&'static str, &'static [&'static str], String)> { vec![$((stringify!($name), <$type as Says>::ALL, self.$name.say())),+] }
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

impl Rules {
    /// A baseline (`B1`, `B2`, or `gol-1` for the frozen defaults), then settings by their old names: `B2 valence=0 seed=3`.
    pub fn parse(text: &str) -> Result<Rules, String> {
        let mut words = text.split([' ', ',']).filter(|w| !w.is_empty());
        let mut changed: Vec<(String, String)> = vec![];
        let base = words.next().unwrap_or("");
        let mut r = Rules::frozen();
        r.base = base.into();
        let given = match base { "gol-1" => String::new(), "B1" => B1.into(), "B2" => format!("{B1} {B2}"), _ => return Err(format!("a world of the first Graph of Life begins with gol-1, B1 or B2, not {base:?}")) };
        for word in given.split_whitespace() { let (name, value) = word.split_once('=').unwrap(); r.set(name, value).unwrap(); }
        for word in words {
            let (name, value) = word.split_once('=').ok_or(format!("{word:?} is no setting=value"))?;
            r.set(name, value).ok_or(format!("{name:?} is no setting here, or {value:?} does not fit it"))?;
            if name.starts_with("islands_") { r.islands = true; }
            changed.retain(|c| c.0 != name);
            if name != "seed" && name != "total_tokens" { changed.push((name.into(), word.into())); }
        }
        r.changed = changed.into_iter().map(|c| c.1).collect();
        if r.n_nodes == 0 { r.n_nodes = (r.total_tokens / 100) as usize; }
        if r.k_neighbors == 0 { r.k_neighbors = (r.n_nodes / 100).max(5); }
        match r.wrong() { Some(why) => Err(why.into()), None => Ok(r) }
    }

    /// Whether an address names a world of the first Graph of Life, and not one of our laws.
    pub fn meant(text: &str) -> bool { ["gol-1", "B1", "B2"].contains(&text.split([' ', ',']).next().unwrap_or("")) }

    pub fn text(&self) -> String {
        let mut all = vec![self.base.clone()];
        all.extend(self.changed.iter().cloned());
        all.extend([format!("total_tokens={}", self.total_tokens), format!("seed={}", self.seed)]);
        all.join(",")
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
pub struct Heads { pub revolt: usize, pub hand: usize, pub gift: usize, pub seek: usize, pub upkeep: usize, pub cut: usize, pub says: usize, pub all: usize }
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
        let says = take(true, r.message_amount);
        Heads { revolt, hand, gift, seek, upkeep, cut, says, all: says + r.message_amount }
    }
}
