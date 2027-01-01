//! The lab's side of the engine. Every command prints plain JSON lines.

use gol2::{cousin::{self, Cousin}, geo, groups::{self, Follower, Look}, law::{self, Spec}, measure::{self, Tally}, mind::{self, Mind, Side}, rng::{below, mix2}, names::SETTINGS, rules::Rules, shape, structure::{self, known, Net, Reading}, world::{hand, Luck, World}};
use std::io::{BufRead, Write};
use std::time::Instant;

fn json(r: &Reading) -> String {
    let fields: Vec<String> = r.iter().map(|(k, v)| format!("\"{k}\":{}", (v * 1e6).round() / 1e6)).collect();
    format!("{{{}}}", fields.join(","))
}

fn say(line: String) {
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{line}").and_then(|_| out.flush()).is_err() { std::process::exit(0); }
}

fn fail(why: String) -> ! {
    eprintln!("{why}");
    std::process::exit(2)
}

fn number(args: &[String], at: usize, or: u64) -> u64 {
    args.get(at).map_or(or, |v| v.parse().unwrap_or_else(|_| fail(format!("not a number: {v}"))))
}

/// Plays a world and reads it at every doubling of its age, until it is dead,
/// still, or as old as asked. The random twin takes time, so it is read at the
/// last look only, or at every look from step `twins` on. With `lives` each look
/// also says how many agents lead each kind of life.
fn run(rules: Rules, steps: u64, twins: u64, lives: bool) {
    let start = Instant::now();
    let (address, tokens, mut w) = (rules.text(), rules.total_tokens, World::of(rules));
    let mut tally = Tally::default();
    let mut look = 1;
    let end = loop {
        let e = w.step();
        tally.add(&e, w.agents());
        tally.count(&w.dropped);
        let end = if w.over() { Some("dead") }
            else if w.link_count > 2 * tokens { Some("too many links") }
            else if tally.still >= 64 { Some("still") }
            else if w.step >= steps { Some("asked") }
            else { None };
        if w.step == look || end.is_some() {
            let r = measure::all(&w, &tally, end.is_some() || w.step >= twins);
            let counts = if lives { format!(",\"lives\":{:?}", measure::life_counts(&w)) } else { String::new() };
            say(format!("{{\"step\":{},\"readings\":{}{counts}}}", w.step, json(&r)));
            tally.restart();
            look *= 2;
        }
        if let Some(why) = end { break why; }
    };
    say(format!("{{\"end\":\"{end}\",\"step\":{},\"seconds\":{:.3},\"state\":\"{:016x}\",\"address\":\"{}\"}}",
                w.step, start.elapsed().as_secs_f64(), w.fingerprint(), address));
}

/// Plays a world and reads it every so many steps, not only at the end.
fn watch(rules: Rules, steps: u64, every: u64) {
    let (mut w, mut tally) = (World::of(rules), Tally::default());
    while w.step < steps && !w.over() {
        let e = w.step();
        tally.add(&e, w.agents());
        if w.step % every == 0 {
            say(format!("{{\"step\":{},\"readings\":{}}}", w.step, json(&measure::all(&w, &tally, true))));
            tally.restart();
        }
    }
}

/// The same as `moments` of the new engine, so that numbers found in worlds of this engine can be used there.
fn moments(rules: Rules, from: u64, until: u64, every: u64) {
    let (mut w, mut tally, mut before) = (World::of(rules), Tally::default(), None);
    while w.step < until && !w.over() {
        let e = w.step();
        tally.add(&e, w.agents());
        if w.step < from || (w.step - from) % every.max(1) != 0 { continue; }
        say(format!("{{\"step\":{},\"lives\":{},{}}}", w.step, json(&measure::lives(&w, &tally)), shape::moment(&w.net(), &mut before)));
        tally.restart();
    }
}

