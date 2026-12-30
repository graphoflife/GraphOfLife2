//! The cousin of a network: the settings of the graph generator (`geo`) whose
//! graphs look most like it. How much two networks look alike is the distance
//! `apart` in `shape.rs`.
//!
//! The search goes in rounds and may be stopped after any of them. In a round
//! about one graph is grown and compared:
//!
//! - It begins with those graphs of a library made beforehand that are nearest.
//! - Then it changes good rules: a little or a lot, one answer or a few amounts,
//!   or by a **forecast**: from all graphs tried so far it learns how each amount
//!   moves each number of the shape, and goes where these together lead nearest.
//! - Every try is grown with the same seed, so that rules are compared and not
//!   luck. Only what then looks better than the best is grown with two more
//!   seeds, and the mean of the three decides. So the best never gets worse.
//! - For a large network the tries are small copies. A small graph has another
//!   shape than a large one by the same rules. How much so is learnt from the
//!   checks, which always have the full size.
//! - Of two rules that are as good the simpler one is taken: every unusual
//!   setting must earn its place. This also keeps cousins of similar networks
//!   similar. A search can start from the cousin of another network.
//!
//! No clock and no shared chance is used: the same seed gives the same cousin
//! after as many rounds, also in the browser.

pub mod library;

use crate::{geo::{plain::{exp, unit}, Grown, Recipe, SETTINGS}, rng::{below, ln, mix2}, shape::{apart, json, names, place, quick}, structure::{Net, Reading}};
use library::Known;
use std::collections::HashSet;

/// Networks up to this size are searched at full size, larger ones by copies of `COPY` nodes.
const WHOLE: usize = 6000;
const COPY: f64 = 4096.0;
/// A generator may place this many times more points than are left at the end.
const WASTE: f64 = 12.0;
/// So many graphs of the library are tried before anything is changed, and at most two that answer all questions alike.
const START: usize = 16;
/// What an unusual setting must win. Two seeds of the same rules lie about 0.02 apart.
const PRICE: f64 = 0.0007;
/// Fewer nodes than this have no shape to speak of.
pub const FEWEST: usize = 16;

pub fn at(name: &str) -> usize { SETTINGS.iter().position(|s| s.name == name).unwrap() }

/// The rules alone: size and seed as usual.
fn plain_rules(r: &Recipe) -> Recipe { r.with(&[(at("number"), 4096.0), (at("seed"), 1.0)]).unwrap_or_else(|| r.clone()) }

/// Grows a graph by these rules that has about so many nodes when all is done. `share` is a guess how many of the points are left.
/// Gives the recipe, the true share and the graph.
fn grow(rules: &Recipe, nodes: f64, share: f64, seed: u64) -> Option<(Recipe, f64, Net)> {
    let mut share = share;
    let mut best: Option<(f64, Recipe, f64, Net)> = None;
    for _ in 0..3 {
        // Where nearly nothing is left, the first guess may be far off, but never without end.
        let points = (nodes / share).round().max(8.0);
        if points > nodes * WASTE + 64.0 { break; }
        let r = rules.with(&[(at("number"), points), (at("seed"), seed as f64)])?;
        let net = Grown::new(r.clone()).net;
        if net.len() < 8 { return None; }
        let off = ln(net.len() as f64 / nodes).abs();
        let new = net.len() as f64 / points;
        let same = (new / share - 1.0).abs() < 0.02;
        if best.as_ref().is_none_or(|b| off < b.0) { best = Some((off, r, new, net)); }
        if off < 0.03 || same { break; }
        share = new;
    }
    best.filter(|b| b.0 < 0.3).map(|(_, r, share, net)| (r, share, net))
}

/// A row of random numbers.
struct Luck(u64);
impl Luck {
    fn draw(&mut self) -> u64 { crate::geo::plain::next(&mut self.0) }
    fn unit(&mut self) -> f64 { unit(self.draw()) }
    fn pick(&mut self, n: usize) -> usize { below(self.draw(), n as u32) as usize }
    /// Between two amounts, small ones as often as large ones.
    fn between(&mut self, low: f64, high: f64) -> f64 { low * exp(self.unit() * ln(high / low)) }
    fn sign(&mut self) -> f64 { if self.draw() & 1 == 0 { 1.0 } else { -1.0 } }
}

