//! One table for everything that can be set. Numbers, words, menus, locks and
//! explanations are all made from it, so nothing is said twice.
//!
//! A capital letter asks a question, the digit behind it is the answer. Small
//! letters behind a capital say more: `C2w1` is a contest over places (`C2`)
//! in which chance picks the winner by the stakes (`w1`). What has its usual
//! value is left out, and so is what means nothing beside the other settings.
//! So a world has exactly one number. `O` is the order of a step: a small
//! letter for each phase, and a digit behind it if it comes not in every step.

use super::order::{Order, Phase};

/// A value of a setting: how it is written and read. `ANSWERS`: word, text for a menu, explanation.
pub trait Value: Sized + Clone + PartialEq {
    const ANSWERS: &'static [(&'static str, &'static str, &'static str)] = &[];
    fn read(text: &str) -> Option<Self>;
    /// As it stands in a number.
    fn code(&self) -> String;
    /// As it stands in words.
    fn word(&self) -> String { self.code() }
}

impl Value for u32 { fn read(t: &str) -> Option<u32> { t.parse().ok() } fn code(&self) -> String { self.to_string() } }
impl Value for u64 { fn read(t: &str) -> Option<u64> { t.parse().ok() } fn code(&self) -> String { self.to_string() } }
impl Value for f64 { fn read(t: &str) -> Option<f64> { t.parse().ok().filter(|x: &f64| x.is_finite()) } fn code(&self) -> String { self.to_string() } }
impl Value for bool {
    const ANSWERS: &'static [(&'static str, &'static str, &'static str)] = &[("no", "no", ""), ("yes", "yes", "")];
    fn read(t: &str) -> Option<bool> { match t { "0" | "no" => Some(false), "1" | "yes" => Some(true), _ => None } }
    fn code(&self) -> String { (*self as u8).to_string() }
    fn word(&self) -> String { Self::ANSWERS[*self as usize].0.into() }
}

/// How many founders: a number, or one for every so many tokens (`1:4`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Many { Number(u32), OneIn(u32) }
impl Value for Many {
    fn read(t: &str) -> Option<Many> { match t.strip_prefix("1:") { Some(n) => n.parse().ok().filter(|&n| n > 0).map(Many::OneIn), None => t.parse().ok().map(Many::Number) } }
    fn code(&self) -> String { match self { Many::Number(n) => n.to_string(), Many::OneIn(n) => format!("1:{n}") } }
}

/// The hidden layers of a net: `16.16`.
#[derive(Clone, Debug, PartialEq)]
pub struct Layers(pub Vec<usize>);
impl Value for Layers {
    fn read(t: &str) -> Option<Layers> { t.split('.').map(|x| x.parse().ok().filter(|n| (1..=256).contains(n))).collect::<Option<Vec<_>>>().filter(|v| v.len() <= 8).map(Layers) }
    fn code(&self) -> String { self.0.iter().map(usize::to_string).collect::<Vec<_>>().join(".") }
}

macro_rules! answers {
    ($($(#[$doc:meta])* $name:ident { $($value:ident $word:literal $text:literal $about:literal;)+ })+) => { $(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($value),+ }
        impl Value for $name {
            const ANSWERS: &'static [(&'static str, &'static str, &'static str)] = &[$(($word, $text, $about)),+];
            fn read(t: &str) -> Option<$name> {
                const ALL: &[$name] = &[$($name::$value),+];
                t.parse::<usize>().ok().or_else(|| Self::ANSWERS.iter().position(|a| a.0 == t)).and_then(|k| ALL.get(k)).copied()
            }
            fn code(&self) -> String { (*self as usize).to_string() }
            fn word(&self) -> String { Self::ANSWERS[*self as usize].0.into() }
        }
    )+ };
}

