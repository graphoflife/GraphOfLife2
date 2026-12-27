//! Who dies, what becomes of the gap it leaves, and who gets what it held.

use super::*;

impl World {
    /// Chance says who dies of old age. The neighbours share what it held, all
    /// at the same moment. So of two neighbours that die at once each inherits
    /// from the other. With nobody around there are no heirs, and it lives on.
    pub(super) fn grow_old(&mut self, s: &mut Scratch) {
        s.gain.clear();
        s.gain.resize(self.id.len(), 0);
        for a in 0..self.live.len() {
            let i = self.live[a];
            let u = i as usize;
            if !rare(mix2(self.luck ^ 0xA6E, self.id[u]), self.spec.more[law::AGE]) || self.links[u].is_empty() { continue; }
            // Where food runs, the food stays food: the richest neighbour gets it, as always.
            let all = if self.law.flows() { std::mem::take(&mut self.tokens[u]) } else { self.empty(i) };
            self.events.moved += all;
            self.spread(s, i, all);
        }
        for &i in &self.live { self.tokens[i as usize] += s.gain[i as usize]; }
    }

    /// Takes everything from a place, and leaves no food there.
    pub(super) fn empty(&mut self, i: u32) -> u32 {
        self.second[i as usize] = 0;
        std::mem::take(&mut self.tokens[i as usize]) + std::mem::take(&mut self.ground[i as usize])
    }

    pub(super) fn remove(&mut self, i: u32) {
        while let Some(k) = self.links[i as usize].len().checked_sub(1) { self.part(i, k); }
        self.free.push(i);
        if self.named { let at = self.number[i as usize]; if at != NONE { self.at[at as usize] = NONE; } }
        self.homeless += std::mem::take(&mut self.springs[i as usize]) as u32;
        self.events.deaths += 1;
    }

    pub(super) fn bury(&mut self, s: &mut Scratch) {
        s.order.clear();
        // Where food runs, who has worn off is dead, whatever lies at its place.
        let flows = self.law.flows();
        for &i in &self.live {
            if self.tokens[i as usize] == 0 && (flows || self.ground[i as usize] == 0) {
                s.order.push((mix2(self.luck ^ 0xDE, self.id[i as usize]), i));
            }
        }
        if s.order.is_empty() { return; }
        s.order.sort_unstable();
        s.conquered.clear();
        s.conquered.resize(self.id.len(), false);
        for at in 0..s.order.len() {
            let i = s.order[at].1;
            let around: Vec<u32> = self.links[i as usize].iter().map(|l| l.to).collect();
            let heir = |w: &World| around.iter().copied().max_by_key(|&x| {
                (w.tokens[x as usize], mix2(w.luck ^ w.id[i as usize], w.id[x as usize]))
            });
            let food = self.ground[i as usize];
            if food > 0 {
                // The richest neighbour gets the food. With nobody around it stays, and so does the agent.
                let Some(h) = heir(self) else { continue };
                self.ground[i as usize] = 0;
                self.ground[h as usize] += food;
                self.second[h as usize] += std::mem::take(&mut self.second[i as usize]);
                self.events.moved += food;
                self.moved(i, h, food, trace::FOOD);
            }
            s.conquered[i as usize] = true;
            if self.springs[i as usize] > 0 {
                if let Some(h) = heir(self) { self.springs[h as usize] += std::mem::take(&mut self.springs[i as usize]); }
            }
            self.remove(i);
            match self.law.death {
                law::JOIN_HANDS | law::TRIANGLE_SHARED => {
                    for pair in around.windows(2) {
                        if self.find(pair[0], pair[1]).is_none() { self.join(pair[0], pair[1]); }
                    }
                }
                law::ONE_HEIR | law::MERGE | law::TWO_LINKS | law::TRIANGLE | law::NO_PASSAGE => {
                    let heir = heir(self);
                    for &x in &around {
                        let h = heir.unwrap();
                        if x != h && self.find(x, h).is_none() { self.join(h, x); }
                    }
                }
                _ => {}
            }
        }
        let gone = &s.conquered;
        self.live.retain(|&i| !gone[i as usize]);
    }