/// Plays a world and follows its dense groups from one step to another. First a
/// line for each group whose members were all replaced, then all readings.
fn follow(rules: Rules, from: u64, until: u64, every: u64, strong: u32) {
    const TWINS: u64 = 8;
    let start = Instant::now();
    let text = rules.text();
    let mut w = World::of(rules);
    while w.step < from && !w.over() { w.step(); }
    let early: std::collections::HashSet<u64> = w.live.iter().map(|&i| w.id[i as usize]).collect();
    let mut f = Follower::new(strong);
    while w.step < until && !w.over() {
        let mut changed = false;
        for _ in 0..every {
            let e = w.step();
            changed |= e.births | e.deaths | e.made | e.cut != 0;
        }
        let twin = (w.step - from) / every % ((until - from) / every / TWINS).max(1) == 0;
        if !changed && !twin && f.again(w.step) { continue; }
        let net = w.net();
        let of = |v: &[u64]| -> Vec<u64> { w.live.iter().map(|&i| v[i as usize]).collect() };
        f.look(&Look { step: w.step, net: &net, name: &of(&w.id), parent: &of(&w.parent) });
        if twin { f.twin(&net, w.step); }
    }
    for (kind, l) in f.renewed() {
        say(format!("{{\"group\":\"{}\",\"first\":{},\"last\":{},\"renewed\":{},\"size\":[{},{}],\"gone\":{},\"dead\":{},\"new\":{},\"heirs\":{},\"beside\":{},\"touched\":{}}}",
                    groups::KINDS.iter().find(|k| k.0 == kind).unwrap().1, l.first, l.last, l.renewed, l.start, l.members.len(), l.gone, l.dead, l.new, l.heirs, l.beside, l.touched));
    }
    let mut r = f.read();
    let n = w.agents() as f64;
    r.push(("agents".into(), n));
    r.push(("replaced".into(), w.live.iter().filter(|&&i| !early.contains(&w.id[i as usize])).count() as f64 / n.max(1.0)));
    say(format!("{{\"address\":\"{}\",\"from\":{from},\"step\":{},\"triangles\":{strong},\"seconds\":{:.1},\"state\":\"{:016x}\",\"readings\":{}}}",
                text, w.step, start.elapsed().as_secs_f64(), w.fingerprint(), json(&r)));
}

/// Reads a network from standard input: one link a line, as two whole numbers.
fn from_input() -> Net {
    let mut name = std::collections::HashMap::new();
    let mut links = vec![];
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let mut ends = line.split_whitespace().map(|x| x.parse::<u64>());
        let mut slot = |x| { let n = name.len() as u32; *name.entry(x).or_insert(n) };
        match (ends.next(), ends.next()) {
            (Some(Ok(a)), Some(Ok(b))) => links.push((slot(a), slot(b))),
            // One name alone: a node without links.
            (Some(Ok(a)), None) => { slot(a); }
            _ => {}
        }
    }
    Net::from_edges(name.len(), &links)
}

/// The algorithm of the first Graph of Life (`rules.rs`), read every so many steps.
fn first(rules: Rules, steps: u64, every: u64) {
    let start = Instant::now();
    let name = rules.text();
    let (seed, tokens, mut w) = (rules.seed, rules.total_tokens, World::of(rules));
    let mut done = 0;
    while done < steps && !w.over() {
        w.step();
        done += 1;
        if done % every == 0 || done == steps || w.over() { say(format!("{{\"step\":{done},\"readings\":{}}}", json(&w.first_all()))); }
    }
    say(format!("{{\"end\":\"{}\",\"step\":{done},\"seconds\":{:.2},\"world\":\"{}\",\"tokens\":{tokens},\"seed\":{seed}}}", if w.over() { "dead" } else { "asked" }, start.elapsed().as_secs_f64(), name.trim()));
}

/// Two files: the links the founders begin with, and the numbers the old program drew. Says the whole world after each step.
/// A world plays on its own for some steps. Then everybody gets one of the 200 rules written by hand, all brains remember the last game, and it goes on.
fn first_dealt(rules: Rules, before: u64, steps: u64, every: u64) {
    let start = Instant::now();
    let (all, mut w) = (hand::all(), World::of(rules));
    let mut alone = 0;
    while alone < before && !w.over() { w.step(); alone += 1; }
    let grown = w.agents();
    if !w.over() {
        (w.r.sense_last_game, w.r.extinction_threshold) = (true, 0);
        w.deal(&all, None);
        for step in 0..=steps {
            if step > 0 { w.step(); }
            let many = w.share_of(&all);
            let last = w.agents() == 0 || many.iter().filter(|&&n| n > 0).count() < 2;
            if step % every == 0 || step == steps || last { say(format!("{{\"step\":{step},\"agents\":{},\"links\":{},\"rules\":{many:?}}}", w.agents(), w.ties().count())); }
            if last { break; }
        }
    }
    say(format!("{{\"grown\":{grown},\"alone\":{alone},\"seconds\":{:.2}}}", start.elapsed().as_secs_f64()));
}

