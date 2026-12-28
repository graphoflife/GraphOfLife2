//! Which links go, which come, and who pays for them.

use super::look::yes_or_no;
use super::*;

impl World {
    /// Everybody meets a neighbour of a neighbour, by chance, and may pay it a
    /// token for a link. The token is the room the other needs for it, so only
    /// the buyer must have room. All decide before the first pays.
    pub(super) fn buy(&mut self, s: &mut Scratch) {
        s.pairs.clear();
        if self.r.parts.minds { self.first.seen = Some(Arc::new(self.view())); }
        for at in 0..self.live.len() {
            let i = self.live[at];
            let (t, d) = (self.tokens[i as usize], self.links[i as usize].len() as u32);
            if d == 0 || t < 2 || (self.law.cost != law::FREE && t < d + 2) { continue; }
            let key = mix2(self.luck ^ 0x5B, self.id[i as usize]);
            let Some(met) = self.stranger(i, key) else { continue };
            // By chance: the answer is for one, the link goes to another.
            let from = if self.spec.trial == law::BLIND {
                let Some(other) = self.stranger(i, mix2(key, 8)) else { continue };
                other
            } else { met };
            if self.says_yes(mind::BUY, i, t, d, 0, met, 0) { s.pairs.push((key, i, from)); }
        }
        s.pairs.sort_unstable();
        for at in 0..s.pairs.len() {
            let (_, i, x) = s.pairs[at];
            if self.find(i, x).is_some() { continue; }
            self.tokens[i as usize] -= 1;
            self.tokens[x as usize] += 1;
            self.events.moved += 1;
            self.moved(i, x, 1, trace::PAID);
            self.join(i, x);
        }
    }

    /// A neighbour's neighbour drawn by chance, if it is a stranger and alive.
    pub(super) fn stranger(&self, i: u32, key: u64) -> Option<u32> {
        let near = &self.links[i as usize];
        let there = &self.links[near[below(mix(key), near.len() as u32) as usize].to as usize];
        let x = there[below(mix(key ^ 1), there.len() as u32) as usize].to;
        (x != i && self.tokens[x as usize] > 0 && self.find(i, x).is_none()).then_some(x)
    }

    /// A loser lets go of the neighbour it lost most to, and takes one of that
    /// neighbour's neighbours instead. With nothing to lose, everyone moves one
    /// link a step.
    pub(super) fn step_on(&mut self, s: &mut Scratch) {
        s.pairs.clear();
        for &i in &self.live {
            let u = i as usize;
            if u >= s.worst.len() { continue; }
            let key = mix2(self.luck ^ 0x57, self.id[u]);
            if !self.law.fights() {
                let d = self.links[u].len() as u32;
                if d > 0 { s.pairs.push((key, i, self.links[u][below(mix(key), d) as usize].to)); }
            } else if s.worst[u].who != NONE && !s.conquered[u] {
                s.pairs.push((key, i, s.worst[u].who));
            }
        }
        s.pairs.sort_unstable();
        for at in 0..s.pairs.len() {
            let (key, i, j) = s.pairs[at];
            let Some(k) = self.find(i, j) else { continue };
            let there = &self.links[j as usize];
            let x = there[below(mix(key ^ 1), there.len() as u32) as usize].to;
            if x == i || !self.room(x) || self.find(i, x).is_some() { continue; }
            self.part(i, k);
            self.join(i, x);
        }
    }