    /// Who has more links than tokens lets go of the extra ones, or hands them
    /// to a neighbour with room.
    pub(super) fn make_room(&mut self, s: &mut Scratch) {
        s.order.clear();
        for &i in &self.live {
            if self.links[i as usize].len() as u32 > self.tokens[i as usize] {
                s.order.push((mix2(self.luck ^ 0x40, self.id[i as usize]), i));
            }
        }
        if s.order.is_empty() { return; }
        s.order.sort_unstable();
        s.stamp.clear();
        s.stamp.resize(self.id.len(), NONE);
        for at in 0..s.order.len() {
            let (key, i) = s.order[at];
            let u = i as usize;
            let mut extra = (self.links[u].len() as u32).saturating_sub(self.tokens[u]);
            if self.law.death == law::LARGEST_PIECE {
                while extra > 0 {
                    extra -= 1;
                    let d = self.links[u].len() as u32;
                    self.part(i, below(mix2(key, extra as u64), d) as usize);
                }
                continue;
            }
            if self.law.death == law::MERGE {
                // Which links go is chance, among those that stood here before.
                s.targets.clear();
                s.targets.extend(self.links[u].iter().map(|l| (mix2(key, self.id[l.to as usize]), l.to)));
                s.targets.sort_unstable();
                for &(_, x) in s.targets.iter().take(extra as usize) {
                    if let Some(k) = self.find(i, x) { self.part_or_merge(i, k); }
                }
                continue;
            }
            if extra == 0 { continue; }
            for l in &self.links[u] { s.stamp[l.to as usize] = i; }
            let mut k = below(key, self.links[u].len() as u32) as usize;
            let mut tries = self.links[u].len();
            while extra > 0 && tries > 0 {
                tries -= 1;
                k %= self.links[u].len();
                let x = self.links[u][k].to;
                if self.links[x as usize].iter().any(|c| s.stamp[c.to as usize] == i) {
                    s.stamp[x as usize] = NONE;
                    self.part(i, k);
                    extra -= 1;
                } else {
                    k += 1;
                }
            }
            if extra == 0 { continue; }
            // No link left that may go. The neighbour with the most room takes some.
            let Some(y) = self.links[u].iter().map(|l| l.to).max_by_key(|&y| {
                (self.tokens[y as usize] as i64 - self.links[y as usize].len() as i64, self.id[y as usize])
            }) else { continue };
            let mut k = 0;
            while extra > 0 && k < self.links[u].len() && self.room(y) {
                let x = self.links[u][k].to;
                if x == y {
                    k += 1;
                    continue;
                }
                self.part(i, k);
                if self.find(x, y).is_none() { self.join(y, x); }
                extra -= 1;
            }
        }
        self.forget_merged();
    }

    /// An agent with two links, to two that are not linked, only passes between
    /// them. If it is poorer than both it goes, and they are linked instead: no
    /// agent has more links than before. Its tokens are halved between them.
    pub(super) fn close_passages(&mut self, s: &mut Scratch) {
        s.pairs.clear();
        for &i in &self.live {
            let [a, b] = self.links[i as usize][..] else { continue };
            let rank = |i: u32| (self.tokens[i as usize], mix2(self.luck ^ 0x71, self.id[i as usize]));
            if rank(i) < rank(a.to) && rank(i) < rank(b.to) { s.pairs.push((mix2(self.luck ^ 0x72, self.id[i as usize]), i, a.to)); }
        }
        s.pairs.sort_unstable();
        for at in 0..s.pairs.len() {
            let (key, i, a) = s.pairs[at];
            let b = self.links[i as usize].iter().map(|l| l.to).find(|&x| x != a).unwrap();
            if self.find(a, b).is_some() { continue; }
            let all = self.empty(i);
            let (more, less) = if (mix(key) & 1 == 1) == (self.id[a as usize] < self.id[b as usize]) { (a, b) } else { (b, a) };
            self.moved(i, more, all.div_ceil(2), trace::TAKEN_IN);
            self.moved(i, less, all / 2, trace::TAKEN_IN);
            self.tokens[more as usize] += all.div_ceil(2);
            self.tokens[less as usize] += all / 2;
            self.events.moved += all;
            self.springs[more as usize] += std::mem::take(&mut self.springs[i as usize]);
            self.remove(i);
            self.merged.push(i);
            self.join(a, b);
        }
        self.forget_merged();
    }

