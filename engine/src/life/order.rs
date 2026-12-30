//! The order of a step: a list of phases. `cb2ud`: the contest, births in every
//! second step, links end, deaths. `b2.1` comes in every second step too, but
//! one step later.

use super::table::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Income, Flow, Gifts, Contest, Births, Search, Ends, Deaths, Minds }

impl Phase {
    pub const ALL: [Phase; 9] = [Phase::Income, Phase::Flow, Phase::Gifts, Phase::Contest, Phase::Births, Phase::Search, Phase::Ends, Phase::Deaths, Phase::Minds];
    pub fn letter(self) -> char { b"ifgcbnudm"[self as usize] as char }
    pub fn title(self) -> &'static str { ["Tokens come and go", "Tokens run", "Gifts", "Contest", "Births", "New links", "Links end", "Deaths", "Minds change"][self as usize] }
    pub fn word(self) -> &'static str { ["income", "flow", "gifts", "contest", "births", "search", "ends", "deaths", "minds"][self as usize] }
    /// What to say where a setting means nothing because this phase never comes.
    pub fn missing(self) -> &'static str {
        ["no tokens come or go", "tokens do not run", "there are no gifts", "nothing is contested", "nobody is born", "nobody looks for new links", "no links end by themselves", "nobody dies", "living minds do not change"][self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beat { pub phase: Phase, pub every: u32, pub first: u32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order(pub Vec<Beat>);

/// More would make no sense, and a number must stay short.
const LONGEST: usize = 16;

impl Order {
    pub fn usual() -> Order { Order::read("cbud").unwrap() }
    pub fn has(&self, p: Phase) -> bool { self.0.iter().any(|b| b.phase == p) }
    /// The phases of this step, each with its place in the list.
    pub fn at(&self, step: u64) -> impl Iterator<Item = (usize, Phase)> + '_ {
        self.0.iter().enumerate().filter(move |(_, b)| step % b.every as u64 == b.first as u64).map(|(k, b)| (k, b.phase))
    }
}

impl Value for Order {
    fn read(text: &str) -> Option<Order> {
        let (mut out, mut rest) = (vec![], text);
        while let Some(c) = rest.chars().next() {
            let phase = *Phase::ALL.iter().find(|p| p.letter() == c)?;
            rest = &rest[c.len_utf8()..];
            let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(rest.len());
            let (digits, more) = rest.split_at(end);
            rest = more;
            let (every, first) = match digits.split_once('.') { _ if digits.is_empty() => (1, 0), Some((a, b)) => (a.parse().ok()?, b.parse().ok()?), None => (digits.parse().ok()?, 0) };
            if !(1..=1000).contains(&every) || first >= every { return None; }
            out.push(Beat { phase, every, first });
        }
        if out.is_empty() || out.len() > LONGEST { None } else { Some(Order(out)) }
    }
    fn code(&self) -> String {
        self.0.iter().map(|b| format!("{}{}", b.phase.letter(), if b.every == 1 { String::new() } else if b.first == 0 { b.every.to_string() } else { format!("{}.{}", b.every, b.first) })).collect()
    }
}
