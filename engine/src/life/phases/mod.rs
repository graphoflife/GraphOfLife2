//! The phases of a step. Each has a file of its own and uses only what `World`
//! offers. What each does stands in `../DESIGN.md`.

mod births;
mod contest;
mod deaths;
mod ends;
mod flow;
mod gifts;
mod income;
mod living;
mod search;

pub use births::Said;

use super::order::Phase;
use super::table::Turns;
use super::world::{Why, World};

pub fn play(w: &mut World, phase: Phase) {
    match phase {
        Phase::Income => income::play(w),
        Phase::Flow => flow::play(w),
        Phase::Gifts => gifts::play(w),
        Phase::Contest => contest::play(w),
        Phase::Births => births::play(w),
        Phase::Search => search::play(w),
        Phase::Ends => ends::play(w),
        Phase::Deaths => deaths::play(w),
        Phase::Minds => living::play(w),
    }
}

/// Where a step begins agents pick up what lies at their place. In a step with the phase Income that phase does it.
pub fn eat(w: &mut World) { income::eat(w) }

/// The order in which agents are asked one after another. Each phase has its own setting for it. With `Together` it is the order of their tickets.
pub fn in_turn(w: &World, mut who: Vec<u32>, turns: Turns) -> Vec<u32> {
    let ticket = |i: u32| w.luck(Why::Order, w.name(i), 0);
    match turns {
        Turns::Together | Turns::Chance => who.sort_unstable_by_key(|&i| ticket(i)),
        Turns::Richest => who.sort_unstable_by_key(|&i| (u32::MAX - w.tokens[i as usize], ticket(i))),
        Turns::Poorest => who.sort_unstable_by_key(|&i| (w.tokens[i as usize], ticket(i))),
    }
    who
}
