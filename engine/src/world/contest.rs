//! Who wins what from whom.

use super::look::{apportion, share_of_first};
use super::*;

/// A fraction in its lowest terms.
fn lowest(a: u32, b: u32) -> (u32, u32) {
    let (mut x, mut y) = (a, b);
    while y > 0 { (x, y) = (y, x % y); }
    (a / x, b / x)
}

pub(super) fn first_best(v: &[f64]) -> usize {
    let mut best = 0;
    for k in 1..v.len() { if v[k] > v[best] { best = k; } }
    best
}

impl World {
    /// A copy of the mind that lives here, for another place. Now and then it changes on the way.
    pub(super) fn copied(&mut self, from: usize, luck: u64) -> Mind {
        if self.minds[from].kind != mind::BRAIN { return self.minds[from].copy(self.spec.mu, luck, &self.usage); }
        let mind = self.minds[from].clone();
        self.mutated(&mind, false)
    }

    /// Each link is a round of the game; the loser owes one token.
    pub(super) fn play_moves(&mut self, s: &mut Scratch) {
        s.ones.clear();
        for &i in &self.live {
            for k in 0..self.links[i as usize].len() {
                let l = self.links[i as usize][k];
                if self.id[i as usize] > self.id[l.to as usize] { continue; }
                let theirs = self.links[l.to as usize][l.rev as usize].did;
                match self.game.beats[l.did as usize][theirs as usize] {
                    0 => {}
                    v => {
                        let (winner, loser) = if v > 0 { (i, l.to) } else { (l.to, i) };
                        self.links[i as usize][k].used = true;
                        s.ones.push((loser, winner, 0));
                    }
                }
            }
        }
        self.pay_ones(s, self.law.lost);
    }

    /// Pays one token for each loss. Who owes more than it has pays what it
    /// has, to the creditors that chance picks.
    pub(super) fn pay_ones(&mut self, s: &mut Scratch, to: u8) {
        s.count.clear();
        s.count.resize(self.id.len(), 0);
        for &(loser, _, _) in &s.ones { s.count[loser as usize] += 1; }
        let short = |w: &World, s: &Scratch, i: u32| s.count[i as usize] > w.tokens[i as usize];
        let mut late: Vec<(u32, u64, u32)> = vec![];
        let ones = std::mem::take(&mut s.ones);
        for &(loser, winner, _) in &ones {
            let tie = mix2(self.luck ^ self.id[loser as usize], self.id[winner as usize]);
            s.worst[loser as usize].offer(1, winner, tie);
            if short(self, s, loser) { late.push((loser, tie, winner)); }
        }
        for &(loser, winner, _) in &ones {
            if !short(self, s, loser) { self.pay(s, loser, winner, 1, to); }
        }
        late.sort_unstable();
        let mut last = (NONE, 0);
        for (loser, _, winner) in late {
            if last.0 != loser { last = (loser, self.tokens[loser as usize]); }
            if last.1 > 0 {
                last.1 -= 1;
                self.pay(s, loser, winner, 1, to);
            }
        }
        s.ones = ones;
    }

    pub(super) fn pay(&mut self, s: &mut Scratch, loser: u32, winner: u32, amount: u32, to: u8) {
        if amount == 0 { return; }
        self.tokens[loser as usize] -= amount;
        self.events.moved += amount;
        match to {
            law::GROUND => {
                self.ground[loser as usize] += amount;
                self.moved(loser, loser, amount, trace::TO_GROUND);
            }
            law::AROUND => self.spread(s, loser, amount),
            _ => {
                s.gain[winner as usize] += amount;
                self.moved(loser, winner, amount, trace::PAID);
            }
        }
    }

    /// Hands tokens out evenly to the neighbours of a place.
    pub(super) fn spread(&mut self, s: &mut Scratch, place: u32, amount: u32) {
        let links = &self.links[place as usize];
        let n = links.len() as u32;
        if n == 0 {
            s.gain[place as usize] += amount;
            return;
        }
        let each = amount / n;
        if each > 0 {
            for l in links { s.gain[l.to as usize] += each; }
        }
        let first = below(mix2(self.luck ^ 0x51, self.id[place as usize] ^ amount as u64), n);
        for k in 0..amount % n {
            s.gain[links[((first + k) % n) as usize].to as usize] += 1;
        }
        if let Some(t) = &mut self.trace {
            for k in 0..n {
                let one = each + ((k + n - first) % n < amount % n) as u32;
                if one > 0 { t.moves.push((place, self.links[place as usize][k as usize].to, one, trace::PAID)); }
            }
        }
    }

