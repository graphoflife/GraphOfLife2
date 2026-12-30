//! What a page must know to show every setting: which menus stand together, and
//! how an amount reads in simple words. The settings themselves stand in `table.rs`.

use super::order::Phase;
use super::table::*;
use super::{draw, number};

/// Settings that stand together: the capital letters they begin with, their title if they belong to no phase, their phase, and the column of the page.
pub struct Group { pub letters: &'static str, pub title: &'static str, pub phase: Option<Phase>, pub column: u32 }

pub const GROUPS: &[Group] = &[
    Group { letters: "O", title: "The order of a step", phase: None, column: 0 },
    Group { letters: "I", title: "", phase: Some(Phase::Income), column: 1 },
    Group { letters: "F", title: "", phase: Some(Phase::Flow), column: 1 },
    Group { letters: "G", title: "", phase: Some(Phase::Gifts), column: 2 },
    Group { letters: "C", title: "", phase: Some(Phase::Contest), column: 2 },
    Group { letters: "BH", title: "", phase: Some(Phase::Births), column: 3 },
    Group { letters: "K", title: "Links of any kind", phase: None, column: 4 },
    Group { letters: "N", title: "", phase: Some(Phase::Search), column: 4 },
    Group { letters: "U", title: "", phase: Some(Phase::Ends), column: 5 },
    Group { letters: "D", title: "", phase: Some(Phase::Deaths), column: 5 },
    Group { letters: "M", title: "Minds", phase: None, column: 6 },
    Group { letters: "WTS", title: "The start", phase: None, column: 6 },
];

impl Setting {
    /// The number of its group.
    pub fn group(&self) -> usize { GROUPS.iter().position(|g| g.letters.contains(&self.at[..1])).unwrap() }

    /// How its value is chosen: among `answers`, or as a `number`, a `part` of all, so `many` founders, `layers` of a net, or the `order` of a step.
    pub fn kind(&self) -> &'static str {
        match self.name {
            "order" => "order",
            "founders" => "many",
            "layers" => "layers",
            _ if !self.answers.is_empty() => "answers",
            _ if self.range == (0.0, 1.0) => "part",
            _ => "number",
        }
    }

    /// The values a menu offers, as they stand in a number.
    pub fn codes(&self) -> Vec<String> {
        if self.answers.is_empty() { return self.offers.iter().map(|o| o.to_string()).collect(); }
        (0..self.answers.len()).filter(|&k| self.offers.is_empty() || self.offers.contains(&self.answers[k].0)).map(|k| k.to_string()).collect()
    }

    /// A value in simple words. `code` is how it stands in a number.
    pub fn says(&self, code: &str) -> String {
        if let Some(a) = code.parse::<usize>().ok().and_then(|k| self.answers.get(k)) { return a.1.into(); }
        let none = match self.name {
            "new_tokens" | "by_chance_too" | "moved" => "none",
            "regrow" => "it never does",
            "toll" | "message" | "chance_inputs" | "by_chance" | "disaster" => "no",
            "keep_home" | "price" => "nothing",
            "loan" | "moves_in" | "mistakes" | "living" | "seek_rate" => "never",
            "way" => "as many as it has tokens",
            "most_links" => "no such limit",
            "oldest" => "as old as it likes",
            _ => "",
        };
        if code == "0" && !none.is_empty() { return none.into(); }
        match (self.name, code.parse::<f64>()) {
            ("founders", _) if code.starts_with("1:") => format!("one for every {} tokens", &code[2..]),
            ("layers", _) => if code.contains('.') { format!("{} layers: {}", code.split('.').count(), code.replace('.', ", ")) } else { format!("one layer of {code}") },
            ("game", Ok(k)) => game(k as usize),
            ("wear", Ok(k)) => format!("1 in {}", grouped(1u64 << k as u32)),
            ("home_weight", Ok(x)) => if x == 1.0 { "as much as elsewhere".into() } else { format!("{x} times as much") },
            ("noise", Ok(x)) => percent(x),
            (_, Ok(x)) if self.kind() == "part" => percent(x),
            ("seed", _) => code.into(),
            (_, Ok(x)) if x >= 1000.0 && x.fract() == 0.0 => grouped(x as u64),
            _ => code.into(),
        }
    }
}

fn percent(x: f64) -> String { format!("{}%", (x * 1e6).round() / 1e4) }
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    digits.char_indices().map(|(k, c)| if k > 0 && (digits.len() - k) % 3 == 0 { format!(",{c}") } else { c.to_string() }).collect()
}
fn game(k: usize) -> String {
    let Some(g) = crate::games::all().get(k) else { return k.to_string() };
    if k == crate::games::ROCK_PAPER_SCISSORS as usize { return format!("{k}: rock, paper, scissors"); }
    let wins = g.beats.iter().flatten().filter(|&&b| b > 0).count();
    format!("{k}: {} moves, {}", g.moves, match wins { 0 => "nobody ever wins".into(), 1 => "one beats another".into(), n => format!("{n} times one beats another") })
}

/// Everything a page needs, as JSON: groups, phases, examples, the large questions, and the table of all settings.
pub fn page() -> String {
    let list = |all: Vec<String>| format!("[{}]", all.join(","));
    let title = |g: &Group| g.phase.map_or(g.title, |p| p.title());
    let groups = GROUPS.iter().map(|g| format!("{{\"title\":{:?},\"phase\":{:?},\"column\":{}}}", title(g), g.phase.map_or(String::new(), |p| p.letter().to_string()), g.column)).collect();
    let phases = Phase::ALL.iter().map(|p| format!("{{\"letter\":\"{}\",\"word\":{:?},\"title\":{:?},\"missing\":{:?},\"large\":{:?}}}", p.letter(), p.word(), p.title(), p.missing(), draw::question(*p).unwrap_or(""))).collect();
    let examples = number::EXAMPLES.iter().map(|e| format!("[{:?},{:?},{:?}]", e.0, e.1, e.2)).collect();
    format!("{{\"groups\":{},\"phases\":{},\"examples\":{},\"rhythms\":{:?},\"large\":{:?},\"settings\":{}}}", list(groups), list(phases), list(examples), draw::RHYTHMS, draw::LARGE.iter().map(|l| l.0).collect::<Vec<_>>(), number::table())
}