/// Amounts on a line from 0 to 1, so that a step says about as much for each and everywhere: half as many links again counts the same at 2 as at 20.
fn bent(k: usize) -> u8 {
    match SETTINGS[k].name { "mean" | "contrast" | "depth" => 0, "closest" | "fewest" | "most" | "limit" | "flights" | "bumps" => 1, "moved" => 2, _ => 3 }
}
fn to_line(k: usize, v: f64) -> f64 {
    let [low, high, _] = SETTINGS[k].range;
    match bent(k) { 0 => ln(v / low) / ln(high / low), 1 => ln(1.0 + v) / ln(1.0 + high), 2 => (v / high).sqrt(), _ => (v - low) / (high - low) }
}
fn from_line(k: usize, x: f64) -> f64 {
    let [low, high, _] = SETTINGS[k].range;
    match bent(k) { 0 => low * exp(x * ln(high / low)), 1 => exp(x * ln(1.0 + high)) - 1.0, 2 => x * x * high, _ => low + x * (high - low) }
}

/// The amounts that can be moved in these rules. A limit of 0 is none at all, which is an answer and no amount.
fn amounts(r: &Recipe) -> Vec<usize> {
    (0..SETTINGS.len()).filter(|&k| { let s = &SETTINGS[k]; s.words.is_empty() && s.group != "Size" && r.matters(k) && !(s.name == "limit" && r.value(k) == 0.0) }).chain([at("depth")]).collect()
}
/// All answers in one number: rules of one kind differ only in amounts.
fn kind(r: &Recipe) -> u64 {
    (0..SETTINGS.len()).filter(|&k| !SETTINGS[k].words.is_empty()).fold((r.count("limit") > 0) as u64, |h, k| mix2(h, r.value(k) as u64))
}
/// How many links these rules make for each point, before any are cut.
fn asked(r: &Recipe) -> f64 { match r.word("links") { "closest" => r.get("closest"), "between" => (r.get("fewest") + r.get("most")) / 2.0, _ => r.get("mean") / 2.0 } }
fn price(r: &Recipe) -> f64 { PRICE * (0..SETTINGS.len()).filter(|&k| SETTINGS[k].name != "number" && SETTINGS[k].name != "seed" && r.unusual(k)).count() as f64 }

/// Rules that were tried.
pub struct Tried {
    rules: Recipe,
    kind: u64,
    share: f64,
    /// The shape of the first graph, at the size at which tries are made.
    place: Vec<f64>,
    /// How far from the target: at first a forecast, then as measured.
    far: f64,
    price: f64,
    checked: bool,
    /// The first graph itself, if it has the full size and may be checked: then it need not be grown again.
    whole: Option<(Recipe, Reading)>,
}
impl Tried {
    pub fn gap(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum() }
    fn worth(&self) -> f64 { self.far + self.price }
}

/// The best so far.
pub struct Best {
    /// The number of a graph: of three seeds the one nearest to the target.
    pub recipe: Recipe,
    /// The mean distance of the three, by which rules are judged, and the distance of the graph above.
    pub distance: f64,
    pub nearest: f64,
    /// How far two seeds lie apart.
    pub seeds: f64,
    pub shape: Reading,
    price: f64,
    rules: Recipe,
}

/// A graph of full size: how far from the target it is, its number, its shape and the place of it.
struct Look { far: f64, recipe: Recipe, shape: Reading, place: Vec<f64> }
/// Rules that are being checked, one graph a round.
struct Exam { of: usize, looks: Vec<Look> }

/// What a check found: how much another shape small copies have than the target's size.
struct Check { small: Vec<f64>, shift: Vec<f64> }

pub struct Cousin {
    seed: u64,
    pub round: usize,
    net: Option<Net>,
    pub target: Reading,
    aim: Vec<f64>,
    nodes: f64,
    /// The size of a try, in nodes.
    size: f64,
    library: Vec<Known>,
    /// The library, the nearest first, and what was not yet tried of it.
    order: Vec<(f64, usize)>,
    turn: usize,
    first: Vec<Recipe>,
    tried: Vec<Tried>,
    seen: HashSet<Recipe>,
    exam: Option<Exam>,
    checks: Vec<Check>,
    since: usize,
    pub best: Option<Best>,
    /// How far a network of pure chance is from the target: with as many nodes and links, and with as many links for each node.
    pub random: f64,
    pub twin: f64,
}