    /// Everyone puts down all its free tokens at once: evenly on what it
    /// marked 2, else on what it marked 1, else on its own place.
    pub(super) fn place_stakes(&mut self, s: &mut Scratch) {
        s.stakes.clear();
        for a in 0..self.live.len() {
            let i = self.live[a];
            let u = i as usize;
            let degree = self.links[u].len();
            let budget = match self.law.cost {
                law::LOCKED => self.tokens[u].saturating_sub(degree as u32),
                _ => self.tokens[u],
            };
            if budget == 0 { continue; }
            let home = self.minds[u].table[mind::HOME + means(self.tokens[u], degree)];
            let (mut twos, mut ones) = (0, 0);
            for l in &self.links[u] {
                twos += (l.did == 2) as u32;
                ones += (l.did == 1) as u32;
            }
            let mark = if twos > 0 || home == 2 { 2 } else { 1 };
            let at_home = home == mark || (mark == 1 && ones == 0);
            // What must stay at home stays there before the rest is dealt.
            let kept = (self.spec.keep as u64 * budget as u64).div_ceil(1000) as u32;
            let all = budget;
            let budget = budget - kept;
            let targets = if mark == 2 { twos } else { ones } + at_home as u32;
            let each = budget / targets;
            let mut spare = budget % targets;
            // Spare tokens go to targets in the order of chance.
            let mut bar = u64::MAX;
            if spare > 0 {
                let own = self.luck ^ self.id[u];
                s.targets.clear();
                if at_home { s.targets.push((mix2(own, 3), NONE)); }
                for l in &self.links[u] {
                    if l.did == mark { s.targets.push((mix2(own, self.id[l.to as usize]), l.to)); }
                }
                bar = s.targets.select_nth_unstable(spare as usize - 1).1 .0;
                spare = 1;
            }
            let own = self.luck ^ self.id[u];
            if at_home || kept > 0 {
                let amount = kept + if at_home { each + (spare > 0 && mix2(own, 3) <= bar) as u32 } else { 0 };
                if amount > 0 {
                    s.stakes.push(Stake { from: i, on: i, amount });
                    self.moved(i, i, amount, trace::STAKED);
                }
            }
            for k in 0..degree {
                let l = self.links[u][k];
                if l.did != mark { continue; }
                let amount = each + (spare > 0 && mix2(own, self.id[l.to as usize]) <= bar) as u32;
                if amount > 0 {
                    s.stakes.push(Stake { from: i, on: l.to, amount });
                    self.links[u][k].stake = amount;
                    self.links[u][k].used = true;
                    self.moved(i, l.to, amount, trace::STAKED);
                }
            }
            self.tokens[u] -= all;
        }
    }

    /// Stakes meet on links.
    pub(super) fn settle_links(&mut self, s: &mut Scratch) {
        for k in &s.stakes { s.gain[k.from as usize] += k.amount; }
        for &i in &self.live { self.tokens[i as usize] += std::mem::take(&mut s.gain[i as usize]); }
        s.ones.clear();
        for a in 0..self.live.len() {
            let i = self.live[a];
            for k in 0..self.links[i as usize].len() {
                let l = self.links[i as usize][k];
                if self.id[i as usize] > self.id[l.to as usize] { continue; }
                let theirs = self.links[l.to as usize][l.rev as usize].stake;
                if l.stake == theirs && (theirs == 0 || self.law.decide != law::LOTTERY) { continue; }
                let mine_wins = if self.law.decide == law::LOTTERY && l.stake > 0 && theirs > 0 {
                    let h = mix2(self.luck ^ self.id[i as usize], self.id[l.to as usize]);
                    race(mix(h), l.stake) < race(mix(h ^ 1), theirs)
                } else {
                    l.stake > theirs
                };
                let (winner, loser, lost) = if mine_wins { (i, l.to, theirs) } else { (l.to, i, l.stake) };
                if self.law.lost == law::BACK {
                    s.ones.push((loser, winner, 0));
                } else if lost > 0 {
                    let tie = mix2(self.luck ^ self.id[loser as usize], self.id[winner as usize]);
                    s.worst[loser as usize].offer(lost, winner, tie);
                    self.pay(s, loser, winner, lost, self.law.lost);
                }
            }
        }
        if self.law.lost == law::BACK { self.pay_ones(s, law::WINNER); }
    }

