//! The program for the new engine. It takes the place of `gol2` when all pages use it.

use gol2::life::{measure::{self, Means, Tally}, number, order::Phase, table::Law, world::World};
use gol2::{cousin::Cousin, shape, structure::Reading};
use std::io::{BufRead, Write};
use std::time::Instant;

fn json(r: &Reading) -> String { format!("{{{}}}", r.iter().map(|(k, v)| format!("\"{k}\":{}", (v * 1e6).round() / 1e6)).collect::<Vec<_>>().join(",")) }

fn say(line: String) {
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{line}").and_then(|_| out.flush()).is_err() { std::process::exit(0); }
}
fn fail(why: String) -> ! { eprintln!("{why}"); std::process::exit(2) }
fn amount(args: &[String], at: usize, or: u64) -> u64 { args.get(at).map_or(or, |v| v.parse().unwrap_or_else(|_| fail(format!("not a number: {v}")))) }

/// Plays a world and reads it at every doubling of its age, until it is dead, still, or as old as asked.
/// The random twin takes time, so it is read at the last look only, or at every look from step `twins` on.
/// Beside the readings stands the shape of the network in the numbers of `shape.rs`. The last line says at which age it settled,
/// how many milliseconds a step took without all this reading, and how many lines of code the world has.
/// If the world lived as long as asked, the last line also has its means over the second half of these steps.
/// With `watched` the whole world is written down as well, every so many steps, each time after a line with its step.
fn run(law: Law, steps: u64, twins: u64, lives: bool, watched: Option<u64>) {
    let (start, lines, mut playing, mut shapes) = (Instant::now(), law.program_lines(), 0.0, vec![]);
    let (name, tokens, mut w, mut tally, mut look, mut means) = (law.number(), law.tokens as usize, World::new(law), Tally::default(), 1, Means::new(steps));
    let end = loop {
        let one = Instant::now();
        let c = w.step();
        playing += one.elapsed().as_secs_f64();
        tally.add(&c, w.live.len());
        means.see(&w, &c);
        if watched.is_some_and(|every| w.step % every == 0) { say(format!("step {}", w.step)); whole(&w); }
        let end = if w.over() { Some("dead") } else if w.link_count > 4 * tokens { Some("too many links") } else if tally.still >= 64 { Some("still") } else if w.step >= steps { Some("asked") } else { None };
        if w.step == look || end.is_some() {
            let counts = if lives { format!(",\"lives\":{:?}", measure::life_counts(&w)) } else { String::new() };
            let shape = shape::quick(&w.net(), 1);
            say(format!("{{\"step\":{},\"readings\":{},\"shape\":{}{counts}}}", w.step, json(&measure::all(&w, &tally, end.is_some() || w.step >= twins)), shape::json(&shape)));
            shapes.push((w.step, shape));
            tally.restart();
            look *= 2;
        }
        if let Some(why) = end { break why; }
    };
    let settled = shape::settled(&shapes);
    let settled = settled.since.map_or("null".into(), |s| s.to_string());
    say(format!("{{\"end\":\"{end}\",\"step\":{},\"settled\":{settled},\"lines\":{lines},\"ms\":{:.4},\"seconds\":{:.3},\"state\":\"{:016x}\",\"address\":\"{name}\"{}}}", w.step, 1e3 * playing / w.step.max(1) as f64, start.elapsed().as_secs_f64(), w.fingerprint(), if end == "asked" { mean(&means) } else { String::new() }));
}

fn mean(means: &Means) -> String {
    let (readings, shape) = means.told();
    format!(",\"looks\":{},\"mean\":{},\"mean_shape\":{}", means.looks, json(&readings), shape::json(&shape))
}

/// Plays a world and reads it at moments close to each other: what happened in between, its shape, and how much that changed.
fn moments(law: Law, from: u64, until: u64, every: u64) {
    let (mut w, mut tally, mut before) = (World::new(law), Tally::default(), None);
    while w.step < until && !w.over() {
        let c = w.step();
        tally.add(&c, w.live.len());
        if w.step < from || (w.step - from) % every.max(1) != 0 { continue; }
        say(format!("{{\"step\":{},\"lives\":{},{}}}", w.step, json(&measure::lives(&w, &tally)), shape::moment(&w.net(), &mut before)));
        tally.restart();
    }
}