impl Cousin {
    /// `start`: the cousin of a similar network, such as the same world at another size.
    pub fn new(net: Net, seed: u64, start: Option<Recipe>) -> Result<Cousin, String> {
        if net.len() < FEWEST || net.links() < FEWEST / 2 { return Err(format!("a network needs at least {FEWEST} nodes and {} links to have a cousin, and this one has {} and {}", FEWEST / 2, net.len(), net.links())); }
        let target = quick(&net, 1);
        let (aim, nodes, library) = (place(&target), net.len() as f64, library::all());
        let order = library::nearest(&library, &aim, nodes);
        let size = if net.len() <= WHOLE { nodes } else { COPY };
        let first = start.iter().map(plain_rules).collect();
        Ok(Cousin { seed, round: 0, net: Some(net), target, aim, nodes, size, library, order, turn: 0, first, tried: vec![], seen: HashSet::new(), exam: None, checks: vec![], since: 0, best: None, random: f64::NAN, twin: f64::NAN })
    }

    fn small(&self) -> bool { self.size < self.nodes }

    /// One more round. Says whether there is a new best.
    pub fn go(&mut self) -> bool {
        self.round += 1;
        if let Some(net) = self.net.take() { self.compare_chance(&net); return false; }
        self.since += 1;
        if self.exam.is_none() { self.exam = self.to_check().map(|of| Exam { of, looks: vec![] }); }
        if let Some(exam) = self.exam.take() { self.since = 0; return self.check(exam); }
        let mut luck = Luck(mix2(self.seed, self.round as u64));
        // Most ideas are new. If one is not, or makes no graph, another one is asked for.
        for _ in 0..40 {
            let Some((rules, share)) = self.idea(&mut luck) else { continue };
            if !self.seen.insert(rules.clone()) { continue; }
            if self.attempt(rules, share) { break; }
        }
        false
    }

    fn compare_chance(&mut self, net: &Net) {
        let far = |net: &Net| Tried::gap(&place(&quick(net, 1)), &self.aim);
        self.random = far(&chance(net.len(), net.links(), self.seed));
        self.twin = far(&net.twin(self.seed));
    }

    /// Which try deserves its three graphs at full size: the one with the best forecast, if it beats the best.
    fn to_check(&self) -> Option<usize> {
        // A check of a large network takes as long as many tries, so about half of the time goes to each.
        let wait = if self.small() && self.checks.len() > 2 { (3.0 * self.nodes / self.size).clamp(3.0, 40.0) as usize } else { 0 };
        if self.since <= wait && self.best.is_some() { return None; }
        let limit = self.best.as_ref().map_or(f64::MAX, |b| b.distance + b.price);
        (0..self.tried.len()).filter(|&k| !self.tried[k].checked && self.tried[k].worth() < limit).min_by(|&a, &b| self.tried[a].worth().total_cmp(&self.tried[b].worth()))
    }

