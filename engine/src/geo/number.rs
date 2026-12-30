//! One table of all settings of a grown graph. Its number, the words for it and
//! the menus of the page 3DWorldGen are all made from this table.
//!
//! `GP5s2-K4f2-N4096-S1`: a `G`, then questions. A capital letter asks, what
//! stands behind it is the answer, and small letters say more about it. The
//! questions P, K, N and S always stand there. Everything else is left out
//! where it has its usual value or means nothing, so a graph has one number.
//!
//! In words it is `points=fractal,slope=2,links=falls`. Words can stand behind
//! a number too. Later pieces win. A `;` in place of a `,` means a wish: what
//! does not go with it gives way.

use crate::rng::{below, mix2};

/// Values are kept as whole numbers of this many to one, so that 0.3116 is exact.
pub const ONE: i64 = 10_000;

/// A setting and the words it must have one of. No words: it must be more than nothing.
pub struct Need { pub name: &'static str, pub words: &'static [&'static str], pub say: &'static str }

pub struct Setting {
    pub at: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub label: &'static str,
    pub about: &'static str,
    /// The answers: a word, how a menu says it, and what it does. Where there are none, the value is an amount.
    pub words: &'static [(&'static str, &'static str, &'static str)],
    pub usual: f64,
    /// For amounts: the least, the most, and the step of a slider.
    pub range: [f64; 3],
    pub needs: &'static [Need],
}