    /// Stakes meet on places. The winner's mind moves in.
    pub(super) fn settle_places(&mut self, s: &mut Scratch) {
        let slots = self.id.len();
        s.top.clear();
        s.top.resize(slots, NOBODY);
        let lottery = self.law.decide == law::LOTTERY;
        let coalition = self.law.decide == law::COALITION;
        let heads = self.spec.has(law::HEADS);
        let (home, away) = lowest(self.spec.weigh, 1000);
        if lottery {
            s.ticket.clear();
            s.ticket.resize(slots, f64::INFINITY);
        }
        if coalition {
            s.lead.clear();
            s.lead.resize(slots, NOBODY);
            s.joined.clear();
            s.joined.resize(slots, 0);
        }
        for k in &s.stakes {
            let on = k.on as usize;
            let tie = mix2(self.luck ^ self.id[on], self.id[k.from as usize]);
            // Where home counts one and a half times: three for each token at home, two for each from outside.
            let amount = k.amount * if on == k.from as usize { home } else { away };
            if lottery {
                let ticket = race(tie, amount);
                if ticket < s.ticket[on] {
                    s.ticket[on] = ticket;
                    s.top[on] = Best { amount, who: k.from, tie };
                }
            } else {
                s.top[on].offer(amount, k.from, tie);
                if coalition && k.on != k.from {
                    let c = compare(s.start[k.from as usize], s.start[on]);
                    if self.minds[k.from as usize].table[mind::JOIN + c] == 1 {
                        s.joined[on] += if heads { 1 } else { amount };
                        s.lead[on].offer(amount, k.from, tie);
                    }
                }
            }
        }
        if coalition {
            for &i in &self.live {
                let i = i as usize;
                if s.joined[i] > if heads { 1 } else { s.top[i].amount } { s.top[i] = s.lead[i]; }
            }
        }
        let stakes = std::mem::take(&mut s.stakes);
        for k in &stakes {
            let on = k.on as usize;
            let winner = s.top[on].who;
            if winner == k.from || self.law.lost == law::WINNER {
                s.gain[on] += k.amount;
                if k.on != k.from { self.events.moved += k.amount; }
            } else {
                match self.law.lost {
                    law::BACK => {
                        s.gain[k.from as usize] += k.amount;
                        self.moved(k.on, k.from, k.amount, trace::PAID);
                    }
                    law::GROUND => {
                        self.ground[on] += k.amount;
                        self.moved(k.on, k.on, k.amount, trace::TO_GROUND);
                        self.events.moved += k.amount;
                    }
                    _ => {
                        self.spread(s, k.on, k.amount);
                        self.events.moved += k.amount;
                    }
                }
            }
            if winner != k.from && k.on != k.from {
                let tie = mix2(self.luck ^ self.id[k.from as usize], self.id[on]);
                s.worst[k.from as usize].offer(k.amount, k.on, tie);
            }
        }
        s.stakes = stakes;
        let mut moving: Vec<(u32, u32, u64)> = vec![];
        for &j in &self.live {
            let w = s.top[j as usize].who;
            if w != NONE && w != j {
                let luck = mix2(self.luck ^ 0xC0, self.id[j as usize]);
                moving.push((j, w, luck));
            }
        }
        let moving: Vec<(u32, Mind)> = moving.into_iter().map(|(j, w, luck)| (j, self.copied(w as usize, luck))).collect();
        for (j, mind) in moving {
            self.minds[j as usize] = mind;
            self.since[j as usize] = self.clock;
            s.conquered[j as usize] = true;
            self.events.conquests += 1;
            self.moved(s.top[j as usize].who, j, 0, trace::MIND);
        }
    }