    /// Grows the next graph of a check. After the third one, or as soon as it cannot win any more, the check is over.
    fn check(&mut self, mut exam: Exam) -> bool {
        let k = exam.of;
        self.tried[k].checked = true;
        if let Some((recipe, shape)) = self.tried[k].whole.take() { exam.looks.push(self.look(recipe, shape)); }
        let next = match exam.looks.first() {
            None => grow(&self.tried[k].rules, self.nodes, self.tried[k].share, 1).map(|(recipe, _, net)| (recipe, net)),
            Some(first) => first.recipe.with(&[(at("seed"), exam.looks.len() as f64 + 1.0)]).map(|r| (r.clone(), Grown::new(r).net)),
        };
        let Some((recipe, net)) = next else { self.tried[k].far = f64::MAX; return false };
        exam.looks.push(self.look(recipe, quick(&net, 1)));

        let limit = self.best.as_ref().map_or(f64::MAX, |b| b.distance);
        let (count, sum) = (exam.looks.len(), exam.looks.iter().map(|l| l.far).sum::<f64>());
        if count < 3 && sum / 3.0 <= limit { self.exam = Some(exam); return false; }
        let (looks, distance) = (exam.looks, sum / count as f64);
        self.tried[k].far = distance;
        if self.small() {
            let small = self.tried[k].place.clone();
            let shift = (0..small.len()).map(|i| small[i] - looks.iter().map(|l| l.place[i]).sum::<f64>() / count as f64).collect();
            self.checks.push(Check { small, shift });
            for i in 0..self.tried.len() { if !self.tried[i].checked { self.tried[i].far = self.forecast(&self.tried[i].place); } }
        }
        let price = self.tried[k].price;
        let better = count == 3 && distance <= limit && self.best.as_ref().is_none_or(|b| distance + price < b.distance + b.price);
        if better {
            let seeds = [(0, 1), (0, 2), (1, 2)].map(|(a, b)| Tried::gap(&looks[a].place, &looks[b].place)).iter().sum::<f64>() / 3.0;
            let Look { far, recipe, shape, .. } = looks.into_iter().min_by(|a, b| a.far.total_cmp(&b.far)).unwrap();
            self.best = Some(Best { recipe, distance, nearest: far, seeds, shape, price, rules: self.tried[k].rules.clone() });
        }
        better
    }
    fn look(&self, recipe: Recipe, shape: Reading) -> Look { let place = place(&shape); Look { far: Tried::gap(&place, &self.aim), recipe, shape, place } }

