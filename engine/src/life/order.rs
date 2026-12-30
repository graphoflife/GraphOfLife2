//! The order of a step: a list of phases. `cbud`: the contest, births, links end,
//! deaths. Every phase in it comes in every step, and it may stand there twice.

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order(pub Vec<Phase>);

/// More would make no sense, and a number must stay short.
const LONGEST: usize = 16;

impl Order {
    pub fn usual() -> Order { Order::read("cbud").unwrap() }
    pub fn has(&self, p: Phase) -> bool { self.0.contains(&p) }
}

impl Value for Order {
    fn read(text: &str) -> Option<Order> {
        let out: Vec<Phase> = text.chars().map(|c| Phase::ALL.into_iter().find(|p| p.letter() == c)).collect::<Option<_>>()?;
        (1..=LONGEST).contains(&out.len()).then_some(Order(out))
    }
    fn code(&self) -> String { self.0.iter().map(|p| p.letter()).collect() }
}