    /// Who lost takes over the mind of the one it lost most to, now and then.
    /// All at once, so a mind goes one link far in a step.
    pub(super) fn catch(&mut self, s: &Scratch) {
        let mut moving: Vec<(u32, u32, u64)> = vec![];
        for &i in &self.live {
            let from = s.worst[i as usize].who;
            let luck = mix2(self.luck ^ 0xCA, self.id[i as usize]);
            if from == NONE || !rare(luck, self.spec.more[law::CATCH]) { continue; }
            moving.push((i, from, mix2(luck, 1)));
        }
        let moving: Vec<(u32, u32, Mind)> = moving.into_iter().map(|(i, from, luck)| (i, from, self.copied(from as usize, luck))).collect();
        for (i, from, mind) in moving {
            self.minds[i as usize] = mind;
            self.since[i as usize] = self.clock;
            self.events.conquests += 1;
            self.moved(from, i, 0, trace::MIND);
        }
    }

    pub(super) fn change_minds(&mut self) {
        for a in 0..self.live.len() {
            let i = self.live[a];
            let luck = mix2(self.luck ^ 0x11F, self.id[i as usize]);
            if !rare(luck, self.spec.more[law::LIVING]) { continue; }
            self.minds[i as usize] = if self.minds[i as usize].kind == mind::BRAIN { let brain = self.minds[i as usize].clone(); self.mutated(&brain, true) } else { self.minds[i as usize].copy(0, mix2(luck, 1), &self.usage) };
        }
    }

    // ---------------------------- stakes of any size

    pub(super) fn kept(&self, tokens: u32) -> u32 { if self.r.keep_home > 0.0 && tokens > 0 { ((self.r.keep_home * tokens as f64).ceil() as u32).max(1) } else { 0 } }