    /// Whoever stands in no triangle and is poorer than all its neighbours goes.
    /// No two neighbours are the poorest at once, so this is one step of news.
    pub(super) fn hold_by_triangles(&mut self, s: &mut Scratch) {
        s.order.clear();
        for &i in &self.live {
            let links = &self.links[i as usize];
            let rank = |i: u32| (self.tokens[i as usize], mix2(self.luck ^ 0x71, self.id[i as usize]));
            if links.is_empty() || links.iter().any(|l| rank(l.to) < rank(i)) { continue; }
            if links.iter().any(|l| self.share(i, l.to)) { continue; }
            s.order.push((mix2(self.luck ^ 0x72, self.id[i as usize]), i));
        }
        s.order.sort_unstable();
        for at in 0..s.order.len() {
            let i = s.order[at].1;
            let mut around: Vec<u32> = self.links[i as usize].iter().map(|l| l.to).collect();
            if self.law.death == law::TRIANGLE {
                let into = around.iter().copied().max_by_key(|&x| (self.tokens[x as usize], mix2(self.luck ^ 0x73, self.id[x as usize])));
                self.merge(i, into.unwrap());
                continue;
            }
            // The tokens go round, one by one, in an order that is chance; what lay on the ground too.
            around.sort_by_cached_key(|&x| mix2(self.luck ^ 0x74 ^ self.id[i as usize], self.id[x as usize]));
            let all = self.empty(i);
            let n = around.len() as u32;
            for (k, &x) in around.iter().enumerate() {
                self.tokens[x as usize] += all / n + ((k as u32) < all % n) as u32;
            }
            self.events.moved += all;
            self.remove(i);
            self.merged.push(i);
            for pair in around.windows(2) {
                if self.find(pair[0], pair[1]).is_none() { self.join(pair[0], pair[1]); }
            }
        }
        self.forget_merged();
    }

    /// Who hangs on a single link is taken in by that neighbour. Who comes to
    /// hang on one only now waits for the next step.
    pub(super) fn take_in(&mut self, s: &mut Scratch) {
        s.order.clear();
        for &i in &self.live {
            if self.degree(i) == 1 { s.order.push((mix2(self.luck ^ 0x2F, self.id[i as usize]), i)); }
        }
        s.order.sort_unstable();
        for at in 0..s.order.len() {
            let i = s.order[at].1;
            if self.degree(i) == 1 { self.merge(i, self.links[i as usize][0].to); }
        }
        self.forget_merged();
    }

    /// Who has no link left is linked to one of all the others, by chance.
    pub(super) fn meet_strangers(&mut self) {
        let n = self.live.len() as u32;
        if n < 2 { return; }
        for a in 0..n {
            let i = self.live[a as usize];
            if !self.links[i as usize].is_empty() { continue; }
            let other = below(mix2(self.luck ^ 0x57, self.id[i as usize]), n - 1);
            self.join(i, self.live[(other + (other >= a) as u32) as usize]);
        }
    }

    /// Pieces drift about and touch. Now and then an agent meets one other out
    /// of all, by chance. If both have room, the two are linked. Neither knows
    /// whether the other belongs to the same piece (tree K2).
    pub(super) fn meet(&mut self) {
        let n = self.live.len() as u32;
        if n < 2 || self.spec.meet == 0 { return; }
        for a in 0..n {
            let i = self.live[a as usize];
            let id = self.id[i as usize];
            if below(mix2(self.luck ^ 0x58, id), 1 << 16) >= self.spec.meet || !self.room(i) { continue; }
            let other = below(mix2(self.luck ^ 0x59, id), n - 1);
            let j = self.live[(other + (other >= a) as u32) as usize];
            if self.room(j) && self.find(i, j).is_none() { self.join(i, j); }
        }
    }

    /// Says in `place` which piece every agent is in, by one of its agents, and
    /// tells of each piece: that agent, its size and its lowest name.
    pub(super) fn mark_pieces(&self, s: &mut Scratch, mut tell: impl FnMut(u32, usize, u64)) {
        s.place.clear();
        s.place.resize(self.id.len(), NONE);
        let mut stack: Vec<u32> = vec![];
        for &root in &self.live {
            if s.place[root as usize] != NONE { continue; }
            let (mut size, mut least) = (0usize, u64::MAX);
            s.place[root as usize] = root;
            stack.push(root);
            while let Some(i) = stack.pop() {
                size += 1;
                least = least.min(self.id[i as usize]);
                for l in &self.links[i as usize] {
                    if s.place[l.to as usize] == NONE {
                        s.place[l.to as usize] = root;
                        stack.push(l.to);
                    }
                }
            }
            tell(root, size, least);
        }
    }

