//! What the browser calls. The page writes an address into `inbox`, and reads
//! numbers out of `outbox` and drawings out of the arrays below.

use crate::{first::{First, Rules}, law::Spec, layout::Layout, measure::{self, Tally}, structure, world::World};
use std::ptr::addr_of_mut;

/// A world of our laws, or one of the first Graph of Life.
enum Play { Laws(World, Tally), First(Box<First>) }

struct Page { play: Play, layout: Layout }

static mut PAGE: Option<Page> = None;
const LONGEST: usize = 2048;
static mut INBOX: [u8; LONGEST] = [0; LONGEST];
static mut TEXT: String = String::new();
static mut SPOTS: Vec<f32> = Vec::new();
static mut LINKS: Vec<u32> = Vec::new();
static mut WIDTHS: Vec<u8> = Vec::new();

fn page() -> &'static mut Page { unsafe { (*addr_of_mut!(PAGE)).as_mut().expect("no world is open") } }
/// Only the page World and the page Structure play worlds of the first project.
fn laws() -> &'static mut World { match &mut page().play { Play::Laws(w, _) => w, Play::First(_) => panic!("only for our own laws") } }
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
    let mut layout = Layout::new(flat);
    let made = if Rules::meant(given) {
        Rules::parse(given).map(|r| { let name = r.text(); let w = First::new(r); layout.follow(&w); (name, Play::First(Box::new(w))) })
    } else {
        Spec::parse(given).map(|s| { let w = World::new(s); layout.follow(&w); (s.text(), Play::Laws(w, Tally::default())) })
    };
    match made {
        Ok((name, play)) => {
            unsafe { PAGE = Some(Page { play, layout }) };
            *text() = name;
            text().len() as i32
        }
        Err(why) => {
            *text() = why;
            -(text().len() as i32)
        }
    }
}

#[no_mangle]
pub extern "C" fn step(times: u32) -> u32 {
    let Page { play, layout } = page();
    match play {
        Play::Laws(w, tally) => {
            for _ in 0..times {
                if w.agents() < 2 { break; }
                let e = w.step();
                tally.add(&e, w.agents());
                layout.follow(w);
            }
            w.agents() as u32
        }
        Play::First(w) => {
            for _ in 0..times {
                if w.extinct() { break; }
                w.step();
                layout.move_up(&**w);
                layout.follow(&**w);
            }
            w.size() as u32
        }
    }
}

#[no_mangle]
pub extern "C" fn relax(times: u32) {
    let Page { play, layout } = page();
    for _ in 0..times { match play { Play::Laws(w, _) => layout.relax(w), Play::First(w) => layout.relax(&**w) } }
}
#[no_mangle]
pub extern "C" fn now() -> u32 { match &page().play { Play::Laws(w, _) => w.step as u32, Play::First(w) => w.iteration } }
/// For how many steps nothing has happened. A world of the first project that has died out stands still for ever.
#[no_mangle]
pub extern "C" fn still() -> u32 { match &page().play { Play::Laws(_, t) => t.still as u32, Play::First(w) => if w.extinct() { u32::MAX >> 1 } else { 0 } } }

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
    let w = match &p.play {
        Play::Laws(w, _) => w,
        Play::First(w) => {
            for (at, a) in p.layout.at.iter().zip(w.portraits()) { s.extend_from_slice(at); s.extend(a); s.push(0.0); }
            for (a, b) in w.places() { l.extend([a, b]); }
            return w.size() as u32;
        }
    };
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
    match &mut page().play {
        Play::Laws(w, tally) => {
            let mut r = measure::lives(w, tally);
            r.push(("agents".into(), w.agents() as f64));
            r.push(("links".into(), w.link_count as f64));
            tally.restart();
            put(&r)
        }
        Play::First(w) => {
            let n = w.size() as f64;
            let mut r = w.readings();
            // Under the names the page has for our own worlds.
            for (ours, theirs, times) in [("median_age", "age", 1.0), ("strategies", "kinds", n)] { let v = r.iter().find(|x| x.0 == theirs).unwrap().1 * times; r.push((ours.into(), v)); }
            r.push(("agents".into(), n));
            r.push(("links".into(), w.links().count() as f64));
            put(&r)
        }
    }
}

/// Every reading of the network and of its random twin, as JSON.
#[no_mangle]
pub extern "C" fn read_all() -> u32 {
    match &mut page().play { Play::Laws(w, tally) => put(&measure::all(w, tally, true)), Play::First(w) => put(&w.read_all()) }
}

/// Plays one step in slow motion: every part of it, as JSON.
#[no_mangle]
pub extern "C" fn slow_step() -> u32 {
    let w = laws();
    if w.agents() < 2 { *text() = "null".into(); return 4; }
    let t = w.slow_step();
    *text() = format!("{{\"step\":{},\"frames\":{}}}", w.step, t.json());
    text().len() as u32
}

/// Who beats whom in this world's game: 1 if the row beats the column.
#[no_mangle]
pub extern "C" fn beats() -> u32 {
    let g = crate::games::all()[laws().spec.game as usize];
    let m = g.moves as usize;
    *text() = format!("{:?}", g.beats[..m].iter().map(|r| r[..m].to_vec()).collect::<Vec<_>>());
    text().len() as u32
}

/// The state in one number, as sixteen hexadecimal digits.
#[no_mangle]
pub extern "C" fn fingerprint() -> u32 { *text() = format!("{:016x}", match &page().play { Play::Laws(w, _) => w.fingerprint(), Play::First(w) => w.fingerprint() }); 16 }

/// For zooming out: holds the network (or its twin), then merges neighbours
/// again and again, and lays out what is left. Returns how many agents that is;
/// three numbers for each stand in `spots_at`, the links in `links_at`.
#[no_mangle]
pub extern "C" fn level(k: u32, twin: bool) -> u32 {
    let (mut net, seed) = match &page().play { Play::Laws(w, _) => (w.net(), w.spec.seed), Play::First(w) => (w.net(), w.r.seed) };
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