answers! {
    /// Where tokens go. One list for every rule in which tokens change hands.
    To {
        Back "back" "back to who had them" "Nothing is lost.";
        Winner "winner" "the winner" "Who won gets them.";
        Ground "ground" "the ground, where they fell" "They lie there until somebody at this place picks them up. If the place is gone, they fall where its neighbours are.";
        Neighbours "neighbours" "all neighbours, evenly" "What does not divide evenly goes to some of them by chance.";
        PoorestNeighbour "poorest_neighbour" "the poorest neighbours" "The poorest around are filled up to one level, as far as the tokens reach.";
        Poorest "poorest" "the poorest of all" "The poorest of the whole world are filled up to one level, as far as the tokens reach. Nobody gets everything alone.";
        OtherEnd "other_end" "the agent at the other end" "Who is linked gets them.";
        Held "held" "the link, which holds them" "They come free when the link ends, and who paid gets them back.";
        Anybody "anybody" "anybody, by chance" "Each token goes to an agent drawn by chance.";
        ByWealth "by_wealth" "the rich, by chance" "Each token goes to an agent drawn by chance, and who has twice as many tokens is drawn twice as often.";
        Newborns "newborns" "the newborns" "Those born since the last step share them. If there are none: anybody.";
        Parents "parents" "those who just had a child" "Those who had a child since the last step share them. If there are none: anybody.";
        NotParents "not_parents" "those who just had no child" "Those who had no child since the last step share them.";
        Children "children" "their own children" "The living children share them. If there are none: the neighbours.";
        NotRelatives "not_relatives" "neighbours who are no relatives" "Parents, children, brothers and sisters get nothing. If nobody else is near: anybody who is no relative.";
        Springs "springs" "the springs" "A few places where tokens come up. When an agent dies at one, its richest neighbour has it.";
        Reserve "reserve" "out of the world" "They are gone, unless a field grows again: it grows from what has left the world.";
        Liked "liked" "the neighbours its mind likes" "Who had them says how much each neighbour gets. If it likes nobody, all neighbours share them. The dead said so just before they died.";
    }
    If { No "no" "no" ""; Yes "yes" "yes" ""; Mind "mind" "if its mind says so" ""; }
    Tax {
        No "no" "nothing" "";
        Each "each" "one token from every agent, in each step" "Living costs something. Who cannot pay dies.";
        Wear "wear" "every token wears off by chance" "The rich lose more, because they have more tokens that can wear off.";
        Mind "mind" "one token, from everybody whose mind gives it" "Nobody gives its last one. Who gives nothing still gets its part of what the others gave, if it goes to all.";
    }
    Runs {
        Poorest "poorest" "to the poorest neighbour" "Tokens run downhill.";
        Poorer "poorer" "to all poorer neighbours" "Tokens run downhill, more of them where it is steeper.";
        River "river" "always the same way" "Each agent has one way out, one of its links, and keeps it. If the link ends, it takes another one by chance. So rivers form.";
        Chance "chance" "to a neighbour by chance" "Tokens wander.";
        Richest "richest" "to the richest neighbour" "Tokens run uphill.";
        Mind "mind" "as the mind likes" "The mind says how much of it goes to which neighbour, also uphill. What passes by goes on as the mind of the agent there likes. If it likes nobody, nothing runs on.";
    }
    Sent {
        One "one" "one token" "";
        Level "level" "half of the difference" "As much as makes both alike.";
        Half "half" "half of what it has" "";
        All "all" "all it has" "";
        Mind "mind" "as much as the mind likes" "";
    }
    Lies {
        Tokens "tokens" "the tokens of the agents" "";
        Ground "ground" "what lies on the ground" "Agents live from what lies at their place. It runs on by itself.";
    }
    Bite {
        One "one" "one token in a step" "";
        All "all" "all that is there" "";
        Mind "mind" "one token, or nothing if it likes" "The mind may leave it, so that it runs on or grows.";
    }
    Gives {
        Mind "mind" "whom it likes, as much as it likes" "The mind says how much, and to which neighbours.";
        Kin "kin" "one token to each poorer relative beside it" "Parents, children, brothers and sisters.";
        Givers "givers" "one token to each who gave to it last time" "Who gives gets. A new neighbour counts as one who gave.";
    }
    Fight {
        Moves "moves" "links, by a small game" "At each link both make a move, and the game says who wins. The loser gives a token.";
        Links "links" "links, by stakes" "At each link both stake tokens. Who stakes less loses them.";
        Places "places" "places, by stakes" "Everybody stakes tokens at home and at its neighbours. Who wins a place gets all that was staked there, and its mind moves in.";
        Pot "pot" "nothing: a common pot at each place" "Whoever stakes at a place lifts one token from the ground there for each one staked. All around the place share the pot evenly, also those who staked nothing.";
    }
    Split {
        Even "even" "evenly, where its mind says so" "The mind only says yes or no for each neighbour.";
        Any "any" "as the mind likes" "The mind says how much goes where.";
        Best "best" "evenly on those it likes most" "The mind says how much it likes each place or link. Only the ones it likes most get something. Who likes nothing stakes nothing, or stays at home.";
        Either "either" "spread or all on one, as the mind says" "The mind says how much it likes each place, and whether to spread or to put all on the best one.";
        PoorestFirst "poorest_first" "one by one, the poorest first" "Everybody puts one token down in turn and sees the game as it stands.";
        RichestFirst "richest_first" "one by one, the richest first" "Everybody puts one token down in turn and sees the game as it stands.";
    }
    Winner {
        Larger "larger" "the largest stake" "Of two as large, chance picks one.";
        Lottery "lottery" "chance, by the stakes" "Who staked twice as much wins twice as often.";
    }
    Union {
        No "no" "never" "";
        Tokens "tokens" "if together they staked more" "Who joins says so with its mind. The largest of them wins the place.";
        Heads "heads" "if they are more than one, whatever they staked" "Each head counts one.";
    }
    Side {
        Nobody "nobody" "nobody" "Everybody plays alone.";
        SameMind "same_mind" "who has the same mind" "Their stakes at a place count together.";
        Relatives "relatives" "relatives" "The stakes of parents, children, brothers and sisters count together.";
        Mind "mind" "who helps the one who lives there, as its mind says" "Everybody who stakes tokens at a neighbour's place says whether they count for that neighbour or against it. So minds can defend each other.";
    }
    When {
        Enough "enough" "as soon as it has enough for two" "Enough is two tokens for itself and two for each of its links. So who has many links must be rich to have a child.";
        Mind "mind" "if its mind says yes" "";
        Won "won" "after it won something" "Only who gained tokens in the last contest has a child.";
        Can "can" "whenever it can" "Whoever has the tokens for a child has one.";
        Crowded "crowded" "if no neighbour has more links than it" "It takes the tokens it has. So whoever is linked with many parts its links with a child, if the child gets some of them.";
    }
    Dowry {
        Least "least" "as few as it needs" "";
        Half "half" "half of its tokens" "Rounded down.";
        Either "either" "as few as it needs, or half, as the mind says" "";
        Gain "gain" "half of what it won last" "Rounded up.";
        Any "any" "as many as the mind likes" "";
        Most "most" "all but one" "";
    }
    Mate {
        No "no" "one parent" "";
        Any "any" "two, the other one is a neighbour by chance" "Each part of the mind comes from one of them.";
        Richest "richest" "two, the other one is the richest neighbour" "Each part of the mind comes from one of them.";
        Parents "parents" "two, if a neighbour has a child too" "Each part of the mind comes from one of them.";
        Mind "mind" "two, the other one is the neighbour its mind likes most" "Each part of the mind comes from one of them. If it likes nobody, there is only one parent.";
    }
    Offered {
        Nobody "nobody" "none, but for those by chance" "";
        Half "half" "half of them, by chance" "";
        Everybody "everybody" "all of them" "";
        Mind "mind" "those the parent's mind says yes to" "";
        Border "border" "half of them, along a border" "The neighbours are parted in two halves that hang together as well as they can. The child gets one half, and the border is linked with both. So surfaces and spaces can grow. They stay whole only if children are born one after another: two neighbours who divide at once cut across each other.";
        Fair "fair" "half of them, along a closed border, or there is no child" "As the last one, but it takes care. On the border everybody must know equally many of the others, yet not all of them, and somebody on each side. Who has no such border, or cannot pay for it, has no child. Of two neighbours who would divide at once only one does. So surfaces and spaces stay whole while they grow.";
    }
    Given {
        Copied "copied" "the parent keeps its own link" "";
        Handed "handed" "the parent hands its link over" "";
        Mind "mind" "the parent's mind says which it hands over" "";
    }
    Pays { Child "child" "the child, from what it was given" ""; Parent "parent" "the parent" ""; Mind "mind" "the parent if its mind says so, else the child" ""; }
    Seeks {
        Everybody "everybody" "everybody" "";
        Mind "mind" "who wants to" "";
        Losers "losers" "who lost something in the last contest" "";
        Lonely "lonely" "who has no link at all" "";
    }
    Finds {
        Walk "walk" "a walk along links, each step by chance" "At its end it meets who is there.";
        Look "look" "a walk along links, and it looks at everybody it meets" "The first stranger both like becomes a neighbour.";
        Steer "steer" "a walk along links, and its mind says where to" "The first stranger both like becomes a neighbour.";
        Anybody "anybody" "anybody in the world" "The only way for pieces to meet. It is not local.";
    }
    Fare {
        Free "free" "nothing" "";
        Limit "limit" "nothing, but it gets no farther than it has tokens" "Tokens only limit the way.";
        Paid "paid" "a token for each step, for the agent there" "The last token is never paid.";
    }
    Agree { Nobody "nobody" "nobody is asked" ""; Seeker "seeker" "only the one who looks" ""; Other "other" "the other one" ""; Both "both" "both" ""; }
    Ends {
        Unused "unused" "if no token went over it" "";
        Unpaid "unpaid" "if nobody pays a token for it" "Minds say for which links they pay.";
        Both "unused_and_unpaid" "if no token went over it and nobody pays for it" "Minds say for which links they pay.";
        Never "never" "never, unless a mind cuts it" "";
    }
    Cuts { No "no" "no" ""; Either "either" "yes, one end is enough" ""; Both "both" "yes, if both ends want it" ""; }
    Room {
        Free "free" "any number of links" "";
        Tokens "tokens" "one link for each token" "Who loses tokens may lose links too.";
        Bound "bound" "one link for each token, and these tokens cannot be staked" "Links bind what an agent has.";
    }
    Crowded {
        End "end" "they end" "Those unused for longest go first. The network may break.";
        Hand "hand" "they end only if the network stays whole, else a neighbour takes them" "A link ends if its two ends share a neighbour. The others go to the neighbour with the most room. If it has none left, the agent keeps them.";
        Keep "keep" "they stay, only no new ones come" "";
        Mind "mind" "those its mind likes least end" "The network may break.";
    }
    Gap {
        Open "open" "nothing: its links are gone" "";
        Hands "hands" "those who would lose touch join hands, in a ring" "Neighbours that are linked among themselves count as one group, and the one with the fewest links joins for it.";
        Chain "chain" "all its neighbours join hands, in a chain" "In an order drawn by chance, whether they are linked among themselves or not.";
        Heir "heir" "one of them takes over all its links" "The richest neighbour does.";
        Clean "clean" "one of them takes over, but only where it leaves no trace" "Nobody dies of age or by chance where the neighbours do not hang together without it. So surfaces and spaces stay whole.";
        Mind "mind" "the one it liked most takes over all its links" "The dead said so just before they died.";
    }
    Struck {
        Anybody "anybody" "anybody" "";
        Fewest "fewest" "only who has the fewest links around" "Nobody it is linked with has fewer. The others are safe in this step.";
        Mind "mind" "only who is ready to go, as its mind says" "";
    }
    Heir {
        Nearest "nearest" "who needs the fewest new links for it" "So a death takes as many links away as it can.";
        Fewest "fewest" "who has the fewest links then" "So links stay spread evenly.";
    }
    Pieces {
        Live "live" "they live on" "";
        Small "small" "small ones die" "";
        Largest "largest" "only the largest piece lives" "This looks at the whole world at once. It is not local.";
    }
    Hang {
        Stay "stay" "nothing" "";
        Leaves "leaves" "who has only one link dies" "";
        Passages "passages" "who has only one link dies, or only passes between two strangers" "Between strangers only who is poorer than both of them dies.";
    }
    Kind {
        Fixed "fixed" "always the same move" "";
        Compares "compares" "it compares tokens" "It sees whether the other one is poorer, as rich or richer, and whether it has itself less than one token for each link, enough for one, or enough for two.";
        Remembers "remembers" "it compares and remembers" "It also sees what the other one did to it last.";
        Listens "listens" "it compares, remembers and listens" "It also sees a signal the other one shows.";
        Rules "rules" "a list of rules that can grow" "The first rule that fits decides. Rules can also read how the other one looks, which is written in its own rules.";
        Net "net" "a small neural net" "It sees tokens, links, memory and signals of both, in rough steps.";
        Brain "brain" "a brain" "A neural net with real numbers. It sees both agents and their surroundings, and they send each other messages.";
    }
    Digits { Real "real" "real numbers" ""; Signs "signs" "-1, 0 and 1" ""; }
    Passes {
        Both "both" "from -1 to 1" "What a unit gives out follows what all others say. So the same brain often answers differently from case to case.";
        Positive "positive" "from 0 to 1" "A unit is silent or loud. So a brain tends to give one answer in nearly all cases.";
    }
    Change {
        Mistake "mistake" "a part of it changes by chance" "";
        Richest "richest" "it takes over a copy of the mind of the richest neighbour" "Copies can have mistakes.";
        Mind "mind" "it takes over a copy of the mind of the neighbour it likes most" "Copies can have mistakes. If it likes nobody, it stays as it is.";
    }
    Turns {
        Together "together" "all at once" "Everybody asks at the same moment. Where there is not enough for all, chance decides, never age or place.";
        Chance "chance" "one after another, in an order by chance" "Each sees what those before it did.";
        Richest "richest" "one after another, the richest first" "Each sees what those before it did.";
        Poorest "poorest" "one after another, the poorest first" "Each sees what those before it did.";
    }
}

