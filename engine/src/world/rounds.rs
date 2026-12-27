//! The game token by token, with the board in view: each agent looks again before each token it puts down.

use super::look::share_of_first;
use super::*;

/// The game as it stands, for one place.
struct Place {
    lead: u32,
    leaders: Vec<u32>,
    below: u32,
    revolt: u32,
    lead_revolts: bool,
    /// Who of those that may stake here has most tokens left, and who comes next.
    left: [(u32, u32); 2],
    taker: u32,
}

/// Who would take a place if the game ended now. Between equals the one who came last into the world, so that looking needs no luck.
fn would_take(stakes: &[(u32, u32)], revolts: &[(u32, u32)], separate: bool) -> u32 {
    if stakes.is_empty() { return NONE; }
    let claim = |s: &(u32, u32)| s.1 - if separate { amount_of(revolts, s.0) } else { 0 };
    let lead = stakes.iter().map(claim).max().unwrap();
    let hegemon = stakes.iter().filter(|s| claim(s) == lead).map(|s| s.0).max().unwrap();
    let mut mob: Vec<(u32, u32)> = revolts.iter().filter(|r| r.0 != hegemon).map(|r| (r.1, r.0)).collect();
    mob.sort_unstable();
    let all: u32 = mob.iter().map(|m| m.0).sum();
    let (mut lower, mut k) = (0, 0);
    while k < mob.len() {
        let from = k;
        while k < mob.len() && mob[k].0 == mob[from].0 { lower += mob[k].0; k += 1; }
        if lower > all - lower + lead { return mob[k - 1].1; }
    }
    hegemon
}

fn add(list: &mut Vec<(u32, u32)>, who: u32, n: u32) { match list.iter_mut().find(|x| x.0 == who) { Some(x) => x.1 += n, None => list.push((who, n)) } }

impl World {
    pub(super) fn place_in_rounds(&mut self, view: &View, l: &mut Look, post: &mut Post, offers: &mut Offers, revolts: &mut Offers) {
        let n = self.id.len();
        let live: Vec<usize> = self.live.iter().map(|&i| i as usize).collect();
        let mut who: Vec<Vec<u32>> = vec![vec![]; n];
        for &i in &live { self.candidates(i, l); who[i] = l.who.clone(); }
        for &i in &live {
            l.who.clone_from(&who[i]);
            self.ask(i, view, l, None);
            self.write(i, l, post);
        }
        let mut left: Vec<u32> = vec![0; n];
        for &i in &live {
            let tokens = self.tokens[i];
            let kept = self.kept(tokens);
            if kept > 0 { offers[i].push((who[i][0], kept)); }
            left[i] = tokens - kept;
        }
        let separate = self.r.revolt_tokens == RevoltTokens::Separate;
        let lottery = self.r.contest == Contest::Lottery;
        for round in (1..=left.iter().copied().max().unwrap_or(0)).rev() {
            // The poorest first: everybody who has a token. The richest first: only who has as many as rounds are left.
            let turn: Vec<usize> = live.iter().copied().filter(|&i| if self.r.allocation == Allocation::Weakest { left[i] > 0 } else { left[i] == round }).collect();
            let mut known: HashMap<u32, Place> = HashMap::new();
            let mut chosen = vec![];
            for i in turn {
                let me = who[i][0];
                let mut board = vec![];
                for &v in &who[i] {
                    let j = self.spot(v);
                    let p = known.entry(v).or_insert_with(|| {
                        let s = &offers[j];
                        let lead = s.iter().map(|x| x.1).max().unwrap_or(0);
                        let leaders: Vec<u32> = s.iter().filter(|x| x.1 == lead).map(|x| x.0).collect();
                        let top = revolts[j].iter().map(|x| x.1).max().unwrap_or(0);
                        let mut most: Vec<(u32, u32)> = who[j].iter().map(|&w| (left[self.spot(w)], w)).collect();
                        most.sort_by_key(|m| std::cmp::Reverse(m.0));
                        most.push((0, NONE));
                        Place {
                            lead, below: s.iter().map(|x| x.1).filter(|&x| x < lead).max().unwrap_or(0), revolt: revolts[j].iter().map(|x| x.1).sum(),
                            lead_revolts: top > 0 && leaders.iter().any(|&w| amount_of(&revolts[j], w) == top), leaders, left: [most[0], most[1]],
                            taker: if lottery { NONE } else { would_take(s, &revolts[j], separate) },
                        }
                    });
                    let staked: u32 = offers[j].iter().map(|x| x.1).sum();
                    let around: u32 = who[j].iter().map(|&w| left[self.spot(w)]).sum();
                    let (mine, leading) = (amount_of(&offers[j], me), p.leaders.contains(&me));
                    let others = if leading && p.leaders.len() == 1 { p.below } else { p.lead };
                    let crossed = v == me || amount_of(&offers[j], me) + amount_of(&offers[i], v) > 0;
                    let rival = p.left.iter().find(|x| x.1 != me).map_or(0, |x| x.0);
                    let would = if lottery { if staked > 0 { mine as f64 / staked as f64 } else { 0.0 } } else { (p.taker == me) as u32 as f64 };
                    let f = |x: u32| x as f64;
                    board.push([
                        f(staked), f(p.lead), f(crossed as u32), f(mine), f(amount_of(&offers[j], v)), if leading { 1.0 / p.leaders.len() as f64 } else { 0.0 },
                        f(left[i]), f(left[j]), f(around), if around > 0 { f(left[i]) / f(around) } else { 0.0 }, f(who[j].len() as u32 - 1), f(around) - f(left[i]), f(rival),
                        f(staked - mine), f(others), f(p.lead - p.below), f(p.lead - p.below) / (1.0 + f(p.lead)), f(p.leaders.len() as u32), f(leading as u32),
                        (f(others) - f(mine) + 1.0).max(0.0), f(p.revolt), f(amount_of(&revolts[j], me)), f(p.lead_revolts as u32), would,
                    ].map(f64::ln_1p));
                }
                l.who.clone_from(&who[i]);
                self.ask(i, view, l, Some(&board));
                let scores: Vec<f64> = l.said.chunks_exact(self.first.heads.all).map(|y| y[STAKE]).collect();
                let k = super::contest::first_best(&scores);
                let y = l.about(k, self.first.heads.all);
                chosen.push((i, k, self.r.allow_revolutions && share_of_first(y[self.first.heads.revolt], y[self.first.heads.revolt + 1]) > 0.5));
            }
            for (i, k, flagged) in chosen {
                let (me, v) = (who[i][0], who[i][k]);
                let j = self.spot(v);
                add(&mut offers[j], me, 1);
                if flagged { add(&mut revolts[j], me, 1); }
                if k > 0 { self.mark(me, v); }
                left[i] -= 1;
            }
        }
        for &i in &live {
            if self.tokens[i] == 0 { continue; }
            let me = who[i][0];
            self.first.counts.spreads += (who[i].iter().filter(|&&v| amount_of(&offers[self.spot(v)], me) > 0).count() > 1) as u64;
            self.first.counts.home += amount_of(&offers[i], me) as u64;
            self.first.counts.staked += self.tokens[i] as u64;
        }
    }
}