    /// What must be taken from the shape of a small copy to get the shape at full size. Checks of similar shapes count most.
    fn shift(&self, small: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; small.len()];
        if !self.small() { return out; }
        if self.checks.is_empty() { out[0] = small[0] - self.aim[0]; return out; }
        let mut all = 0.0;
        for c in &self.checks {
            let near = Tried::gap(&c.small, small) + 0.005;
            let w = 1.0 / (near * near);
            all += w;
            for (o, s) in out.iter_mut().zip(&c.shift) { *o += w * s; }
        }
        for o in &mut out { *o /= all; }
        out
    }
    fn forecast(&self, small: &[f64]) -> f64 {
        let shift = self.shift(small);
        small.iter().zip(&shift).zip(&self.aim).map(|((v, s), a)| (v - s - a).abs()).sum()
    }

    /// Grows a try and keeps it. False if these rules make no graph of this size.
    fn attempt(&mut self, rules: Recipe, share: f64) -> bool {
        // Rules that make very many links, also if most are cut again, are slow, and simpler ones do the same.
        if asked(&rules) > 6.0 * self.links() + 6.0 { return false; }
        let Some((recipe, share, net)) = grow(&rules, self.size, share, 1) else { return false };
        let shape = quick(&net, 1);
        let place = place(&shape);
        let (far, price) = (self.forecast(&place), price(&rules));
        let hopeful = !self.small() && self.best.as_ref().is_none_or(|b| far + price < b.distance + b.price);
        self.tried.push(Tried { kind: kind(&rules), price, rules, share, place, far, checked: false, whole: hopeful.then_some((recipe, shape)) });
        true
    }
    fn links(&self) -> f64 { self.target.iter().find(|x| x.0 == "links").map_or(1.0, |x| x.1) }

    /// The next rules to try, and a guess of the share of points that will be left.
    fn idea(&mut self, luck: &mut Luck) -> Option<(Recipe, f64)> {
        if let Some(r) = self.first.pop() { return Some((r, 1.0)); }
        if self.tried.len() < START || luck.pick(12) == 0 { return self.from_library(); }
        let parent = self.parent(luck);
        let t = &self.tried[parent];
        let rules = match luck.pick(20) {
            0..=10 => self.by_forecast(parent, luck).or_else(|| nudge(&t.rules, luck)),
            11..=15 => nudge(&t.rules, luck),
            16..=17 => self.other_answer(&t.rules, luck),
            _ => simpler(&t.rules, luck),
        }?;
        Some((rules, t.share))
    }

    fn from_library(&mut self) -> Option<(Recipe, f64)> {
        while self.turn < self.order.len() {
            let known = &self.library[self.order[self.turn].1];
            self.turn += 1;
            let mine = kind(&known.rules);
            if self.tried.len() < START && self.tried.iter().filter(|t| t.kind == mine).count() >= 2 { continue; }
            return Some((known.rules.clone(), known.share(self.size)));
        }
        Some((library::draw(mix2(self.seed, self.round as u64 ^ 0x6e65_7700)), 0.8))
    }

    /// Whom to change: the best, or one of the next, or mostly the best of another kind, so that no kind is given up because it began badly.
    /// Then it is the turn of the kind with the fewest tries, but one that is twice as far from the target gets an eighth of them.
    fn parent(&self, luck: &mut Luck) -> usize {
        let mut order: Vec<usize> = (0..self.tried.len()).collect();
        order.sort_by(|&a, &b| self.tried[a].worth().total_cmp(&self.tried[b].worth()).then(a.cmp(&b)));
        match luck.pick(10) {
            0..=2 => self.best.as_ref().and_then(|b| self.tried.iter().position(|t| t.rules == b.rules)).unwrap_or(order[0]),
            3 => order[luck.pick(order.len().min(8))],
            _ => {
                let mut kinds: Vec<(u64, usize, f64)> = vec![];
                for &k in &order {
                    match kinds.iter_mut().find(|x| x.0 == self.tried[k].kind) { Some(x) => x.2 += 1.0, None => kinds.push((self.tried[k].kind, k, 1.0)) }
                }
                let turn = |&(_, k, count): &(u64, usize, f64)| { let far = self.tried[k].worth() / self.tried[order[0]].worth().max(1e-9); count * far * far * far };
                kinds.iter().min_by(|a, b| turn(a).total_cmp(&turn(b))).unwrap().1
            }
        }
    }

    /// Learns from all tries of the same kind how each amount moves each number of the shape (the nearest tries count most),
    /// and gives the rules whose forecast is nearest to the target, not too far from the parent.
    fn by_forecast(&self, parent: usize, luck: &mut Luck) -> Option<Recipe> {
        let p = &self.tried[parent];
        let free = amounts(&p.rules);
        let d = free.len();
        let line = |r: &Recipe| -> Vec<f64> { free.iter().map(|&k| to_line(k, r.value(k))).collect() };
        let here = line(&p.rules);
        let mut near: Vec<(f64, usize, Vec<f64>)> = self.tried.iter().enumerate().filter(|(k, t)| *k != parent && t.kind == p.kind).map(|(k, t)| {
            let x: Vec<f64> = line(&t.rules).iter().zip(&here).map(|(a, b)| a - b).collect();
            (x.iter().map(|v| v * v).sum::<f64>().sqrt(), k, x)
        }).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.truncate(20 + 6 * d);
        if near.len() < d / 2 + 2 { return None; }
        let reach = luck.between(0.02, 0.2);
        // Least squares. A little is added to the diagonal: what was never moved is thought to do nothing.
        let long = self.aim.len();
        let (mut a, mut b) = (vec![vec![0.0; d]; d], vec![vec![0.0; long]; d]);
        for (far, k, x) in &near {
            let w = 1.0 / (reach * reach + far * far);
            for i in 0..d {
                if x[i] == 0.0 { continue; }
                for j in 0..d { a[i][j] += w * x[i] * x[j]; }
                for (n, b) in b[i].iter_mut().enumerate() { *b += w * x[i] * (self.tried[*k].place[n] - p.place[n]); }
            }
        }
        for (i, row) in a.iter_mut().enumerate() { row[i] += 0.05; }
        solve(&mut a, &mut b);
        // Walks downhill on the forecast, one or two amounts at a time.
        let shift = self.shift(&p.place);
        let mut gap: Vec<f64> = (0..long).map(|n| p.place[n] - shift[n] - self.aim[n]).collect();
        let mut step = vec![0.0; d];
        let mut far: f64 = gap.iter().map(|g| g.abs()).sum();
        for turn in 0..60 * d {
            let i = luck.pick(d);
            let size = reach * exp(-3.0 * turn as f64 / (60 * d) as f64);
            let to = (step[i] + size * (2.0 * luck.unit() - 1.0)).clamp(-2.0 * reach, 2.0 * reach).clamp(-here[i], 1.0 - here[i]);
            let by = to - step[i];
            let new: f64 = gap.iter().zip(&b[i]).map(|(g, b)| (g + by * b).abs()).sum();
            if new < far { far = new; step[i] = to; for (g, b) in gap.iter_mut().zip(&b[i]) { *g += by * b; } }
        }
        let changes: Vec<(usize, f64)> = (0..d).filter(|&i| step[i].abs() > 1e-4).map(|i| (free[i], from_line(free[i], here[i] + step[i]))).collect();
        p.rules.with(&changes)
    }

    /// Another answer to one question, or a limit where there was none.
    fn other_answer(&self, r: &Recipe, luck: &mut Luck) -> Option<Recipe> {
        let limit = at("limit");
        let asked: Vec<usize> = (0..SETTINGS.len()).filter(|&k| k == limit || !SETTINGS[k].words.is_empty() && r.matters(k)).collect();
        let k = asked[luck.pick(asked.len())];
        if k == limit {
            let most = self.target.iter().find(|x| x.0 == "hub").map_or(0.0, |x| x.1) * self.nodes;
            return r.with(&[(k, if r.value(k) > 0.0 { 0.0 } else { (most * luck.between(0.5, 1.2)).round().max(2.0) })]);
        }
        let other = (r.value(k) as usize + 1 + luck.pick(SETTINGS[k].words.len() - 1)) % SETTINGS[k].words.len();
        let mut changes = vec![(k, other as f64)];
        // The number of links goes along to rules that call it otherwise.
        if SETTINGS[k].name == "links" {
            let each = match r.word("links") { "closest" => r.get("closest") * 1.2, "between" => (r.get("fewest") + r.get("most")) * 0.6, _ => r.get("mean") };
            changes.extend([(at("mean"), each), (at("closest"), each / 1.2), (at("most"), each / 0.6 - 1.0), (at("fewest"), 1.0)]);
        }
        r.with(&changes)
    }

    /// Everything a page or the lab wants to know, as JSON.
    pub fn told(&self) -> String {
        let number = |x: f64| if x.is_finite() { x.to_string() } else { "null".into() };
        let start = format!("{{\"round\":{},\"tried\":{},\"nodes\":{},\"tried_at\":{},\"random\":{},\"twin\":{}", self.round, self.tried.len(), self.nodes, self.size, number(self.random), number(self.twin));
        let Some(b) = &self.best else { return format!("{start},\"best\":null}}") };
        let (_, mut parts) = apart(&self.target, &b.shape);
        let all = parts.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect::<Vec<_>>().join(",");
        parts.sort_by(|x, y| y.1.total_cmp(&x.1));
        let read = |r: &Reading, name: &str| r.iter().find(|x| x.0 == name).map_or("null".into(), |x| x.1.to_string());
        let worst = parts.iter().take(5).map(|(k, v)| format!("{{\"name\":\"{k}\",\"part\":{v},\"target\":{},\"cousin\":{}}}", read(&self.target, k), read(&b.shape, k))).collect::<Vec<_>>().join(",");
        format!("{start},\"best\":\"{}\",\"distance\":{},\"nearest\":{},\"seeds\":{},\"cousin\":\"{}\",\"worst\":[{worst}],\"parts\":{{{all}}}}}", b.recipe.text(), b.distance, b.nearest, b.seeds, self.verdict())
    }

    /// All numbers of both shapes and what each of them says, as JSON. Too long to be told after every round.
    pub fn compared(&self) -> Option<String> {
        let b = self.best.as_ref()?;
        Some(format!("{{\"target\":{},\"cousin\":{},\"table\":[{}]}}", json(&self.target), json(&b.shape), names().join(",")))
    }

    /// Is it worth its name? It must look like the target, and beat both networks of chance clearly.
    /// Two networks of different kinds lie about 0.5 apart, two worlds 0.3, two seeds of one world 0.09 (`shape.rs`).
    pub fn verdict(&self) -> &'static str {
        let Some(b) = &self.best else { return "none" };
        // The shape is that of the largest piece. If most nodes are elsewhere, it says little about the network.
        if self.target.iter().any(|(name, share)| name == "largest" && *share < 0.5) { return "pieces"; }
        let clearly = b.distance < self.random.min(self.twin) * 2.0 / 3.0;
        match b.distance {
            d if d <= 0.1 && clearly => "good",
            // It looks alike, but so does a network of chance: the target has little shape of its own.
            d if d <= 0.1 => "chance",
            d if d <= 0.2 && clearly => "distant",
            _ => "none",
        }
    }
}

