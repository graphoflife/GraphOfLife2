//! Food runs downhill, tokens wear off, and tokens are passed on. The first Graph of Life had none of this.

use super::*;

impl World {
    /// Everybody eats one token of the food at its place, or dams the place.
    pub(super) fn eat(&mut self, s: &mut Scratch) {
        s.dams.clear();
        s.dams.resize(self.id.len(), false);
        for a in 0..self.live.len() {
            let i = self.live[a] as usize;
            if self.minds[i].table[mind::HOME + means(self.tokens[i], self.links[i].len())] == mind::DAM {
                s.dams[i] = true;
            } else if self.food(i, self.trade[i]) > 0 {
                self.add_food(i, self.trade[i], -1);
                self.tokens[i] += 1;
            }
        }
    }

    /// The food of one kind at a place. Where there is only one, it is kind 0, and everybody asks for that.
    #[inline(always)]
    pub(super) fn food(&self, i: usize, kind: u8) -> u32 {
        if !self.spec.two_foods() { self.ground[i] } else if kind == 0 { self.ground[i] - self.second[i] } else { self.second[i] }
    }

    #[inline(always)]
    pub(super) fn add_food(&mut self, i: usize, kind: u8, n: i32) {
        self.ground[i] = self.ground[i].wrapping_add_signed(n);
        if kind == 1 && self.spec.two_foods() { self.second[i] = self.second[i].wrapping_add_signed(n); }
    }

    /// Each place without a dam passes one token of food to the neighbour with
    /// the least food, if that has less. All look before the first token moves.
    /// Two kinds of food run each by itself.
    pub(super) fn run_downhill(&mut self, s: &mut Scratch) {
        for kind in 0..1 + self.spec.two_foods() as u8 { self.run_kind(s, kind); }
        if self.spec.has(law::VEINS) { self.fit_veins(); }
    }

    /// A link that was full gets wider by one. One that was not gets narrower
    /// by one, with the chance with which tokens wear off.
    pub(super) fn fit_veins(&mut self) {
        for a in 0..self.live.len() {
            let i = self.live[a];
            for k in 0..self.links[i as usize].len() {
                let l = self.links[i as usize][k];
                if i > l.to { continue; }
                let (u, back) = (l.to as usize, l.rev as usize);
                let full = l.full || self.links[u][back].full;
                let key = mix2(self.luck ^ 0x7E1, self.id[i as usize].wrapping_add(self.id[u]));
                let width = if full { l.width.saturating_add(1) } else if l.width > 1 && rare(key, self.spec.wear) { l.width - 1 } else { l.width };
                for (at, end) in [(i as usize, k), (u, back)] {
                    let l = &mut self.links[at][end];
                    (l.width, l.full) = (width, false);
                }
            }
        }
    }

    pub(super) fn run_kind(&mut self, s: &mut Scratch, kind: u8) {
        let mut has = std::mem::take(&mut s.count);
        has.clear();
        has.extend((0..self.id.len()).map(|i| self.food(i, kind)));
        s.pairs.clear();
        for a in 0..self.live.len() {
            let i = self.live[a];
            let u = i as usize;
            if has[u] == 0 || s.dams[u] { continue; }
            if self.spec.has(law::VEINS) {
                // Over every link that leads down, the lowest first: as much as
                // it is wide, but at most half of the difference.
                s.order.clear();
                for (k, l) in self.links[u].iter().enumerate().filter(|(_, l)| has[l.to as usize] < has[u]) {
                    s.order.push(((has[l.to as usize] as u64) << 32 | mix2(self.luck ^ self.id[u], self.id[l.to as usize] ^ 0xF1 ^ kind as u64) >> 32, k as u32));
                }
                s.order.sort_unstable();
                let mut left = has[u];
                for &(_, k) in &s.order {
                    let l = &mut self.links[u][k as usize];
                    let amount = (l.width as u32).min((has[u] - has[l.to as usize]).div_ceil(2)).min(left);
                    if amount == 0 { break; }
                    left -= amount;
                    l.used = true;
                    l.full |= amount == l.width as u32;
                    s.pairs.push((amount as u64, i, l.to));
                }
                continue;
            }
            let Some(k) = self.lowest(i, &has, has[u] - 1, 0xF1 ^ kind as u64) else { continue };
            self.links[u][k].used = true;
            s.pairs.push((1, i, self.links[u][k].to));
        }
        for at in 0..s.pairs.len() {
            let (n, from, to) = s.pairs[at];
            self.add_food(from as usize, kind, -(n as i32));
            self.add_food(to as usize, kind, n as i32);
            self.moved(from, to, n as u32, trace::FOOD);
            self.events.moved += n as u32;
        }
        s.count = has;
    }

