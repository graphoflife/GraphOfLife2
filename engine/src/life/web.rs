//! What the page World calls. Texts and drawings go the same way as in `crate::web`:
//! the page writes into `inbox`, and reads what `text_at`, `spots_at`, `links_at` and `widths_at` point to.

use super::{measure::{self, Tally}, menu, order::Phase, story, table::Law, world::World};
use crate::layout::Layout;
use crate::web::{answer, given, links, put, spots, text, widths, written, zoomed};
use std::ptr::addr_of_mut;

struct Page { world: World, tally: Tally, layout: Layout, plan: Vec<(usize, Phase)> }
static mut PAGE: Option<Page> = None;
fn page() -> &'static mut Page { unsafe { (*addr_of_mut!(PAGE)).as_mut().expect("no world is open") } }

fn told(law: &Law) -> String { format!("{{\"address\":{:?},\"told\":{}}}", law.number(), law.told()) }

/// All settings, their groups and the phases, as JSON.
#[no_mangle]
pub extern "C" fn life_table() -> i32 { answer(Ok(menu::page())) }

/// Reads the world in the inbox without building it: its number and all its settings, or what is wrong with it.
#[no_mangle]
pub extern "C" fn life_fit(length: usize) -> i32 { answer(Law::read(given(length)).map(|l| told(&l))) }

/// Builds the world in the inbox, and says the same as `life_fit`.
#[no_mangle]
pub extern "C" fn life_open(length: usize, flat: bool) -> i32 {
    answer(Law::read(given(length)).map(|law| {
        let said = told(&law);
        // The old world goes first, so that two large ones never stand beside each other.
        unsafe { PAGE = None; }
        let (world, mut layout) = (World::new(law), Layout::new(flat));
        layout.follow(&world);
        unsafe { PAGE = Some(Page { world, tally: Tally::default(), layout, plan: vec![] }); }
        said
    }))
}

/// The number of a world by chance. In the inbox stands a world that says how many tokens it has, and in a second line what may come (see `draw.rs`).
#[no_mangle]
pub extern "C" fn life_any(length: usize, luck: u32) -> i32 {
    let (like, limits) = given(length).split_once('\n').unwrap_or((given(length), ""));
    answer(Law::read(like).and_then(|l| l.any(limits, luck as u64)).map(|l| l.number()))
}

/// The world as a Python program.
#[no_mangle]
pub extern "C" fn life_program() -> i32 { answer(Ok(page().world.law.program())) }

/// The world in the inbox as a Python program, without opening it.
#[no_mangle]
pub extern "C" fn life_text(length: usize) -> i32 { answer(Law::read(given(length)).map(|l| l.program())) }

/// All that the page Learn says about the world in the inbox: its settings, the parts of its step in words, and the number of a small world with the same rules.
#[no_mangle]
pub extern "C" fn life_learn(length: usize) -> i32 { answer(Law::read(given(length)).map(|l| l.learned())) }

/// The first steps of the world in the inbox, picture by picture. It should be a small one.
#[no_mangle]
pub extern "C" fn life_film(length: usize, steps: u32) -> i32 { answer(Law::read(given(length)).map(|l| story::film_json(&l, steps as u64))) }

/// Begins a step and returns how many phases it has. The page plays them one by one with `life_play` and then calls `life_finish`,
/// so that it can take the time of each: there is no clock in here.
#[no_mangle]
pub extern "C" fn life_begin() -> u32 { let p = page(); p.plan = p.world.begin(); p.plan.len() as u32 }
/// Plays one phase of the step, and says which one it was: its place in the list of all phases.
#[no_mangle]
pub extern "C" fn life_play(k: usize) -> u32 { let p = page(); let (beat, phase) = p.plan[k]; p.world.play(beat, phase); phase as u32 }
#[no_mangle]
pub extern "C" fn life_finish() { let p = page(); let c = p.world.finish(); p.tally.add(&c, p.world.live.len()); }
/// Newcomers get their place in the picture.
#[no_mangle]
pub extern "C" fn life_follow() { let p = page(); p.layout.follow(&p.world); }
#[no_mangle]
pub extern "C" fn life_relax(times: u32) { let p = page(); for _ in 0..times { p.layout.relax(&p.world); } }