    pub(super) fn cut_unused(&mut self, s: &mut Scratch) {
        s.pairs.clear();
        for a in 0..self.live.len() {
            let i = self.live[a] as usize;
            for k in 0..self.links[i].len() {
                let l = self.links[i][k];
                self.links[i][k].idle = !l.used && !self.links[l.to as usize][l.rev as usize].used;
            }
        }
        let key = |w: &World, a: u32, b: u32| mix2(w.luck ^ 0xCC, w.id[a as usize].wrapping_add(w.id[b as usize]));
        // Where food runs, links age like tokens: only some of the unused go in each step.
        let stays = |w: &World, a: u32, b: u32| w.law.flows() && !rare(mix(key(w, a, b)), w.spec.wear);
        if matches!(self.law.death, law::LARGEST_PIECE | law::MERGE) {
            for &i in &self.live {
                for l in &self.links[i as usize] {
                    if l.idle && self.id[i as usize] < self.id[l.to as usize] {
                        if !stays(self, i, l.to) { s.pairs.push((key(self, i, l.to), i, l.to)); }
                    }
                }
            }
        } else {
            // A link may go only if its ends stay joined through a common
            // neighbour. Of a triangle that is idle all round only the side
            // with the highest key goes, so the network never falls apart.
            s.stamp.clear();
            s.stamp.resize(self.id.len(), NONE);
            s.place.resize(self.id.len(), 0);
            for &i in &self.live {
                let mine = &self.links[i as usize];
                let owns = |l: &Link| {
                    let d = self.links[l.to as usize].len();
                    l.idle && (mine.len(), self.id[i as usize]) > (d, self.id[l.to as usize])
                };
                if !mine.iter().any(owns) { continue; }
                for (k, l) in mine.iter().enumerate() {
                    s.stamp[l.to as usize] = i;
                    s.place[l.to as usize] = k as u32;
                }
                for l in mine.iter().filter(|l| owns(l)) {
                    let own = key(self, i, l.to);
                    let safe = self.links[l.to as usize].iter().any(|c| {
                        s.stamp[c.to as usize] == i
                            && (!c.idle || key(self, l.to, c.to) < own)
                            && (!mine[s.place[c.to as usize] as usize].idle || key(self, i, c.to) < own)
                    });
                    if safe && !stays(self, i, l.to) { s.pairs.push((own, i, l.to)); }
                }
            }
        }
        s.pairs.sort_unstable();
        for at in 0..s.pairs.len() {
            let (_, i, j) = s.pairs[at];
            let Some(k) = self.find(i, j) else { continue };
            if self.law.death == law::MERGE { self.part_or_merge(i, k); } else { self.part(i, k); }
        }
        if self.law.death == law::MERGE { self.forget_merged(); }
    }

    /// Whether two agents have a neighbour in common.
    pub(super) fn share(&self, a: u32, b: u32) -> bool {
        let (few, other) = if self.degree(a) <= self.degree(b) { (a, b) } else { (b, a) };
        self.links[few as usize].iter().any(|l| l.to != other && self.find(l.to, other).is_some())
    }

    /// Cuts a link if its ends stay joined through a common neighbour. If not,
    /// the poorer end goes into the richer, so the network never falls apart.
    pub(super) fn part_or_merge(&mut self, a: u32, k: usize) {
        let b = self.links[a as usize][k].to;
        if self.share(a, b) { return self.part(a, k); }
        let rank = |i: u32| (self.tokens[i as usize], mix2(self.luck ^ 0x3E, self.id[i as usize]));
        if rank(a) < rank(b) { self.merge(a, b) } else { self.merge(b, a) }
    }

    /// One agent goes into a neighbour, with its tokens and its links. It stays
    /// in `live` until `forget_merged`.
    pub(super) fn merge(&mut self, gone: u32, into: u32) {
        let around: Vec<u32> = self.links[gone as usize].iter().map(|l| l.to).collect();
        let (g, i) = (gone as usize, into as usize);
        self.moved(gone, into, self.tokens[g] + self.ground[g], trace::TAKEN_IN);
        self.events.moved += self.tokens[g];
        self.tokens[i] += std::mem::take(&mut self.tokens[g]);
        self.ground[i] += std::mem::take(&mut self.ground[g]);
        self.second[i] += std::mem::take(&mut self.second[g]);
        self.springs[i] += std::mem::take(&mut self.springs[g]);
        self.remove(gone);
        self.merged.push(gone);
        for x in around {
            if x != into && self.find(x, into).is_none() { self.join(into, x); }
        }
    }

    pub(super) fn forget_merged(&mut self) {
        if self.merged.is_empty() { return; }
        let gone: std::collections::HashSet<u32> = self.merged.drain(..).collect();
        self.live.retain(|i| !gone.contains(i));
    }

