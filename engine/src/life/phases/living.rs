//! Living minds change, each by itself. Nobody dies of it, and nobody is asked.
use crate::life::story::Scene;
use crate::life::world::{Why, World};

pub fn play(w: &mut World) {
    for k in 0..w.live.len() {
        let i = w.live[k];
        let me = w.name(i);
        if w.chance(Why::Living, me, 0) >= w.law.living { continue; }
        let mind = w.mind[i as usize].changed(&w.law, w.luck(Why::Living, me, 1));
        w.move_in(i, mind, me);
    }
    w.scene(Scene::Change);
}