fn first_from_tape(rules: Rules, steps: u64, links: &str, tape: &str, hands: Option<usize>) {
    let text = std::fs::read_to_string(links).unwrap_or_else(|e| fail(format!("{links}: {e}")));
    let links: Vec<(u32, u32)> = text.lines().filter_map(|l| l.split_once(' ')).map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).collect();
    let tape = std::fs::File::open(tape).unwrap_or_else(|e| fail(format!("{tape}: {e}")));
    let mut w = World::with(rules, &links, Luck::Tape(Box::new(std::io::BufReader::new(tape))));
    if let Some(from) = hands {
        let (all, n) = (hand::all(), w.agents());
        w.deal(&(0..n).map(|i| all[(7 * i + from) % all.len()]).collect::<Vec<_>>(), Some((0..n).collect()));
    }
    for step in 1..=steps {
        w.step();
        let held: Vec<String> = w.holdings().map(|(a, t)| format!("[{a},{t}]")).collect();
        let links: Vec<String> = w.ties().map(|(a, b)| format!("[{a},{b}]")).collect();
        say(format!("{{\"step\":{step},\"tokens\":[{}],\"links\":[{}],\"readings\":{}}}", held.join(","), links.join(","), json(&w.first_readings())));
    }
}

/// One of the networks whose answers are known: `known KIND DEPTH SEED`.
fn known_net(args: &[String]) -> Net {
    let depth = number(args, 2, 6) as u32;
    let seed = number(args, 3, 1);
    match args.get(1).map(String::as_str) {
        Some("grid") => known::grid(1 << depth),
        Some("random") => known::random(1 << (2 * depth), 2 << (2 * depth), seed),
        Some("holes") => known::holes(depth, false, seed),
        Some("regions") => known::holes(depth, true, seed),
        Some("hubs") => known::hubs(1 << (2 * depth), seed),
        Some("nested") => known::nested(depth),
        Some("torn") => known::torn(depth, number(args, 4, 500), seed),
        Some("twice") => known::twice(&known::holes(depth, false, seed)),
        _ => fail("grid, random, hubs, holes, regions, nested, torn or twice".into()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rules = |at: usize| Rules::fitted(args.get(at).map_or("", |s| s)).unwrap_or_else(|e| fail(e));
    // Some commands know only worlds that are played by small steps.
    let spec = |at: usize| Spec::parse(args.get(at).map_or("", |s| s)).unwrap_or_else(|e| fail(e));
    match args.first().map(String::as_str) {
        Some("laws") => law::all_laws().iter().for_each(|l| say(l.text())),
        Some("run") => run(rules(1), number(&args, 2, 4096), number(&args, 3, u64::MAX), args.get(4).is_some_and(|x| x == "lives")),
        Some("watch") => watch(rules(1), number(&args, 2, 4096), number(&args, 3, 256)),
        Some("moments") => moments(rules(1), number(&args, 2, 64), number(&args, 3, 120), number(&args, 4, 8)),
        // Plays a world, deals its links out again by chance (or leaves them), and plays on as long: does the structure come back?
        Some(how @ ("deal" | "leave")) => {
            let steps = number(&args, 2, 4096);
            let mut w = World::of(rules(1));
            let mut tally = Tally::default();
            let read = |w: &World, tally: &Tally, after: u64| say(format!("{{\"after\":{after},\"readings\":{}}}", json(&measure::all(w, tally, true))));
            while w.step < steps && !w.over() { let e = w.step(); tally.add(&e, w.agents()); }
            read(&w, &tally, 0);
            if how == "deal" && !w.over() { let seed = w.spec.seed; w.deal_links(seed); }
            for after in 1..=steps {
                if w.over() { break; }
                if after == 1 { tally = Tally::default(); }
                let e = w.step();
                tally.add(&e, w.agents());
                if after == steps || (after >= 16 && after.is_power_of_two() && after.trailing_zeros() % 2 == 0) { read(&w, &tally, after); }
            }
        }
        // Every setting: where it stands in the number, the words for its values (none: an amount), and its usual value.
        Some("all-settings") => for x in &SETTINGS { say(format!("{{\"name\":\"{}\",\"at\":\"{}\",\"words\":{:?},\"usual\":\"{}\"}}", x.name, x.at, x.words, x.usual)); },
        Some(what) if what.starts_with("first") => {
            let rules = Rules::parse(args.get(1).map_or("", |s| s)).unwrap_or_else(|e| fail(e));
            let (steps, text) = (number(&args, 2, 1000), |at: usize| args.get(at).unwrap_or_else(|| fail("a file is missing".into())));
            match what {
                "first" => first(rules, steps, number(&args, 3, 100).max(1)),
                "first-tape" => first_from_tape(rules, steps, text(3), text(4), args.get(5).and_then(|x| x.parse().ok())),
                "first-dealt" => first_dealt(rules, steps, number(&args, 3, 500), number(&args, 4, 50).max(1)),
                "first-links" | "first-state" => {
                    let mut w = World::of(rules);
                    for _ in 0..steps { if !w.over() { w.step(); } }
                    if what == "first-state" { say(format!("{:016x}", w.fingerprint())); } else { for (a, b) in w.ties() { say(format!("{a} {b}")); } }
                }
                _ => fail("first, first-dealt, first-tape, first-links or first-state".into()),
            }
        }
        Some("name") => say(rules(1).text()),
        // The numbers of many worlds, one for each line of the standard input.
        Some("names") => for line in std::io::stdin().lock().lines().map_while(Result::ok) { say(Rules::fitted(&line).map_or_else(|why| format!("no world: {why}"), |r| r.text())); },
        // The same world in words.
        Some("words") => say(rules(1).words()),
        // Every setting with its value, whether it matters in this world, whether it is unusual, and how it stands in the number.
        Some("settings") => say(rules(1).told()),
        Some("state") => {
            let mut w = World::of(rules(1));
            for _ in 0..number(&args, 2, 100) { w.step(); }
            say(format!("{:016x}", w.fingerprint()));
        }
        // The states of many worlds after so many steps, one for each line of the standard input.
        Some("states") => for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            let state = std::panic::catch_unwind(|| {
                let mut w = World::of(Rules::parse(&line).unwrap_or_else(|e| fail(format!("{line}: {e}"))));
                for _ in 0..number(&args, 1, 20) { if w.over() { break; } w.step(); }
                w.fingerprint()
            });
            say(format!("{line} {}", state.map_or("panic".into(), |s| format!("{s:016x}"))));
        },
        Some("links") => {
            let mut w = World::of(rules(1));
            for _ in 0..number(&args, 2, 4096) { w.step(); }
            for (a, b) in w.net().edges() { say(format!("{a} {b}")); }
        }
        // Tokens, links and age of every agent that the readings count, one line each.
        Some("agents") => {
            let mut w = World::of(rules(1));
            for _ in 0..number(&args, 2, 1024) { if w.over() { break; } w.step(); }
            for &i in &w.live { say(format!("{} {} {}", w.tokens[i as usize], w.degree(i), w.step - w.born[i as usize] as u64)); }
        }
        // The commonest tables: how many agents, then the entries that are read.
        Some("minds") => {
            let mut w = World::new(spec(1));
            for _ in 0..number(&args, 2, 4096) { w.step(); }
            let mut count = std::collections::BTreeMap::new();
            for &i in &w.live {
                let t = &w.minds[i as usize].table;
                let text: String = (0..mind::ENTRIES).map(|k| if w.usage.read[k] { (b'0' + t[k]) as char } else { '.' }).collect();
                *count.entry(text).or_insert(0u32) += 1;
            }
            let mut all: Vec<_> = count.into_iter().collect();
            all.sort_by_key(|x| std::cmp::Reverse(x.1));
            for (t, c) in all.iter().take(12) { say(format!("{c:>7}  {t}")); }
        }
        // For each kind of mind: how often one mistake changes any answer to a
        // neighbour, and how many answers it then changes. All answers three.
        Some("mistakes") => for kind in [mind::LISTEN, mind::NET, mind::LARGE, mind::WIDE] {
            let usage = mind::Use { read: [true; mind::ENTRIES], answers: [3; mind::ENTRIES], choices: [0; 2] };
            let (mut heard, mut share, minds, looks) = (0u32, 0.0, 4000, 200);
            for k in 0..minds {
                let a = Mind::founder(kind, k, &usage);
                let b = a.copy(0, mix2(k, 1), &usage);
                let changed = (0..looks).filter(|&q| {
                    let h = mix2(mix2(k, 2), q);
                    let size = |at: u64| 1u32 << below(mix2(h, at), 6);
                    let (me, other) = (Side { tokens: size(0), links: size(1), did: below(mix2(h, 2), 3) as usize },
                                       Side { tokens: size(3), links: size(4), did: below(mix2(h, 5), 3) as usize });
                    let signal = below(mix2(h, 6), 3) as usize;
                    let entry = mind::towards(kind, (other.tokens >= me.tokens) as usize + (other.tokens > me.tokens) as usize, other.did, signal);
                    let does = |m: &Mind| if kind == mind::WIDE { m.net.as_ref().unwrap().towards(0, me, other, signal, 3) } else { m.table[entry] };
                    does(&a) != does(&b)
                }).count();
                heard += (changed > 0) as u32;
                share += changed as f64 / looks as f64;
            }
            say(format!("{{\"mind\":{kind},\"mistakes_heard\":{:.3},\"answers_changed_when_heard\":{:.3}}}", heard as f64 / minds as f64, share / heard.max(1) as f64));
        },
        // Follows every dense group between two steps. See `groups.rs`.
        Some("groups") => follow(rules(1), number(&args, 2, 4096), number(&args, 3, 8192), number(&args, 4, 1).max(1), number(&args, 5, 2) as u32),
        // Every piece dropped by "only the largest piece lives on": how many of each size, and their tokens.
        Some("pieces") => {
            let mut w = World::new(spec(1));
            let mut sizes = std::collections::BTreeMap::<u32, (u64, u64)>::new();
            for _ in 0..number(&args, 2, 1024) {
                w.step();
                for &(size, tokens) in &w.dropped {
                    let e = sizes.entry(size).or_default();
                    e.0 += 1;
                    e.1 += tokens as u64;
                }
            }
            for (size, (pieces, tokens)) in sizes { say(format!("{{\"size\":{size},\"pieces\":{pieces},\"tokens\":{tokens}}}")); }
        }
        // A graph grown from points in a box (`geo.rs`): what it is, and all readings of its network. `links` prints its links, `places` its points, `facts` leaves out the readings, which take long in large graphs.
        Some("grow") => {
            let start = Instant::now();
            let g = geo::Grown::new(geo::Recipe::parse(args.get(1).map_or("", |s| s)).unwrap_or_else(|e| fail(e)));
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            match args.get(2).map(String::as_str) {
                Some("links") => { let mut out = std::io::BufWriter::new(std::io::stdout().lock()); for (a, b) in g.net.edges() { if writeln!(out, "{a} {b}").is_err() { return; } } }
                Some("places") => { let mut out = std::io::BufWriter::new(std::io::stdout().lock()); for i in 0..g.left.len() as u32 { let [x, y, z] = g.place(i); if writeln!(out, "{x} {y} {z}").is_err() { return; } } }
                Some("facts") => say(format!("{{\"ms\":{ms:.1},\"grown\":{}}}", g.told())),
                None => say(format!("{{\"ms\":{ms:.1},\"grown\":{},\"readings\":{}}}", g.told(), json(&structure::read(&g.net, 1)))),
                Some(other) => fail(format!("links, places or facts, not {other}")),
            }
        }
        // The facts of many graphs, one for each line of the standard input.
        Some("grow-many") => for line in std::io::stdin().lock().lines().map_while(Result::ok) { say(geo::Recipe::parse(&line).map_or_else(|why| format!("no graph: {why}"), |r| geo::Grown::new(r).told())); },
        // Rules by chance, as the dice of the page 3DWorldGen draw them, with as many points as this number.
        Some("grow-any") => say(geo::Recipe::parse(args.get(1).map_or("", |s| s)).unwrap_or_else(|e| fail(e)).any(number(&args, 2, 1), false).text()),
        Some("grow-settings") => say(geo::table()),
        Some("grow-name") => say(geo::Recipe::parse(&args[1..].join(" ")).unwrap_or_else(|e| fail(e)).text()),
        Some("read") => {
            let net = from_input();
            let mut r = structure::read(&net, 1);
            r.extend(structure::read(&net.twin(1), 1).into_iter().map(|(k, v)| (format!("twin.{k}"), v)));
            say(json(&r));
        }
        // The quick shape (see `shape.rs`) of a network from the standard input, of a known one, or of a world after so many steps.
        Some("shape") => {
            let net = match args.get(1).map(String::as_str) {
                None => from_input(),
                Some("known") => known_net(&args[1..]),
                Some(_) => {
                    let mut w = World::of(rules(1));
                    for _ in 0..number(&args, 2, 1024) { w.step(); }
                    w.net()
                }
            };
            say(shape::json(&shape::quick(&net, 1)));
        }
        // The settings of a grown graph that looks most like the network from the standard input (`cousin.rs`). `60s` searches for a minute, `300` for
        // 300 rounds, which gives the same every time. A line for each new best one, and one at the end. The third may be the cousin of a similar network, to start from.
        Some("cousin") => {
            let start = Instant::now();
            let long = args.get(1).map_or("60s", |s| s);
            let (seconds, rounds) = match long.strip_suffix('s') {
                Some(s) => (s.parse().unwrap_or_else(|_| fail(format!("not a time: {long}"))), u64::MAX),
                None => (f64::MAX, number(&args, 1, 0)),
            };
            let from = args.get(3).map(|s| geo::Recipe::parse(s).unwrap_or_else(|e| fail(e)));
            let mut c = Cousin::new(from_input(), number(&args, 2, 1), from).unwrap_or_else(|e| fail(e));
            while (c.round as u64) < rounds && start.elapsed().as_secs_f64() < seconds { if c.go() { say(c.told()); } }
            say(format!("{},\"seconds\":{:.1}}}", c.told().strip_suffix('}').unwrap(), start.elapsed().as_secs_f64()));
        }
        // Lines for the library of graphs made beforehand: rules by chance, from this luck on, so many.
        Some("cousin-library") => for luck in number(&args, 1, 0)..number(&args, 1, 0) + number(&args, 2, 10) { if let Some(line) = cousin::library::line(&cousin::library::draw(luck)) { say(line); } },
        Some("shape-names") => shape::names().into_iter().for_each(say),
        Some("known") => {
            let (net, seed) = (known_net(&args), number(&args, 3, 1));
            let mut r = structure::read(&net, seed);
            r.extend(structure::far(&net, seed));
            let twin = net.twin(seed);
            r.extend(structure::read(&twin, seed).into_iter().chain(structure::far(&twin, seed)).map(|(k, v)| (format!("twin.{k}"), v)));
            say(json(&r));
        }
        Some("speed") => {
            let steps = number(&args, 2, 100);
            for power in 10..=18 {
                let mut w = World::new(Spec { tokens: 1 << power, ..spec(1) });
                for _ in 0..steps { w.step(); }
                let start = Instant::now();
                let mut work = 0u64;
                for _ in 0..steps { w.step(); work += w.agents() as u64; }
                let t = start.elapsed().as_secs_f64() * 1e6;
                say(format!("{{\"tokens\":{},\"agents\":{},\"links\":{},\"us_per_agent_step\":{:.4},\"us_per_token_step\":{:.4}}}",
                            1u32 << power, w.agents(), w.link_count, t / work.max(1) as f64, t / steps as f64 / (1u64 << power) as f64));
            }
        }
        _ => fail("gol2 laws | run | watch | moments | first | deal | leave | name | names | words | settings | all-settings | state | states | links | minds | mistakes | groups | pieces | grow | grow-many | grow-any | grow-settings | grow-name | read | shape | cousin | cousin-library | shape-names | known | speed".into()),
    }
}
