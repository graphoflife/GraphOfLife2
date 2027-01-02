//! What is true in a world, and the values and short texts that depend on it.
//! The library asks for these by name. An unknown name breaks down, and so does
//! the compiler if a setting or an answer is missing here.

use super::Printer;
use crate::games;
use crate::life::mind::{output, Shape, Sight, To2, QUESTIONS, SIGN, TICKET, TOWARDS};
use crate::life::order::Phase;
use crate::life::table::*;
use crate::life::world::Why;
use std::collections::HashMap;

/// The names of all questions to minds, in the order of `mind.rs`: those about others, those about itself, and the sign it shows.
const ASKED: [&str; QUESTIONS] = ["move", "stake", "join", "child", "hand", "gift", "keep", "cut", "meet", "run", "side", "mate", "learn", "home", "breed", "give", "hold", "gifts", "eat", "seek", "spread", "pay", "send", "treat", "bind", "live", "sign"];

/// How the program calls the uses of luck.
pub const LUCK: &[(&str, Why)] = &[
    ("start", Why::Start), ("settle", Why::Settle), ("tax", Why::Tax), ("new", Why::New), ("regrow", Why::Regrow), ("flow", Why::Flow), ("toll", Why::Toll), ("way", Why::Way), ("gift", Why::Gift), ("stake", Why::Stake),
    ("win", Why::Win), ("moves_in", Why::MovesIn), ("birth", Why::Birth), ("mate", Why::Mate), ("offer", Why::Offer), ("copy", Why::Copy), ("seek", Why::Seek), ("walk", Why::Walk), ("end", Why::End), ("cut", Why::Cut),
    ("trim", Why::Trim), ("die", Why::Die), ("gap", Why::Gap), ("disaster", Why::Disaster), ("living", Why::Living), ("input", Why::Input), ("order", Why::Order), ("dice", Why::Dice),
];

#[derive(Clone)]
pub struct Facts { law: Law, facts: HashMap<String, bool>, values: HashMap<&'static str, String> }

/// For each setting with named answers a fact `setting-answer` for every answer. The list must name them all, or this does not compile.
macro_rules! answers {
    ($facts:ident, $($name:ident: $type:ident { $($value:ident)+ })+) => { $(
        let is = match $name { $($type::$value => $type::$value.word()),+ };
        for word in [$($type::$value.word()),+] { $facts.insert(format!("{}-{word}", stringify!($name)), word == is); }
    )+ };
}

fn is_net(kind: Kind) -> bool { match kind { Kind::Net | Kind::Brain => true, Kind::Fixed | Kind::Compares | Kind::Remembers | Kind::Listens | Kind::Rules => false } }
/// Minds of one make can be mixed.
fn make(kind: Kind) -> &'static str { match kind { Kind::Fixed | Kind::Compares | Kind::Remembers | Kind::Listens => "table", Kind::Rules => "rules", Kind::Net => "net", Kind::Brain => "brain" } }

/// The function of the program for a payee, and whether all that goes there is dealt out together. The others must know who had the tokens.
fn payee(to: To) -> (&'static str, bool) {
    match to {
        To::Reserve => ("to_reserve", true),
        To::Poorest => ("to_poorest", true),
        To::Anybody => ("to_anybody", true),
        To::ByWealth => ("to_by_wealth", true),
        To::Newborns => ("to_newborns", true),
        To::Parents => ("to_parents", true),
        To::NotParents => ("to_not_parents", true),
        To::Springs => ("to_springs", true),
        To::Ground => ("to_ground", false),
        To::Neighbours => ("to_neighbours", false),
        To::PoorestNeighbour => ("to_poorest_neighbour", false),
        To::Children => ("to_children", false),
        To::NotRelatives => ("to_not_relatives", false),
        To::Liked => ("to_liked", false),
        To::OtherEnd => ("to_other_end", false),
        // The rules see to these themselves, so nothing is ever on its way to them.
        To::Back | To::Winner | To::Held => unreachable!("tokens never travel there: {to:?}"),
    }
}
/// Whether tokens go to somebody near the one who had them.
fn near(to: To) -> bool { matches!(to, To::Ground | To::Neighbours | To::PoorestNeighbour | To::Children | To::NotRelatives | To::Liked) }

/// A tuple in Python.
fn tuple(names: &[&str]) -> String { format!("({}{})", names.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", "), if names.len() == 1 { "," } else { "" }) }
fn number_word(n: u32, one: &str, more: &str) -> String { if n == 1 { one.into() } else { format!("{n} {more}").trim_end().into() } }

impl Facts {
    pub fn is(&self, name: &str) -> bool { *self.facts.get(name).unwrap_or_else(|| panic!("no fact is called {name}")) }
    pub fn value(&self, name: &str, printer: &Printer) -> String {
        match name {
            "dicts" => printer.known(self),
            // This is put in last of all.
            "lucks" => "$lucks".into(),
            _ => self.values.get(name).unwrap_or_else(|| panic!("no value is called {name}")).clone(),
        }
    }
    /// The name of a piece. Pieces of nets have a name for each kind of net.
    pub fn named(&self, name: &str) -> String { match name.strip_prefix('$') { Some(n) => self.values.get(n).cloned().unwrap_or_default(), None => name.into() } }

