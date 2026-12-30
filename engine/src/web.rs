//! What the browser calls. The page writes an address into `inbox`, and reads
//! numbers out of `outbox` and drawings out of the arrays below.

use crate::{geo, layout::Layout, measure::{self, Tally}, rules::Rules, structure, world::World};
use std::ptr::addr_of_mut;

struct Page { world: World, tally: Tally, layout: Layout }

static mut PAGE: Option<Page> = None;
const LONGEST: usize = 2048;
static mut INBOX: [u8; LONGEST] = [0; LONGEST];
static mut TEXT: String = String::new();
static mut SPOTS: Vec<f32> = Vec::new();
static mut LINKS: Vec<u32> = Vec::new();
static mut WIDTHS: Vec<u8> = Vec::new();

fn page() -> &'static mut Page { unsafe { (*addr_of_mut!(PAGE)).as_mut().expect("no world is open") } }
fn text() -> &'static mut String { unsafe { &mut *addr_of_mut!(TEXT) } }
fn spots() -> &'static mut Vec<f32> { unsafe { &mut *addr_of_mut!(SPOTS) } }
fn widths() -> &'static mut Vec<u8> { unsafe { &mut *addr_of_mut!(WIDTHS) } }
fn links() -> &'static mut Vec<u32> { unsafe { &mut *addr_of_mut!(LINKS) } }

#[no_mangle]
pub extern "C" fn inbox() -> *mut u8 { addr_of_mut!(INBOX) as *mut u8 }
#[no_mangle]
pub extern "C" fn text_at() -> *const u8 { text().as_ptr() }

/// Opens the world whose address stands in the inbox. Writes the address in
/// its plain form, or what is wrong with it, and returns the text's length;
/// below zero for a mistake.
#[no_mangle]
pub extern "C" fn open(length: usize, flat: bool) -> i32 {
    let given = unsafe { &(&*addr_of_mut!(INBOX))[..length.min(LONGEST)] };
    let given = std::str::from_utf8(given).unwrap_or("");
    match Rules::fitted(given) {
        Ok(rules) => {
            let (name, world, mut layout) = (rules.text(), World::of(rules), Layout::new(flat));
            layout.follow(&world);
            unsafe { PAGE = Some(Page { world, tally: Tally::default(), layout }) };
            *text() = name;
            text().len() as i32
        }
        Err(why) => {
            *text() = why;
            -(text().len() as i32)
        }
    }
}

/// Reads the world whose address stands in the inbox, without building it: the open one lives on. Writes its number and all its settings as JSON,
/// or what is wrong with it, like `open`. So a page can try many changes in a moment.
#[no_mangle]
pub extern "C" fn fit(length: usize) -> i32 {
    let given = unsafe { &(&*addr_of_mut!(INBOX))[..length.min(LONGEST)] };
    let (said, good) = match Rules::fitted(std::str::from_utf8(given).unwrap_or("")) {
        Ok(rules) => (format!("{{\"address\":{:?},\"told\":{}}}", rules.text(), rules.told()), 1),
        Err(why) => (why, -1),
    };
    *text() = said;
    good * text().len() as i32
}

#[no_mangle]
pub extern "C" fn step(times: u32) -> u32 {
    let Page { world: w, tally, layout } = page();
    for _ in 0..times {
        if over(w) { break; }
        let e = w.step();
        tally.add(&e, w.agents());
        layout.follow(w);
    }
    w.agents() as u32
}

/// One of our worlds may be watched down to its last two agents.
fn over(w: &World) -> bool { if w.r.parts.round { w.over() } else { w.agents() < 2 } }

#[no_mangle]
pub extern "C" fn relax(times: u32) {
    let Page { world, layout, .. } = page();
    for _ in 0..times { layout.relax(world); }
}
/// All settings of this world, as JSON.
#[no_mangle]
pub extern "C" fn settings() -> u32 { *text() = page().world.r.told(); text().len() as u32 }

#[no_mangle]
pub extern "C" fn now() -> u32 { page().world.step as u32 }
/// For how many steps nothing has happened. A world that has died out stands still for ever.
#[no_mangle]
pub extern "C" fn still() -> u32 { let p = page(); if over(&p.world) { u32::MAX >> 1 } else { p.tally.still as u32 } }