    /// Trial: small pieces that break off die (tree I10). Of what was one
    /// network at the start of a step, the largest piece lives on, and so does
    /// every other with more than `crumb` agents. The tokens of a piece that
    /// dies go to those it broke off from. If `crumb` is small, its members can
    /// see all of it, so this rule needs no view of the whole network.
    pub(super) fn crumbs_die(&mut self, s: &mut Scratch) {
        if self.spec.crumb == 0 || self.cuts.is_empty() || self.live.is_empty() { return; }
        let mut size = vec![(0usize, 0u64); self.id.len()];
        let mut count = 0;
        self.mark_pieces(s, |root, n, least| { size[root as usize] = (n, least); count += 1; });
        if count == 1 { return; }
        // What hung together before the cuts of this step; the dead count too.
        let mut of: Vec<u32> = (0..self.id.len() as u32).map(|i| if s.place[i as usize] == NONE { i } else { s.place[i as usize] }).collect();
        for &(a, b) in &self.cuts {
            let (a, b) = (root(&mut of, a), root(&mut of, b));
            of[a as usize] = b;
        }
        let mut best = vec![NONE; self.id.len()];
        for &i in self.live.iter().filter(|&&i| s.place[i as usize] == i) {
            let b = &mut best[root(&mut of, i) as usize];
            let ((n, least), old) = (size[i as usize], if *b == NONE { (0, 0) } else { size[*b as usize] });
            if n > old.0 || (n == old.0 && least < old.1) { *b = i; }
        }
        let stays: Vec<bool> = (0..self.id.len() as u32).map(|i| {
            s.place[i as usize] == i && (size[i as usize].0 > self.spec.crumb as usize || best[root(&mut of, i) as usize] == i)
        }).collect();
        let falls_to = self.beside(s, |piece| stays[piece as usize]);
        let live = std::mem::take(&mut self.live);
        let mut lost = std::collections::BTreeMap::new();
        for &i in &live {
            let piece = s.place[i as usize];
            if stays[piece as usize] { continue; }
            let has = self.tokens[i as usize] + self.ground[i as usize];
            let all: &mut (u32, u32) = lost.entry(piece).or_default();
            *all = (all.0 + 1, all.1 + has);
            self.events.culled += has;
            self.empty(i);
            self.remove(i);
        }
        self.live = live;
        self.live.retain(|&i| stays[s.place[i as usize] as usize]);
        self.dropped.extend(lost.values());
        for (piece, (_, tokens)) in lost { self.tokens[falls_to[piece as usize] as usize] += tokens; }
    }

    /// The original rule, and the one that is not local: only the largest
    /// piece lives on. The tokens of the others fall to survivors at random.
    pub(super) fn keep_largest(&mut self, s: &mut Scratch) {
        if self.events.cut == 0 && self.events.deaths == 0 && !self.r.parts.births || self.live.is_empty() { return; }
        let mut best = (0usize, 0u64, NONE);
        self.mark_pieces(s, |root, size, least| if size > best.0 || (size == best.0 && least < best.1) { best = (size, least, root); });
        if best.0 == self.live.len() { return; }
        if self.spec.trial == law::SEWN { return self.sew(s); }
        let falls_to = if self.spec.trial == law::IN_PLACE { self.beside(s, |piece| piece == best.2) } else { vec![] };
        let mut pool = 0;
        let live = std::mem::take(&mut self.live);
        let mut sizes = std::collections::BTreeMap::new();
        for &i in live.iter().filter(|&&i| s.place[i as usize] != best.2) {
            let piece: &mut (u32, u32) = sizes.entry(s.place[i as usize]).or_default();
            piece.0 += 1;
            piece.1 += self.tokens[i as usize] + self.ground[i as usize];
        }
        self.dropped.extend(sizes.values());
        for &i in &live {
            if s.place[i as usize] == best.2 { continue; }
            pool += self.empty(i);
            self.remove(i);
        }
        self.live = live;
        self.live.retain(|&i| s.place[i as usize] == best.2);
        self.events.culled += pool;
        if self.spec.trial == law::IN_PLACE {
            for (piece, (_, tokens)) in sizes { self.tokens[falls_to[piece as usize] as usize] += tokens; }
            return;
        }
        let n = self.live.len() as u32;
        for k in 0..pool {
            let i = self.live[below(mix2(self.luck ^ 0xC1, k as u64), n) as usize];
            self.tokens[i as usize] += 1;
            self.moved(NONE, i, 1, trace::RAIN);
        }
    }