    /// Each token an agent holds falls off with a small chance (`rare`) and is
    /// food from then on: at its own place, or at its neighbours', one token
    /// each, beginning with the one that has the least food.
    /// With two trades it is food for the other one.
    pub(super) fn wear_off(&mut self, s: &mut Scratch) {
        s.gain.fill(0);
        // What falls of the second kind; `gain` holds all of it.
        s.count.clear();
        s.count.resize(self.id.len(), 0);
        // With springs, all comes up there: dealt round them, beginning with one drawn by chance.
        let mut springs: Vec<u32> = if self.spec.has(law::SPRINGS) { self.live.iter().flat_map(|&i| (0..self.springs[i as usize]).map(move |_| i)).collect() } else { vec![] };
        springs.sort_by_key(|&i| self.id[i as usize]);
        let mut next = [0, 1].map(|kind| below(mix2(self.luck ^ 0x5E0, kind), springs.len().max(1) as u32) as usize);
        for a in 0..self.live.len() {
            let i = self.live[a];
            let u = i as usize;
            let own = self.luck ^ self.id[u];
            let luck = mix2(own, 0xEA);
            let fallen = (0..self.tokens[u] as u64).filter(|&k| rare(luck.wrapping_add(k), self.spec.wear)).count() as u32;
            if fallen == 0 { continue; }
            self.tokens[u] -= fallen;
            self.events.moved += fallen;
            let degree = self.links[u].len();
            let kind = 1 - self.trade[u].min(1);
            let second = (self.spec.two_foods() && kind == 1) as u32;
            if !springs.is_empty() {
                for _ in 0..fallen {
                    let at = &mut next[second as usize];
                    let to = springs[*at];
                    *at = (*at + 1) % springs.len();
                    s.gain[to as usize] += 1;
                    s.count[to as usize] += second;
                    self.moved(i, to, 1, trace::FOOD);
                }
                continue;
            }
            if self.law.lost != law::AROUND || degree == 0 {
                s.gain[u] += fallen;
                s.count[u] += fallen * second;
                self.moved(i, i, fallen, trace::TO_GROUND);
                continue;
            }
            s.order.clear();
            for (k, l) in self.links[u].iter().enumerate() {
                let tie = mix2(own, self.id[l.to as usize] ^ 0xF3);
                s.order.push(((self.food(l.to as usize, kind) as u64) << 32 | tie >> 32, k as u32));
            }
            s.order.sort_unstable();
            for n in 0..fallen as usize {
                let l = &mut self.links[u][s.order[n % degree].1 as usize];
                l.used = true;
                let to = l.to;
                s.gain[to as usize] += 1;
                s.count[to as usize] += second;
                self.moved(i, to, 1, trace::FOOD);
            }
        }
        for &i in &self.live {
            self.ground[i as usize] += s.gain[i as usize];
            self.second[i as usize] += s.count[i as usize];
        }
    }

    /// Which link leads to the neighbour that has the least, if that is at most
    /// `limit`. Between equals chance decides.
    #[inline(always)]
    pub(super) fn lowest(&self, i: u32, has: &[u32], limit: u32, salt: u64) -> Option<usize> {
        let mut best = (limit, 0u64, None);
        for (k, l) in self.links[i as usize].iter().enumerate() {
            let theirs = has[l.to as usize];
            if theirs > best.0 { continue; }
            let tie = mix2(self.luck ^ self.id[i as usize], self.id[l.to as usize] ^ salt);
            if theirs < best.0 || best.2.is_none() || tie > best.1 { best = (theirs, tie, Some(k)); }
        }
        best.2
    }

    /// Everyone passes one token to its poorest neighbour, if that makes the two more equal.
    pub(super) fn pass_on(&mut self, s: &mut Scratch) {
        for &i in &self.live { s.gain[i as usize] = 0; }
        s.count.clear();
        s.count.resize(self.id.len(), 0);
        for a in 0..self.live.len() {
            let i = self.live[a] as usize;
            let mine = self.tokens[i];
            if mine < 2 { continue; }
            if let Some(k) = self.lowest(i as u32, &self.tokens, mine - 2, 0x9) {
                let l = &mut self.links[i][k];
                l.used = true;
                s.gain[l.to as usize] += 1;
                s.count[i] = 1;
                self.events.moved += 1;
                let to = l.to;
                self.moved(i as u32, to, 1, trace::PAID);
            }
        }
        for &i in &self.live {
            let i = i as usize;
            self.tokens[i] = self.tokens[i] + s.gain[i] - s.count[i];
        }
    }
}