/// One to three amounts are moved, by little or by much.
fn nudge(r: &Recipe, luck: &mut Luck) -> Option<Recipe> {
    let free = amounts(r);
    let changes: Vec<(usize, f64)> = (0..1 + luck.pick(3)).map(|_| {
        let k = free[luck.pick(free.len())];
        let x = to_line(k, r.value(k)) + luck.sign() * luck.between(0.01, 0.3);
        let v = from_line(k, x.clamp(0.0, 1.0));
        // A whole number moves by one at least.
        let v = if SETTINGS[k].range[2] == 1.0 && v.round() == r.value(k) && !matches!(SETTINGS[k].name, "moved" | "cut") { r.value(k) + luck.sign() } else { v };
        (k, v)
    }).collect();
    r.with(&changes)
}

/// One unusual setting becomes usual again.
fn simpler(r: &Recipe, luck: &mut Luck) -> Option<Recipe> {
    let odd: Vec<usize> = (0..SETTINGS.len()).filter(|&k| r.unusual(k) && !matches!(SETTINGS[k].name, "number" | "seed" | "links" | "points" | "mean")).collect();
    if odd.is_empty() { return None; }
    let k = odd[luck.pick(odd.len())];
    r.with(&[(k, SETTINGS[k].usual)])
}

/// Solves a·x = b for many right sides at once. `a` is symmetric with something on its diagonal; x stands in `b` afterwards.
fn solve(a: &mut [Vec<f64>], b: &mut [Vec<f64>]) {
    let n = a.len();
    for i in 0..n {
        let (top, rest) = a.split_at_mut(i + 1);
        let (done, below) = b.split_at_mut(i + 1);
        for (row, b) in rest.iter_mut().zip(below) {
            let f = row[i] / top[i][i];
            if f == 0.0 { continue; }
            for (x, y) in row.iter_mut().zip(&top[i]) { *x -= f * y; }
            for (x, y) in b.iter_mut().zip(&done[i]) { *x -= f * y; }
        }
    }
    for i in (0..n).rev() {
        let (upper, done) = b.split_at_mut(i + 1);
        for (j, row) in (i + 1..n).zip(done.iter()) { let f = a[i][j]; for (x, y) in upper[i].iter_mut().zip(row) { *x -= f * y; } }
        for x in &mut upper[i] { *x /= a[i][i]; }
    }
}