    /// Trial: ties pieces together again where they broke apart. `place` holds
    /// the piece of every agent. A dead agent is stood in for by a link
    /// between those who were around it.
    pub(super) fn sew(&mut self, s: &mut Scratch) {
        let mut of: Vec<u32> = (0..self.id.len() as u32).map(|i| if s.place[i as usize] == NONE { i } else { s.place[i as usize] }).collect();
        let alive = |i: u32| s.place[i as usize] != NONE;
        let cuts = std::mem::take(&mut self.cuts);
        // The dead who stood together leave one gap.
        for &(a, b) in cuts.iter().filter(|c| !alive(c.0) && !alive(c.1)) {
            let (a, b) = (root(&mut of, a), root(&mut of, b));
            of[a as usize] = b;
        }
        let mut gaps: std::collections::HashMap<u32, Vec<(u64, u32)>> = Default::default();
        let mut ties = vec![];
        for &(a, b) in &cuts {
            match (alive(a), alive(b)) {
                (true, true) => ties.push((a, b)),
                (true, false) => gaps.entry(root(&mut of, b)).or_default().push((self.id[a as usize], a)),
                (false, true) => gaps.entry(root(&mut of, a)).or_default().push((self.id[b as usize], b)),
                _ => {}
            }
        }
        for around in gaps.values_mut() {
            around.sort_unstable();
            ties.extend(around.windows(2).map(|p| (p[0].1, p[1].1)));
        }
        let key = |w: &World, (a, b): (u32, u32)| mix2(w.luck ^ 0x5E, w.id[a as usize].wrapping_add(w.id[b as usize]));
        ties.sort_by_cached_key(|&t| key(self, t));
        for (a, b) in ties {
            let (ra, rb) = (root(&mut of, a), root(&mut of, b));
            if ra != rb {
                of[ra as usize] = rb;
                self.join(a, b);
            }
        }
        self.cuts = cuts;
    }

    /// Trial: for every piece that goes, the agent of one that stays which it broke off from.
    /// A piece that hung on another one is handed on with it.
    pub(super) fn beside(&self, s: &Scratch, stays: impl Fn(u32) -> bool) -> Vec<u32> {
        let piece = |i: u32| if s.place[i as usize] == NONE { i } else { s.place[i as usize] };
        let mut cuts: Vec<(u32, u32)> = self.cuts.iter().flat_map(|&(a, b)| [(a, b), (b, a)]).collect();
        cuts.sort_by_cached_key(|&(a, b)| mix2(self.luck ^ 0xFA ^ self.id[a as usize], self.id[b as usize]));
        let mut to = vec![NONE; self.id.len()];
        loop {
            let mut more = false;
            for &(a, b) in &cuts {
                let from = if stays(piece(a)) { a } else { to[piece(a) as usize] };
                let b = piece(b);
                if from != NONE && !stays(b) && to[b as usize] == NONE {
                    to[b as usize] = from;
                    more = true;
                }
            }
            if !more { return to; }
        }
    }

    // ---------------------------- the rules of the first Graph of Life

