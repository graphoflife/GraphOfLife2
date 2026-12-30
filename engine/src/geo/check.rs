//! Whether grown graphs are what they claim to be.
use super::{links::{links, Rule}, tree::Tree, *};
use crate::rng::mix2;

fn grow(text: &str) -> Grown { Grown::new(Recipe::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"))) }
fn fact(g: &Grown, name: &str) -> f64 { g.facts.iter().find(|f| f.0 == name).unwrap_or_else(|| panic!("no {name}")).1 }
fn near(a: f64, b: f64, share: f64, what: &str) { assert!((a / b - 1.0).abs() < share, "{what}: {a}, not {b}"); }
const PLACES: [&str; 9] = ["P0", "P1j0.5", "P2j0.3", "P3j1", "P4", "P5", "P6", "P7", "P8"];

/// Where points are spread evenly, one can work out how far links must reach for so many of them.
#[test]
fn the_reach_is_the_one_of_theory() {
    let n = 30_000.0;
    for m in [3.0, 6.0, 25.0] {
        let g = grow(&format!("GP0-K0m{m}-N{n}"));
        near(fact(&g, "links_per_node"), m, 0.025, "links in a radius");
        near(fact(&g, "radius"), equal_radius(m, n, 1.0), 0.015, "the radius");
        // The integral of the chance over all of space, with a reach of 1.
        for (rule, room) in [("K4", 8.0 * PI), ("K4f1", PI.powf(1.5)), ("K4f2p6", 4.0 * PI * (1.0 / 3.0 + 1.0 / 3.0)), ("K4c0.2f1", 0.2 * PI.powf(1.5))] {
            let g = grow(&format!("GP0-{rule}m{m}-N{n}"));
            near(fact(&g, "links_per_node"), m, 0.03, rule);
            near(fact(&g, "reach"), (m / n / room).cbrt(), 0.02, rule);
        }
        // Evenly between w and 1, the larger of two radii: the mean of its cube.
        let g = grow(&format!("GP0-K1w0m{m}-N{n}"));
        near(fact(&g, "largest_radius"), (m / n / (4.0 / 3.0 * PI * 2.0 / 5.0)).cbrt(), 0.02, "the largest radius");
        near(fact(&g, "links_per_node"), m, 0.05, "radii");
    }
    for place in ["P4", "P5", "P6", "P7", "P8", "P5c3"] { for rule in ["K0", "K1", "K1v1b1", "K1v2", "K4", "K4f1c0.1", "K4f2p2"] {
        let g = grow(&format!("G{place}-{rule}-N20000"));
        near(fact(&g, "links_per_node"), 6.0, 0.08, &g.recipe.text());
    } }
    // In a slab the ball is cut off above and below.
    let g = grow("GP0-K0m30-N20000d0.03");
    near(fact(&g, "radius"), fact(&g, "equal_radius"), 0.02, "in a slab");
}

/// A pattern has the neighbours it is known for, and no radius lies among points that are equally far away.
#[test]
fn patterns_are_patterns() {
    for (text, links) in [("GP1-K0m6", 6), ("GP1-K0m5", 6), ("GP1-K0m1", 6), ("GP1-K0m11", 6), ("GP1-K0m13", 18), ("GP2-K0m8", 8), ("GP2-K0m13", 14), ("GP3-K0m12", 12), ("GP3-K0m17", 18), ("GP1-K0-N1000", 6), ("GP1-K0-N900d0.3", 6), ("GP1-K2n6", 6), ("GP3-K2n12", 12)] {
        let g = grow(text);
        assert!((0..g.net.len() as u32).all(|i| g.net.degree(i) == links), "{text}: {}", fact(&g, "links_per_node"));
    }
    assert_eq!(grow("GP1-N4100").left.len(), 4096);
    assert_eq!(grow("GP3-N32").left.len(), 32);
    // Which of the closest come first must be chance, not a direction.
    let g = grow("GP1-K2n1-N8000");
    let ways = g.net.edges().iter().fold([0; 3], |mut w, &(a, b)| { let (a, b) = (g.spot(a), g.spot(b)); let far = [0, 1, 2].map(|k| (a[k].wrapping_sub(b[k]) as i32).unsigned_abs()); w[(0..3).max_by_key(|&k| far[k]).unwrap()] += 1; w });
    for w in ways { near(w as f64, g.net.links() as f64 / 3.0, 0.08, "one direction"); }
}

/// The quick way against asking every pair. Where the rule leaves nothing to chance, link by link.
#[test]
fn the_quick_way_finds_the_links_of_the_slow_one() {
    for place in PLACES { for size in ["N300", "N250d0.2", "N60d0.02"] { for rule in ["K0m9", "K0m0.5", "K1m7", "K1v1b1", "K1v2t2.1", "K1v2b1", "K2n5", "K2n5b1", "K3a0z4", "K3b1"] {
        let r = Recipe::parse(&format!("G{place}-{rule}-{size}")).unwrap();
        let g = Ground::new(&r);
        let (t, n) = (&g.tree, g.tree.len());
        let made = links(&r, t, &g.around);
        let d = |i: usize, j: usize| t.between(t.spots[i], t.spots[j]);
        let both = r.word("agree") == "both";
        let mut want = vec![];
        for i in 0..n { for j in i + 1..n {
            let reaches = |a: usize, b: usize| if r.word("links") == "radius" { d(a, b) < made.reach * made.reach } else { d(a, b).sqrt() as f32 <= made.own[a] };
            let (a, b) = (reaches(i, j), reaches(j, i));
            if if both { a && b } else { a || b } { want.push((i as u32, j as u32)); }
        } }
        let mut got = made.links.clone();
        got.sort_unstable();
        assert_eq!(got, want, "{}", r.text());
    } } }
}

/// Where chance decides, the lengths of the links over many seeds.
#[test]
fn the_quick_way_has_the_chances_of_the_slow_one() {
    for place in ["P0", "P5c2", "P1", "P7"] { for size in ["N200", "N150d0.1"] { for rule in ["K4", "K4f1", "K4f2p2m3", "K4f2p6c0.3", "K4c0.02", "K4f1c0.1m1", "K4m40"] {
        let r = Recipe::parse(&format!("G{place}-{rule}-{size}")).unwrap();
        let g = Ground::new(&r);
        let t: &Tree = &g.tree;
        let way = Rule::of(&r, t.len()).unwrap();
        let (mut got, mut want, mut spread) = ([0.0; 12], [0.0; 12], [0.0; 12]);
        let bar = |d: f64| ((d * 14.0) as usize).min(11);
        const SEEDS: u64 = 400;
        let mut reach = 0.0;
        for seed in 0..SEEDS {
            // The points stay, and only the luck of the links changes.
            let made = links(&Recipe::parse(&format!("{};seed={seed}", r.text())).unwrap(), t, &g.around);
            reach = made.reach;
            let mut seen = std::collections::HashSet::new();
            for (a, b) in made.links { assert!(a < b && seen.insert((a, b)), "a link twice"); got[bar(t.between(t.spots[a as usize], t.spots[b as usize]).sqrt())] += 1.0; }
        }
        for i in 0..t.len() { for j in 0..i { let d = t.between(t.spots[i], t.spots[j]).sqrt(); let p = way.chance(d / reach); want[bar(d)] += p * SEEDS as f64; spread[bar(d)] += p * (1.0 - p) * SEEDS as f64; } }
        for k in 0..12 { assert!((got[k] - want[k]).abs() < 4.7 * spread[k].sqrt() + 1.0, "{}: {} links of length {k}, not {}", r.text(), got[k], want[k]); }
        // With so low a chance and so few points there cannot be as many links as wished.
        if r.get("chance") * t.len() as f64 > 2.0 * r.get("mean") { near(want.iter().sum::<f64>() * 2.0 / SEEDS as f64 / t.len() as f64, r.get("mean"), 0.06, &r.text()); }
    } } }
}

/// No place of the box is special: neither the edge nor the middle. Points and links there are as many as elsewhere.
#[test]
fn nobody_sees_the_edge() {
    for place in ["P0", "P1j0.2", "P3", "P4", "P5", "P5s1", "P6", "P7", "P7r1", "P8"] { for rule in ["K0", "K2n4", "K4f2"] {
        let (mut points, mut crossing) = (vec![], vec![]);
        // Between two layers of a pattern there is no point anywhere, so there only planes a whole number of layers away are compared.
        let layers = match place { "P1j0.2" => 8u64, "P3" => 5, _ => 0 };
        for seed in 0..60u64 {
            let g = grow(&format!("G{place}-{rule}-N512-S{seed}"));
            for k in 0..3 {
                if layers == 0 { points.push((0..512.min(g.left.len()) as u32).filter(|&i| g.spot(i)[k].wrapping_add(1 << 28) < 1 << 29).count() as f64 / g.left.len() as f64 - 0.125); }
                // Links that go through the plane at the edge, less those through another plane.
                let through = |at: u32| g.net.edges().iter().filter(|&&(a, b)| { let d = |i| g.spot(i)[k].wrapping_sub(at) as i32; let (x, y) = (d(a) as i64, d(b) as i64); (x < 0) != (y < 0) && (x - y).abs() < 1 << 31 }).count() as f64;
                crossing.push(through(0) - through(if layers > 0 { (((1 + seed % (layers - 1)) << 32) / layers) as u32 } else { 1_500_000_000 + seed as u32 * 7_000_000 }));
            }
        }
        for (what, v) in [("points", points), ("links", crossing)] {
            if v.is_empty() { continue; }
            let n = v.len() as f64;
            let mean = v.iter().sum::<f64>() / n;
            let wide = (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n / n).sqrt();
            assert!(mean.abs() < 4.2 * wide + 2e-3, "{place} {rule}: {what} at the edge differ by {mean}, and {wide} is chance");
        }
    } }
}

#[test]
fn noise_goes_around() {
    for text in ["GP4", "GP4w1", "GP5", "GP5o6", "GP4w7-N9d0.3"] {
        let r = Recipe::parse(text).unwrap();
        let map = points::density(&r, r.get("depth")).unwrap();
        // The jump across the edge, against jumps as wide elsewhere.
        for k in 0..3 {
            let jump = |at: f64| (0..900).map(|i| { let mut p = [(i % 30) as f64 / 30.0, (i / 30) as f64 / 30.0, (i % 17) as f64 / 17.0]; p[k] = at; let a = map.read(p); p[k] = (at + 0.999).fract(); (a.ln() - map.read(p).ln()).abs() }).sum::<f64>();
            let usual = (1..40).map(|i| jump(i as f64 / 40.0)).sum::<f64>() / 39.0;
            assert!(jump(0.0) < 2.5 * usual + 1e-9, "{text}: {} at the edge, {usual} elsewhere", jump(0.0));
        }
        let mean = (0..64_000).map(|i| map.read([(i % 40) as f64 / 40.0, (i / 40 % 40) as f64 / 40.0, (i / 1600) as f64 / 40.0])).sum::<f64>() / 64_000.0;
        near(mean, 1.0, 0.1, "the mean density");
    }
}

/// Points follow the map: in the denser half of the box there are as many as the map says.
#[test]
fn points_stand_where_it_is_dense() {
    for text in ["GP4", "GP5", "GP6", "GP8", "GP5-N4096d0.2"] {
        let g = grow(&format!("{text};number=60000"));
        let n = 32;
        let (mut want, mut got) = (vec![0.0; n * n], vec![0.0; n * n]);
        for z in 0..64 { for (w, v) in want.iter_mut().zip(g.slice((z as f64 + 0.5) / 64.0, n * 4).unwrap().chunks(n * 4).collect::<Vec<_>>().chunks(4).flat_map(|rows| (0..n).map(|x| rows.iter().map(|r| r[4 * x..4 * x + 4].iter().sum::<f32>()).sum::<f32>()).collect::<Vec<_>>())) { *w += v as f64 / 16.0 / 64.0 * 60_000.0 / (n * n) as f64; } }
        for i in 0..60_000 { let p = g.place(i); got[(p[0] * n as f32) as usize % n + n * ((p[1] * n as f32) as usize % n)] += 1.0; }
        let off = want.iter().zip(&got).map(|(w, g)| (w - g) * (w - g) / (w + 1.0)).sum::<f64>() / (n * n) as f64;
        assert!(off < 1.35, "{text}: off by {off}, where 1 is chance");
    }
}

/// Averages over cubes of the fractal map: their spread falls with the size of the cubes by the power that the slope asks for.
#[test]
fn fractal_noise_has_its_slope() {
    for (slope, power) in [(1.5, 1.5), (2.0, 1.0), (2.5, 0.5)] {
        let mut spread = [0.0; 3];
        for seed in 0..12 {
            let map = points::density(&Recipe::parse(&format!("GP5s{slope}o6c0.1-S{seed}")).unwrap(), 1.0).unwrap();
            for (k, side) in [4usize, 8, 16].into_iter().enumerate() {
                let many = 128 / side;
                let mut sum = vec![0.0; many * many * many];
                for (i, v) in map.at.iter().enumerate() { sum[i % 128 / side + many * (i / 128 % 128 / side + many * (i / 16384 / side))] += (*v as f64).ln(); }
                let mean = sum.iter().sum::<f64>() / sum.len() as f64;
                spread[k] += sum.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / sum.len() as f64 / (side as f64).powi(6);
            }
        }
        let got = (spread[0] / spread[2]).log2() / 2.0;
        assert!((got - power).abs() < 0.3, "slope {slope}: {got}, not {power}");
    }
}

/// Points with twice as many links are rarer by the power that was asked for.
#[test]
fn hubs_are_as_rare_as_asked() {
    for tail in [2.3, 3.0] {
        let g = grow(&format!("GP0-K1v2t{tail}m10-N200000"));
        let more = |k: usize| (0..200_000).filter(|&i| g.net.degree(i) >= k).count() as f64;
        let got = (more(60) / more(480)).log2() / 3.0;
        assert!((got - (tail - 1.0)).abs() < 0.2, "tail {tail}: {}", got + 1.0);
    }
}

#[test]
fn afterwards_does_what_it_says() {
    let base = "GP5-K0m4-N3000";
    let plain = grow(base);
    let links = plain.net.links() as f64;
    near(grow(&format!("{base}-C30")).net.links() as f64, links * 0.7, 1e-3, "cut");
    let (cut, long) = (grow(&format!("{base}-C30")), grow(&format!("{base}-C30w1")));
    assert!(fact(&long, "longest") < 0.95 * fact(&cut, "longest") && long.net.links() == cut.net.links());
    let moved = grow(&format!("{base}-M50"));
    assert_eq!(moved.net.links(), plain.net.links());
    let old: std::collections::HashSet<_> = plain.net.edges().into_iter().collect();
    near(moved.net.edges().iter().filter(|e| !old.contains(e)).count() as f64, links / 2.0, 0.01, "moved");
    let degree = |g: &Grown, k: usize| (0..g.net.len() as u32).filter(|&i| g.net.degree(i) == k).count();
    let leaves = degree(&plain, 1);
    assert_eq!(grow(&format!("{base}-E1")).left.len(), plain.left.len() - leaves);
    assert_eq!(grow(&format!("{base}-E1p40")).left.len(), plain.left.len() - (leaves as f64 * 0.4 + 0.5) as usize);
    assert_eq!(degree(&grow(&format!("{base}-E2")), 1), 0);
    let limited = grow(&format!("{base}-H3"));
    assert!(fact(&plain, "most_links") > 9.0 && fact(&limited, "most_links") == 3.0);
    let lone = degree(&plain, 0);
    assert_eq!(degree(&grow(&format!("{base}-W0o100")), 0), 0);
    assert_eq!(degree(&grow(&format!("{base}-W0o50")), 0), lone - (lone as f64 / 2.0 + 0.5) as usize);
    let (few, one) = (grow(&format!("{base}-W0b100")), grow(&format!("{base}-W1")));
    assert_eq!((fact(&few, "pieces"), fact(&one, "pieces")), (lone as f64 + 1.0, 1.0));
    assert_eq!(one.left.len(), pieces(&plain.net).iter().map(|p| p.len()).max().unwrap());
}

#[test]
fn loops_are_found() {
    let net = |n, e: &[(u32, u32)]| Net::from_edges(n, e);
    assert_eq!(in_loops(&net(4, &[(0, 1), (1, 2), (2, 3)])), 0.0);
    assert_eq!(in_loops(&net(5, &[(0, 1), (1, 2), (0, 2), (2, 3), (3, 4)])), 0.6);
    for seed in 0..60u64 {
        let edges: Vec<(u32, u32)> = (0..14u32).flat_map(|a| (0..a).map(move |b| (b, a))).filter(|&(a, b)| mix2(seed, both_ends(a, b)) % 7 == 0).collect();
        if edges.is_empty() { continue; }
        let whole = pieces(&net(14, &edges)).len();
        let inside = (0..edges.len()).filter(|&k| { let mut e = edges.clone(); e.remove(k); pieces(&net(14, &e)).len() == whole }).count();
        assert!((in_loops(&net(14, &edges)) - inside as f64 / edges.len() as f64).abs() < 1e-12);
    }
}

/// The same number gives the same graph, also when the points of the last one are used again.
#[test]
fn a_graph_is_its_number() {
    let mut last = None;
    for text in ["GP5-K0", "GP5-K4f2-M10", "GP5-K2", "GP5-K2-S2", "GP5c2-K2-S2", "GP1-K1v2-W1", "GP1-K3-E2", "GP7-K0", "GP7-K0-N4096d0.5"] {
        let fresh = grow(text);
        let again = Grown::again(Recipe::parse(text).unwrap(), last.take());
        assert_eq!(fresh.told(), again.told(), "{text}");
        assert_eq!(grow(&fresh.recipe.text()).fingerprint(), fresh.fingerprint());
        last = Some(again);
    }
}

/// Every setting changes the graph, and every answer to every question another way.
#[test]
fn every_setting_does_something() {
    let ground = |s: &Setting| match s.name {
        "contrast" | "bumps" => "GP4", "poorer" => "GP6", "shake" => "GP1", "fineness" | "slope" => "GP5", "open" => "GP8", "jumps" | "flights" => "GP7",
        "fewest" | "most" => "GK3", "agree" | "closest" => "GK2", "chance" | "fall" => "GK4", "power" => "GK4f2", "spread" | "narrow" => "GK1", "tail" => "GK1v2", "which" => "GC20", "plucked" => "GE1", _ => "G",
    };
    for s in &SETTINGS {
        // Two points of three have neighbours at all: so there are leaves, lone points and small pieces.
        let thin = if s.group == "Afterwards" { "K0m2" } else { "" };
        let mut seen = std::collections::HashSet::new();
        let values: Vec<String> = if s.words.is_empty() { [0.13, 0.4, 0.8].map(|u| { let [low, high, step] = s.range; let high = match s.name { "number" => 3000.0, "seed" => 50.0, "limit" => 6.0, "flights" => 60.0, _ => high }; format!("{}", (((low + (high - low) * u) / step).round() * step * 1e4).round() / 1e4) }).into() } else { s.words.iter().map(|w| w.0.into()).collect() };
        for v in &values {
            let r = Recipe::parse(&format!("{}{thin};number=600;{}={v}", ground(s), s.name)).unwrap_or_else(|e| panic!("{} {v}: {e}", s.name));
            assert!(seen.insert(Grown::new(r).fingerprint()), "{} = {v} changes nothing", s.name);
        }
    }
}

/// Any rules whatever, also absurd ones, make some graph, and the page can show it.
#[test]
fn any_rules_make_a_graph() {
    for luck in 0..3000u64 {
        let base = Recipe::parse(&format!("GN{}", 8 + mix2(luck, 1) % if luck % 50 == 0 { 9000 } else { 500 })).unwrap();
        let g = Grown::new(base.any(luck, luck % 3 != 0));
        let r = &g.recipe;
        assert!(g.net.len() == g.left.len() && g.own.len() % g.left.len().max(1) == 0, "{}", r.text());
        let mut seen = std::collections::HashSet::new();
        for (a, b) in g.net.edges() { assert!(a < b && seen.insert((a, b)), "{}", r.text()); }
        assert_eq!(seen.len(), g.net.links(), "{}", r.text());
        if r.count("limit") > 0 { assert!(fact(&g, "most_links") <= r.count("limit") as f64); }
        assert!(g.facts.iter().all(|f| f.1.is_finite()) && g.rule.iter().chain(&g.came).all(|v| v.is_finite()) && !g.told().contains("NaN"), "{}: {}", r.text(), g.told());
        for i in 0..g.left.len() as u32 { let p = g.place(i); assert!(p[0] <= 1.0 && p[1] <= 1.0 && p[2] as f64 <= g.ground.tree.depth * 1.0001); }
        if luck % 10 == 0 { assert_eq!(g.crowds().len(), g.left.len()); if let Some(s) = g.slice(0.4, 20) { assert!(s.iter().all(|v| v.is_finite() && *v >= 0.0)); } }
    }
}