    /// Texts that depend on the world: `None` if they mean nothing here.
    pub fn call(&self, name: &str, args: &[&str]) -> Option<String> {
        let l = &self.law;
        let other = args.get(3).copied().unwrap_or("0");
        Some(match (name, args) {
            // Tokens go on their way: which setting says where to, how many, who had them, and who else is meant.
            ("owe", _) => {
                let to = match args[0] { "income_to" => l.income_to, "tax_to" => l.tax_to, "lost_to" => l.lost_to, "upkeep_to" => l.upkeep_to, "price_to" => l.price_to, "dead_to" => l.dead_to, x => panic!("{x} names no payee") };
                if to == To::OtherEnd { return self.call("owe_other", &[args[1], args[2], other]); }
                if to == To::Reserve && !self.is("regrow") { return None; }
                let (payee, pot) = payee(to);
                if pot { format!("pots[{payee}] += {}", args[1]) }
                else if to == To::Neighbours && self.is("others") { format!("owed.append(({payee}, {}, {}, {other}))", args[1], args[2]) }
                else { format!("owed.append(({payee}, {}, {}))", args[1], args[2]) }
            }
            ("owe_ground", [n, giver]) => format!("owed.append((to_ground, {n}, {giver}))"),
            ("owe_other", [n, giver, other]) => if self.is("other_dies") { format!("owed.append((to_other_end, {n}, {giver}, {other}))") } else { format!("owed.append((to_other_end, {n}, {other}))") },
            ("link", [payer, a, b, easy]) => format!("link({}{a}, {b}{})", if self.is("price") { format!("{payer}, ") } else { String::new() }, if self.is("easy") && !easy.is_empty() { format!(", {easy}") } else { String::new() }),
            ("instead", [payer, a, b, x, y]) => format!("link_instead({}{a}, {b}, {x}, {y})", if self.is("price") { format!("{payer}, ") } else { String::new() }),
            // Some agents, or else all, in the order of a setting.
            ("turns", _) => {
                let turns = match args[0] { "flow_turns" => l.flow_turns, "gift_turns" => l.gift_turns, "contest_turns" => l.contest_turns, "birth_turns" => l.birth_turns, "search_turns" => l.search_turns, "end_turns" => l.end_turns, "upkeep_turns" => l.upkeep_turns, "trim_turns" => l.trim_turns, "death_turns" => l.death_turns, "mind_turns" => l.mind_turns, x => panic!("{x} names no order") };
                format!("{}({})", match turns { Turns::Together | Turns::Chance => "shuffled", Turns::Richest => "richest_first", Turns::Poorest => "poorest_first" }, args.get(1).unwrap_or(&"near"))
            }
            ("copy", [mind, luck]) => if l.mistakes > 0.0 { format!("copied({mind}, {luck})") } else { mind.to_string() },
            _ => panic!("no text is called {name} with {} parts", args.len()),
        })
    }

    /// The facts of a world, and after them those of each kind of net in it.
    pub fn all(law: &Law) -> Vec<Facts> {
        let mut out = vec![Facts::of(law)];
        let nets: Vec<Kind> = if law.at_random { vec![] } else { kinds(law).into_iter().filter(|&k| is_net(k)).collect() };
        for &kind in &nets { let f = out[0].of_net(kind, nets.len() > 1); out.push(f); }
        out
    }