/// Fills the drawing: for every agent x, y, z, tokens, age, age of its mind,
/// links, a name for its mind (0 to 1), the slot it lives in and its trade; and for every
/// link its two ends, numbered in the same order. With veins also how wide each link is.
#[no_mangle]
pub extern "C" fn draw() -> u32 {
    let p = page();
    let (s, l) = (spots(), links());
    s.clear();
    l.clear();
    widths().clear();
    let w = &p.world;
    let veins = w.spec.has(crate::law::VEINS);
    let mut name = vec![0u32; w.id.len()];
    for (k, &i) in w.live.iter().enumerate() { name[i as usize] = k as u32; }
    for &i in &w.live {
        let u = i as usize;
        let mind = w.usage.name(&w.minds[u], 7);
        s.extend_from_slice(&p.layout.at[u]);
        s.extend([w.tokens[u] as f32, (w.step as u32 - w.born[u]) as f32, (w.step as u32 - w.since[u]) as f32,
                  w.links[u].len() as f32, (mind >> 40) as f32 / (1u64 << 24) as f32, i as f32, w.trade[u] as f32]);
        for x in &w.links[u] { if i < x.to {
            l.extend([name[u], name[x.to as usize]]);
            if veins { widths().push(x.width); }
        } }
    }
    w.live.len() as u32
}
#[no_mangle]
pub extern "C" fn spots_at() -> *const f32 { spots().as_ptr() }
#[no_mangle]
pub extern "C" fn widths_at() -> *const u8 { widths().as_ptr() }
/// None where all links are alike.
#[no_mangle]
pub extern "C" fn widths_count() -> u32 { widths().len() as u32 }
#[no_mangle]
pub extern "C" fn links_at() -> *const u32 { links().as_ptr() }
#[no_mangle]
pub extern "C" fn links_count() -> u32 { links().len() as u32 / 2 }

fn put(r: &structure::Reading) -> u32 {
    *text() = format!("{{{}}}", r.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect::<Vec<_>>().join(","));
    text().len() as u32
}

/// Lives, wealth and minds since the last call, as JSON.
#[no_mangle]
pub extern "C" fn read_lives() -> u32 {
    let Page { world: w, tally, .. } = page();
    let mut r = measure::lives(w, tally);
    if w.r.parts.any() { r.extend(w.first_readings().into_iter().map(|(k, v)| (format!("life.{k}"), v))); }
    r.push(("agents".into(), w.agents() as f64));
    r.push(("links".into(), w.link_count as f64));
    tally.restart();
    put(&r)
}

/// Every reading of the network and of its random twin, as JSON.
#[no_mangle]
pub extern "C" fn read_all() -> u32 {
    let Page { world, tally, .. } = page();
    put(&measure::all(world, tally, true))
}

/// The quick shape of the network, as JSON. See `shape.rs`.
#[no_mangle]
pub extern "C" fn read_shape() -> u32 {
    *text() = crate::shape::json(&crate::shape::quick(&page().world.net(), 1));
    text().len() as u32
}

/// Plays one step in slow motion: every part of it, as JSON.
#[no_mangle]
pub extern "C" fn slow_step() -> u32 {
    let w = &mut page().world;
    if over(w) { *text() = "null".into(); return 4; }
    let t = w.slow_step();
    *text() = format!("{{\"step\":{},\"frames\":{}}}", w.step, t.json());
    text().len() as u32
}

/// Who beats whom in this world's game: 1 if the row beats the column.
#[no_mangle]
pub extern "C" fn beats() -> u32 {
    let g = crate::games::all()[page().world.spec.game as usize];
    let m = g.moves as usize;
    *text() = format!("{:?}", g.beats[..m].iter().map(|r| r[..m].to_vec()).collect::<Vec<_>>());
    text().len() as u32
}

/// The state in one number, as sixteen hexadecimal digits.
#[no_mangle]
pub extern "C" fn fingerprint() -> u32 { *text() = format!("{:016x}", page().world.fingerprint()); 16 }

/// For zooming out: holds the network (or its twin), then merges neighbours
/// again and again, and lays out what is left. Returns how many agents that is;
/// three numbers for each stand in `spots_at`, the links in `links_at`.
#[no_mangle]
pub extern "C" fn level(k: u32, twin: bool) -> u32 {
    let (mut net, seed) = { let w = &page().world; (w.net(), w.spec.seed) };
    if twin { net = net.twin(seed); }
    for i in 0..k { net = net.coarse(crate::rng::mix2(seed, 100 + i as u64)); }
    let l = links();
    l.clear();
    for (a, b) in net.edges() { l.extend([a, b]); }
    let places = Layout::still(&net, if net.len() > 4000 { 120 } else { 260 });
    spots().clear();
    spots().extend(places.at.iter().flatten());
    net.len() as u32
}