/// Everybody in the order of names: tokens, what lies on the ground, and the names of all neighbours.
fn whole(w: &World) {
    let mut text = String::new();
    for i in w.in_order() {
        let mut near: Vec<u64> = w.neighbours(i).map(|j| w.name(j)).collect();
        near.sort_unstable();
        let ground = if w.law.to_ground() { format!(" {}", w.ground[i as usize]) } else { String::new() };
        text += &format!("{} {}{ground}{}\n", w.name(i), w.tokens[i as usize], near.iter().map(|n| format!(" {n}")).collect::<String>());
    }
    if !text.is_empty() { say(text.trim_end().into()); }
}

/// Plays a world, deals its links out again, and plays on. What comes back was made, and what does not was left over.
/// The same world is also left alone. Both are read when that happens, and after 1, 2, 4 and more steps.
fn dealt(law: Law, at: u64, steps: u64) {
    for deal in [false, true] {
        let (mut w, mut tally, mut look) = (World::new(law.clone()), Tally::default(), 1);
        while w.step < at && !w.over() { w.step(); }
        let seed = gol2::rng::mix2(w.law.seed, 0xDEA1);
        let say_now = |w: &World, tally: &Tally| say(format!("{{\"dealt\":{deal},\"after\":{},\"readings\":{}}}", w.step - at, json(&measure::all(w, tally, true))));
        if w.over() { return say(format!("{{\"end\":\"dead\",\"step\":{}}}", w.step)); }
        if !deal { say_now(&w, &tally); } else { w.deal_links(seed); say_now(&w, &tally); }
        while w.step < at + steps && !w.over() {
            let c = w.step();
            tally.add(&c, w.live.len());
            if w.step - at == look { say_now(&w, &tally); tally.restart(); look *= 2; }
        }
    }
    say("{\"end\":\"asked\"}".into());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let law = |at: usize| Law::read(args.get(at).map_or("start", |s| s)).unwrap_or_else(|e| fail(e));
    let played = |steps: u64| { let mut w = World::new(law(1)); while w.step < steps && !w.over() { w.step(); } w };
    match args.first().map(String::as_str) {
        Some("run") => run(law(1), amount(&args, 2, 1024), amount(&args, 3, u64::MAX), args.get(4).is_some_and(|x| x == "lives"), None),
        // life watch NUMBER STEPS EVERY
        Some("watch") => run(law(1), amount(&args, 2, 1024), u64::MAX, false, Some(amount(&args, 3, 100).max(1))),
        // life moments NUMBER FROM UNTIL EVERY
        Some("moments") => moments(law(1), amount(&args, 2, 64), amount(&args, 3, 120), amount(&args, 4, 8)),
        // life dealt NUMBER AT STEPS
        Some("dealt") => dealt(law(1), amount(&args, 2, 1024), amount(&args, 3, 1024)),
        Some("name") => say(law(1).number()),
        Some("words") => say(law(1).words()),
        Some("settings") => say(law(1).told()),
        Some("all-settings") => say(number::table()),
        // Worlds by chance, as the button "Random world" draws them: life any LIMITS HOW_MANY LUCK
        Some("any") => for k in 0..amount(&args, 2, 1) { say(Law::usual().any(args.get(1).map_or("", |s| s), gol2::rng::mix2(amount(&args, 3, 1), k)).unwrap_or_else(|e| fail(e)).number()); },
        // All that the page World knows of the settings.
        Some("page") => say(gol2::life::menu::page()),
        Some("examples") => for e in number::EXAMPLES { say(format!("{}\t{}\t{}", e.0, e.1, e.2)); },
        // The numbers of many worlds, one for each line of the standard input.
        Some("names") => for line in std::io::stdin().lock().lines().map_while(Result::ok) { say(Law::read(&line).map_or_else(|why| format!("no world: {why}"), |l| l.number())); },
        // The same with the answers of the large questions and the lines of code behind each number: what the lab writes down of a law.
        Some("facts") => for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            say(Law::read(&line).map_or_else(|why| format!("no world: {why}"), |l| format!("{}\t{}\t{}", l.number(), l.large().join(" "), l.program_lines())));
        },
        Some("state") => say(format!("{:016x}", played(amount(&args, 2, 100)).fingerprint())),
        Some("links") => for (a, b) in played(amount(&args, 2, 1024)).net().edges() { say(format!("{a} {b}")); },
        // The graph of 3DWorldGen that looks most like the world after so many steps, as the page Cousin finds it: life cousin NUMBER STEPS ROUNDS
        Some("cousin") => {
            let mut c = Cousin::new(played(amount(&args, 2, 1024)).net(), 1, None).unwrap_or_else(|e| fail(e));
            for _ in 0..amount(&args, 3, 300) { c.go(); }
            say(c.told());
        }
        // The world as a Python program, and how many lines of code that has.
        Some("program") => { let mut text = law(1).program(); text.truncate(text.trim_end().len()); say(text); }
        Some("lines") => say(law(1).program_lines().to_string()),
        // As the program with `--state` says it: name, tokens, what lies on the ground (if anything ever does), and the names of all neighbours.
        Some("whole") if args.len() < 4 => whole(&played(amount(&args, 2, 100))),
        // The same at many moments of one world, each after a line with its step: life whole NUMBER FROM UNTIL EVERY
        Some("whole") => {
            let (from, until, every) = (amount(&args, 2, 100), amount(&args, 3, 200), amount(&args, 4, 100).max(1));
            let mut w = World::new(law(1));
            while w.step < until && !w.over() {
                w.step();
                if w.step >= from && (w.step - from) % every == 0 { say(format!("step {}", w.step)); whole(&w); }
            }
        }
        // Worlds drawn by chance: from which number on, and how many.
        Some("draw") => { let from = amount(&args, 1, 0); for k in from..from + amount(&args, 2, 1) { say(number::drawn(k).number()); } }
        // What the page Learn says about a world, and the first steps of a small one, picture by picture.
        Some("learn") => say(law(1).learned()),
        Some("film") => say(gol2::life::story::film_json(&law(1), amount(&args, 2, 24))),
        // Tokens, links and age of every agent.
        Some("agents") => for f in measure::facts(&played(amount(&args, 2, 1024))) { say(format!("{} {} {}", f[0], f[1], f[2])); },
        // Milliseconds of each phase, for one step on average, after a world has run in.
        Some("speed") => {
            let steps = amount(&args, 2, 50).max(1);
            let mut w = played(steps);
            let (mut spent, mut done) = ([0.0f64; 10], 0);
            while done < steps && !w.over() {
                let plan = w.begin();
                for (k, phase) in plan { let t = Instant::now(); w.play(k, phase); spent[phase as usize] += t.elapsed().as_secs_f64(); }
                let t = Instant::now();
                w.finish();
                spent[9] += t.elapsed().as_secs_f64();
                done += 1;
            }
            let names = Phase::ALL.iter().map(|p| p.word()).chain(["end"]);
            let parts: Vec<String> = names.zip(spent).filter(|x| x.1 > 0.0).map(|(name, s)| format!("\"{name}\":{:.3}", 1e3 * s / done.max(1) as f64)).collect();
            say(format!("{{\"agents\":{},\"links\":{},\"ms\":{:.3},{}}}", w.live.len(), w.link_count, 1e3 * spent.iter().sum::<f64>() / done.max(1) as f64, parts.join(",")));
        }
        _ => fail("life run | watch | moments | dealt | name | names | facts | words | settings | all-settings | page | any | examples | state | whole | links | cousin | agents | speed | program | lines | draw | learn | film".into()),
    }
}