const fn need(name: &'static str, words: &'static [&'static str], say: &'static str) -> Need { Need { name, words, say } }
const fn ask(at: &'static str, name: &'static str, group: &'static str, label: &'static str, about: &'static str, words: &'static [(&'static str, &'static str, &'static str)], usual: f64, needs: &'static [Need]) -> Setting {
    Setting { at, name, group, label, about, words, usual, range: [0.0, words.len() as f64 - 1.0, 1.0], needs }
}
const fn amount(at: &'static str, name: &'static str, group: &'static str, label: &'static str, about: &'static str, usual: f64, range: [f64; 3], needs: &'static [Need]) -> Setting {
    Setting { at, name, group, label, about, words: &[], usual, range, needs }
}

const PATTERN: &[Need] = &[need("points", &["cubic", "body", "face"], "only for points in a pattern")];
const NOISE: &[Need] = &[need("points", &["smooth", "fractal"], "only for noise")];
const SHAPES: &[Need] = &[need("points", &["fractal", "cascade", "clusters"], "only for shapes of many sizes")];
const FLIGHT: &[Need] = &[need("points", &["flights"], "only for flights")];
const MEAN: &[Need] = &[need("links", &["radius", "radii", "falls"], "the closest are counted out")];
const TWO: &[Need] = &[need("links", &["radii", "closest", "between"], "both ends always agree here")];
const RADII: &[Need] = &[need("links", &["radii"], "only if each point has its own radius")];
const FALLS: &[Need] = &[need("links", &["falls"], "only if the chance falls with distance")];
const BETWEEN: &[Need] = &[need("links", &["between"], "only for the closest A to B")];
const ALL: &[Need] = &[need("pieces", &["all"], "only the largest piece stays anyway")];
const POINTS: &str = "Points";
const LINKS: &str = "Links";
const AFTER: &str = "Afterwards";
const SIZE: &str = "Size";

/// Every setting, in the order of the number. Afterwards is done in the order in which it stands here.
pub static SETTINGS: [Setting; 34] = [
    ask("P", "points", POINTS, "Where are the points?", "The box is filled with points first. The box has no edge: who leaves it on one side comes in on the other.", &[
        ("chance", "Anywhere, by chance", "Every place is as likely as every other one."),
        ("cubic", "Pattern: simple cubes", "Points stand at the corners of cubes, like boxes in a store. Each has 6 closest others."),
        ("body", "Pattern: cubes with a middle", "Corners of cubes, and one more point in the middle of each. Each has 8 closest others."),
        ("face", "Pattern: closest packing", "Corners of cubes, and one more point in the middle of each side, like oranges in a pile. Each has 12 closest others."),
        ("smooth", "Smooth noise", "Dense and empty regions, all about equally large."),
        ("fractal", "Fractal noise", "Dense and empty regions of every size, large ones with small ones inside. No size is special."),
        ("cascade", "Cascade", "The box is cut into halves again and again. Each time chance makes half of the parts poorer and the others richer. Dense places become rare and very dense."),
        ("flights", "Flights with rare long jumps", "A point is one short jump away from the last one, and now and then a very long one (Lévy flights). This makes groups of groups of groups."),
        ("clusters", "A cluster about to fall apart", "Small cubes are open or shut by chance. Points stand only in the largest open piece. At the critical share it is a fractal with holes of every size."),
    ], 0.0, &[]),
    amount("Pa", "jumps", POINTS, "How rare are long jumps?", "The higher, the rarer. Below 2 the points fill the space only as a fractal with about this many dimensions.", 1.5, [0.5, 3.0, 0.1], FLIGHT),
    amount("Pc", "contrast", POINTS, "Contrast", "How much denser the dense regions are than the empty ones.", 1.5, [0.1, 3.0, 0.1], NOISE),
    amount("Pd", "poorer", POINTS, "What the poorer half loses", "At each cut the poorer parts lose this share of their points, and the richer ones win it.", 0.7, [0.05, 0.95, 0.05], &[need("points", &["cascade"], "only for a cascade")]),
    amount("Pj", "shake", POINTS, "Shake", "How far each point is moved from its place by chance. At 1 it may be anywhere in its own small cube.", 0.0, [0.0, 1.0, 0.05], PATTERN),
    amount("Po", "fineness", POINTS, "How fine are the smallest shapes?", "Each step makes the smallest shapes half as large. At 5 there is room for 32 of them side by side.", 5.0, [2.0, 6.0, 1.0], SHAPES),
    amount("Pq", "open", POINTS, "Share of open cubes", "At 0.3116 the open cubes just hang together: the critical point. With fewer there are only small islands, with more a sponge.", 0.3116, [0.2, 0.9, 0.01], &[need("points", &["clusters"], "only for a cluster")]),
    amount("Pr", "flights", POINTS, "Number of flights", "Each flight begins somewhere else.", 8.0, [1.0, 1000.0, 1.0], FLIGHT),
    amount("Ps", "slope", POINTS, "Large or small shapes?", "At 3 shapes of every size are equally strong. At 2 small ones are stronger, as in water at its critical point. Above 3 the large ones win.", 3.0, [0.5, 6.0, 0.1], &[need("points", &["fractal"], "only for fractal noise")]),
    amount("Pw", "bumps", POINTS, "Regions side by side", "How many dense and empty regions fit along one side of the box.", 4.0, [1.0, 32.0, 1.0], &[need("points", &["smooth"], "only for smooth noise")]),

    ask("K", "links", LINKS, "Who is linked?", "The rule that makes links out of places.", &[
        ("radius", "All within a radius", "Every point is linked with every other point inside one radius, the same for all."),
        ("radii", "Each point has its own radius", "Every point draws a radius by chance, and reaches all others inside it."),
        ("closest", "The closest X", "Every point is linked with a fixed number of its closest others."),
        ("between", "The closest A to B", "Every point draws a number between A and B, and is linked with that many of its closest others."),
        ("falls", "By chance, the farther the rarer", "Each possible link is made with a chance that falls with the distance."),
    ], 0.0, &[]),
    amount("Ka", "fewest", LINKS, "Closest: at least (A)", "The least number a point can draw.", 3.0, [0.0, 63.0, 1.0], BETWEEN),
    ask("Kb", "agree", LINKS, "Must both ends agree?", "A point may reach another one that does not reach back.", &[
        ("one", "One is enough", "There is a link if at least one of the two reaches the other."),
        ("both", "Both must", "There is a link only if each reaches the other."),
    ], 0.0, TWO),
    amount("Kc", "chance", LINKS, "Chance of the shortest link", "Below 1 even neighbours are often not linked. Then links must reach farther, so that there are as many as you asked for.", 1.0, [0.01, 1.0, 0.01], FALLS),
    ask("Kf", "fall", LINKS, "How does the chance fall?", "The shape of the curve beside the box.", &[
        ("exponential", "Exponential", "It falls by the same share with every step. Some links are fairly long."),
        ("bell", "Bell curve", "It stays high nearby and then falls quickly. Long links are missing."),
        ("power", "Power law", "It falls slowly. There are links of every length, also right across the box."),
    ], 0.0, FALLS),
    amount("Km", "mean", LINKS, "Links of a point, on average", "The radius, or the reach, is worked out so that this many come out. A link counts at both its ends. In a perfect pattern only some numbers are possible.", 6.0, [0.1, 100.0, 0.1], MEAN),
    amount("Kn", "closest", LINKS, "How many closest (X)", "Each point asks for this many. If one end is enough, a point can end up with more.", 6.0, [1.0, 64.0, 1.0], &[need("links", &["closest"], "only for the closest X")]),
    amount("Kp", "power", LINKS, "Power of the fall", "A link twice as long is this many times halved in chance. Below 3 most links are long, above 6 few are.", 5.0, [0.5, 12.0, 0.1], &[need("links", &["falls"], "only if the chance falls with distance"), need("fall", &["power"], "only for a power law")]),
    amount("Kt", "tail", LINKS, "How rare are hubs?", "The higher, the rarer. Points with twice as many links are 2 to this power times rarer. Between 2 and 3 a few hubs hold much of the graph.", 2.5, [2.05, 6.0, 0.05], &[need("links", &["radii"], "only if each point has its own radius"), need("spread", &["tail"], "only with a few very large ones")]),
    ask("Kv", "spread", LINKS, "How do the radii differ?", "What is drawn by chance: the radius, or the room inside it.", &[
        ("radius", "Every radius as likely", "Evenly between the smallest and the largest radius."),
        ("volume", "Every volume as likely", "Evenly between the smallest and the largest sphere, by the room inside. Large radii come more often."),
        ("tail", "A few very large ones", "Most radii are small and a few are huge. These points become hubs."),
    ], 0.0, RADII),
    amount("Kw", "narrow", LINKS, "Smallest radius, against the largest", "At 0.2 the smallest radius is a fifth of the largest one. The largest is worked out from the number of links.", 0.2, [0.0, 0.95, 0.05], &[need("links", &["radii"], "only if each point has its own radius"), need("spread", &["radius", "volume"], "only where the radii lie between two ends")]),
    amount("Kz", "most", LINKS, "Closest: at most (B)", "The highest number a point can draw.", 9.0, [1.0, 64.0, 1.0], BETWEEN),

    amount("M", "moved", AFTER, "Links moved far away, in percent", "One end of the link stays, the other one goes to any point of the box. A few such links make all ways short.", 0.0, [0.0, 100.0, 1.0], &[]),
    amount("C", "cut", AFTER, "Links cut, in percent", "These links are taken away.", 0.0, [0.0, 99.0, 1.0], &[]),
    ask("Cw", "which", AFTER, "Which links are cut?", "Only if links are cut at all.", &[("chance", "Any, by chance", "Each link is as likely as every other one."), ("longest", "The longest", "The longest links go first.")], 0.0, &[need("cut", &[], "no links are cut")]),
    ask("E", "leaves", AFTER, "Leaves", "A leaf is a point with a single link.", &[("stay", "Stay", "Nothing happens to them."), ("once", "Are taken away once", "Others may become leaves by that, and these stay."), ("until", "Are taken away until none is left", "Whole branches go. What stays are loops, the ways between them, and lone points.")], 0.0, &[]),
    amount("Ep", "plucked", AFTER, "Leaves taken away, in percent", "This share of all leaves goes.", 100.0, [1.0, 100.0, 1.0], &[need("leaves", &["once"], "only if leaves are taken away once")]),
    amount("H", "limit", AFTER, "Most links of a point (0: no limit)", "Short links are served first. A link is left out if one of its ends has no room for it.", 0.0, [0.0, 200.0, 1.0], &[]),
    ask("W", "pieces", AFTER, "Which pieces stay?", "The graph may be in several pieces that are not linked with each other.", &[("all", "All, but for the shares below", "Lone points and small pieces stay, but for the shares you set."), ("largest", "Only the largest one", "Everything that does not hang on it goes.")], 0.0, &[]),
    amount("Wb", "small_pieces", AFTER, "Small pieces taken away, in percent", "Of all pieces with two or more points, but for the largest one.", 0.0, [0.0, 100.0, 1.0], ALL),
    amount("Wo", "lone", AFTER, "Lone points taken away, in percent", "Of all points without any link.", 0.0, [0.0, 100.0, 1.0], ALL),

    amount("N", "number", SIZE, "Number of points", "A pattern takes the number next to this one that fills the box without a gap.", 4096.0, [8.0, 2_000_000.0, 1.0], &[]),
    amount("Nd", "depth", SIZE, "How deep is the box?", "At 1 it is a cube. At 0.1 it is a slab, ten times as wide as it is deep.", 1.0, [0.02, 1.0, 0.01], &[]),
    amount("S", "seed", SIZE, "Seed", "The luck of this graph. Another seed gives another graph by the same rules.", 1.0, [0.0, 4_294_967_295.0, 1.0], &[]),
];

/// These stand in every number.
const ALWAYS: [&str; 4] = ["P", "K", "N", "S"];
/// More links than this no page can draw, and few computers can hold.
const MOST_LINKS: f64 = 20_000_000.0;

fn place(name: &str) -> usize { SETTINGS.iter().position(|s| s.name == name).unwrap_or_else(|| panic!("no setting {name}")) }
fn fixed(v: f64) -> i64 { (v * ONE as f64).round() as i64 }

impl Setting {
    fn question(&self) -> bool { self.at.len() == 1 }
    fn whole(&self) -> bool { self.range[2] >= 1.0 && self.name != "moved" && self.name != "cut" }
    /// The value as it stands in a number.
    fn short(&self, v: i64) -> String { (v as f64 / ONE as f64).to_string() }
    fn long(&self, v: i64) -> String { if self.words.is_empty() { self.short(v) } else { self.words[(v / ONE) as usize].0.into() } }
    /// Reads a word or an amount.
    fn read(&self, text: &str) -> Result<i64, String> {
        if let Some(k) = self.words.iter().position(|w| w.0 == text) { return Ok(k as i64 * ONE); }
        let v = if text.bytes().all(|b| b.is_ascii_digit() || b == b'.') { text.parse::<f64>().ok() } else { None };
        let v = v.ok_or_else(|| self.refuse(text))?;
        let near = fixed(v);
        if v < self.range[0] || v > self.range[1] || (v * ONE as f64 - near as f64).abs() > 1e-6 * v.max(1.0) { return Err(self.refuse(text)); }
        if self.whole() && near % ONE != 0 { return Err(self.refuse(text)); }
        Ok(near)
    }
    fn refuse(&self, text: &str) -> String {
        if !self.words.is_empty() { return format!("“{text}” is no answer to {} ({}). There are: {}", self.at, self.name, self.words.iter().enumerate().map(|(k, w)| format!("{k} {}", w.0)).collect::<Vec<_>>().join(", ")); }
        format!("{} ({}) must be {} from {} to {}, not “{text}”", self.at, self.name, if self.whole() { "a whole number" } else { "a number" }, self.range[0], self.range[1])
    }
}

/// Everything that makes a graph: one value for each setting.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Recipe { v: [i64; SETTINGS.len()] }

impl Default for Recipe {
    fn default() -> Recipe { let mut v = [0; SETTINGS.len()]; for (v, s) in v.iter_mut().zip(&SETTINGS) { *v = fixed(s.usual); } Recipe { v } }
}

impl Recipe {
    pub fn get(&self, name: &str) -> f64 { self.v[place(name)] as f64 / ONE as f64 }
    pub fn count(&self, name: &str) -> usize { (self.v[place(name)] / ONE) as usize }
    pub fn word(&self, name: &str) -> &'static str { let k = place(name); SETTINGS[k].words[(self.v[k] / ONE) as usize].0 }
    pub fn seed(&self) -> u64 { (self.v[place("seed")] / ONE) as u64 }

    /// What keeps a setting from meaning something here.
    fn shut(&self, s: &Setting) -> Option<&'static str> {
        s.needs.iter().find(|n| if n.words.is_empty() { self.v[place(n.name)] == 0 } else { !n.words.contains(&self.word(n.name)) }).map(|n| n.say)
    }

    /// What means nothing goes back to its usual value, and what says the same as something simpler becomes that.
    fn plain(mut self) -> Recipe {
        if self.word("pieces") == "all" && self.count("lone") == 100 && self.count("small_pieces") == 100 { self.v[place("pieces")] = ONE; }
        for (k, s) in SETTINGS.iter().enumerate() { if self.shut(s).is_some() { self.v[k] = fixed(s.usual); } }
        self
    }

    fn wrong(&self) -> Option<String> {
        if self.word("links") == "between" && self.count("fewest") >= self.count("most") { return Some("the closest A to B: A (Ka) must be smaller than B (Kz)".into()); }
        let each = match self.word("links") { "closest" => self.get("closest"), "between" => self.get("most"), _ => self.get("mean") / 2.0 };
        if each * self.get("number") > MOST_LINKS { return Some(format!("that would be up to {} links, and at most {MOST_LINKS} fit. Take fewer points or fewer links", (each * self.get("number")).round())); }
        None
    }

    /// Reads a number, words, or a number with words behind it.
    pub fn parse(text: &str) -> Result<Recipe, String> {
        let mut r = Recipe::default();
        let text = text.trim();
        if text.is_empty() { return Err("nothing is written here. A graph is a number like GP0-K0-N4096-S1".into()); }
        let mut wish = false;
        let mut from = 0;
        let ends = text.char_indices().filter(|(_, c)| matches!(c, ',' | ';' | ' ')).map(|(k, c)| (k, c == ';')).chain([(text.len(), false)]).collect::<Vec<_>>();
        for (end, next) in ends {
            let piece = &text[from..end];
            from = end + 1;
            if let Some((name, value)) = piece.split_once('=') {
                let k = SETTINGS.iter().position(|s| s.name == name || s.at == name).ok_or_else(|| format!("there is no setting “{name}”"))?;
                let value = SETTINGS[k].read(value)?;
                r.v[k] = value;
                if wish { r.give_way(k); }
            } else if !piece.is_empty() { r.read_number(piece)?; }
            wish = next;
        }
        let r = r.plain();
        match r.wrong() { Some(why) => Err(why), None => Ok(r) }
    }

    /// A wish for A or B moves the other one along.
    fn give_way(&mut self, k: usize) {
        let (a, b) = (place("fewest"), place("most"));
        if self.v[a] >= self.v[b] { if k == a { self.v[b] = self.v[a] + ONE; } else if k == b { self.v[a] = self.v[b] - ONE; } }
    }

    fn read_number(&mut self, text: &str) -> Result<(), String> {
        let rest = text.strip_prefix('G').ok_or_else(|| format!("the number of a graph begins with G, and “{text}” does not"))?;
        let (mut capital, mut at) = (' ', 0);
        let c = rest.as_bytes();
        while at < c.len() {
            let letter = c[at] as char;
            if letter == '-' { at += 1; continue; }
            if !letter.is_ascii_alphabetic() { return Err(format!("a letter is missing before “{}”", &rest[rest.char_indices().map(|x| x.0).filter(|&x| x <= at).last().unwrap_or(0)..])); }
            at += 1;
            let from = at;
            while at < c.len() && (c[at].is_ascii_digit() || c[at] == b'.') { at += 1; }
            if letter.is_ascii_uppercase() { capital = letter; }
            let name = if letter.is_ascii_uppercase() { letter.to_string() } else { format!("{capital}{letter}") };
            let k = SETTINGS.iter().position(|s| s.at == name).ok_or_else(|| if capital == ' ' { format!("“{letter}” needs a capital letter before it") } else { format!("there is no setting {name}") })?;
            if from == at { return Err(format!("{name} ({}) has no value", SETTINGS[k].name)); }
            self.v[k] = SETTINGS[k].read(&rest[from..at])?;
        }
        Ok(())
    }

    fn stands(&self, k: usize) -> bool { let s = &SETTINGS[k]; ALWAYS.contains(&s.at) || self.v[k] != fixed(s.usual) }

    /// The number of this graph.
    pub fn text(&self) -> String { self.write(&|_| true) }
    /// The part of the number that says where the points are. Graphs that share it share their points.
    pub fn ground(&self) -> String { self.write(&|s| s.group == POINTS || s.group == SIZE) }
    fn write(&self, wanted: &dyn Fn(&Setting) -> bool) -> String {
        let mut out = String::from("G");
        for (k, s) in SETTINGS.iter().enumerate() {
            // A question stands in front of its details, also if it has its usual answer itself.
            let asked = self.stands(k) || s.question() && SETTINGS.iter().enumerate().any(|(j, d)| d.at.starts_with(s.at) && self.stands(j));
            if !asked || !wanted(s) { continue; }
            if s.question() && out.len() > 1 { out.push('-'); }
            out += &s.at[s.at.len() - 1..];
            out += &s.short(self.v[k]);
        }
        out
    }

    /// The same in words.
    pub fn words(&self) -> String { SETTINGS.iter().enumerate().filter(|(k, _)| self.stands(*k)).map(|(k, s)| format!("{}={}", s.name, s.long(self.v[k]))).collect::<Vec<_>>().join(",") }

    /// Every setting with its value, whether it is unusual, how it stands in the number, and why it means nothing here if so, as JSON.
    pub fn told(&self) -> String {
        format!("{{{}}}", SETTINGS.iter().enumerate().map(|(k, s)| format!("\"{}\":[{:?},{},\"{}{}\",{:?}]", s.name, s.long(self.v[k]), self.v[k] != fixed(s.usual), s.at, s.short(self.v[k]), self.shut(s).unwrap_or(""))).collect::<Vec<_>>().join(","))
    }

    // For whoever searches among the settings: they go by their place in the table there.

    pub fn value(&self, k: usize) -> f64 { self.v[k] as f64 / ONE as f64 }
    /// Does this setting mean something beside the others?
    pub fn matters(&self, k: usize) -> bool { self.shut(&SETTINGS[k]).is_none() }
    pub fn unusual(&self, k: usize) -> bool { self.v[k] != fixed(SETTINGS[k].usual) }
    /// The same with other values, brought to the nearest allowed ones: amounts to a tenth of a slider's step. None if that makes no graph.
    pub fn with(&self, changes: &[(usize, f64)]) -> Option<Recipe> {
        let mut r = self.clone();
        for &(k, v) in changes {
            let s = &SETTINGS[k];
            let step = if s.whole() || !s.words.is_empty() { 1.0 } else { s.range[2] / 10.0 };
            r.v[k] = fixed(((v / step).round() * step).clamp(s.range[0], s.range[1]));
            r.give_way(k);
        }
        let r = r.plain();
        if r.wrong().is_none() { Some(r) } else { None }
    }

    /// Other rules by chance, with as many points. `wide` takes any allowed value, else they stay near the usual ones and little is done afterwards.
    pub fn any(&self, luck: u64, wide: bool) -> Recipe {
        for turn in 0.. {
            let mut r = self.clone();
            for (k, s) in SETTINGS.iter().enumerate() {
                let h = |q: u64| mix2(mix2(luck, turn), k as u64 * 8 + q);
                let u = below(h(0), 1 << 20) as f64 / (1 << 20) as f64;
                if s.name == "number" { continue; }
                if s.name == "seed" { r.v[k] = (1 + below(h(1), 999_999)) as i64 * ONE; continue; }
                let calm = !wide && below(h(2), 4) > 0;
                r.v[k] = if !s.words.is_empty() { if calm && s.group == AFTER { fixed(s.usual) } else { below(h(3), s.words.len() as u32) as i64 * ONE } } else {
                    let [low, high, step] = s.range;
                    let v = if wide { low + (high - low) * u } else if calm && (s.group == AFTER || s.group == SIZE || below(h(4), 2) == 0) { s.usual } else if s.group == AFTER { (high * 0.4).min(40.0) * u } else if s.group == SIZE { 0.1 + 0.5 * u } else { s.usual * (0.5 + 1.2 * u) };
                    if v == s.usual { fixed(v) } else { fixed(((v / step).round() * step).clamp(low, high)) }
                };
            }
            let (a, b) = (place("fewest"), place("most"));
            if r.v[a] >= r.v[b] { r.v[b] = r.v[a] + ONE; }
            let r = r.plain();
            if r.wrong().is_none() { return r; }
        }
        unreachable!()
    }
}

/// The whole table as JSON, for the page and for the lab.
pub fn table() -> String {
    format!("[{}]", SETTINGS.iter().map(|s| format!("{{\"at\":{:?},\"name\":{:?},\"group\":{:?},\"label\":{:?},\"about\":{:?},\"words\":[{}],\"usual\":{:?},\"range\":[{},{},{}],\"needs\":[{}]}}",
        s.at, s.name, s.group, s.label, s.about, s.words.iter().map(|w| format!("[{:?},{:?},{:?}]", w.0, w.1, w.2)).collect::<Vec<_>>().join(","), s.long(fixed(s.usual)), s.range[0], s.range[1], s.range[2],
        s.needs.iter().map(|n| format!("[{:?},{:?},{:?}]", n.name, n.words, n.say)).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(","))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn name(text: &str) -> String { Recipe::parse(text).unwrap_or_else(|e| panic!("{text}: {e}")).text() }

    #[test]
    fn one_graph_has_one_number() {
        for (from, to) in [
            ("G", "GP0-K0-N4096-S1"), ("GS7N100K2n4P5s2", "GP5s2-K2n4-N100-S7"), ("GP0c2w3s1-K0n9p2-N64", "GP0-K0-N64-S1"), ("GP5s3c1.5", "GP5-K0-N4096-S1"), ("GK0m8-K0m5.5", "GP0-K0m5.5-N4096-S1"),
            ("points=fractal,slope=2,links=falls,fall=power", "GP5s2-K4f2-N4096-S1"), ("GP1-S5,seed=6,shake=0.25", "GP1j0.25-K0-N4096-S6"), ("GC0w1", "GP0-K0-N4096-S1"), ("GC10w1", "GP0-K0-C10w1-N4096-S1"),
            ("GW0o100b100", "GP0-K0-W1-N4096-S1"), ("GW1o50", "GP0-K0-W1-N4096-S1"), ("GW0o50", "GP0-K0-W0o50-N4096-S1"), ("GK3;most=2", "GP0-K3a1z2-N4096-S1"), ("GK3;fewest=9", "GP0-K3a9z10-N4096-S1"),
            ("GP8q0.3116", "GP8-K0-N4096-S1"), ("GP8q0.35,Nd=0.5", "GP8q0.35-K0-N4096d0.5-S1"), ("GE0p40-E1", "GP0-K0-E1p40-N4096-S1"), ("GK1v2w0.5t3", "GP0-K1t3v2-N4096-S1"),
        ] { assert_eq!(name(from), to, "{from}"); assert_eq!(name(to), to); assert_eq!(name(&Recipe::parse(to).unwrap().words()), to); }
    }

    #[test]
    fn what_makes_no_graph_is_refused() {
        for text in ["", "P0", "C3D2F1P2", "GP9", "GP", "GP0-Q1", "Gx1", "G5", "GN4", "GN4096.5", "GK2n0", "GK3a9z3", "GPw1000", "GN2000000-K0m100", "Gé", "GPé", "GN1e3", "points=round", "colour=red", "GKm0.00001", "GC100", "GP0--é"] {
            assert!(Recipe::parse(text).is_err(), "{text} is {}", Recipe::parse(text).unwrap().text());
        }
    }

    /// Letters are their own, details follow their question in the order of the alphabet, usual values are allowed ones, and needs name real answers.
    #[test]
    fn the_table_is_in_order() {
        let mut seen = std::collections::HashSet::new();
        for s in &SETTINGS {
            assert!(seen.insert(s.at) && seen.insert(s.name), "{}", s.name);
            assert_eq!(s.read(&s.long(fixed(s.usual))), Ok(fixed(s.usual)), "{}", s.name);
            for n in s.needs { for w in n.words { assert!(SETTINGS[place(n.name)].words.iter().any(|x| x.0 == *w), "{} needs {w}", s.name); } }
        }
        for (a, b) in SETTINGS.iter().zip(&SETTINGS[1..]) { assert!(b.question() || a.at[..1] == b.at[..1] && a.at < b.at, "{} before {}", a.name, b.name); }
    }

    #[test]
    fn any_rules_have_a_number() {
        for luck in 0..5000 {
            let r = Recipe::default().any(luck, luck % 2 == 0);
            assert_eq!(Recipe::parse(&r.text()).as_ref(), Ok(&r), "{}", r.text());
            assert_eq!(Recipe::parse(&r.words()).as_ref(), Ok(&r), "{}", r.words());
        }
    }
}