#[no_mangle]
pub extern "C" fn life_now() -> u32 { page().world.step as u32 }
#[no_mangle]
pub extern "C" fn life_agents() -> u32 { page().world.live.len() as u32 }
#[no_mangle]
pub extern "C" fn life_links() -> u32 { page().world.link_count as u32 }
/// For how many steps nothing has happened. A world that has died out stands still for ever.
#[no_mangle]
pub extern "C" fn life_still() -> u32 { let p = page(); if p.world.over() { u32::MAX >> 1 } else { p.tally.still as u32 } }

/// Fills the drawing as `crate::web::draw` does. The last number says whether an agent has the other kind of mind, where two kinds began.
#[no_mangle]
pub extern "C" fn life_draw() -> u32 {
    let Page { world: w, layout, .. } = page();
    let (s, l, wide) = (spots(), links(), widths());
    s.clear();
    l.clear();
    wide.clear();
    let (veins, rival, now) = (w.law.has(Phase::Flow) && w.law.veins, w.law.rival.kind(), w.step as u32);
    let mut name = vec![0u32; w.id.len()];
    for (k, &i) in w.live.iter().enumerate() { name[i as usize] = k as u32; }
    for &i in &w.live {
        let u = i as usize;
        s.extend_from_slice(&layout.at[u]);
        s.extend([w.tokens[u] as f32, (now - w.born[u]) as f32, (now - w.since[u]) as f32, w.links[u].len() as f32, (w.mind[u].name >> 40) as f32 / (1u64 << 24) as f32, i as f32,
                  (rival == Some(w.mind[u].kind)) as u32 as f32]);
        for x in &w.links[u] { if i < x.to {
            l.extend([name[u], name[x.to as usize]]);
            if veins { wide.push(x.width); }
        } }
    }
    w.live.len() as u32
}

/// Lives, wealth and minds since the last call, as JSON.
#[no_mangle]
pub extern "C" fn life_read() -> u32 {
    let Page { world: w, tally, .. } = page();
    let mut r = measure::lives(w, tally);
    r.extend([("agents".into(), w.live.len() as f64), ("links".into(), w.link_count as f64)]);
    tally.restart();
    put(&r)
}

/// The shape of a network whose links were written after `cousin_links`, as JSON: the page measures a picture of a world while the world plays on.
#[no_mangle]
pub extern "C" fn life_shape(nodes: usize) -> i32 { answer(written(nodes).map(|net| crate::shape::json(&crate::shape::quick(&net, 1)))) }

/// Every reading of the network and of its random twin, as JSON.
#[no_mangle]
pub extern "C" fn life_all() -> u32 { let Page { world, tally, .. } = page(); put(&measure::all(world, tally, true)) }

/// For zooming out: the largest piece of the network, or its twin, merged `k` times and laid out, as `crate::web::level` does it.
#[no_mangle]
pub extern "C" fn life_level(k: u32, twin: bool) -> u32 { let w = &page().world; zoomed(w.net().largest().0, w.law.seed, k, twin) }

/// The state in one number, as sixteen hexadecimal digits.
#[no_mangle]
pub extern "C" fn life_state() -> u32 { *text() = format!("{:016x}", page().world.fingerprint()); 16 }

// ---- The network alone, for the page that looks for its cousin.

/// Fills `links_at` with the links between agents numbered by their names, as `life cousin` numbers them on the laptop: the same numbers give the same cousin.
/// Returns how many agents there are.
#[no_mangle]
pub extern "C" fn life_net() -> u32 {
    let net = page().world.net();
    let l = links();
    l.clear();
    for (a, b) in net.edges() { l.extend([a, b]); }
    net.len() as u32
}