/// How the order in which agents are asked touches a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Everybody acts on what was there before. The order cannot matter.
    AtOnce,
    /// As the setting of its group says that asks for the order.
    AsSet,
    /// It is no rule of a step.
    Still,
}
pub use Mark::*;

pub struct Setting {
    pub at: &'static str,
    pub name: &'static str,
    /// The question, for a menu, and more about it.
    pub ask: &'static str,
    pub about: &'static str,
    pub mark: Mark,
    pub answers: &'static [(&'static str, &'static str, &'static str)],
    /// The answers that are allowed here, or for amounts the values a menu offers. Empty: all.
    pub offers: &'static [&'static str],
    /// The smallest and the largest amount.
    pub range: (f64, f64),
    /// Why it means nothing in this world, if so.
    pub idle: fn(&Law) -> Option<&'static str>,
}

const ANY: (f64, f64) = (0.0, 4e9);

/// `laws!` writes the fields, the table and their reading once.
macro_rules! laws {
    ($($at:literal $name:ident: $type:ty = $usual:expr, $mark:ident, $ask:literal, $about:literal, $offers:expr, $range:expr, $idle:expr;)+) => {
        /// What the rules of a world are.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Law { $(pub $name: $type,)+ }
        impl Law {
            pub fn usual() -> Law { Law { $($name: $usual,)+ } }
            /// One setting, as it stands in the number, or in words.
            pub fn code(&self, name: &str) -> String { match name { $(stringify!($name) => self.$name.code(),)+ _ => String::new() } }
            pub fn word(&self, name: &str) -> String { match name { $(stringify!($name) => self.$name.word(),)+ _ => String::new() } }
            pub fn put(&mut self, name: &str, text: &str) -> Result<(), String> {
                let s = find(name).ok_or_else(|| format!("there is no setting called {name}"))?;
                match name { $(stringify!($name) => {
                    let value = <$type as Value>::read(text).ok_or_else(|| format!("{name} cannot be {text}"))?;
                    if !s.answers.is_empty() && !s.offers.is_empty() && !s.offers.contains(&value.word().as_str()) { return Err(format!("{name} cannot be {}", value.word())); }
                    if s.range != ANY { if let Ok(x) = value.code().parse::<f64>() { if x < s.range.0 || x > s.range.1 { return Err(format!("{name} lies between {} and {}", s.range.0, s.range.1)); } } }
                    self.$name = value;
                })+ _ => unreachable!() }
                Ok(())
            }
        }
        /// Every setting, in the order of a number.
        pub static TABLE: &[Setting] = &[$(Setting { at: $at, name: stringify!($name), ask: $ask, about: $about, mark: $mark, answers: <$type as Value>::ANSWERS, offers: $offers, range: $range, idle: $idle }),+];
    };
}