    /// Everybody divides its tokens as it likes between its own place and its
    /// neighbours'. Who takes a place gets all that was staked there, and its mind moves in.
    pub(super) fn contest_by_shares(&mut self, s: &mut Scratch) {
        for &i in &self.live { for l in &mut self.links[i as usize] { l.used = false; } }
        if !self.r.game { return; }
        // Small minds mark their neighbours first, and stake on whom they marked.
        if !self.r.parts.minds || self.spec.rival.is_some() { self.look(); self.show("look"); }
        let l = &mut Look::default();
        let view = self.view();
        let n = self.id.len();
        let live: Vec<usize> = self.live.iter().map(|&i| i as usize).collect();
        self.talk(&view, l);
        let mut post = vec![];
        let (mut offers, mut revolts): (Offers, Offers) = (vec![vec![]; n], vec![vec![]; n]);
        if self.r.allocation == Allocation::Full {
            // Whole islands may stake as one: then an agent's stakes wait until all of its island have said what they want.
            type Waiting = (usize, Vec<u32>, Vec<f64>, Vec<f64>, bool);
            let mut waiting: BTreeMap<u32, Vec<Waiting>> = BTreeMap::new();
            for &i in &live {
                self.candidates(i, l);
                self.ask(i, &view, l, None);
                self.write(i, l, &mut post);
                let tokens = self.tokens[i];
                if tokens == 0 { continue; }
                let scores: Vec<f64> = l.said.chunks_exact(self.first.heads.all).map(|y| y[STAKE]).collect();
                let spread = l.mean(STAKE_MODE, self.first.heads.all) > l.mean(STAKE_MODE + 1, self.first.heads.all);
                let flags = if self.r.allow_revolutions { l.said.chunks_exact(self.first.heads.all).map(|y| share_of_first(y[self.first.heads.revolt], y[self.first.heads.revolt + 1])).collect() } else { vec![0.0; l.who.len()] };
                self.first.counts.spreads += spread as u64;
                if self.r.islands && self.r.islands_tokens == IslandTokens::Island {
                    waiting.entry(self.more[i].island).or_default().push((i, l.who.clone(), scores, flags, spread));
                    continue;
                }
                let stake = tokens - self.kept(tokens);
                let stakes = if spread { apportion(&scores, stake) } else { let mut all = vec![0; scores.len()]; all[first_best(&scores)] = stake; all };
                self.lay(i, &l.who, stakes, &flags, &mut offers, &mut revolts);
            }
            for all in waiting.into_values() {
                let mut weights = vec![];
                for (_, _, scores, _, spread) in &all {
                    let mut w: Vec<f64> = scores.iter().map(|s| s.max(0.0)).collect();
                    if !spread { let sum = w.iter().sum(); w.fill(0.0); w[first_best(scores)] = sum; }
                    weights.extend(w);
                }
                let pile = all.iter().map(|w| { let t = self.tokens[w.0]; t - self.kept(t) }).sum();
                let (dealt, mut from) = (apportion(&weights, pile), 0);
                for (i, who, _, flags, _) in &all {
                    self.lay(*i, who, dealt[from..from + who.len()].to_vec(), flags, &mut offers, &mut revolts);
                    from += who.len();
                }
            }
        } else {
            self.place_in_rounds(&view, l, &mut post, &mut offers, &mut revolts);
        }

        let mut next: Vec<(usize, Option<Mind>, u32, u32)> = vec![];
        let hurt = self.law.steps();
        for &i in &live {
            let own = self.more[i].island;
            if offers[i].is_empty() { next.push((i, None, own, NONE)); continue; }
            let me = self.number[i];
            let (winner, by_revolt, island) = if self.r.islands { self.island_winner(me, &offers[i], &revolts[i]) } else {
                let (w, by) = self.winner(me, &offers[i], &revolts[i]);
                (w, by, NONE)
            };
            self.first.counts.won += (winner != me) as u64;
            // For links that step on by our rule: whom everybody lost most to.
            if hurt {
                s.conquered[i] = winner != me;
                for &(from, lost) in offers[i].iter().filter(|o| o.0 != winner && o.0 != me) {
                    let from = self.spot(from);
                    s.worst[from].offer(lost, i as u32, mix2(self.luck ^ self.id[from], self.id[i]));
                }
            }
            self.first.counts.revolts += by_revolt as u64;
            let mind = self.minds[self.spot(winner)].clone();
            next.push(if self.r.islands { if island != own { (i, Some(mind), island, winner) } else { (i, None, own, winner) } }
                else if winner != me { (i, Some(if self.r.mutate_on_replication { self.mutated(&mind, false) } else { mind }), own, winner) }
                else { (i, None, own, winner) });
        }
        for (i, mind, island, taker) in next {
            if let Some(mind) = mind {
                if self.minds[i].name != mind.name { self.since[i] = self.clock; }
                self.minds[i] = mind;
                self.events.conquests += 1;
            }
            let own = amount_of(&offers[i], self.number[i]);
            (self.more[i].before, self.more[i].taker) = (self.tokens[i], taker);
            (self.tokens[i], self.more[i].island) = (offers[i].iter().map(|o| o.1).sum(), island);
            self.events.moved += self.tokens[i] - own;
            if self.r.sense_last_game { self.more[i].staked = std::mem::take(&mut offers[i]); }
        }
        self.deliver(post);
    }

    /// What follows on a contest once the dead are gone.
    pub(super) fn after_the_game(&mut self) {
        if !self.r.game { return self.forget_words(); }
        if self.r.islands { self.settle_islands(); }
        if self.r.wealth_guard == WealthGuard::Level { self.level(); }
        if self.r.islands {
            match self.r.islands_mutation {
                IslandMutation::Island => for members in self.islands().into_values() {
                    let brain = self.minds[members[0]].clone();
                    let brain = self.mutated(&brain, false);
                    for i in members { self.minds[i] = brain.clone(); }
                },
                IslandMutation::Node => { self.leave(); self.settle_islands(); }
                _ => {}
            }
        } else if !self.r.mutate_on_replication && (self.r.parts.contested || self.r.parts.births) {
            for a in 0..self.live.len() {
                let i = self.live[a] as usize;
                let mind = self.minds[i].clone();
                self.minds[i] = self.mutated(&mind, false);
            }
        }
        self.forget_words();
    }