    /// The poor and the old die, pieces that broke off too, and what the dead held goes to the living.
    pub(super) fn clean_up(&mut self) {
        let fixed = self.r.network == Network::Fixed;
        let (limit, now) = (self.r.max_age, self.clock);
        // Who has no tokens but something on the ground at its place picks that up. Where food runs, food is no tokens.
        let flows = self.law.flows();
        let all = || self.live.iter().map(|&i| i as usize);
        let mut dying: Vec<u32> = all().filter(|&i| self.tokens[i] == 0 && !fixed && (flows || self.ground[i] == 0)).map(|i| self.number[i]).collect();
        let mut aged: Vec<u32> = all().filter(|&i| self.tokens[i] > 0 && limit > 0 && now - self.born[i] >= limit).map(|i| self.number[i]).collect();
        let mut pool = if self.r.source == Source::Node { 0 } else { self.r.tokens_created_per_phase } + std::mem::take(&mut self.first.upkeep_pool);
        if !aged.is_empty() && self.r.buy_life {
            // A life past its end is bought, a token an iteration.
            if self.first.life_paid == now { aged.clear(); } else {
                self.first.life_paid = now;
                aged.retain(|&u| {
                    let held = &mut self.tokens[self.at[u as usize] as usize];
                    let pays = *held >= 2;
                    if pays { *held -= 1; pool += 1; }
                    !pays
                });
            }
        }
        self.first.counts.starved += dying.len() as u64;
        self.first.counts.aged += aged.len() as u64;
        dying.extend(aged);
        dying.sort_unstable();
        let local = self.r.redistribution == Heirs::Local;
        let mut estates: BTreeMap<u32, u32> = BTreeMap::new();
        let mut heirs_of_source: Option<Vec<(u32, u32)>> = None;
        if self.r.mend_on_death {
            // One after another, each gap closed before the next.
            let mut pending: BTreeSet<u32> = dying.iter().copied().collect();
            for &u in &dying {
                self.release(&BTreeSet::from([u]));
                self.leave_food(u, &pending);
                let held = self.held(u);
                if local { pool += self.flow(&BTreeMap::from([(u, held)]), &pending); } else { estates.insert(u, held); pool += held; }
                pending.remove(&u);
                if u == self.first.source {
                    heirs_of_source = Some(self.near_of(u).filter(|v| !pending.contains(v)).map(|v| (v, self.held(v))).collect());
                    self.first.source = NONE;
                }
                let near = self.unlink(u);
                self.close(near);
            }
            dying.clear();
        }
        let mut doomed: BTreeSet<u32> = dying.into_iter().collect();
        if self.r.cull == Cull::Largest && !fixed {
            let off = self.cut_off(&doomed);
            self.first.counts.cut_off += off.len() as u64;
            if let Some(h) = &mut heirs_of_source { h.retain(|h| !off.contains(&h.0)); }
            doomed.extend(off);
        }
        if let Some(h) = heirs_of_source { self.first.source = self.heir(h); }
        self.release(&doomed);
        for &u in &doomed { self.leave_food(u, &doomed); }
        if local {
            let held = doomed.iter().map(|&u| (u, self.held(u))).collect();
            pool += self.flow(&held, &doomed);
        } else {
            for &u in &doomed { let held = self.held(u); estates.insert(u, held); pool += held; }
        }
        if doomed.contains(&self.first.source) {
            let heirs = self.near_of(self.first.source).filter(|v| !doomed.contains(v)).map(|v| (v, self.held(v))).collect();
            self.first.source = self.heir(heirs);
        }
        for &u in &doomed { self.unlink(u); }

        let live = std::mem::take(&mut self.live);
        self.live = live.iter().copied().filter(|&i| !self.more[i as usize].dead).collect();
        for i in live {
            let u = i as usize;
            if !self.more[u].dead { continue; }
            self.at[self.number[u] as usize] = NONE;
            (self.tokens[u], self.ground[u], self.second[u]) = (0, 0, 0);
            // Slots of the dead are used again, but not by this step's newborn, so none of them inherits a mind or words.
            self.more[u] = More::default();
            self.free.push(i);
            self.events.deaths += 1;
        }
        if self.live.is_empty() {
            let brain = self.new_mind();
            let island = if self.r.islands { self.new_island() } else { NONE };
            let one = self.register(self.r.total_tokens, brain, NONE, island);
            if self.r.source == Source::Node { self.first.source = one; }
        } else if pool > 0 { self.share_out(pool, &estates); }
    }

    /// What lies at the place of who goes: food goes to its richest neighbour that stays. Without one, and where food does not run, it counts as tokens.
    fn leave_food(&mut self, u: u32, doomed: &BTreeSet<u32>) {
        let i = self.spot(u);
        if self.ground[i] == 0 { return; }
        let (all, second) = (std::mem::take(&mut self.ground[i]), std::mem::take(&mut self.second[i]));
        let heir = if self.law.flows() { self.near(i).filter(|v| !doomed.contains(v)).max_by_key(|&v| (self.held(v), v)) } else { None };
        match heir {
            Some(h) => { let h = self.spot(h); self.ground[h] += all; self.second[h] += second; }
            None => self.tokens[i] += all,
        }
    }

    /// Takes an agent out of the network. Says who its neighbours were.
    pub(super) fn unlink(&mut self, u: u32) -> Vec<u32> {
        let i = self.spot(u);
        self.more[i].dead = true;
        let near: Vec<u32> = self.near(i).collect();
        while let Some(k) = self.links[i].len().checked_sub(1) { self.part(i as u32, k); }
        self.homeless += std::mem::take(&mut self.springs[i]) as u32;
        near
    }

    /// Everybody outside the first of the largest pieces, once the doomed are gone.
    pub(super) fn cut_off(&self, doomed: &BTreeSet<u32>) -> Vec<u32> {
        let mut piece: Vec<u32> = vec![NONE; self.id.len()];
        let mut out = vec![true; self.id.len()];
        for &i in &self.live { out[i as usize] = self.more[i as usize].dead || doomed.contains(&self.number[i as usize]); }
        let (mut best, mut pieces, mut todo) = ((0, NONE), 0, vec![]);
        for &i in &self.live {
            let i = i as usize;
            if out[i] || piece[i] != NONE { continue; }
            let mut size = 0;
            piece[i] = pieces;
            todo.push(i);
            while let Some(a) = todo.pop() {
                size += 1;
                for l in &self.links[a] {
                    let j = l.to as usize;
                    if !out[j] && piece[j] == NONE { piece[j] = pieces; todo.push(j); }
                }
            }
            if size > best.0 { best = (size, pieces); }
            pieces += 1;
        }
        self.live.iter().map(|&i| i as usize).filter(|&i| !out[i] && piece[i] != best.1).map(|i| self.number[i]).collect()
    }