fn unless(on: bool, why: &'static str) -> Option<&'static str> { if on { None } else { Some(why) } }
fn needs(l: &Law, p: Phase) -> Option<&'static str> { unless(l.order.has(p), p.missing()) }
fn fights(l: &Law) -> Option<&'static str> { needs(l, Phase::Contest) }
fn stakes(l: &Law) -> Option<&'static str> { fights(l).or(unless(l.contest != Fight::Moves, "nothing is staked")) }
fn places(l: &Law) -> Option<&'static str> { fights(l).or(unless(l.contest == Fight::Places, "places are not contested")) }
fn births(l: &Law) -> Option<&'static str> { needs(l, Phase::Births) }
fn seeks(l: &Law) -> Option<&'static str> { needs(l, Phase::Search) }
fn ends(l: &Law) -> Option<&'static str> { needs(l, Phase::Ends) }
fn dies(l: &Law) -> Option<&'static str> { needs(l, Phase::Deaths) }
fn thinks(l: &Law) -> Option<&'static str> { unless(l.asks(), "no mind is ever asked") }
fn nets(l: &Law) -> Option<&'static str> { thinks(l).or(unless(matches!(l.minds, Kind::Net | Kind::Brain) || l.rival == Rival::Net || l.rival == Rival::Brain, "no mind is a net")) }
fn brains(l: &Law) -> Option<&'static str> { thinks(l).or(unless(l.minds == Kind::Brain || l.rival == Rival::Brain, "no mind is a brain")) }
fn makes_links(l: &Law) -> bool { l.order.has(Phase::Births) || l.order.has(Phase::Search) || l.order.has(Phase::Deaths) && l.gap != Gap::Open }

answers! {
    Rival {
        No "no" "no, all founders have the same kind" "";
        Fixed "fixed" "yes: always the same move" "";
        Compares "compares" "yes: it compares tokens" "";
        Remembers "remembers" "yes: it compares and remembers" "";
        Listens "listens" "yes: it compares, remembers and listens" "";
        Rules "rules" "yes: a list of rules that can grow" "";
        Net "net" "yes: a small neural net" "";
        Brain "brain" "yes: a brain" "";
    }
}

impl Split {
    /// Whether the stakes are put down one after another by themselves.
    pub fn in_turn(self) -> bool { matches!(self, Split::PoorestFirst | Split::RichestFirst) }
}

impl Crowded {
    /// Whether links that are too many simply end.
    pub fn ends(self) -> bool { matches!(self, Crowded::End | Crowded::Mind) }
}

const DEAD: &[&str] = &["ground", "neighbours", "poorest_neighbour", "liked", "poorest", "anybody", "by_wealth", "newborns", "parents", "not_parents", "children", "not_relatives", "springs", "reserve"];
const LOST: &[&str] = &["back", "winner", "ground", "neighbours", "poorest_neighbour", "liked", "poorest", "anybody", "by_wealth", "not_relatives", "springs", "reserve"];
const NEW: &[&str] = &["ground", "poorest", "anybody", "by_wealth", "newborns", "parents", "not_parents", "springs", "reserve"];
const TAXED: &[&str] = &["ground", "neighbours", "poorest_neighbour", "liked", "poorest", "anybody", "by_wealth", "newborns", "parents", "not_parents", "springs", "reserve"];
const PRICE: &[&str] = &["held", "other_end", "ground", "neighbours", "poorest_neighbour", "liked", "poorest", "anybody", "springs", "reserve"];
const CHANCES: &[&str] = &["0", "0.01", "0.03", "0.0625", "0.1", "0.2", "0.5", "1"];

laws! {
    "O" order: Order = Order::usual(), Still, "What happens in a step, and in which order?", "A step is a list of phases, and all of them come in every step. A phase may stand there twice, or not at all.", &[], ANY, |_| None;

    "I" tax: Tax = Tax::No, AtOnce, "What does living cost?", "Tokens that are taken in every step. Here nobody has to wait for a turn: all pay only for themselves, so an order would change nothing.", &[], ANY, |l| needs(l, Phase::Income);
    "Iw" wear: u32 = 5, AtOnce, "How fast do tokens wear off?", "Each token wears off with a chance of 1 in 2, multiplied by itself so many times. 5 means 1 in 32.", &["3", "4", "5", "6", "7", "8", "10"], (0.0, 30.0), |l| needs(l, Phase::Income).or(unless(l.tax == Tax::Wear, "tokens do not wear off"));
    "It" tax_to: To = To::Springs, AtOnce, "Where does that go?", "What was taken for living.", TAXED, ANY, |l| needs(l, Phase::Income).or(unless(l.tax != Tax::No, "living costs nothing"));
    "In" new_tokens: u32 = 0, AtOnce, "New tokens in each step", "They come from what has left the world, and if nothing has, they are made anew.", &["0", "1", "10", "100", "1000"], (0.0, 1e6), |l| needs(l, Phase::Income);
    "Ig" income_to: To = To::Springs, AtOnce, "Who gets the new tokens?", "", NEW, ANY, |l| needs(l, Phase::Income).or(unless(l.new_tokens > 0, "no new tokens come"));
    "Is" springs: u32 = 1, AtOnce, "How many springs?", "Places where tokens come up. They are drawn by chance at the start.", &["1", "2", "4", "8", "16", "64"], (1.0, 1e6), |l| unless(l.to_springs(), "nothing goes to springs");
    "Ir" regrow: f64 = 0.0, AtOnce, "How fast does a field grow again?", "Each token on the ground brings another one out of the reserve with this chance, at its place or next to it. A place that was eaten bare grows again only from its neighbours.", &["0", "0.01", "0.03", "0.1", "0.3"], (0.0, 1.0), |l| needs(l, Phase::Income).or(unless(l.to_ground(), "nothing ever lies on the ground"));

    "F" flow: Runs = Runs::Poorest, AsSet, "Where do tokens run?", "They run along links. They do so by themselves, unless the mind steers them.", &[], ANY, |l| needs(l, Phase::Flow);
    "Fq" flow_turns: Turns = Turns::Together, AsSet, "Do tokens run all at once, or one agent after another?", "One after another: each sends by what it and its neighbours have when its turn comes, also what just came to it.", &[], ANY, |l| needs(l, Phase::Flow);
    "Fw" flow_of: Lies = Lies::Tokens, AsSet, "What runs?", "", &[], ANY, |l| needs(l, Phase::Flow).or(unless(l.to_ground(), "nothing ever lies on the ground"));
    "Fa" flow_amount: Sent = Sent::One, AsSet, "How much runs?", "", &[], ANY, |l| needs(l, Phase::Flow);
    "Fm" must: bool = false, AsSet, "Must everybody send?", "If not, tokens only run where the other one is poorer by at least two, and nobody sends its last one. Uphill and as the mind likes they run without this difference. If yes, they run in any case.", &[], ANY, |l| needs(l, Phase::Flow).or(unless(!matches!(l.flow, Runs::River | Runs::Chance) || l.flow_of == Lies::Tokens, "what lies on the ground runs in any case"));
    "Fs" flow_self: bool = false, AsSet, "May an agent also send to itself?", "If yes, it is one of those its tokens can run to, by the same rule as its neighbours, and what it sends to itself stays. A mind likes itself as much as it likes to keep tokens. In a river such an agent is a lake: what comes there stays.", &[], ANY, |l| needs(l, Phase::Flow).or(unless(l.must || !matches!(l.flow, Runs::Poorest | Runs::Poorer), "tokens only run to who is poorer, and nobody is poorer than itself"));
    "Fr" reach: u32 = 1, AsSet, "How far do they run in one step?", "In links.", &["1", "2", "3", "5", "10"], (1.0, 64.0), |l| needs(l, Phase::Flow);
    "Ft" toll: f64 = 0.0, AsSet, "Toll on the way", "The chance that an agent on the way keeps a token that passes by.", &["0", "0.1", "0.3", "0.5"], (0.0, 1.0), |l| needs(l, Phase::Flow).or(unless(l.reach > 1, "tokens only run to the next one"));
    "Fv" veins: bool = false, AtOnce, "Do links widen with use?", "A link over which more ran takes more next time. Unused ones narrow again.", &[], ANY, |l| needs(l, Phase::Flow);
    "Fe" bite: Bite = Bite::One, AtOnce, "How much does an agent pick up from the ground?", "", &[], ANY, |l| unless(l.to_ground(), "nothing ever lies on the ground");

    "G" gifts: Gives = Gives::Mind, AsSet, "Whom do agents give tokens?", "", &[], ANY, |l| needs(l, Phase::Gifts);
    "Gq" gift_turns: Turns = Turns::Together, AsSet, "Does everybody give at once, or one after another?", "One after another: each gives by what it has when its turn comes, also what it just got.", &[], ANY, |l| needs(l, Phase::Gifts);
    "Gl" loan: u32 = 0, AsSet, "After how many steps must a gift be paid back?", "0: never. Who cannot pay gives what it has.", &["0", "1", "4", "16", "64"], (0.0, 65000.0), |l| needs(l, Phase::Gifts);

    "C" contest: Fight = Fight::Places, AsSet, "What is contested?", "", &[], ANY, fights;
    "Cq" contest_turns: Turns = Turns::Together, AsSet, "Is everything decided at once, or one after another?", "One after another: a place or a link is decided before the next one, and the winner’s mind moves in at once. Whoever stakes there does it with what it has then, also with what it just won, and keeps a part for those that are still to come.", &[], ANY, |l| fights(l).or(unless(l.contest == Fight::Moves || !l.split.in_turn(), "the stakes are put down one after another already"));
    "Cg" game: u32 = 8, AsSet, "Which game?", "All games with two, three or four moves. 8 is rock, paper, scissors.", &["0", "1", "2", "5", "8", "20", "50"], (0.0, 50.0), |l| fights(l).or(unless(l.contest == Fight::Moves, "nobody makes a move"));
    "Cs" split: Split = Split::Any, AsSet, "How are tokens staked?", "", &[], ANY, stakes;
    "Ci" home_weight: f64 = 1.0, AsSet, "How much does a token at home count?", "1.5: one and a half times.", &["0.5", "1", "1.5", "2", "4"], (0.01, 1000.0), |l| stakes(l).or(places(l));
    "Ck" keep_home: f64 = 0.0, AsSet, "Which share must stay at home?", "", &["0", "0.1", "0.3", "0.5"], (0.0, 1.0), |l| stakes(l).or(places(l));
    "Cw" winner: Winner = Winner::Larger, AsSet, "Who wins?", "", &[], ANY, |l| stakes(l).or(unless(l.contest != Fight::Pot, "nobody wins a common pot"));
    "Cu" union: Union = Union::No, AsSet, "Can the smaller ones join against the largest?", "", &[], ANY, |l| places(l).or(unless(l.winner == Winner::Larger, "chance picks the winner"));
    "Cp" side: Side = Side::Nobody, AsSet, "Who plays on one side?", "", &[], ANY, places;
    "Cl" lost_to: To = To::Winner, AsSet, "Where do lost tokens go?", "", LOST, ANY, |l| fights(l).or(unless(l.contest != Fight::Pot, "nobody loses in a common pot"));
    "Cm" moves_in: f64 = 1.0, AsSet, "How often does the winner's mind move in?", "The loser goes on with a copy of the winner's mind.", CHANCES, (0.0, 1.0), |l| fights(l).or(unless(l.contest != Fight::Pot, "nobody wins a common pot"));

    "B" births: When = When::Enough, AsSet, "When is a child born?", "", &[], ANY, births;
    "Bq" birth_turns: Turns = Turns::Together, AsSet, "Are children born all at once, or one after another?", "All at once: everybody looks at the same network, then all children appear together. One after another: a child is born and linked before the next parent looks.", &[], ANY, births;
    "Ba" dowry: Dowry = Dowry::Half, AsSet, "How many tokens does a child get?", "", &["least", "half", "either", "gain", "any", "most"], ANY, births;
    "Bc" least_child: u32 = 1, AsSet, "How many tokens does a child need?", "If half would be less, it gets so many. If the parent has not so many to give, or its mind wants to give less, there is no birth.", &["1", "2", "5", "10", "20", "50"], (1.0, 1e6), births;
    "Bk" parent_keeps: bool = true, AsSet, "Does the parent keep at least one token?", "If not, it may give all and die.", &[], ANY, |l| births(l).or(unless(l.dowry == Dowry::Any, "it always keeps some"));
    "Bm" second_parent: Mate = Mate::No, AsSet, "One parent or two?", "", &[], ANY, births;
    "Bp" mate_pays: If = If::No, AsSet, "Does the second parent pay too?", "It gives as much as the first one, if it has it. Its own mind is asked.", &[], ANY, |l| births(l).or(unless(l.second_parent != Mate::No, "there is no second parent"));

    "H" offered: Offered = Offered::Nobody, AsSet, "To which neighbours of its parent is a child linked?", "What a link costs, who may have how many, and when it ends is the same for all links. See “Links”.", &[], ANY, births;
    "Hn" by_chance_too: u32 = 0, AsSet, "And to how many of them by chance?", "In any case, whatever the parent's mind says. Chance picks among those that have room for a link.", &["0", "1", "2", "3", "5"], (0.0, 1e6), |l| births(l).or(unless(matches!(l.offered, Offered::Nobody | Offered::Mind), "the number follows by itself"));
    "Ho" with_parent: If = If::Yes, AsSet, "And to the parent itself?", "Then no child is born where there is no room or no token for this link.", &[], ANY, |l| births(l).or(unless(l.offers(), "else it would have no link at all"));
    "Hg" given: Given = Given::Copied, AsSet, "And what about the parent's own link there?", "", &[], ANY, |l| births(l).or(unless(l.offers() && !l.splits(), "no such link is offered"));
    "Hw" birth_payer: Pays = Pays::Child, AsSet, "Who pays for the links of a child?", "", &[], ANY, |l| births(l).or(unless(l.price > 0, "a link costs nothing"));

    "N" seekers: Seeks = Seeks::Mind, AsSet, "Who looks for a new neighbour?", "", &[], ANY, seeks;
    "Nq" search_turns: Turns = Turns::Together, AsSet, "Does everybody search at once, or one after another?", "All at once: all go their ways on the network as it was. One after another: each is linked with whom it found before the next one sets out.", &[], ANY, seeks;
    "Nr" seek_rate: f64 = 1.0, AsSet, "How often?", "The chance in each step.", &["1", "0.5", "0.1", "0.03", "0.01", "0.001"], (0.0, 1.0), seeks;
    "Nf" finds: Finds = Finds::Walk, AsSet, "How does it find somebody?", "", &[], ANY, |l| seeks(l).or(unless(l.seekers != Seeks::Lonely, "who has no link cannot walk and can only meet anybody"));
    "Ns" way: u32 = 2, AsSet, "How many steps does it go at most?", "2 steps lead to a neighbour's neighbour. 0: as many as it has tokens.", &["0", "2", "3", "5", "10"], (0.0, 1e6), |l| seeks(l).or(unless(!l.meets_anybody(), "it does not walk"));
    "Np" fare: Fare = Fare::Free, AsSet, "What does a step cost?", "", &[], ANY, |l| seeks(l).or(unless(!l.meets_anybody(), "it does not walk"));
    "Nc" consent: Agree = Agree::Both, AsSet, "Who must agree to the link?", "", &[], ANY, seeks;
    "Nm" instead: If = If::No, AsSet, "Does it give up the link it went over?", "Then it steps on, and its number of links stays the same.", &[], ANY, |l| seeks(l).or(unless(!l.meets_anybody(), "it went over no link of its own"));

    "U" ends: Ends = Ends::Unused, AsSet, "When does a link end?", "Tokens that are staked, sent, given or lost along a link use it. A new link counts as used.", &[], ANY, ends;
    "Uq" end_turns: Turns = Turns::Together, AsSet, "Do links end all at once, or one after another?", "Who may go hangs on the way round it. All at once: a link counts only on neighbours that will stay for certain. One after another: on those that are still there when its turn comes.", &[], ANY, |l| ends(l).or(unless(l.needs_shared > 0 && (l.ends != Ends::Never || l.minds_cut != Cuts::No), "no link here hangs on what becomes of another one"));
    "Uw" unused_for: u32 = 1, AsSet, "How many times in a row must it be unused?", "Counted each time this phase comes.", &["1", "2", "4", "8", "16", "64"], (1.0, 200.0), |l| ends(l).or(unless(matches!(l.ends, Ends::Unused | Ends::Both), "unused links stay"));
    "Un" needs_shared: u32 = 1, AsSet, "How many neighbours must both ends share, so that it may go?", "With 1 a cut can never break the network: a way round stays. With 0 every such link goes.", &["0", "1", "2", "3"], (0.0, 64.0), |l| ends(l).or(unless(l.ends != Ends::Never || l.minds_cut != Cuts::No, "no link ends here"));
    "Uc" minds_cut: Cuts = Cuts::No, AsSet, "May minds cut a link?", "", &[], ANY, ends;
    "Ut" upkeep_to: To = To::OtherEnd, AsSet, "Who gets what is paid to keep a link?", "", &["other_end", "ground", "neighbours", "poorest_neighbour", "liked", "poorest", "anybody", "springs", "reserve"], ANY, |l| ends(l).or(unless(matches!(l.ends, Ends::Unpaid | Ends::Both), "nobody pays to keep a link"));
    "Uo" upkeep_turns: Turns = Turns::Together, AsSet, "Do they pay all at once, or one after another?", "One after another: nobody pays for a link that its neighbour has paid for already.", &[], ANY, |l| ends(l).or(unless(matches!(l.ends, Ends::Unpaid | Ends::Both), "nobody pays to keep a link"));

    "K" room: Room = Room::Free, Still, "How many links can an agent have?", "This holds for every link, however it was made.", &[], ANY, |_| None;
    "Kc" crowded: Crowded = Crowded::End, AsSet, "What becomes of links that an agent has too few tokens for?", "Asked at the end of each step. Links can be handed over only one after another, else the network could break. If they do not simply end, links that close the gap of a dead one are made in any case.", &[], ANY, |l| unless(l.room != Room::Free, "an agent may have any number of links");
    "Kq" trim_turns: Turns = Turns::Together, AsSet, "Do links that are too many go at once, or one after another?", "One after another: who comes later sees which links are gone already, so fewer end.", &[], ANY, |l| unless(l.most_links > 0 || l.room != Room::Free && l.crowded.ends(), if l.room == Room::Free { "an agent may have any number of links" } else { "links can only be handed over one after another" });
    "Km" most_links: u32 = 0, AsSet, "Never more than", "0: no such limit.", &["0", "4", "6", "8", "16", "32"], (0.0, 1e6), |_| None;
    "Kp" price: u32 = 0, Still, "What does it cost to make a link?", "In tokens. Whoever wants the link pays it, and keeps at least one token. Who cannot pay gets no link.", &["0", "1", "2", "5"], (0.0, 1000.0), |l| unless(makes_links(l), "no link is ever made");
    "Kt" price_to: To = To::Held, Still, "Where does the price go?", "", PRICE, ANY, |l| unless(makes_links(l), "no link is ever made").or(unless(l.price > 0, "a link costs nothing"));

    "D" gap: Gap = Gap::Open, AsSet, "What closes the gap when an agent dies?", "Who has no tokens left dies.", &[], ANY, dies;
    "Dq" death_turns: Turns = Turns::Together, AsSet, "Do agents die all at once, or one after another?", "One after another: a gap closes before the next one is asked whether it dies. Pieces that break off always go all at once.", &[], ANY, dies;
    "Da" by_chance: f64 = 0.0, AsSet, "Can an agent die by chance?", "The chance in each step.", &["0", "0.001", "0.004", "0.01", "0.03", "0.1"], (0.0, 1.0), dies;
    "Dw" struck: Struck = Struck::Anybody, AsSet, "Whom can bad luck strike?", "", &[], ANY, |l| dies(l).or(unless(l.by_chance > 0.0, "nobody dies by chance"));
    "De" heir: Heir = Heir::Nearest, AsSet, "Who takes over, if several can without a trace?", "", &[], ANY, |l| dies(l).or(unless(l.gap == Gap::Clean, "the gap closes in another way"));
    "Do" oldest: u32 = 0, AsSet, "How old can an agent get?", "In steps. 0: as old as it likes.", &["0", "10", "50", "100", "300", "1000"], (0.0, 4e9), dies;
    "Db" buys_life: If = If::No, AsSet, "Can it pay to live on?", "One token for each step beyond that age.", &[], ANY, |l| dies(l).or(unless(l.oldest > 0, "nobody dies of age"));
    "Dt" dead_to: To = To::Neighbours, AsSet, "Where do the tokens of the dead go?", "", DEAD, ANY, |l| dies(l).or(unless(l.leaves_tokens(), "who dies has nothing left"));
    "Dp" pieces: Pieces = Pieces::Live, AtOnce, "What happens to pieces that break off?", "", &[], ANY, dies;
    "Dk" small: u32 = 8, AtOnce, "How small is small?", "Pieces with at most so many agents die.", &["1", "2", "4", "8", "16", "64"], (1.0, 1e6), |l| dies(l).or(unless(l.pieces == Pieces::Small, "small pieces are not asked for"));
    "Dh" hangers: Hang = Hang::Stay, AsSet, "What happens to those who only hang on?", "What they had goes where the tokens of the dead go.", &[], ANY, dies;
    "Dd" disaster: f64 = 0.0, AtOnce, "Do disasters happen?", "The chance in each step. A disaster strikes a place, and everybody within a few links dies.", &["0", "0.01", "0.03", "0.1", "0.3"], (0.0, 1.0), dies;
    "Dr" radius: u32 = 2, AtOnce, "How far does a disaster reach?", "In links.", &["1", "2", "3", "5"], (0.0, 64.0), |l| dies(l).or(unless(l.disaster > 0.0, "there are no disasters"));

    "M" minds: Kind = Kind::Compares, AtOnce, "What kind of mind do agents have?", "A mind answers all questions of the other rules.", &[], ANY, thinks;
    "Mu" mistakes: f64 = 0.0625, Still, "How often is a mind copied with a mistake?", "", CHANCES, (0.0, 1.0), thinks;
    "Ml" living: f64 = 0.03, AsSet, "How often does a living mind change?", "The chance each time the phase “Minds change” comes.", &["0.01", "0.03", "0.0625", "0.1", "0.2", "0.5", "1"], (0.0, 1.0), |l| needs(l, Phase::Minds).or(thinks(l));
    "Mc" change: Change = Change::Mistake, AsSet, "How does a living mind change?", "", &[], ANY, |l| needs(l, Phase::Minds).or(thinks(l)).or(unless(l.living > 0.0, "living minds do not change"));
    "Mq" mind_turns: Turns = Turns::Together, AsSet, "Do minds change all at once, or one after another?", "One after another: who copies a neighbour gets the mind that this one has by then, perhaps a new one.", &[], ANY, |l| needs(l, Phase::Minds).or(thinks(l)).or(unless(l.living > 0.0 && l.change != Change::Mistake, "nobody looks at others for this"));
    "Mr" at_random: bool = false, AtOnce, "Do minds answer by chance?", "This is a test: whatever still happens needs no mind.", &[], ANY, thinks;
    "Mh" layers: Layers = Layers(vec![16]), Still, "How large is a net?", "Its hidden layers.", &["8", "16", "32", "16.16", "50.45.40.35.30"], ANY, nets;
    "Mk" digits: Digits = Digits::Real, Still, "What is a brain made of?", "", &[], ANY, brains;
    "Mf" passes: Passes = Passes::Both, Still, "Which numbers pass on inside a brain?", "Between its layers.", &[], ANY, brains;
    "Mm" message: u32 = 4, AtOnce, "How long is a message?", "So many numbers go to each neighbour, and are read in the next look. 0: no messages.", &["0", "2", "4", "8", "16"], (0.0, 64.0), brains;
    "Mg" memory: bool = true, Still, "Does a brain remember?", "It sees its age, who won last, what was staked, and who gave it something.", &[], ANY, brains;
    "Md" noise: f64 = 0.2, Still, "How large is a change in a brain?", "One weight in ten changes, by about this much of its usual size.", &["0.05", "0.1", "0.2", "0.4"], (0.0, 10.0), brains;
    "Mz" chance_inputs: u32 = 2, Still, "Does a brain hear a dice?", "So many inputs are drawn by chance at every look.", &["0", "1", "2", "5", "10"], (0.0, 64.0), brains;

    "W" founders: Many = Many::OneIn(4), Still, "How many agents begin?", "A number, or one for every so many tokens.", &["3", "32", "100", "1000", "1:100", "1:10", "1:4"], ANY, |_| None;
    "Wl" ring: u32 = 2, Still, "How many links has each at the start?", "They stand on a ring, and each is linked with the next ones on both sides.", &["2", "4", "6", "10", "20"], (2.0, 1000.0), |_| None;
    "Wm" moved: f64 = 0.0, Still, "Which share of these links leads anywhere?", "They are moved to agents drawn by chance.", &["0", "0.05", "0.2", "0.5", "1"], (0.0, 1.0), |_| None;
    "Wr" rival: Rival = Rival::No, Still, "Has every second founder another kind of mind?", "Then two kinds of minds compete.", &[], ANY, thinks;
    "T" tokens: u32 = 4096, Still, "How many tokens?", "More tokens make a larger world.", &["1024", "4096", "16384", "65536", "262144"], (2.0, 1e8), |_| None;
    "S" seed: u64 = 1, Still, "Seed", "The luck of this world. The same number gives the same world again.", &[], (0.0, 1.8e19), |_| None;
}

pub fn find(name: &str) -> Option<&'static Setting> { TABLE.iter().find(|s| s.name == name) }

impl Law {
    /// Every payee that some rule in this world names.
    fn payees(&self) -> Vec<To> {
        let on = |name: &str, to: To| if (find(name).unwrap().idle)(self).is_none() { Some(to) } else { None };
        // `springs` and the ground ask for this, so no `idle` below may ask for them.
        [on("income_to", self.income_to), on("tax_to", self.tax_to), on("lost_to", self.lost_to), on("upkeep_to", self.upkeep_to), on("price_to", self.price_to), if self.order.has(Phase::Deaths) { Some(self.dead_to) } else { None }].into_iter().flatten().collect()
    }
    pub fn to_springs(&self) -> bool { self.payees().contains(&To::Springs) }
    pub fn to_ground(&self) -> bool { self.payees().contains(&To::Ground) }
    /// Whether somebody says whom its tokens go to.
    pub fn to_liked(&self) -> bool { [self.tax_to, self.lost_to, self.upkeep_to, self.price_to, self.dead_to].contains(&To::Liked) && self.payees().contains(&To::Liked) }
    pub fn has(&self, p: Phase) -> bool { self.order.has(p) }

    /// The order in which agents are asked, for the settings and the phase of this letter.
    pub fn turns(&self, letter: char) -> Turns {
        match letter.to_ascii_uppercase() {
            'F' => self.flow_turns,
            'G' => self.gift_turns,
            'C' => self.contest_turns,
            'B' | 'H' => self.birth_turns,
            'N' => self.search_turns,
            'U' => self.end_turns,
            'D' => self.death_turns,
            'M' => self.mind_turns,
            'K' => self.trim_turns,
            // Everybody pays only for itself, and what comes in arrives when all have paid.
            _ => Turns::Together,
        }
    }
    /// Whether agents act one after another where this rule is played.
    pub fn in_turn(&self, s: &Setting) -> bool {
        if matches!(s.name, "upkeep_to" | "upkeep_turns") { return self.upkeep_turns != Turns::Together; }
        s.mark == AsSet && (self.turns(s.at.chars().next().unwrap()) != Turns::Together || s.name == "split" && self.split.in_turn() || s.name == "crowded" && self.crowded == Crowded::Hand)
    }

    /// Whether anybody can die who still holds tokens.
    fn leaves_tokens(&self) -> bool { self.by_chance > 0.0 || self.oldest > 0 || self.pieces != Pieces::Live || self.hangers != Hang::Stay || self.disaster > 0.0 || self.price > 0 && self.price_to == To::Held || self.to_ground() }

    /// Whether searchers walk nowhere, but meet somebody drawn out of all.
    pub fn meets_anybody(&self) -> bool { self.finds == Finds::Anybody || self.seekers == Seeks::Lonely }

    /// Whether a child is linked to neighbours of its parent at all.
    /// Whether mother and child part the neighbours between them, along a border.
    pub fn splits(&self) -> bool { matches!(self.offered, Offered::Border | Offered::Fair) }
    pub fn offers(&self) -> bool { self.offered != Offered::Nobody || self.by_chance_too > 0 }

    /// What means nothing here gets its usual value. So a world has one number.
    pub fn quiet(&mut self) {
        let usual = Law::usual();
        for _ in 0..TABLE.len() {
            let was = self.clone();
            for s in TABLE { if (s.idle)(self).is_some() { self.put(s.name, &usual.code(s.name)).unwrap(); } }
            if *self == was { return; }
        }
        unreachable!("the settings do not come to rest: {self:?}")
    }

    /// Why these settings make no world. As few reasons as possible.
    pub fn wrong(&self) -> Option<String> {
        let n = self.founders();
        if n < 2 { return Some("a world needs at least two founders".into()); }
        if n as u64 > self.tokens as u64 { return Some("each founder needs a token".into()); }
        if self.ring as u64 >= n as u64 { return Some("each founder can only be linked with the others".into()); }
        None
    }

    pub fn founders(&self) -> u32 { match self.founders { Many::Number(n) => n, Many::OneIn(k) => self.tokens / k } }
}