    fn of(law: &Law) -> Facts {
        // Every setting stands here, so that a new one cannot be forgotten.
        let Law {
            ref order, flow_turns, gift_turns, contest_turns, birth_turns, search_turns, end_turns, upkeep_turns, trim_turns, death_turns, mind_turns, tax, wear, tax_to, new_tokens, income_to, springs, regrow, flow, flow_self, flow_of, flow_amount, must, reach, toll, veins, bite, gifts, loan, contest, game, split, home_weight, keep_home, winner, union, side, lost_to, moves_in,
            births, dowry, least_child, parent_keeps, second_parent, mate_pays, offered, by_chance_too, with_parent, given, birth_payer, seekers, seek_rate, finds, way, fare, consent, instead, ends, unused_for, needs_shared, minds_cut, upkeep_to,
            room, crowded, most_links, price, price_to, gap, by_chance, struck, heir, oldest, buys_life, dead_to, pieces, small, hangers, disaster, radius, minds, mistakes, living, change, at_random, layers: _, digits, passes, message, memory: _, noise: _, chance_inputs: _,
            founders: _, ring, moved, rival, tokens, seed,
        } = *law;
        let mut facts: HashMap<String, bool> = HashMap::new();
        answers! { facts,
            flow_turns: Turns { Together Chance Richest Poorest }
            gift_turns: Turns { Together Chance Richest Poorest }
            contest_turns: Turns { Together Chance Richest Poorest }
            birth_turns: Turns { Together Chance Richest Poorest }
            search_turns: Turns { Together Chance Richest Poorest }
            upkeep_turns: Turns { Together Chance Richest Poorest }
            end_turns: Turns { Together Chance Richest Poorest }
            trim_turns: Turns { Together Chance Richest Poorest }
            death_turns: Turns { Together Chance Richest Poorest }
            mind_turns: Turns { Together Chance Richest Poorest }
            tax: Tax { No Each Wear Mind }
            flow: Runs { Poorest Poorer River Chance Richest Mind }
            bite: Bite { One All Mind }
            gifts: Gives { Mind Kin Givers }
            contest: Fight { Moves Links Places Pot }
            split: Split { Even Any Best Either PoorestFirst RichestFirst }
            winner: Winner { Larger Lottery }
            union: Union { No Tokens Heads }
            side: Side { Nobody SameMind Relatives Mind }
            births: When { Enough Mind Won Can Crowded }
            dowry: Dowry { Least Half Either Gain Any Most }
            offered: Offered { Nobody Half Everybody Mind Border Fair }
            given: Given { Copied Handed Mind }
            birth_payer: Pays { Child Parent Mind }
            mate_pays: If { No Yes Mind }
            with_parent: If { No Yes Mind }
            instead: If { No Yes Mind }
            buys_life: If { No Yes Mind }
            crowded: Crowded { End Hand Keep Mind }
            change: Change { Mistake Richest Mind }
            seekers: Seeks { Everybody Mind Losers Lonely }
            finds: Finds { Walk Look Steer Anybody }
            fare: Fare { Free Limit Paid }
            consent: Agree { Nobody Seeker Other Both }
            ends: Ends { Unused Unpaid Both Never }
            minds_cut: Cuts { No Either Both }
            gap: Gap { Open Hands Chain Heir Clean Mind }
            struck: Struck { Anybody Fewest Mind }
            heir: Heir { Nearest Fewest }
            pieces: Pieces { Live Small Largest }
            hangers: Hang { Stay Leaves Passages }
            lost_to: To { Back Winner Ground Neighbours PoorestNeighbour Poorest OtherEnd Held Anybody ByWealth Newborns Parents NotParents Children NotRelatives Springs Reserve Liked }
            income_to: To { Back Winner Ground Neighbours PoorestNeighbour Poorest OtherEnd Held Anybody ByWealth Newborns Parents NotParents Children NotRelatives Springs Reserve Liked }
            price_to: To { Back Winner Ground Neighbours PoorestNeighbour Poorest OtherEnd Held Anybody ByWealth Newborns Parents NotParents Children NotRelatives Springs Reserve Liked }
        }
        let has = |p: Phase| order.has(p);
        let (pool, veins_on) = (match flow_of { Lies::Tokens => "tokens", Lies::Ground => "ground" }, veins);
        let (bound, room_counts) = match room { Room::Free => (false, false), Room::Tokens => (false, true), Room::Bound => (true, true) };
        // Whether some links are made also where an agent has too few tokens, and whether links that are too many are handed on.
        let (easy, hand) = match crowded { Crowded::End | Crowded::Mind => (false, false), Crowded::Hand => (room_counts, room_counts), Crowded::Keep => (room_counts, false) };
        let trim_all = most_links > 0 || room_counts && !easy;
        let (mate, mate_word) = match second_parent { Mate::No => (false, ""), Mate::Any => (true, "any"), Mate::Richest => (true, "richest"), Mate::Parents => (true, "parents"), Mate::Mind => (true, "mind") };
        let (mate_pays, with_parent, instead, sends) = (mate_pays != If::No, with_parent != If::No, instead != If::No, flow_amount == Sent::Mind);
        let positive = match passes { Passes::Both => false, Passes::Positive => true };
        let real = match digits { Digits::Real => true, Digits::Signs => false };
        let kinds = kinds(law);
        let brains = kinds.contains(&Kind::Brain);
        let (two, two_makes) = (kinds.len() > 1, kinds.len() > 1 && make(kinds[0]) != make(kinds[1]));
        let tables: Vec<Kind> = if at_random { vec![] } else { kinds.iter().copied().filter(|&k| make(k) == "table").collect() };
        let shows = !at_random && kinds.iter().any(|k| matches!(k, Kind::Listens | Kind::Net));

        let (limited, limited_offers, priced) = (room_counts || most_links > 0, law.offers(), price > 0);
        let must = must || flow_of == Lies::Ground && matches!(flow, Runs::River | Runs::Chance);
        let itself = has(Phase::Flow) && flow_self;
        // How much a mind sends hangs on its links alone, not on itself.
        let there = itself && flow == Runs::Mind && (veins_on || flow_amount == Sent::Level);
        let pays = matches!(ends, Ends::Unpaid | Ends::Both);
        let cuts = minds_cut != Cuts::No;
        let talk = brains && message > 0 && !at_random;
        let killed = by_chance > 0.0 || oldest > 0 || pieces != Pieces::Live || hangers != Hang::Stay || disaster > 0.0;
        let held = priced && price_to == To::Held;
        let third_payer = has(Phase::Births) && limited_offers && birth_payer != Pays::Child && priced;
        let mends = has(Phase::Deaths) && gap != Gap::Open;
        // Whether somebody can die after others have closed their gaps.
        let later_rounds = hangers != Hang::Stay || pieces != Pieces::Live || death_turns != Turns::Together;
        let (dead_tokens, dead_ground) = (killed || held, killed && law.to_ground());
        let wills = has(Phase::Deaths) && (gap == Gap::Mind || dead_tokens && dead_to == To::Liked || priced && mends && later_rounds && price_to == To::Liked);
        let graves = wills || has(Phase::Deaths) && (dead_tokens && near(dead_to) || dead_ground || priced && mends && later_rounds && near(price_to));
        let hands = limited_offers && (given != Given::Copied || law.splits());
        let hands_some = hands && (given == Given::Mind || law.splits());
        let births_scarce = limited || hands || mate_pays;
        let sorted = limited_offers && (births_scarce || priced || by_chance_too > 0 || matches!(offered, Offered::Half | Offered::Border | Offered::Fair));
        let steps_paid = has(Phase::Search) && fare == Fare::Paid && !law.meets_anybody();
        let new = new_tokens > 0 && (income_to != To::Reserve || regrow > 0.0);
        let simple = !limited && !priced;
                let after = |p: Phase| order.0.iter().skip_while(|b| **b != Phase::Deaths).skip(1).any(|&b| b == p);
        let decides = winner == Winner::Lottery || union != Union::No || side != Side::Nobody;
        let half = ring / 2;
        let all_births_talk = |yes: bool| has(Phase::Births) && yes;
        let births_each = all_births_talk(offered == Offered::Mind || given == Given::Mind || law.mate_pays == If::Mind);
        let births_own = all_births_talk(births == When::Mind || matches!(dowry, Dowry::Any | Dowry::Either) || birth_payer == Pays::Mind || law.with_parent == If::Mind);
        for (name, yes) in [
            ("has-births", has(Phase::Births)), ("has-contest", has(Phase::Contest)), ("has-gifts", has(Phase::Gifts)), ("has-ends", has(Phase::Ends)), ("has-deaths", has(Phase::Deaths)),
            // Tokens and links.
            ("uneven", tokens % law.founders() != 0), ("ring-simple", half == 1 && moved == 0.0), ("moved", moved > 0.0), ("always_moved", moved >= 1.0),
            ("room", room_counts), ("bound", bound), ("easy", easy), ("hand", hand), ("most_links", most_links > 0), ("limited", limited), ("simple_links", simple), ("price", priced), ("held", held), ("third_payer", third_payer),
            ("trim_all", trim_all), ("to_ground", law.to_ground()), ("regrow", regrow > 0.0), ("graves", graves), ("wills", wills), ("liked_first", law.to_liked() && law.to_ground() && brains && !at_random), ("other_dies", priced && mends && later_rounds && price_to == To::OtherEnd),
            ("others", has(Phase::Ends) && pays && upkeep_to == To::Neighbours || priced && price_to == To::Neighbours), ("homeless", has(Phase::Deaths)), ("dead_parents", has(Phase::Deaths) && dead_tokens && dead_to == To::NotRelatives),
            ("new_tokens", new), ("tax_owed", tax_to != To::Reserve || regrow > 0.0), ("after_deaths", after(Phase::Income) || after(Phase::Deaths)),
            // What runs.
            ("self", itself), ("uphill", must || flow == Runs::Richest), ("flow_own", sends || itself && flow == Runs::Mind), ("there", there),
            ("must", must), ("veins", veins_on), ("far", reach > 1), ("toll", toll > 0.0), ("flow-plain", flow_amount == Sent::One && !veins_on), ("gaps", veins_on && flow != Runs::Mind || flow_amount == Sent::Level), ("flow-shares", matches!(flow, Runs::Poorer | Runs::Mind)), ("sends", sends), ("may_keep", sends && !must), ("plain_weights", veins_on && flow == Runs::Mind), ("loan", loan > 0),
            // The contest.
            ("contest-own", contest != Fight::Moves && !(contest == Fight::Links && split == Split::Even)), ("stake-home", !(contest == Fight::Links && split == Split::Even)), ("single_stakes", !matches!(split, Split::PoorestFirst | Split::RichestFirst)),
            ("keep_home", keep_home > 0.0), ("home_weight", home_weight != 1.0), ("full", matches!(split, Split::Any | Split::Either) && keep_home == 0.0), ("union", union != Union::No), ("sides", side != Side::Nobody), ("decides", decides),
            ("loses_something", lost_to != To::Back), ("lost_owed", lost_to != To::Back && lost_to != To::Winner && (lost_to != To::Reserve || regrow > 0.0)), ("moves_in", moves_in > 0.0), ("always_moves_in", moves_in >= 1.0),
            // Births.
            ("births-own", births_own), ("births-asks", births_each), ("second-mind", mate_word == "mind"), ("births-scarce", births_scarce), ("births-two_loops", limited || priced || mate_pays), ("mate", mate), ("second-any", mate_word == "any"), ("second-richest", mate_word == "richest"), ("mate-parents", mate_word == "parents"), ("mate_pays", mate && mate_pays),
            ("parent_keeps", parent_keeps), ("one_is_enough", least_child == 1), ("dowry-sure", least_child == 1 && births == When::Enough && matches!(dowry, Dowry::Least | Dowry::Half | Dowry::Either | Dowry::Most)), ("offers", limited_offers), ("offers-sorted", sorted), ("by_chance_too", by_chance_too > 0), ("few", limited_offers && offered == Offered::Nobody && !limited),
            ("hands", hands), ("hands_some", hands_some), ("hands_all", hands && !hands_some), ("with_parent", with_parent), ("retry", with_parent && limited && hands), ("room_check", with_parent && !simple),
            // New links and the end of links.
            ("meets_anybody", law.meets_anybody()), ("search-scarce", !simple || instead), ("seek_rate", seek_rate < 1.0), ("way-few", way > 0), ("instead", instead), ("path", instead || steps_paid),
            ("pays", pays), ("cuts", cuts), ("costs", ends == Ends::Both || cuts), ("needs_shared", needs_shared > 0), ("idle_far", limited || brains && law.memory && !at_random),
            // Deaths.
            ("disaster", disaster > 0.0), ("asked", by_chance > 0.0 || oldest > 0), ("by_chance", by_chance > 0.0), ("oldest", oldest > 0), ("buys_life", buys_life != If::No), ("asks_live", oldest > 0 && buys_life == If::Mind || by_chance > 0.0 && struck == Struck::Mind), ("at_its_turn", by_chance > 0.0 && struck != Struck::Anybody), ("hangers", hangers != Hang::Stay), ("gaps-scarce", !simple), ("dead_tokens", dead_tokens), ("dead_ground", dead_ground),
            // Minds.
            ("rival", two), ("one_make", !two_makes), ("tag_makes", at_random && mate && two_makes), ("at_random", at_random), ("strangers", law.asked()[To2::Meet as usize]), ("shows", shows), ("talk", talk), ("all_talk", kinds == [Kind::Brain]),
            ("nets", !at_random && kinds.iter().any(|&k| is_net(k))), ("real_weights", brains && real && !at_random), ("mistakes", mistakes > 0.0), ("always_wrong", mistakes >= 1.0), ("always_change", living >= 1.0), ("living", living > 0.0), ("rules", !at_random && kinds.contains(&Kind::Rules)),
            ("table", !tables.is_empty()), ("two_tables", tables.len() > 1),
            // These hold for one kind of net only.
            ("brain", false), ("whole", false), ("real", false), ("positive", positive),
        ] { facts.insert(name.into(), yes); }

        let asked = |kind: Kind| -> Vec<usize> { let mut on = law.asked(); on[SIGN] = kind == Kind::Listens; (0..QUESTIONS).filter(|&q| on[q]).collect() };
        let questions = asked(Kind::Fixed);
        let words = |some: &dyn Fn(usize) -> bool| -> Vec<&str> { questions.iter().filter(|&&q| some(q)).map(|&q| ASKED[q]).collect() };
        let (others, own) = (words(&|q| q < TOWARDS), words(&|q| q >= TOWARDS));
        let sight = Sight::of(law);
        let about = |a: &str, b: &str| if at_random { format!("by_chance({a}, {b}, ABOUT_OTHERS)") } else { format!("mind[{a}].about({a}, {b})") };
        let tag_makes = at_random && mate && two_makes;
        let founder = |kind: Kind| match make(kind) {
            _ if at_random => if tag_makes { format!("Tag(\"{}\")", make(kind)) } else { "Tag()".into() },
            "table" if tables.len() > 1 => format!("new_table_of(\"{}\", mix2(me, 7))", kind.word()),
            "table" => "new_table(mix2(me, 7))".into(),
            "rules" => "new_rules(mix2(me, 7))".into(),
            _ if kinds.iter().filter(|&&k| is_net(k)).count() > 1 => format!("new_{}(mix2(me, 7))", make(kind)),
            _ => "new_net(mix2(me, 7))".into(),
        };
        // The questions to a table: where its first answer stands, how many cases or what it can tell apart, and how many answers there are.
        let with_sign: Vec<usize> = questions.iter().copied().chain(shows.then_some(SIGN)).collect();
        let table = |kind: Option<&Kind>, many: bool| -> String {
            let Some(&kind) = kind else { return String::new() };
            let (rich, last, signs) = (kind != Kind::Fixed, matches!(kind, Kind::Remembers | Kind::Listens), kind == Kind::Listens);
            let about = [if rich { 3 } else { 1 }, if last { sight.deeds } else { 1 }, if signs { 3 } else { 1 }];
            let itself = [about[0], if last { sight.lucks } else { 1 }, 1];
            with_sign.iter().map(|&q| {
                let cases = if q < TOWARDS { about } else { itself };
                // As in `mind/small.rs`: questions of the first days stand in rows of nine.
                let first = match TICKET[q] { t @ 0..=8 => t, t @ 9..=17 => about.iter().product::<usize>() * 9 + t - 9, t => (t - 17) << 16 };
                // A fixed move does not hang on any case.
                if !many && !rich { return format!("\"{}\": ({first}, {}),\n", ASKED[q], sight.answers(q)); }
                let cases = if many { format!("({}, {}, {})", cases[0], cases[1], cases[2]) } else { cases.iter().product::<usize>().to_string() };
                format!("\"{}\": ({first}, {cases}, {}),\n", ASKED[q], sight.answers(q))
            }).collect()
        };
        let table_asked = |kind: Option<&Kind>, all: &str| {
            let Some(&kind) = kind else { return String::new() };
            // The table holds all questions. Who does not talk is not asked for a sign.
            if asked(kind) == with_sign { format!("list({all})") } else { format!("[question for question in {all} if question != \"sign\"]") }
        };
        let own_table = |kind: Option<&Kind>| table_asked(kind, &kind.map_or(String::new(), |k| format!("QUESTIONS[\"{}\"]", k.word())));
        let rule = |q: &usize| if has(Phase::Contest) { format!("\"{}\": ({}, {}),\n", ASKED[*q], sight.answers(*q), sight.lasts(*q)) } else { format!("\"{}\": {},\n", ASKED[*q], sight.answers(*q)) };
        for (name, yes) in [("table-rich", tables.first() != Some(&Kind::Fixed)), ("table-deeds", sight.deeds > 1 && matches!(tables.first(), Some(Kind::Remembers | Kind::Listens))), ("table-luck", sight.lucks > 1 && matches!(tables.first(), Some(Kind::Remembers | Kind::Listens))), ("table-signs", tables.first() == Some(&Kind::Listens))] { facts.insert(name.into(), yes); }

        let payer = match birth_payer { Pays::Child => "child", Pays::Parent => "a", Pays::Mind => "payer" };
        let said_of = |pair: &str, question: &str| if birth_turns == Turns::Together { format!("each[{pair}][\"{question}\"]") } else { format!("said({pair}, each)[\"{question}\"]") };
        let said = |question: &str| said_of("a, b", question);
        let most = |of: &str| match (room_counts, most_links > 0) { (true, true) => format!("min({of}, {most_links})"), (true, false) => of.into(), _ => most_links.to_string() };
        let wide = if veins_on { " * near[a][b][\"width\"]" } else { "" };
        let one = match flow_amount { Sent::One => "1", Sent::Level => "max(abs(before[a] - before[b]) // 2, 1)", Sent::Half => "max(before[a] // 2, 1)", Sent::All => "before[a]", Sent::Mind if must => "max(int(send * before[a]), 1)", Sent::Mind => "int(send * before[a])" };
        let all_ways = if reach > 1 { "ways[a]" } else { "ways" };
        let here = if there { "there" } else { all_ways };
        let every = match flow_amount { Sent::One => "1".into(), Sent::Level => format!("max(gaps // (len({here}) + 1), 1)"), Sent::Half => "max(before[a] // 2, 1)".into(), Sent::All => "before[a]".into(), Sent::Mind => one.into() };
        let every = if veins_on && flow == Runs::Mind { format!("{every} * sum({here}.values()) // plain") } else if veins_on { format!("{every} * sum({here}.values()) // gaps") } else { every };
        let game = &games::all()[game as usize];
        let beats: Vec<String> = (0..game.moves as usize).flat_map(|a| (0..game.moves as usize).map(move |b| (a, b))).filter(|&(a, b)| game.beats[a][b] > 0).map(|(a, b)| format!("({a}, {b})")).collect();
        let doomed = if gap == Gap::Clean { "asked" } else { "dead" };
        let also: Vec<&str> = [(by_chance > 0.0, "some die by chance"), (oldest > 0, "some of age"), (disaster > 0.0, "some in disasters")].into_iter().filter(|x| x.0).map(|x| x.1).collect();
        let values: HashMap<&'static str, String> = [
            ("seed", seed.to_string()), ("tokens", tokens.to_string()), ("founders", law.founders().to_string()), ("ring_half", half.to_string()), ("ring_text", number_word(half, "one", "")), ("moved", moved.to_string()), ("springs", springs.to_string()),
            ("new_mind", founder(kinds[0])), ("new_rival", founder(*kinds.last().unwrap())), ("says", message.to_string()),
            ("link_args", format!("{}a, b{}", if priced { "payer, " } else { "" }, if easy { ", easy=()" } else { "" })), ("instead_args", format!("{}a, b, x, y", if priced { "payer, " } else { "" })),
            ("link_if", match (limited, priced) { (false, false) => "there is none yet", (true, false) => "there is room at both ends", (false, true) => "the payer can pay and keeps a token", (true, true) => "there is room at both ends, and the payer can pay and keeps a token" }.into()),
            ("price", price.to_string()), ("most_links", most_links.to_string()), ("n_other", if facts["other_dies"] { "n, giver, other" } else { "n, other" }.into()), ("other_param", if facts["others"] { ", other" } else { "" }.into()), ("giver_other", if facts["others"] { "giver ^ other" } else { "giver" }.into()),
            ("then_settle", String::new()), ("phases", steps(law, new, has(Phase::Deaths) && law.to_springs(), if trim_all { Some("trim") } else if hand { Some("release") } else { None })),
            // What comes and runs.
            ("wear", (1u64 << wear).to_string()), ("new_tokens", new_tokens.to_string()), ("regrow", regrow.to_string()), ("pool", pool.into()), ("by_two", if must { "" } else { ", if by two at least" }.into()), ("least_gap", if must { "1" } else { "2" }.into()),
            ("and_width", if veins_on { ", and by how wide the link is" } else { "" }.into()), ("gap", if flow == Runs::Mind { "abs(before[a] - before[b])" } else { "before[a] - before[b]" }.into()), ("gaps_are", if flow == Runs::Mind { "how far they are from it, together" } else { "by how much they are poorer, together" }.into()),
            ("last_one", if must { "" } else { " - 1" }.into()), ("amount", format!("{one}{wide}")), ("here", here.into()), ("all_ways", all_ways.into()), ("amount_all", every), ("reach", reach.to_string()), ("toll", toll.to_string()), ("less_toll", if toll > 0.0 { " - stay" } else { "" }.into()), ("loan", loan.to_string()),
            // The contest.
            ("pays_nothing", if lost_to == To::Back { ", but nobody pays" } else { " them" }.into()), ("stake_args", if facts["contest-own"] { "own, each" } else { "each" }.into()), ("stake_with", format!(", open_ways{}{}", if contest == Fight::Pot { "" } else { ", laid" }, if keep_home > 0.0 { ", kept" } else { "" })), ("keep_home", keep_home.to_string()), ("home_weight", home_weight.to_string()), ("moves_in", moves_in.to_string()), ("beats", if beats.is_empty() { "set()  # nobody ever wins".into() } else { format!("{{{}}}", beats.join(", ")) }),
            // Births.
            ("plan", format!("a, dowry{}{}", if limited_offers { ", offers" } else { "" }, if hands_some { ", handed" } else { "" })), ("and_what", if limited_offers { ", *what" } else { "" }.into()), ("mate_args", match mate_word { "parents" => "a, having", "mind" => "a, each", _ => "a" }.into()), ("says_mate", said("mate")), ("says_gift", said_of("mate, a", "gift")), ("and_likes", if law.mate_pays == If::Mind { ", and if it likes to" } else { "" }.into()), ("about_giver", about("giver", "b")), ("about_first", about("a", "path[0]")), ("trip", if law.instead == If::Mind { "a, path, met, leaves" } else { "a, path, met" }.into()),
            ("decide_args", if union != Union::No || side == Side::Mind { "place, claims, each" } else { "place, claims" }.into()), ("least_child", least_child.to_string()), ("by_chance_too", by_chance_too.to_string()),
            ("quiet_heir", if simple { "quiet(a, beside)" } else { "(quiet(a, beside) and able(a, beside))" }.into()), ("struck", format!("unit(luck(\"die\", a, 0)) < {by_chance}{}", match struck { Struck::Anybody => "", Struck::Fewest => " and has_fewest(a)", Struck::Mind => " and own[a][\"live\"] <= 0" })), ("quiet_one", if simple { "quiet(b, near[a], a)" } else { if held || limited { "quiet(b, near[a], a) and able(b, near[a], a)" } else { "quiet(b, near[a], a) and able(b, near[a])" } }.into()), ("heir_says", match heir { Heir::Nearest => "who needs the fewest new links", Heir::Fewest => "who has the fewest links then" }.into()), ("heir_cost", match heir { Heir::Nearest => "-known[a]", Heir::Fewest => "len(near[a]) - known[a]" }.into()), ("able_params", if held || limited { "a, beside, gone=None" } else { "a, beside" }.into()),
            ("says_child", said("child")), ("says_hand", said("hand")), ("payer", payer.into()), ("about_ab", about("a", "b")), ("about_ba", about("b", "a")), ("room_args", format!("a{}{}{}", if room_counts || priced { ", dowry" } else { "" }, if !(hands && limited) { "" } else if hands_some { ", handed" } else { ", offers" }, if birth_payer == Pays::Mind { ", own" } else { "" })), ("room_params", format!("a{}{}{}", if room_counts || priced { ", dowry" } else { "" }, if hands && limited { ", handed" } else { "" }, if birth_payer == Pays::Mind { ", own" } else { "" })),
            ("way_args", if flow == Runs::Mind { if itself { "a, own, each" } else { "a, each" } } else if must && matches!(flow, Runs::River | Runs::Chance) { "a" } else { "a, before" }.into()), ("first_way", if flow == Runs::Chance { "a, ways[a], 0, 0" } else { "ways[a], 0" }.into()), ("onward_way", if flow == Runs::Chance { "b, ways[b], a, hop" } else { "ways[b], a" }.into()), ("costs_args", if cuts { "a, b, each" } else { "a, b" }.into()), ("child_most", most("child")), ("parent_most", most("parent")),
            // New links and the end of links.
            ("seek_rate", seek_rate.to_string()), ("way", way.to_string()), ("unused_for", unused_for.to_string()), ("needs_shared", needs_shared.to_string()), ("shared_text", number_word(needs_shared, "a neighbour", "neighbours")), ("costs", if facts["costs"] { if cuts { " and costs(a, b, each)" } else { " and costs(a, b)" } } else { "" }.into()),
            ("cut_order", match end_turns {
                Turns::Together | Turns::Chance => "luck(\"cut\", *two)",
                Turns::Richest => "(-max(tokens[a] for a in two), luck(\"cut\", *two))",
                Turns::Poorest => "(min(tokens[a] for a in two), luck(\"cut\", *two))",
            }.into()),
            // Deaths.
            ("also_dies", if also.is_empty() { String::new() } else { format!(", {}", also.join(", ")) }), ("disaster", disaster.to_string()), ("radius", radius.to_string()), ("by_chance", by_chance.to_string()), ("oldest", oldest.to_string()), ("doomed", doomed.into()), ("small", small.to_string()), ("living", living.to_string()),
            // Minds.
            ("own_real", tuple(&own)), ("own_questions", if shows { "(*ABOUT_ITSELF, \"sign\")" } else { "ABOUT_ITSELF" }.into()), ("other_questions", tuple(&others)), ("random_questions", questions.iter().map(|&q| format!("\"{}\": ({}, {}),\n", ASKED[q], TICKET[q], sight.answers(q))).collect()),
            ("mistakes", mistakes.to_string()), ("with_mistake", if mistakes < 1.0 { ", now and then with a mistake" } else { ", always with a mistake" }.into()), ("in_each_case", if tables.first() == Some(&Kind::Fixed) { "" } else { " in each case that it can tell apart" }.into()), ("deeds", sight.deeds.to_string()),
            ("table_questions", table(tables.first(), tables.len() > 1)), ("rival_questions", table(tables.get(1), true)), ("table_asked", if tables.len() > 1 { own_table(tables.first()) } else { table_asked(tables.first(), "QUESTIONS") }), ("rival_asked", own_table(tables.get(1))),
            ("rules_questions", questions.iter().map(rule).collect()), ("minds", minds.word()), ("rival", rival.word()),
        ].into_iter().collect();
        Facts { law: law.clone(), facts, values }
    }

    /// The same, and what holds for one kind of net.
    fn of_net(&self, kind: Kind, two: bool) -> Facts {
        let (mut f, l) = (self.clone(), &self.law);
        let sight = Sight::of(l);
        let s = Shape::of(l, kind, &sight);
        let brain = kind == Kind::Brain;
        let between = 2 * (sight.deeds - 1) * s.memory as usize + if brain && s.memory { 6 } else { 0 };
        for (name, yes) in [
            ("brain", brain), ("whole", s.whole), ("real", !s.whole), ("positive", s.positive), ("memory", s.memory), ("heard", s.says > 0), ("between", between + s.says > 0), ("signs", !brain), ("staked", l.has(Phase::Contest) && l.contest != Fight::Moves), ("asks-move", l.asked()[0]), ("asks-more", l.asked()[1..TOWARDS].contains(&true)),
        ] { f.facts.insert(name.into(), yes); }
        let name = |one: &str, net: &str, its: &str| if !two { one.to_string() } else if brain { its.into() } else { net.into() };
        let (net, layers) = (if brain { "Brain" } else { "Net" }, s.layers().collect::<Vec<_>>());
        let face = name("face", "net_face", "brain_face");
        let gap = if s.face % 4 > 0 { format!(" + [0] * {}", 4 - s.face % 4) } else { String::new() };
        let dice = |b: &str| if s.dice > 0 { format!(" + dice_inputs(me, {b})") } else { String::new() };
        let mut itself = format!("{face}(me){gap} + [0] * {} + [wealth(me) - 1]", s.face);
        if s.says + s.dice > 0 && between > 0 { itself += &format!(" + [0] * {between}"); }
        if s.says > 0 { itself += " + heard"; }
        // As in `mind/net.rs`: answers about itself come first, then moves and the other answers about a neighbour, the message, and later questions.
        let units = |some: std::ops::Range<usize>| -> String { format!("{{{}}}", some.filter(|&q| l.asked()[q]).map(|q| format!("\"{}\": {}", ASKED[q], match TICKET[q] { _ if q >= TOWARDS => output(q), t @ 0..=8 => t + 19, t => 28 + s.says + t - 18 })).collect::<Vec<_>>().join(", ")) };
        let shown = |x: f32| (x as f64).to_string();
        f.values.extend([
            ("a_net", if brain { "brain" } else { "net" }.to_string()), ("with_what", if brain && !s.whole { " with real numbers" } else { " with whole numbers" }.into()), ("Net", net.into()), ("LAYERS", name("LAYERS", "NET_LAYERS", "BRAIN_LAYERS")), ("ROWS", name("ROWS", "NET_ROWS", "BRAIN_ROWS")),
            ("new_net", name("new_net", "new_net", "new_brain")), ("face", face.clone()), ("between", name("between", "net_between", "brain_between")), ("between_many", (between + s.says).to_string()),
            ("layers", layers.iter().map(|l| format!("({}, {}, {})", l.from, l.to, l.at)).collect::<Vec<_>>().join(", ")), ("last", (layers.len() - 1).to_string()), ("limit", (s.limit() as i32).to_string()),
            ("most", s.most().to_string()), ("levels", (2 * s.most() + 1).to_string()), ("bar", s.bar().to_string()), ("noise", shown(s.noise)), ("shrink", shown(s.shrink())), ("root", shown(1.732_050_8)),
            ("OWN_UNITS", name("OWN_UNITS", "NET_OWN", "BRAIN_OWN")), ("OTHER_UNITS", name("OTHER_UNITS", "NET_OTHERS", "BRAIN_OTHERS")), ("own_units", units(TOWARDS..SIGN)), ("other_units", units(1..TOWARDS)), ("moves", sight.moves.to_string()), ("dice", s.dice.to_string()), ("says", s.says.to_string()),
            ("itself_sees", itself + &dice("me")),
            ("faces", format!("{face}(me){gap} + {face}(other)")),
            ("about_sees", format!("faces + [richer(me, other) - 1]{}{}{}", if between + s.says > 0 { " + common" } else { "" }, if brain { "" } else { " + [shown]" }, dice("other"))),
            ("face_more", if s.memory { ", what lies at its place, its age, and what it won last" } else { ", and what lies at its place" }.into()),
        ]);
        f
    }
}