    /// Where links hold a token: it goes to the end that lives on, or between two doomed to one of them.
    pub(super) fn release(&mut self, doomed: &BTreeSet<u32>) {
        if !self.r.link_token { return; }
        let links: BTreeSet<(u32, u32)> = doomed.iter().flat_map(|&u| self.near_of(u).map(move |v| key(u, v))).collect();
        for (a, b) in links {
            let end = if doomed.contains(&a) && doomed.contains(&b) { if self.chance.pick(2) == 0 { a } else { b } } else if doomed.contains(&a) { b } else { a };
            *self.purse(end) += 1;
        }
    }

    /// The richest of these gets the source.
    pub(super) fn heir(&mut self, of: Vec<(u32, u32)>) -> u32 {
        let most = of.iter().map(|h| h.1).max().unwrap_or(0);
        let mut tied: Vec<u32> = of.into_iter().filter(|h| h.1 == most).map(|h| h.0).collect();
        tied.sort_unstable();
        match tied.len() { 0 => NONE, 1 => tied[0], n => tied[self.chance.pick(n)] }
    }

    /// The neighbours of a dead agent close in a ring round the gap: each group of
    /// them that is linked already gets a link to the next, at the one with the fewest links.
    pub(super) fn close(&mut self, near: Vec<u32>) {
        let mut groups: Vec<Vec<u32>> = vec![];
        for x in near {
            let mut touched: Vec<usize> = (0..groups.len()).filter(|&g| groups[g].iter().any(|&y| self.linked(x, y))).collect();
            if touched.is_empty() { groups.push(vec![x]); continue; }
            let keep = touched.remove(0);
            groups[keep].push(x);
            for g in touched { let more = std::mem::take(&mut groups[g]); groups[keep].extend(more); }
        }
        groups.retain(|g| !g.is_empty());
        let n = groups.len();
        for k in 0..if n >= 3 { n } else { n.saturating_sub(1) } {
            let least = |g: &[u32]| *g.iter().min_by_key(|&&z| (self.links_of(z), z)).unwrap();
            let (a, b) = (least(&groups[k]), least(&groups[(k + 1) % n]));
            self.make_link(a, b);
        }
    }

    /// What the doomed held runs to the nearest of the living, also over links lost in this phase. Says what found no way.
    pub(super) fn flow(&mut self, estates: &BTreeMap<u32, u32>, doomed: &BTreeSet<u32>) -> u32 {
        let mut extra: HashMap<u32, Vec<u32>> = HashMap::new();
        for &(a, b) in &self.first.lapsed {
            if self.lives(a) && self.lives(b) { extra.entry(a).or_default().push(b); extra.entry(b).or_default().push(a); }
        }
        let around = |w: &World, u: u32| -> BTreeSet<u32> { w.near_of(u).chain(extra.get(&u).into_iter().flatten().copied()).collect() };
        let mut region = BTreeSet::new();
        let mut todo: Vec<u32> = estates.iter().filter(|e| *e.1 > 0).map(|e| *e.0).collect();
        while let Some(u) = todo.pop() { if region.insert(u) { todo.extend(around(self, u).into_iter().filter(|v| doomed.contains(v) && !region.contains(v))); } }
        let mut far: BTreeMap<u32, u32> = BTreeMap::new();
        let mut wave: Vec<u32> = region.iter().copied().filter(|&u| around(self, u).iter().any(|v| !doomed.contains(v))).collect();
        for &u in &wave { far.insert(u, 1); }
        while !wave.is_empty() {
            let mut next = vec![];
            for u in wave {
                for v in around(self, u) { if region.contains(&v) && !far.contains_key(&v) { far.insert(v, far[&u] + 1); next.push(v); } }
            }
            wave = next;
        }
        let mut carry: BTreeMap<u32, u32> = estates.iter().filter(|e| *e.1 > 0).map(|e| (*e.0, *e.1)).collect();
        for &u in estates.keys() { *self.purse(u) = 0; }
        let mut order: Vec<(u32, u32)> = far.iter().map(|(&u, &d)| (u, d)).collect();
        order.sort_by_key(|&(u, d)| (std::cmp::Reverse(d), u));
        for (u, d) in order {
            let Some(amount) = carry.remove(&u).filter(|&n| n > 0) else { continue };
            let onward: Vec<u32> = around(self, u).into_iter().filter(|v| if d == 1 { !doomed.contains(v) } else { far.get(v) == Some(&(d - 1)) }).collect();
            let n = onward.len() as u32;
            let (share, left) = (amount / n, (amount % n) as usize);
            let lucky: Vec<usize> = if left > 0 { self.chance.order(onward.len()).into_iter().take(left).collect() } else { vec![] };
            for (k, v) in onward.into_iter().enumerate() {
                let n = share + lucky.contains(&k) as u32;
                if n == 0 { continue; }
                if doomed.contains(&v) { *carry.entry(v).or_insert(0) += n; } else { *self.purse(v) += n; }
            }
        }
        let mut rest = 0;
        for (u, amount) in carry {
            let parent = self.more[self.spot(u)].parent;
            if !doomed.contains(&parent) && self.lives(parent) { *self.purse(parent) += amount; } else { rest += amount; }
        }
        rest
    }

