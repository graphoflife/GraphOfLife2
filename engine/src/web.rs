//! What the browser calls. The page writes an address into `inbox`, and reads
//! numbers out of `outbox` and drawings out of the arrays below.

use crate::{cousin::Cousin, geo, layout::Layout, measure::{self, Tally}, rules::Rules, structure, world::World};
use std::ptr::addr_of_mut;

struct Page { world: World, tally: Tally, layout: Layout }

static mut PAGE: Option<Page> = None;
const LONGEST: usize = 1 << 14;
static mut INBOX: [u8; LONGEST] = [0; LONGEST];
static mut TEXT: String = String::new();
static mut SPOTS: Vec<f32> = Vec::new();
static mut LINKS: Vec<u32> = Vec::new();
static mut WIDTHS: Vec<u8> = Vec::new();

fn page() -> &'static mut Page { unsafe { (*addr_of_mut!(PAGE)).as_mut().expect("no world is open") } }
pub fn text() -> &'static mut String { unsafe { &mut *addr_of_mut!(TEXT) } }
pub fn spots() -> &'static mut Vec<f32> { unsafe { &mut *addr_of_mut!(SPOTS) } }
pub fn widths() -> &'static mut Vec<u8> { unsafe { &mut *addr_of_mut!(WIDTHS) } }
pub fn links() -> &'static mut Vec<u32> { unsafe { &mut *addr_of_mut!(LINKS) } }

/// What the page wrote into the inbox.
pub fn given(length: usize) -> &'static str { std::str::from_utf8(unsafe { &(&*addr_of_mut!(INBOX))[..length.min(LONGEST)] }).unwrap_or("") }
/// Writes a text and returns its length, below zero for a mistake.
pub fn answer(said: Result<String, String>) -> i32 {
    let good = if said.is_ok() { 1 } else { -1 };
    *text() = said.unwrap_or_else(|why| why);
    good * text().len() as i32
}

#[no_mangle]
pub extern "C" fn inbox() -> *mut u8 { addr_of_mut!(INBOX) as *mut u8 }
#[no_mangle]
pub extern "C" fn text_at() -> *const u8 { text().as_ptr() }

/// Opens the world whose address stands in the inbox. Writes the address in
/// its plain form, or what is wrong with it, and returns the text's length;
/// below zero for a mistake.
#[no_mangle]
pub extern "C" fn open(length: usize, flat: bool) -> i32 {
    match Rules::fitted(given(length)) {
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
    answer(Rules::fitted(given(length)).map(|rules| format!("{{\"address\":{:?},\"told\":{}}}", rules.text(), rules.told())))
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

/// Readings as JSON.
pub fn put(r: &structure::Reading) -> u32 {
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
    let (net, seed) = { let w = &page().world; (w.net(), w.spec.seed) };
    zoomed(net, seed, k, twin)
}
/// Merges a network, or its twin, `k` times and lays it out.
pub fn zoomed(mut net: structure::Net, seed: u64, k: u32, twin: bool) -> u32 {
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
    geo::Recipe::parse(given(length))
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

// ---- The cousin of a network: the settings of a grown graph that looks most like it (`cousin.rs`). It stands beside the open world and the open graph.
//
// A page asks for room for its links and writes them there, or says which open network it means. Then it calls `cousin_round` as long as it likes:
// each call tries one set of rules, and the text says the best so far.

static mut COUSIN: Option<Cousin> = None;
fn cousin() -> &'static mut Option<Cousin> { unsafe { &mut *addr_of_mut!(COUSIN) } }

/// Room for so many links, two numbers each. The page writes the names of the ends into it: 0, 1, 2 and so on.
/// The memory may grow here, so the page must ask for `memory.buffer` after this call, not before.
#[no_mangle]
pub extern "C" fn cousin_links(count: usize) -> *mut u32 { let l = links(); l.clear(); l.resize(2 * count, 0); l.as_mut_ptr() }

/// The network of so many nodes whose links were written after `cousin_links`.
pub fn written(nodes: usize) -> Result<structure::Net, String> {
    let pairs: Vec<(u32, u32)> = links().chunks_exact(2).map(|l| (l[0], l[1])).collect();
    if pairs.iter().any(|&(a, b)| a.max(b) as usize >= nodes) { return Err("a link leads to a node that does not exist".into()); }
    Ok(structure::Net::from_edges(nodes, &pairs))
}

/// Begins a search. `whose` network: 0 the links written after `cousin_links`, with so many `nodes`, 1 the open world, 2 the open grown graph.
/// The number in the inbox, if `length` is not 0, is the cousin of a similar network to start from. Writes the state as JSON, or what is wrong.
#[no_mangle]
pub extern "C" fn cousin_open(whose: u32, nodes: usize, seed: u32, length: usize) -> i32 {
    *cousin() = None;
    answer((|| {
        let net = match whose {
            0 => written(nodes)?,
            1 => unsafe { (*addr_of_mut!(PAGE)).as_ref() }.ok_or("no world is open")?.world.net(),
            _ => grown().as_ref().ok_or("no graph is open")?.net.clone(),
        };
        let start = if length > 0 { Some(recipe(length)?) } else { None };
        let c = Cousin::new(net, seed as u64, start)?;
        let said = c.told();
        *cousin() = Some(c);
        Ok(said)
    })())
}

/// One more round. Writes the state as JSON: `distance` never grows from one call to the next.
#[no_mangle]
pub extern "C" fn cousin_round() -> i32 {
    answer(cousin().as_mut().ok_or("no search was begun".to_string()).map(|c| { c.go(); c.told() }))
}

/// All numbers of the shapes of the network and of its best cousin, and what each of them says, as JSON. See `shape.rs`.
#[no_mangle]
pub extern "C" fn cousin_compared() -> i32 { answer(cousin().as_ref().and_then(Cousin::compared).ok_or("there is no cousin yet".into())) }

/// Forgets the search and gives its memory back.
#[no_mangle]
pub extern "C" fn cousin_close() { *cousin() = None; }

// ---- Any network laid out from its links alone, as `grow_lay` lays out a grown graph: so two pictures can be compared.

static mut LOOSE: Option<(structure::Net, Layout)> = None;

/// Begins with the links written after `cousin_links` between so many `nodes`, or with none if a link leads nowhere. Fills `spots_at` with x, y and z of each node, and returns how many nodes there are.
#[no_mangle]
pub extern "C" fn loose_open(nodes: usize) -> u32 {
    let pairs: Vec<(u32, u32)> = links().chunks_exact(2).map(|l| (l[0], l[1])).collect();
    let good = pairs.iter().all(|&(a, b)| (a.max(b) as usize) < nodes);
    unsafe { LOOSE = good.then(|| { let net = structure::Net::from_edges(nodes, &pairs); let at = Layout::loose(&net, 1); (net, at) }); }
    loose_lay(0)
}
/// Goes on for so many rounds.
#[no_mangle]
pub extern "C" fn loose_lay(rounds: u32) -> u32 {
    let Some((net, l)) = (unsafe { (*addr_of_mut!(LOOSE)).as_mut() }) else { return 0 };
    for _ in 0..rounds { l.relax(net); }
    *spots() = l.at.concat();
    net.len() as u32
}