/// The kinds of minds in this world: one or two.
fn kinds(law: &Law) -> Vec<Kind> {
    let rival = match law.rival { Rival::No => None, Rival::Fixed => Some(Kind::Fixed), Rival::Compares => Some(Kind::Compares), Rival::Remembers => Some(Kind::Remembers), Rival::Listens => Some(Kind::Listens), Rival::Rules => Some(Kind::Rules), Rival::Net => Some(Kind::Net), Rival::Brain => Some(Kind::Brain) };
    [law.minds].into_iter().chain(rival.filter(|&k| k != law.minds)).collect()
}

/// The phases of a step, one line for each, in their order.
fn steps(law: &Law, new_tokens: bool, homeless: bool, trim: Option<&str>) -> String {
    let line = |k: usize, phase: &str| format!("play({k}, {phase})\n");
    let mut out = String::new();
    // Agents pick up from the ground where the first income of a step comes, or where a step begins that has none.
    let mut eats = law.to_ground();
    if eats && !law.has(Phase::Income) { out += &line(30, "eat"); }
    for (k, phase) in law.order.0.iter().enumerate() {
        let name = match phase {
            Phase::Income => {
                if std::mem::take(&mut eats) { out += &line(k, "eat"); }
                if law.tax == Tax::No && !new_tokens && law.regrow == 0.0 { continue; }
                "income"
            }
            Phase::Flow => "flow", Phase::Gifts => "gifts", Phase::Births => "births", Phase::Search => "search", Phase::Deaths => "deaths",
            Phase::Contest => { out += &format!("@contest_counts{{\n{}@}}\n", line(k, "contest")); continue; }
            // Where links never end, they may still have to grow old.
            Phase::Ends => { let text = line(k, "ends"); out += &if law.ends == Ends::Never && law.minds_cut == Cuts::No { format!("@+\"idle\"{{\n{text}@}}\n") } else { text }; continue; }
            Phase::Minds => { out += &format!("@+mind&living{{\n{}@}}\n", line(k, "minds_change")); continue; }
        };
        out += &line(k, name);
    }
    if let Some(trim) = trim { out += &line(31, trim); }
    if homeless { out += "@+springs| play(31, new_springs)\n"; }
    out
}