    pub(super) fn deal_to_all(&mut self, pool: u32) {
        let got = self.chance.deal(pool, self.live.len());
        for (&i, extra) in self.live.iter().zip(got) { self.tokens[i as usize] += extra; }
    }

    /// What the dead held, by the rule of the world.
    pub(super) fn share_out(&mut self, mut pool: u32, estates: &BTreeMap<u32, u32>) {
        let (n, now) = (self.live.len(), self.clock);
        let weights: Vec<f64> = match self.r.redistribution {
            Heirs::Uniform | Heirs::Local => return self.deal_to_all(pool),
            Heirs::Poorest => return self.fill_from_below(pool),
            Heirs::ByTokens => self.live.iter().map(|&i| self.tokens[i as usize] as f64).collect(),
            Heirs::Newborns => self.live.iter().map(|&i| (self.born[i as usize] == now && self.more[i as usize].parent != NONE) as u32 as f64).collect(),
            Heirs::Parents => {
                let mut w = vec![0.0; self.id.len()];
                for &i in &self.live { let parent = self.more[i as usize].parent; if self.born[i as usize] == now && self.lives(parent) { w[self.spot(parent)] += 1.0; } }
                self.live.iter().map(|&i| w[i as usize]).collect()
            }
            Heirs::Children => {
                let mut heirs: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
                for &i in &self.live { let parent = self.more[i as usize].parent; if estates.contains_key(&parent) { heirs.entry(parent).or_default().push(i as usize); } }
                for (dead, kids) in heirs {
                    let estate = estates[&dead];
                    if estate == 0 { continue; }
                    let got = self.chance.deal(estate, kids.len());
                    for (i, extra) in kids.into_iter().zip(got) { self.tokens[i] += extra; }
                    pool -= estate;
                }
                if pool > 0 { self.deal_to_all(pool); }
                return;
            }
        };
        let heirs: Vec<usize> = (0..n).filter(|&i| weights[i] > 0.0 || self.r.redistribution == Heirs::ByTokens).collect();
        if weights.iter().all(|&w| w == 0.0) { return self.deal_to_all(pool); }
        let weights: Vec<f64> = heirs.iter().map(|&i| weights[i]).collect();
        let got = self.chance.deal_by(pool, &weights);
        for (k, extra) in heirs.into_iter().zip(got) { self.tokens[self.live[k] as usize] += extra; }
    }

    /// Raises the poorest to one level, as high as the pool reaches.
    pub(super) fn fill_from_below(&mut self, pool: u32) {
        let held: Vec<u64> = self.live.iter().map(|&i| self.tokens[i as usize] as u64).collect();
        let least = *held.iter().min().unwrap();
        let (mut low, mut high) = (least, least + pool as u64);
        let cost = |level: u64| held.iter().map(|&h| level.saturating_sub(h)).sum::<u64>();
        while low < high {
            let level = (low + high).div_ceil(2);
            if cost(level) <= pool as u64 { low = level; } else { high = level - 1; }
        }
        let rest = (pool as u64 - cost(low)) as usize;
        for (&i, &h) in self.live.iter().zip(&held) { self.tokens[i as usize] += low.saturating_sub(h) as u32; }
        if rest > 0 {
            let level: Vec<usize> = (0..held.len()).filter(|&i| held[i] <= low).collect();
            for k in self.chance.take(rest, &level) { self.tokens[self.live[k] as usize] += 1; }
        }
    }
}