    // ---------------------------- the large rules

    /// A link made in play. Where links hold a token its maker pays it, and without one there is no link.
    pub(super) fn make_link(&mut self, maker: u32, other: u32) -> bool {
        if self.r.link_token && maker != other && !self.linked(maker, other) {
            if self.held(maker) < 1 { return false; }
            *self.purse(maker) -= 1;
        }
        self.tie(maker, other);
        true
    }

    /// Links over which nothing went for too long, in order.
    pub(super) fn stale(&self) -> Vec<(u32, u32)> {
        let oldest = self.first.phase + 1 - if self.r.inactive_window == Window::Phase { 1 } else { 2 };
        let now = self.clock as i32;
        let is = |t: &Link| match self.r.link_upkeep {
            Upkeep::PaidOnly => t.paid < now,
            Upkeep::PaidOrUsed => t.active < oldest && t.paid < now,
            Upkeep::Off => t.active < oldest,
        };
        let need = self.r.prune_needs;
        let mut gone: Vec<Vec<bool>> = if need > 0 { self.links.iter().map(|l| vec![false; l.len()]).collect() } else { vec![] };
        let mut out = vec![];
        for &i in &self.live {
            let (i, mine) = (i as usize, &self.links[i as usize]);
            for (k, t) in mine.iter().enumerate() {
                let to = self.number[t.to as usize];
                if to < self.number[i] || !is(t) { continue; }
                if need > 0 {
                    // Only if both ends share so many neighbours, over links that stay.
                    let j = t.to as usize;
                    let other = &self.links[j];
                    let (mut x, mut y, mut shared) = (0, 0, 0);
                    while x < mine.len() && y < other.len() {
                        match self.number[mine[x].to as usize].cmp(&self.number[other[y].to as usize]) {
                            std::cmp::Ordering::Less => x += 1,
                            std::cmp::Ordering::Greater => y += 1,
                            std::cmp::Ordering::Equal => { shared += (!gone[i][x] && !gone[j][y]) as usize; x += 1; y += 1; }
                        }
                    }
                    if shared < need { continue; }
                    gone[i][k] = true;
                    gone[j][t.rev as usize] = true;
                }
                out.push((self.number[i], to));
            }
        }
        out
    }

    /// Lets links go. The token a link held goes to one of its ends.
    pub(super) fn lapse(&mut self, mut links: Vec<(u32, u32)>) {
        links.sort_unstable();
        if self.r.link_token {
            for &(a, b) in &links { let end = if self.chance.pick(2) == 0 { a } else { b }; *self.purse(end) += 1; }
        }
        for &(a, b) in &links { self.untie(a, b); }
        self.first.lapsed.extend(links);
    }

    /// A token a link, the one it wants most first, and never the last token.
    pub(super) fn pay_upkeep(&mut self, mut wanted: Vec<(u32, f64, u32)>) {
        wanted.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
        let now = self.clock as i32;
        for (payer, _, other) in wanted {
            if !self.linked(payer, other) || self.held(payer) < 2 { continue; }
            *self.purse(payer) -= 1;
            if self.r.upkeep_to == UpkeepTo::End { *self.purse(other) += 1; } else { self.first.upkeep_pool += 1; }
            for (a, b) in [(payer, other), (other, payer)] { let i = self.spot(a); let k = self.tie_of(i, b).unwrap(); self.links[i][k].paid = now; }
        }
    }