/// What stands above the program.
pub fn head(law: &Law) -> String {
    let text = |name: &str| { let (s, word) = (find(name).unwrap(), law.word(name)); s.answers.iter().find(|a| a.0 == word).map_or(word.clone(), |a| a.1.to_string()) };
    let phases: Vec<String> = law.order.0.iter().map(|phase| {
        let of = |name: &str| format!("{} ({})", phase.title().to_lowercase(), text(name));
        match phase {
            Phase::Income | Phase::Minds => phase.title().to_lowercase(),
            Phase::Flow => of("flow"), Phase::Gifts => of("gifts"), Phase::Contest => of("contest"), Phase::Births => of("births"), Phase::Search => of("seekers"), Phase::Ends => of("ends"), Phase::Deaths => of("gap"),
        }
    }).collect();
    let mut out = format!("# Graph of Life, world {}\n#\n", law.number());
    let mut say = |text: String| {
        let mut line = String::from("#");
        for word in text.split(' ') { if line.len() + word.len() > 115 { out.push_str(&line); out.push('\n'); line = "#".into(); } line.push(' '); line.push_str(word); }
        out.push_str(&line);
        out.push('\n');
    };
    say(format!("What happens in a step: {}.", phases.join("; ")));
    if law.asks() {
        let rival = if law.rival.word() == "no" { String::new() } else { format!(" Has every second founder another kind? {}.", text("rival")) };
        say(format!("What agents have for a mind: {}.{rival}{}", text("minds"), if law.at_random { " But here chance answers in place of all minds." } else { "" }));
    }
    say("It plays the same world as the engine, agent for agent. It needs only Python 3.8 or newer. Run it:".into());
    out + "# python3 file.py [steps] [--state]\n\n"
}
