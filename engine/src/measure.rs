//! Readings of a world: its network (see `structure`), and the lives, wealth
//! and minds in it.

use crate::mind::ENTRIES;
use crate::rng::mix2;
use crate::structure::{self, kinds_and_bits, Net, Reading};
use crate::world::{Events, World};

impl World {
    /// The network alone, with agents numbered in the order they stand in `live`.
    pub fn net(&self) -> Net {
        let mut name = vec![0u32; self.id.len()];
        for (k, &i) in self.live.iter().enumerate() { name[i as usize] = k as u32; }
        let mut net = Net { at: vec![0], to: Vec::with_capacity(2 * self.link_count as usize) };
        for &i in &self.live {
            net.to.extend(self.links[i as usize].iter().map(|l| name[l.to as usize]));
            net.at.push(net.to.len() as u32);
        }
        net
    }

    /// The network, its random twin and the lives, under the names the first project gave them.
    pub fn first_all(&mut self) -> Reading {
        let net = self.net();
        let mut r: Reading = structure::read(&net, 1);
        r.extend(structure::read(&net.twin(1), 1).into_iter().map(|(k, v)| (format!("twin.{k}"), v)));
        r.extend(self.first_readings().into_iter().map(|(k, v)| (format!("life.{k}"), v)));
        r
    }

    /// How the agents live: shares over the steps since the counts were last taken, and the state now.
    pub fn first_readings(&mut self) -> Vec<(String, f64)> {
        let c = self.take_counts();
        let n = self.live.len().max(1) as f64;
        let part = |a: f64, b: u64| a / b.max(1) as f64;
        let mut held: Vec<u32> = self.live.iter().map(|&i| self.tokens[i as usize]).collect();
        held.sort_unstable();
        let total: f64 = held.iter().map(|&t| t as f64).sum();
        let uneven: f64 = held.iter().enumerate().map(|(i, &t)| (2.0 * i as f64 - n + 1.0) * t as f64).sum();
        let mut ages: Vec<u32> = self.live.iter().map(|&i| self.step as u32 - self.born[i as usize]).collect();
        ages.sort_unstable();
        let mut kinds: Vec<u64> = self.live.iter().map(|&i| self.minds[i as usize].name).collect();
        kinds.sort_unstable();
        let common = kinds.chunk_by(|a, b| a == b).map(<[u64]>::len).max().unwrap_or(0);
        kinds.dedup();
        let pieces = self.net().largest().1;
        [
            ("births", part(c.births as f64, c.agents)), ("given", part(c.given, c.births)), ("child_links", part(c.child_links as f64, c.births)),
            ("handed", part(c.handed as f64, c.births)), ("starved", part(c.starved as f64, c.agents)), ("aged", part(c.aged as f64, c.agents)),
            ("cut_off", part(c.cut_off as f64, c.agents)), ("won", part(c.won as f64, c.players)), ("revolts", part(c.revolts as f64, c.players)),
            ("spreads", part(c.spreads as f64, c.players)), ("home", part(c.home as f64, c.staked)), ("links_cut", part(c.links_cut as f64, c.players)),
            ("gifts", part(c.gifts as f64, c.agents)), ("strangers", part(c.strangers as f64, c.agents)),
            ("gini", uneven / (n * total)), ("richest", *held.last().unwrap_or(&0) as f64 / total), ("age", ages[ages.len() / 2] as f64),
            ("kinds", kinds.len() as f64 / n), ("commonest", common as f64 / n),
            ("most_links", self.live.iter().map(|&i| self.degree(i)).max().unwrap_or(0) as f64),
            ("size", part(c.agents as f64, c.steps)), ("single", held.iter().filter(|&&t| t == 1).count() as f64 / n), ("alone", self.live.iter().filter(|&&i| self.degree(i) == 0).count() as f64 / n),
            ("pieces", pieces.len() as f64), ("largest_piece", pieces.iter().max().map_or(0.0, |&p| p as f64) / n),
        ].map(|(k, v)| (k.to_string(), v)).to_vec()
    }}

/// What happened since the last look, added up.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    pub steps: u64,
    pub agent_steps: u64,
    pub births: u64,
    pub deaths: u64,
    pub conquests: u64,
    pub moved: u64,
    pub made: u64,
    pub cut: u64,
    pub culled: u64,
    pub asked: [[u64; 3]; 2],
    pub yes: [[u64; 3]; 2],
    /// Pieces that broke off and were dropped, by size: 1, 2 to 3, 4 to 7 and so on.
    pub pieces: [u64; 24],
    /// Their sizes added up, and the squares of their sizes; and the largest.
    pub lost: u64,
    pub lost_squares: f64,
    pub lost_most: u32,
    /// Steps in a row in which nothing happened at all.
    pub still: u64,
}

