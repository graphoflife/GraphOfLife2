//! For now only who has nothing dies.
use crate::life::world::World;

pub fn play(w: &mut World) { for i in w.in_order() { if w.tokens[i as usize] == 0 && w.ground[i as usize] == 0 { w.bury(i); } } }