    /// Puts an agent's stakes down, with what it keeps at home.
    pub(super) fn lay(&mut self, i: usize, who: &[u32], mut stakes: Vec<u32>, flags: &[f64], offers: &mut Offers, revolts: &mut Offers) {
        let tokens = self.tokens[i];
        for c in 1..who.len() {
            let j = self.spot(who[c]);
            let most = if self.r.locks && !self.brain(i).opens(self.brain(j)) { 0 }
                else if self.r.wealth_guard == WealthGuard::Limit && !(self.r.islands && self.more[i].island == self.more[j].island) { self.tokens[j] } else { u32::MAX };
            let over = stakes[c].saturating_sub(most);
            stakes[c] -= over;
            stakes[0] += over;
        }
        stakes[0] += self.kept(tokens);
        self.first.counts.home += stakes[0] as u64;
        self.first.counts.staked += tokens as u64;
        for (c, &v) in who.iter().enumerate() {
            if stakes[c] == 0 { continue; }
            let j = self.spot(v);
            offers[j].push((who[0], stakes[c]));
            let flagged = (flags[c] * stakes[c] as f64).floor() as u32;
            if flagged > 0 { revolts[j].push((who[0], flagged)); }
            if c > 0 { self.mark(who[0], v); }
        }
    }

    /// Who takes a place, out of the stakes on it, and whether by a revolt.
    pub(super) fn winner(&mut self, place: u32, offers: &[(u32, u32)], revolts: &[(u32, u32)]) -> (u32, bool) {
        let separate = self.r.revolt_tokens == RevoltTokens::Separate;
        let mut claims: Vec<(u32, f64)> = offers.iter().map(|&(u, n)| (u, (n - if separate { amount_of(revolts, u) } else { 0 }) as f64 * if u == place { self.r.incumbency } else { 1.0 })).collect();
        if self.r.pool != Pool::Off && claims.len() > 1 { claims = self.pooled(place, claims); }
        self.decide(claims, revolts)
    }

    pub(super) fn decide(&mut self, mut claims: Vec<(u32, f64)>, revolts: &[(u32, u32)]) -> (u32, bool) {
        if self.r.contest == Contest::Lottery {
            claims.sort_by_key(|c| c.0);
            let weights: Vec<f64> = claims.iter().map(|c| c.1).collect();
            return (claims[self.chance.weighted(&weights)].0, false);
        }
        let most = claims.iter().map(|c| c.1).fold(f64::MIN, f64::max);
        let top: Vec<u32> = claims.iter().filter(|c| c.1 == most).map(|c| c.0).collect();
        let hegemon = top[self.chance.pick(top.len())];
        let mut mob: Vec<(u32, u32)> = revolts.iter().filter(|r| r.0 != hegemon).copied().collect();
        mob.sort_by_key(|m| m.1);
        let heads = self.r.wealth_guard == WealthGuard::Heads;
        let weight = |n: u32| if heads { 1.0 } else { n as f64 };
        let all: f64 = mob.iter().map(|m| weight(m.1)).sum();
        let (mut lower, mut k) = (0.0, 0);
        while k < mob.len() {
            let from = k;
            while k < mob.len() && mob[k].1 == mob[from].1 { lower += weight(mob[k].1); k += 1; }
            if lower > all - lower + if heads { 1.0 } else { most } { return (mob[from + self.chance.pick(k - from)].0, true); }
        }
        (hegemon, false)
    }

    /// Stakes of one side as one offer, made by the owner of the place or else by the side's largest staker.
    pub(super) fn pooled(&self, place: u32, mut claims: Vec<(u32, f64)>) -> Vec<(u32, f64)> {
        claims.sort_by_key(|c| c.0);
        let own = self.side(self.spot(place));
        let mut sides: Vec<(u64, u32, f64, f64)> = vec![];
        for (u, n) in claims {
            let side = self.side(self.spot(u));
            match sides.iter_mut().find(|s| s.0 == side) {
                Some(s) => { s.3 += n; if side != own && n > s.2 { (s.1, s.2) = (u, n); } }
                None => sides.push((side, if side == own { place } else { u }, n, n)),
            }
        }
        sides.into_iter().map(|s| (s.1, s.3)).collect()
    }

    /// Token for token across each link from the richer to the poorer.
    pub(super) fn level(&mut self) {
        let links: Vec<_> = self.ties().collect();
        for k in self.chance.order(links.len()) {
            let (a, b) = links[k];
            let (x, y) = (self.held(a), self.held(b));
            if x.abs_diff(y) < 2 { continue; }
            let (rich, poor) = if x > y { (a, b) } else { (b, a) };
            *self.purse(rich) -= 1;
            *self.purse(poor) += 1;
        }
    }
}