impl Tally {
    pub fn add(&mut self, e: &Events, agents: usize) {
        self.steps += 1;
        self.agent_steps += agents as u64;
        self.births += e.births as u64;
        self.deaths += e.deaths as u64;
        self.conquests += e.conquests as u64;
        self.moved += e.moved as u64;
        self.made += e.made as u64;
        self.cut += e.cut as u64;
        self.culled += e.culled as u64;
        for q in 0..2 { for c in 0..3 {
            self.asked[q][c] += e.asked[q][c] as u64;
            self.yes[q][c] += e.yes[q][c] as u64;
        } }
        self.still = if e.any() { 0 } else { self.still + 1 };
    }

    /// The pieces dropped in the last step.
    pub fn count(&mut self, dropped: &[(u32, u32)]) {
        for &(size, _) in dropped {
            self.pieces[(size.max(1).ilog2() as usize).min(23)] += 1;
            self.lost += size as u64;
            self.lost_squares += size as f64 * size as f64;
            self.lost_most = self.lost_most.max(size);
        }
    }

    pub fn restart(&mut self) { *self = Tally { still: self.still, ..Tally::default() }; }
}

fn gini(sorted: &[u32]) -> f64 {
    let n = sorted.len() as f64;
    let total: f64 = sorted.iter().map(|&x| x as f64).sum();
    let ranked: f64 = sorted.iter().enumerate().map(|(i, &x)| (i as f64 + 1.0) * x as f64).sum();
    (2.0 * ranked / (n * total) - (n + 1.0) / n).max(0.0)
}

fn double(x: u64) -> u64 { (x + 1).ilog2() as u64 }

/// Tokens, links and age of every agent.
fn facts(w: &World) -> Vec<[u64; 3]> {
    w.live.iter().map(|&i| [w.tokens[i as usize] as u64, w.degree(i) as u64, w.step - w.born[i as usize] as u64]).collect()
}

fn life(f: &[u64; 3]) -> u64 { double(f[0]) << 16 | double(f[1]) << 8 | double(f[2]) }

/// How many agents lead each kind of life, the commonest first. `life_kinds` is made of these numbers.
pub fn life_counts(w: &World) -> Vec<usize> {
    let mut all: Vec<u64> = facts(w).iter().map(life).collect();
    all.sort_unstable();
    let mut out: Vec<usize> = all.chunk_by(|a, b| a == b).map(<[u64]>::len).collect();
    out.sort_unstable_by(|a, b| b.cmp(a));
    out
}