// ---- Graphs grown from points in a box, for the page 3DWorldGen. They stand beside the open world and do not touch it.

static mut GROWN: Option<geo::Grown> = None;
static mut LAID: Option<Layout> = None;
fn grown() -> &'static mut Option<geo::Grown> { unsafe { &mut *addr_of_mut!(GROWN) } }
fn laid() -> &'static mut Option<Layout> { unsafe { &mut *addr_of_mut!(LAID) } }
fn recipe(length: usize) -> Result<geo::Recipe, String> {
    geo::Recipe::parse(std::str::from_utf8(unsafe { &(&*addr_of_mut!(INBOX))[..length.min(LONGEST)] }).unwrap_or(""))
}
/// Writes a text and returns its length, below zero for a mistake.
fn answer(said: Result<String, String>) -> i32 {
    let good = if said.is_ok() { 1 } else { -1 };
    *text() = said.unwrap_or_else(|why| why);
    good * text().len() as i32
}

/// All settings of a graph, as JSON.
#[no_mangle]
pub extern "C" fn grow_table() -> i32 { answer(Ok(geo::table())) }

/// Reads the number in the inbox without growing anything: its plain form and its settings.
#[no_mangle]
pub extern "C" fn grow_fit(length: usize) -> i32 { answer(recipe(length).map(|r| format!("{{\"address\":\"{}\",\"told\":{}}}", r.text(), r.told()))) }

/// The number of a graph with rules by chance and as many points as the one in the inbox.
#[no_mangle]
pub extern "C" fn grow_any(length: usize, luck: u32) -> i32 { answer(recipe(length).map(|r| r.any(luck as u64, false).text())) }

/// Grows the graph in the inbox. If only its links differ from those of the last one, the points are used again.
#[no_mangle]
pub extern "C" fn grow_open(length: usize) -> i32 {
    answer(recipe(length).map(|r| {
        let told = r.told();
        let g = geo::Grown::again(r, grown().take());
        let said = format!("{{\"told\":{told},\"grown\":{}}}", g.told());
        *grown() = Some(g);
        *laid() = None;
        said
    }))
}

/// Fills `spots_at` with x, y, z, links and own reach (0: none) of each point, and `links_at` with the links. Returns how many points there are.
#[no_mangle]
pub extern "C" fn grow_draw() -> u32 {
    let Some(g) = grown() else { return 0 };
    let (s, l) = (spots(), links());
    s.clear();
    l.clear();
    for i in 0..g.net.len() as u32 {
        s.extend(g.place(i));
        s.extend([g.net.degree(i) as f32, g.own.get(i as usize).copied().unwrap_or(0.0)]);
    }
    for i in 0..g.net.len() as u32 { for &j in g.net.of(i) { if i < j { l.extend([i, j]); } } }
    g.net.len() as u32
}

/// Lays the grown graph out from its links alone, by the forces that the page World uses: where its points stand is not asked.
/// The first call begins, and each further one goes on for so many rounds. Fills `spots_at` with x, y and z of each point, and returns how many points there are.
#[no_mangle]
pub extern "C" fn grow_lay(rounds: u32) -> u32 {
    let Some(g) = grown() else { return 0 };
    let l = laid().get_or_insert_with(|| Layout::loose(&g.net, 1));
    for _ in 0..rounds { l.relax(&g.net); }
    *spots() = l.at.concat();
    g.net.len() as u32
}

/// Fills `spots_at` with how crowded it is around each point.
#[no_mangle]
pub extern "C" fn grow_crowds() -> u32 { let Some(g) = grown() else { return 0 }; *spots() = g.crowds(); spots().len() as u32 }

/// Fills `spots_at` with the density on a flat cut through the box. Returns how many numbers that is: 0 where every place is as likely.
#[no_mangle]
pub extern "C" fn grow_slice(z: f64, side: usize) -> u32 { let Some(g) = grown() else { return 0 }; *spots() = g.slice(z, side).unwrap_or_default(); spots().len() as u32 }
