//! Many graphs made beforehand: their rules and their shapes at two sizes, but
//! not the graphs. A search starts from those that look most like its target.
//! `lab/cousin.py library` makes the file. If the scales in `shape.rs` or the
//! generator change, it must be made again; a test says so.

use super::{plain_rules, Tried};
use crate::{geo::Recipe, rng::{below, ln, mix2}, shape::{place, quick}};

/// The two sizes, in nodes. Between them and a little beyond, a shape is taken to change evenly with each doubling.
pub const SIZES: [f64; 2] = [1024.0, 8192.0];
/// Places are kept as whole numbers of this many to one.
const FINE: f64 = 2000.0;

pub struct Known { pub rules: Recipe, pub share: [f64; 2], place: [Vec<f64>; 2] }

impl Known {
    /// Where on the way from the first size to the second a size is. Not trusted farther than one such way beyond.
    fn way(nodes: f64) -> f64 { (ln(nodes / SIZES[0]) / ln(SIZES[1] / SIZES[0])).clamp(-1.0, 2.0) }
    /// The shape that a graph with so many nodes should have.
    pub fn place(&self, nodes: f64) -> Vec<f64> { let w = Known::way(nodes); self.place[0].iter().zip(&self.place[1]).map(|(a, b)| a + (b - a) * w).collect() }
    /// The share of the points that are left at the end.
    pub fn share(&self, nodes: f64) -> f64 { let w = Known::way(nodes).clamp(0.0, 1.0); self.share[0] + (self.share[1] - self.share[0]) * w }

    fn read(line: &str) -> Option<Known> {
        let mut parts = line.split('|');
        let rules = Recipe::parse(parts.next()?).ok()?;
        let mut look = || -> Option<(f64, Vec<f64>)> {
            let mut v = parts.next()?.split_whitespace().map(|x| x.parse::<f64>().map(|x| x / FINE).ok());
            let share = v.next()??;
            let mut v = v.collect::<Option<Vec<f64>>>()?;
            // The last marks of the spread are all alike and stand there once.
            v.resize(LONG, *v.last()?);
            Some((share, v))
        };
        let (a, b) = (look()?, look()?);
        Some(Known { rules, share: [a.0, b.0], place: [a.1, b.1] })
    }
}
/// So many numbers has a place.
const LONG: usize = crate::shape::TABLE.len() - 4 + crate::shape::MARKS;

pub fn all() -> Vec<Known> { include_str!("library.txt").lines().filter_map(Known::read).collect() }

/// One line of the library, or nothing if these rules make no graph of that size or one that is mostly crumbs.
pub fn line(rules: &Recipe) -> Option<String> {
    let mut out = plain_rules(rules).text();
    for nodes in SIZES {
        let (_, share, net) = super::grow(rules, nodes, 1.0, 1)?;
        let r = quick(&net, 1);
        if r.iter().find(|x| x.0 == "largest")?.1 < 0.2 { return None; }
        let mut v: Vec<i64> = place(&r).iter().map(|x| (x * FINE).round() as i64).collect();
        while v.len() > 2 && v[v.len() - 1] == v[v.len() - 2] { v.pop(); }
        out += &format!("|{} {}", (share * FINE).round().max(1.0), v.iter().map(i64::to_string).collect::<Vec<_>>().join(" "));
    }
    Some(out)
}

/// Rules by chance for the library. Networks of worlds mostly hang together and have few links for each node, so such graphs come most often.
pub fn draw(luck: u64) -> Recipe {
    let h = |q: u64| mix2(mix2(luck, 0x6c69_6272), q);
    let part = |q: u64| below(h(q), 1 << 20) as f64 / (1 << 20) as f64;
    let r = Recipe::default().any(h(0), below(h(1), 4) == 0);
    let at = |name: &str| super::at(name);
    // From about one to about twenty links at each node, small numbers more often.
    let many = crate::geo::plain::exp(part(2) * ln(20.0));
    let mut changes = vec![(at("mean"), many), (at("closest"), (many * 0.8).max(1.0)), (at("number"), 4096.0), (at("seed"), 1.0)];
    if below(h(3), 5) > 0 { changes.push((at("depth"), 1.0)); }
    if below(h(4), 4) > 0 { changes.push((at("pieces"), 1.0)); }
    if below(h(6), 4) == 0 { changes.push((at("leaves"), 2.0)); }
    if below(h(5), 3) == 0 { changes.extend([(at("moved"), 0.0), (at("cut"), 0.0)]); }
    r.with(&changes).unwrap_or(r)
}

/// The library as a list of what could be tried, the nearest to a target first.
pub fn nearest(all: &[Known], aim: &[f64], nodes: f64) -> Vec<(f64, usize)> {
    let mut order: Vec<(f64, usize)> = all.iter().enumerate().map(|(k, x)| (Tried::gap(&x.place(nodes), aim), k)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    /// If this fails, the generator or the scales in `shape.rs` have changed: `python3.12 lab/cousin.py library`, then build again.
    #[test]
    fn the_library_is_up_to_date() {
        let lines: Vec<&str> = include_str!("library.txt").lines().collect();
        assert!(lines.len() > 500);
        assert_eq!(all().len(), lines.len(), "a line cannot be read");
        for k in 0..6 {
            let line_there = lines[k * (lines.len() - 1) / 5];
            assert_eq!(line(&Known::read(line_there).unwrap().rules).as_deref(), Some(line_there), "the library is out of date");
        }
    }
}