pub fn lives(w: &World, tally: &Tally) -> Reading {
    let mut out: Reading = vec![];
    let mut put = |name: &str, v: f64| out.push((name.to_string(), if v.is_finite() { v } else { 0.0 }));
    let n = w.agents() as f64;
    let total = w.spec.tokens as f64;
    put("agents_per_token", n / total);
    let each = tally.agent_steps.max(1) as f64;
    put("births", tally.births as f64 / each);
    put("deaths", tally.deaths as f64 / each);
    put("conquests", tally.conquests as f64 / each);
    put("links_made", tally.made as f64 / each);
    put("links_cut", tally.cut as f64 / each);
    put("moved", tally.moved as f64 / (total * tally.steps.max(1) as f64));
    put("culled", tally.culled as f64 / (total * tally.steps.max(1) as f64));
    if tally.lost > 0 {
        for (k, &pieces) in tally.pieces.iter().enumerate() { if pieces > 0 { put(&format!("pieces_{}", 1u32 << k), pieces as f64); } }
        // The size of the piece that a dropped agent was in, on average; and the largest piece.
        put("piece_typical", tally.lost_squares / tally.lost as f64);
        put("piece_most", tally.lost_most as f64);
    }
    let mut wealth: Vec<u32> = w.live.iter().map(|&i| w.tokens[i as usize]).collect();
    wealth.sort_unstable();
    put("gini", gini(&wealth));
    put("richest", *wealth.last().unwrap_or(&0) as f64 / total);
    put("poor", wealth.partition_point(|&t| t < 2) as f64 / n);
    put("on_ground", w.live.iter().map(|&i| w.ground[i as usize] as f64).sum::<f64>() / total);
    let mut age: Vec<u64> = w.live.iter().map(|&i| w.step - w.born[i as usize] as u64).collect();
    age.sort_unstable();
    put("median_age", age.get(age.len() / 2).copied().unwrap_or(0) as f64);
    let mut held: Vec<u64> = w.live.iter().map(|&i| w.step - w.since[i as usize] as u64).collect();
    held.sort_unstable();
    put("median_mind_age", held.get(held.len() / 2).copied().unwrap_or(0) as f64);

    // Kinds of lives: agents are alike when their tokens, links and age lie in
    // the same doubling (1, 2 to 3, 4 to 7 and so on). A number of kinds is
    // counted as if all were equally common, so rare kinds add little. Beside
    // it stands the share of agents with the commonest value.
    let facts = facts(w);
    for (k, name) in ["wealth", "links", "age"].iter().enumerate() {
        let classes: Vec<u64> = facts.iter().map(|f| double(f[k])).collect();
        put(&format!("{name}_kinds"), kinds_and_bits(&classes).1.exp2());
        let mut exact: Vec<u64> = facts.iter().map(|f| f[k]).collect();
        exact.sort_unstable();
        put(&format!("{name}_alike"), exact.chunk_by(|a, b| a == b).map(<[u64]>::len).max().unwrap_or(0) as f64 / n);
    }
    put("life_kinds", kinds_and_bits(&facts.iter().map(life).collect::<Vec<u64>>()).1.exp2());

    // Strategies: only the entries that are read count. A brain has its own name.
    let read = &w.usage.read;
    let names: Vec<u64> = w.live.iter().map(|&i| w.usage.name(&w.minds[i as usize], 1)).collect();
    let (kinds, bits) = kinds_and_bits(&names);
    put("strategies", kinds as f64);
    put("strategy_bits", bits);
    // Changes kept per entry that is read, over changes kept per entry that is
    // not. Below 1: selection throws changes out. Above 1: it takes them up.
    let reads = read.iter().filter(|&&r| r).count() as f64;
    let (mut a, mut b) = (0.0, 0.0);
    for &i in &w.live {
        a += w.minds[i as usize].changed_read as f64;
        b += w.minds[i as usize].changed_unread as f64;
    }
    if reads > 0.0 && b > 0.0 { put("kept_changes", (a / reads) / (b / (ENTRIES as f64 - reads))); }
    put("changes", (a + b) / n);
    // How often minds said yes to a link with somebody poorer, as rich and
    // richer: what they did, and what all minds alive would answer.
    for (which, name) in ["child", "buy"].iter().enumerate() {
        if w.usage.choices[which] == 0 { continue; }
        put(&format!("{name}_yes"), tally.yes[which].iter().sum::<u64>() as f64 / each);
        for (c, who) in ["poorer", "equal", "richer"].iter().enumerate() {
            if tally.asked[which][c] > 0 { put(&format!("{name}_yes_{who}"), tally.yes[which][c] as f64 / tally.asked[which][c] as f64); }
            let asked = w.usage.choices[which] & (0xFFF << (12 * c));
            if asked == 0 { continue; }
            let yes: u32 = w.live.iter().map(|&i| (w.minds[i as usize].yes[which] & asked).count_ones()).sum();
            put(&format!("{name}_would_{who}"), yes as f64 / asked.count_ones() as f64 / n);
        }
    }
    // Two trades: how many have the rarer one; how many links join both, beside
    // what blind mixing would give (1: as if by chance, below 1: each to its own);
    // and how much food lies where the agent on it cannot eat it.
    if w.spec.trades > 0 {
        let second = w.live.iter().filter(|&&i| w.trade[i as usize] == 1).count() as f64;
        put("trade_rarer", second.min(n - second) / n);
        let across = w.live.iter().map(|&i| w.links[i as usize].iter().filter(|l| i < l.to && w.trade[l.to as usize] != w.trade[i as usize]).count()).sum::<usize>() as f64;
        put("trade_across", across / w.link_count as f64);
        put("trade_mixed", across / w.link_count as f64 / (2.0 * second * (n - second) / (n * (n - 1.0))));
        if w.spec.two_foods() {
            let wrong: u32 = w.live.iter().map(|&i| { let i = i as usize; if w.trade[i] == 0 { w.second[i] } else { w.ground[i] - w.second[i] } }).sum();
            put("trade_waste", wrong as f64 / total);
        }
    }
    // Minds made of rules: how many rules they have, how many of them they have
    // the tokens for, how often no rule fits, how often the rule that decides
    // asks for looks, and for how long a pattern then.
    let mut decided = [0u64; 5];
    let (mut held, mut used) = (0usize, 0usize);
    for &i in &w.live {
        let u = i as usize;
        let Some(rules) = &w.minds[u].rules else { continue };
        held += rules.list.len();
        used += rules.used(w.tokens[u]);
        for l in &w.links[u] {
            let (j, mine, theirs) = (l.to as usize, w.tokens[u], w.tokens[l.to as usize]);
            let did = w.links[j][l.rev as usize].did as usize;
            decided[0] += 1;
            match rules.fits(mine, (theirs >= mine) as usize + (theirs > mine) as usize, did, w.look_of(j)).map(|k| rules.list[k]) {
                None => decided[1] += 1,
                Some(r) if r.len > 0 => { decided[2] += 1; decided[3] += r.len as u64; }
                Some(r) if r.rich > 0 || r.last > 0 => decided[4] += 1,
                _ => {}
            }
        }
    }
    if decided[0] > 0 {
        let of = |k: usize| decided[k] as f64 / decided[0] as f64;
        for (name, v) in [("rules_held", held as f64 / n), ("rules_used", used as f64 / n), ("rules_none", of(1)), ("rules_looks", of(2)),
                          ("rules_bits", decided[3] as f64 / decided[2].max(1) as f64), ("rules_wealth", of(4))] { put(name, v); }
    }
    // Springs: how much richer the third of the agents nearest to one is than the farthest third.
    if w.spec.has(crate::law::SPRINGS) && w.live.len() > 5 {
        let mut order: Vec<u32> = w.live.iter().copied().filter(|&i| w.springs[i as usize] > 0).collect();
        let mut seen = vec![false; w.id.len()];
        for &i in &order { seen[i as usize] = true; }
        put("spring_places", order.len() as f64);
        let mut at = 0;
        while at < order.len() {
            for l in &w.links[order[at] as usize] { if !std::mem::replace(&mut seen[l.to as usize], true) { order.push(l.to); } }
            at += 1;
        }
        let third = order.len() / 3;
        let rich = |who: &[u32]| who.iter().map(|&i| w.tokens[i as usize] as f64).sum::<f64>() / who.len().max(1) as f64;
        put("spring_pull", rich(&order[..third]) / rich(&order[order.len() - third..]).max(0.5));
    }
    // Veins: how wide the links are; and the share of all width in the widest tenth.
    if w.spec.has(crate::law::VEINS) {
        let mut width: Vec<u32> = w.live.iter().flat_map(|&i| w.links[i as usize].iter().filter(move |l| i < l.to).map(|l| l.width as u32)).collect();
        width.sort_unstable_by(|a, b| b.cmp(a));
        let sum = width.iter().sum::<u32>().max(1) as f64;
        put("vein_mean", sum / width.len().max(1) as f64);
        put("vein_widest", width.first().copied().unwrap_or(0) as f64);
        put("vein_top", width[..width.len().div_ceil(10)].iter().sum::<u32>() as f64 / sum);
    }
    // How far the second kind of mind has spread, where two kinds began.
    if let Some(rival) = w.spec.rival {
        let theirs = || w.live.iter().filter(|&&i| w.minds[i as usize].kind == rival);
        put("rival_agents", theirs().count() as f64 / n);
        put("rival_tokens", theirs().map(|&i| w.tokens[i as usize] as f64).sum::<f64>() / w.live.iter().map(|&i| w.tokens[i as usize] as f64).sum::<f64>().max(1.0) + 0.0);
    }
    out
}