/// As many nodes and links, and otherwise chance.
fn chance(n: usize, links: usize, seed: u64) -> Net {
    let (mut have, mut edges) = (HashSet::new(), Vec::with_capacity(links));
    // Never more than half of all possible links, so that new ones are found quickly.
    let links = links.min(n * (n - 1) / 4);
    let mut luck = Luck(mix2(seed, 0x6368_616e));
    while edges.len() < links {
        let (a, b) = (luck.pick(n) as u32, luck.pick(n) as u32);
        if a != b && have.insert((a.min(b), a.max(b))) { edges.push((a, b)); }
    }
    Net::from_edges(n, &edges)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::known;

    fn grown(text: &str) -> Net { Grown::new(Recipe::parse(text).unwrap()).net }
    fn search(net: Net, seed: u64, rounds: usize) -> Cousin {
        let mut c = Cousin::new(net, seed, None).unwrap();
        while c.round < rounds { c.go(); }
        c
    }

    #[test]
    fn a_hidden_graph_is_found_again() {
        for text in ["GP5s2-K4f1m5-W1-N1500-S77", "GP2j0.3-K2n5-M10-N1000-S78", "GP0-K1m4t2.3v2-C20-W1-N1500-S79"] {
            // How far two other seeds of the true settings are from it.
            let there = place(&quick(&grown(text), 1));
            let truth = [80, 81].map(|s| Tried::gap(&place(&quick(&grown(&format!("{text},seed={s}")), 1)), &there)).iter().sum::<f64>() / 2.0;
            let c = search(grown(text), 1, 250);
            let b = c.best.as_ref().unwrap();
            println!("{text}: {} at {:.4}, two seeds {truth:.4}, chance {:.4} {:.4}, {}", b.recipe.text(), b.distance, c.random, c.twin, c.verdict());
            assert!(b.distance < 2.0 * truth + 0.01, "{text}: {} is {} away, and two seeds {truth}", b.recipe.text(), b.distance);
            assert_eq!(c.verdict(), "good");
        }
    }

    /// Small networks at full size, and one that is searched by copies.
    #[test]
    fn the_same_seed_gives_the_same_and_the_best_never_gets_worse() {
        for (text, rounds) in [("GP8-K0m4-W1-N1500-S5", 120), ("GP4-K4m6-C20-W1-N14000-S5", 60)] {
            let (mut a, mut b) = (Cousin::new(grown(text), 3, None).unwrap(), Cousin::new(grown(text), 3, None).unwrap());
            assert_eq!(a.small(), text.contains("14000"));
            let mut last = f64::MAX;
            for _ in 0..rounds {
                let new = a.go();
                b.go();
                assert_eq!(a.told(), b.told());
                let now = a.best.as_ref().map_or(f64::MAX, |b| b.distance);
                assert!(now <= last && (new || now == last), "{now} after {last}");
                last = now;
            }
            // What stands there is what grows from the number.
            let best = a.best.as_ref().unwrap();
            assert!((Tried::gap(&place(&quick(&grown(&best.recipe.text()), 1)), &a.aim) - best.nearest).abs() < 1e-12);
            assert!(best.nearest <= best.distance && ln(best.shape[0].1 / a.nodes).abs() < 0.3);
        }
    }

    /// One hub that holds all, a tree of hubs, one long line, everybody with everybody, two pieces: no box holds some of these, but nothing breaks.
    #[test]
    fn strange_networks() {
        let star = Net::from_edges(300, &(1..300).map(|i| (0, i)).collect::<Vec<_>>());
        let line = Net::from_edges(300, &(1..300).map(|i| (i - 1, i)).collect::<Vec<_>>());
        let all = Net::from_edges(40, &(0..40).flat_map(|a| (a + 1..40).map(move |b| (a, b))).collect::<Vec<_>>());
        for (name, net) in [("star", star), ("line", line), ("all", all), ("hubs", known::hubs(1024, 1)), ("twice", known::twice(&known::grid(16))), ("lone", Net::from_edges(100, &[(0, 1); 1].repeat(8)))] {
            let c = search(net, 1, 40);
            println!("{name}: {} {}", c.verdict(), c.told());
            assert!(c.best.is_some(), "{name}");
            if name == "star" || name == "line" { assert_eq!(c.verdict(), "none", "{name}"); }
        }
        assert!(Cousin::new(Net::from_edges(5, &[(0, 1)]), 1, None).is_err());
    }

    #[test]
    fn a_search_may_start_from_a_cousin() {
        let start = Recipe::parse("GP5s2-K4f1m5-W1-N5000-S9").unwrap();
        let mut c = Cousin::new(grown("GP5s2-K4f1m5.2-W1-N1500-S77"), 1, Some(start.clone())).unwrap();
        for _ in 0..4 { c.go(); }
        assert_eq!(c.best.as_ref().unwrap().rules, plain_rules(&start));
    }

    #[test]
    fn many_equations_at_once() {
        let mut b = vec![vec![1.0, 0.0], vec![2.0, 1.0], vec![3.0, 0.0]];
        let a = vec![vec![4.0, 1.0, 0.5], vec![1.0, 3.0, 0.2], vec![0.5, 0.2, 2.0]];
        let right = b.clone();
        solve(&mut a.clone(), &mut b);
        for i in 0..3 { for n in 0..2 { assert!(((0..3).map(|j| a[i][j] * b[j][n]).sum::<f64>() - right[i][n]).abs() < 1e-12); } }
    }

    /// Amounts keep their value on the way to the line and back.
    #[test]
    fn the_line_goes_both_ways() {
        for (k, s) in SETTINGS.iter().enumerate().filter(|(_, s)| s.words.is_empty() && s.group != "Size") {
            for x in [0.0, 0.3, 1.0] { assert!((to_line(k, from_line(k, x)) - x).abs() < 1e-9, "{}", s.name); }
        }
    }
}