    /// Agents look for strangers: in one go (`Jump`, `Reach`), or with a scout that takes one step in a turn (`Walk`, `Roam`).
    /// With `Jump` and `Walk` every step costs a token, which the agent there gets. With `Reach` and `Roam` the tokens
    /// of an agent only say how far it can get. A free scout that has gone so far begins anew at home.
    /// `Explore` and `ExploreFree` are walks in one go that look around at every step, see `explore`.
    pub(super) fn search(&mut self, mut searches: BTreeMap<u32, u32>, l: &mut Look) {
        let walk = matches!(self.r.link_search, Search::Walk | Search::Roam);
        if walk { for &i in &self.live { let i = i as usize; if self.more[i].scout != NONE { searches.entry(self.number[i]).or_insert(0); } } }
        if searches.is_empty() { return; }
        let view = self.view();
        if matches!(self.r.link_search, Search::Explore | Search::ExploreFree) {
            for u in searches.into_keys() { self.explore(u, &view, l); }
            return;
        }
        let pays = matches!(self.r.link_search, Search::Walk | Search::Jump);
        for (u, steps) in searches {
            let mut here = if walk && self.lives(self.more[self.spot(u)].scout) { self.more[self.spot(u)].scout } else { u };
            if self.r.link_search == Search::Roam {
                let at = self.spot(u);
                if here == u || steps > 0 && self.more[at].walked >= self.held(u) { here = u; self.more[at].walked = 0; }
            }
            let steps = if pays { steps.min(self.held(u).saturating_sub(1)) } else { steps };
            for _ in 0..steps {
                let Some(next) = self.search_step(u, here, &view, l) else { break };
                here = next;
                if pays { *self.purse(u) -= 1; *self.purse(here) += 1; }
                if self.r.link_search == Search::Roam { let at = self.spot(u); self.more[at].walked += 1; }
            }
            let at = self.spot(u);
            self.more[at].scout = NONE;
            if here == u || self.linked(u, here) || !self.would_link(u, here, &view, l) {
                if walk && here != u { self.more[at].scout = here; }
                continue;
            }
            let agreed = self.r.link_consent == Consent::Forced || self.would_link(here, u, &view, l);
            if agreed && !self.full(u) && !self.full(here) { self.make_link(u, here); }
            self.first.counts.strangers += self.linked(u, here) as u64;
        }
    }

    /// Walks from home, at most as many links as it has tokens. At every step it looks at who is there: if that is a
    /// stranger it likes, and the stranger agrees, they are linked and the walk is over. With `Explore` each step costs a
    /// token, which the agent there gets, but never the last one. With `ExploreFree` nobody pays. Returns the steps it went.
    pub(super) fn explore(&mut self, u: u32, view: &View, l: &mut Look) -> u32 {
        let pays = self.r.link_search == Search::Explore;
        let most = if pays { self.held(u).saturating_sub(1) } else { self.held(u) };
        let mut here = u;
        for step in 1..=most {
            let Some(next) = self.search_step(u, here, view, l) else { return step - 1 };
            here = next;
            if pays { *self.purse(u) -= 1; *self.purse(here) += 1; }
            if self.full(u) { return step; }
            if here == u || self.linked(u, here) || self.full(here) || !self.would_link(u, here, view, l) { continue; }
            if self.r.link_consent != Consent::Forced && !self.would_link(here, u, view, l) { continue; }
            if self.make_link(u, here) {
                self.first.counts.strangers += 1;
                return step;
            }
        }
        most
    }

    pub(super) fn search_step(&mut self, u: u32, here: u32, view: &View, l: &mut Look) -> Option<u32> {
        let options: Vec<u32> = self.near_of(here).collect();
        if options.is_empty() { return None; }
        if self.r.link_steering == Steering::Random { return Some(options[self.chance.pick(options.len())]); }
        l.who.clear();
        l.who.push(u);
        l.who.extend(&options);
        self.ask(self.spot(u), view, l, None);
        let at = self.first.heads.seek + 2;
        let liking: Vec<f64> = l.said.chunks_exact(self.first.heads.all).skip(1).map(|y| y[at] - y[at + 1]).collect();
        let most = liking.iter().copied().fold(f64::MIN, f64::max);
        let best: Vec<usize> = (0..liking.len()).filter(|&k| liking[k] == most).collect();
        Some(options[best[self.chance.pick(best.len())]])
    }

    pub(super) fn would_link(&mut self, u: u32, w: u32, view: &View, l: &mut Look) -> bool {
        l.who.clear();
        l.who.extend([u, w]);
        self.ask(self.spot(u), view, l, None);
        yes_or_no(l.about(1, self.first.heads.all), self.first.heads.seek + 2, LINK_MODE, &mut self.chance)
    }
}