/// Everything at once; with `twin`, the same network readings of its random twin.
pub fn all(w: &World, tally: &Tally, twin: bool) -> Reading {
    let mut net = w.net();
    let luck = mix2(w.spec.seed, 0x5EE);
    let mut out: Reading = vec![];
    // A network in pieces is read by its largest piece alone. The lives are those of all.
    if w.may_part() {
        let all = net.len().max(1) as f64;
        let alone = w.live.iter().filter(|&&i| w.degree(i) == 0).count() as f64;
        let (piece, mut sizes) = net.largest();
        out.extend([("pieces".into(), sizes.len() as f64), ("largest_piece".into(), piece.len() as f64 / all), ("alone".into(), alone / all), ("all_agents".into(), all)]);
        // The others: how many agents the largest of them has, and in how large a piece one of their agents is on average.
        sizes.sort_unstable();
        sizes.pop();
        let square = sizes.iter().map(|&s| (s * s) as f64).sum::<f64>();
        out.extend([("others_most".into(), sizes.last().map_or(0.0, |&s| s as f64)), ("others_typical".into(), square / sizes.iter().sum::<usize>().max(1) as f64)]);
        net = piece;
    }
    out.extend(structure::read(&net, luck));
    let (agent, link) = structure::weakest(&net);
    out.extend([("agent_cut".into(), agent), ("link_cut".into(), link)]);
    out.extend(lives(w, tally));
    if twin && net.len() >= 8 {
        let by_chance = net.twin(luck);
        out.extend(structure::far(&net, luck));
        // A sparse twin falls into pieces, which clump by being apart. So its largest piece is read alone as well.
        out.extend(structure::far(&by_chance.largest().0, luck).into_iter().filter(|(k, _)| k == "clump_far").map(|(k, v)| (format!("twin_piece.{k}"), v)));
        out.extend(structure::read(&by_chance, luck).into_iter().chain(structure::far(&by_chance, luck)).map(|(k, v)| (format!("twin.{k}"), v)));
    }
    out
}
