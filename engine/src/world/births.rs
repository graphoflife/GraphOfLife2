//! Who has a child, what it gets, and whom it is linked to.

use super::look::{apportion, share_of_first, yes_or_no};
use super::*;

impl World {
    /// A copy of the parent's mind, or of a mix with that of one of its neighbours.
    pub(super) fn child_mind(&self, i: u32, id: u64) -> Mind {
        let (u, luck) = (i as usize, mix2(id, 7));
        let around = &self.links[u];
        let other = match self.spec.more[law::MIX] {
            _ if around.is_empty() => None,
            0 => None,
            1 => Some(around[below(mix2(id, 9), around.len() as u32) as usize].to),
            _ => around.iter().map(|l| l.to).max_by_key(|&x| (self.tokens[x as usize], mix2(id ^ 9, self.id[x as usize]))),
        };
        match other {
            Some(x) => self.minds[u].mixed(&self.minds[x as usize], mix2(id, 10), &self.usage).copy(self.spec.mu, luck, &self.usage),
            None => self.minds[u].copy(self.spec.mu, luck, &self.usage),
        }
    }

    /// A brain for a child, where our rules decide when it is born.
    fn child_brain(&mut self, u: usize) -> Mind {
        let (me, near) = (self.number[u], self.near(u).collect::<Vec<_>>());
        let (brain, _) = self.inherited(me, &near);
        self.mutated(&brain, false)
    }

    /// A child has the trade of its parent. Now and then it takes up the other one.
    fn inherit_trade(&mut self, parent: usize, child: usize) {
        if self.spec.trades == 0 { return; }
        let other = self.spec.trades < 63 && rare(mix2(self.id[child], 8), self.spec.trades);
        self.trade[child] = self.trade[parent] ^ other as u8;
    }

    pub(super) fn breed(&mut self, s: &mut Scratch) {
        if self.r.parts.minds && (self.r.parts.round || self.r.parts.contested) { self.brains_mark(false); }
        s.order.clear();
        for &i in &self.live {
            let u = i as usize;
            let t = self.tokens[u];
            if t < 2 { continue; }
            let degree = self.links[u].len();
            let given = match self.law.birth {
                0 if means(t, degree) == 2 => t / 2,
                1 => match self.minds[u].table[mind::BREED + means(t, degree)] {
                    0 => 0,
                    1 => 1,
                    _ => t / 2,
                },
                2 if s.start.get(u).is_some_and(|&then| t > then) => (t - s.start[u]).div_ceil(2).min(t - 1),
                _ => 0,
            };
            let least = self.spec.more[law::LEAST] as u32;
            let given = if given == 0 || t <= least { 0 } else { given.max(least) };
            // The parent must have room for its child as well.
            if given == 0 || (self.law.cost != law::FREE && degree as u32 + 1 > t - given) { continue; }
            s.count.resize(self.id.len().max(s.count.len()), 0);
            s.count[u] = given;
            s.order.push((mix2(self.luck ^ 0xB1, self.id[u]), i));
        }
        s.order.sort_unstable();
        for at in 0..s.order.len() {
            let i = s.order[at].1;
            let u = i as usize;
            let given = s.count[u];
            let id = mix2(self.id[u], self.luck ^ 0xB2);
            let mind = if self.minds[u].kind == mind::BRAIN { self.child_brain(u) } else { self.child_mind(i, id) };
            self.tokens[u] -= given;
            let before = self.links[u].len();
            let child = self.settle(id, given, mind, self.id[u]);
            self.inherit_trade(u, child as usize);
            if self.named { self.more[child as usize].parent = self.number[u]; }
            self.join(i, child);
            self.events.births += 1;
            self.moved(i, child, given, trace::BIRTH);
            let spare = (given as usize - 1).min(before);
            if spare == 0 || self.law.child == 0 { continue; }
            match self.law.child {
                1 => {
                    // Each other link is handed over or not, each as likely.
                    let mut k = 0;
                    let mut handed = 0;
                    let mut tries = before;
                    while tries > 0 && handed < spare {
                        tries -= 1;
                        let l = self.links[u][k];
                        if l.to != child && mix2(id, self.id[l.to as usize]) & 1 == 1 {
                            self.part(i, k);
                            self.join(child, l.to);
                            self.events.cut -= 1;
                            self.events.made -= 1;
                            handed += 1;
                        } else {
                            k += 1;
                        }
                    }
                }
                law::CHOSEN => {
                    let holds = self.tokens[u] + given;
                    let first = below(mix(id), before as u32) as usize;
                    s.targets.clear();
                    let mut yes = 0;
                    for k in 0..before {
                        let l = self.links[u][(first + k) % before];
                        if !self.room(l.to) { continue; }
                        let did = self.links[l.to as usize][l.rev as usize].did;
                        // By chance: as many as it says yes to, whoever they are.
                        s.targets.push((mix2(id ^ 0xB3, self.id[l.to as usize]), l.to));
                        if self.says_yes(mind::CHILD, i, holds, before as u32, l.did, l.to, did) {
                            yes += 1;
                            if self.spec.trial != law::BLIND && yes <= spare { self.join(child, l.to); }
                        }
                    }
                    if self.spec.trial == law::BLIND {
                        s.targets.sort_unstable();
                        for &(_, x) in s.targets.iter().take(yes.min(spare)) { self.join(child, x); }
                    }
                }
                n => {
                    let wanted = if n == 2 { 1 } else { spare };
                    let first = below(mix(id), before as u32) as usize;
                    let mut got = 0;
                    for k in 0..before {
                        if got == wanted { break; }
                        let x = self.links[u][(first + k) % before].to;
                        if self.room(x) {
                            self.join(child, x);
                            got += 1;
                        }
                    }
                }
            }
        }
    }

    /// What a mind answers when asked for a link with `to`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn says_yes(&mut self, which: usize, i: u32, tokens: u32, links: u32, mine: u8, to: u32, did: u8) -> bool {
        if self.minds[i as usize].kind == mind::BRAIN { return self.brain_says_yes(i as usize, to as usize); }
        let (mind, x) = (&self.minds[i as usize], to as usize);
        let signal = if self.law.signals() { self.signal[x] as usize } else { 0 };
        let c = compare(tokens, self.tokens[x]);
        let yes = if mind.kind == mind::WIDE {
            let me = mind::Side { tokens, links, did: mine as usize };
            let other = mind::Side { tokens: self.tokens[x], links: self.links[x].len() as u32, did: did as usize };
            mind.net.as_ref().unwrap().towards(5 + which, me, other, signal, 2) == 1
        } else {
            mind.yes[which] >> mind::towards(mind.kind, c, if mind.kind >= mind::REMEMBER { did as usize } else { 0 }, signal) & 1 == 1
        };
        self.events.asked[which][c] += 1;
        self.events.yes[which][c] += yes as u32;
        yes
    }

    // ---------------------------- the large rules

    pub(super) fn begin(&mut self, game: bool) {
        self.first.phase += 1;
        self.first.lapsed.clear();
        if self.r.game { self.first.in_game = game; }
        if self.first.source != NONE { let s = self.first.source; *self.purse(s) += self.r.tokens_created_per_phase; }
    }

    /// Everybody gives a child as many tokens as it likes, and says whom it is
    /// linked to. Brains are asked about gifts and links in the same look.
    pub(super) fn births_by_shares(&mut self) {
        if self.r.network == Network::Fixed { return self.forget_words(); }
        let l = &mut Look::default();
        let view = self.view();
        let all = self.first.heads.all;
        self.talk(&view, l);
        // Whom each saw when the phase began: births do not change it.
        let near: Vec<(usize, Vec<u32>)> = self.live.iter().map(|&i| (i as usize, self.near(i as usize).collect())).collect();
        let (mut post, mut hand_over, mut gifts, mut upkeep, mut cuts, mut searches, mut dues) = (vec![], vec![], vec![], vec![], vec![], BTreeMap::new(), vec![]);
        for (i, near) in near {
            let (me, tokens) = (self.number[i], self.tokens[i]);
            if tokens == 0 { continue; }
            l.who.clear();
            l.who.push(me);
            l.who.extend(&near);
            self.ask(i, &view, l, None);
            self.write(i, l, &mut post);

            let wanted = (share_of_first(l.mean(GIVE, all), l.mean(GIVE + 1, all)) * tokens as f64).floor() as u32;
            let given = self.endowment(i, wanted.min(tokens));
            if given > 0 {
                let (child, mate) = self.spawn(i, given, l, &near);
                if self.r.mate_pays && mate != NONE { dues.push((mate, child, given)); }
                if self.r.allow_handover {
                    for (k, &v) in near.iter().enumerate() {
                        if yes_or_no(l.about(k + 1, all), self.first.heads.hand, self.first.heads.hand + 2, &mut self.chance) { hand_over.push((me, v, child)); }
                    }
                }
            }
            self.choose_gifts(me, tokens - given, l, &mut gifts);
            for (k, &v) in near.iter().enumerate() {
                if self.r.link_upkeep == Upkeep::Off { break; }
                let y = l.about(k + 1, all);
                if yes_or_no(y, self.first.heads.upkeep, LINK_MODE, &mut self.chance) { upkeep.push((me, y[self.first.heads.upkeep + 1] - y[self.first.heads.upkeep], v)); }
            }
            for (k, &v) in near.iter().enumerate() {
                if self.r.link_cut == LinkCut::Off { break; }
                if yes_or_no(l.about(k + 1, all), self.first.heads.cut, LINK_MODE, &mut self.chance) { cuts.push((key(me, v), me)); }
            }
            if self.r.link_search != Search::Off && tokens > given {
                let purse = tokens - given;
                let mut steps = (share_of_first(l.mean(self.first.heads.seek, all), l.mean(self.first.heads.seek + 1, all)) * purse as f64).floor() as u32;
                if matches!(self.r.link_search, Search::Walk | Search::Roam) { steps = steps.min(1); }
                // Who explores only says whether it goes. How far it can get is a matter of what it has.
                if matches!(self.r.link_search, Search::Explore | Search::ExploreFree) { steps = (l.mean(self.first.heads.seek, all) > l.mean(self.first.heads.seek + 1, all)) as u32; }
                if steps > 0 { searches.insert(me, steps.min(purse)); }
            }
        }
        self.first.counts.handed += hand_over.len() as u64;
        for (parent, v, child) in hand_over {
            if !self.linked(parent, v) { continue; }
            let merged = self.linked(child, v);
            self.tie(child, v);
            self.untie(parent, v);
            if merged && self.r.link_token { *self.purse(child) += 1; }
        }
        self.pay_gifts(gifts);
        for (mate, child, wanted) in dues {
            let amount = wanted.min(self.held(mate).saturating_sub(1));
            *self.purse(mate) -= amount;
            *self.purse(child) += amount;
        }
        self.pay_upkeep(upkeep);
        if self.r.link_search != Search::Off { self.search(searches, l); }
        let mut votes: BTreeMap<(u32, u32), BTreeSet<u32>> = BTreeMap::new();
        for (link, who) in cuts { votes.entry(link).or_default().insert(who); }
        let need = if self.r.link_cut == LinkCut::Both { 2 } else { 1 };
        let cut: Vec<_> = votes.into_iter().filter(|(e, who)| who.len() >= need && self.linked(e.0, e.1)).map(|v| v.0).collect();
        self.lapse(cut);
        self.deliver(post);
    }

    /// What a birth may take from who wants to give this much. 0: no child.
    pub(super) fn endowment(&self, i: usize, wanted: u32) -> u32 {
        let r = &self.r;
        let wanted = if r.parent_keeps { wanted.min(self.tokens[i] - 1) } else { wanted };
        if wanted < r.min_child || self.full(self.number[i]) { return 0; }
        if r.child_floor == ChildFloor::Neighbours && !self.links[i].is_empty() {
            let mut held: Vec<u32> = self.links[i].iter().map(|l| self.tokens[l.to as usize]).collect();
            held.sort_unstable();
            let n = held.len();
            if 2 * wanted < held[(n - 1) / 2] + held[n / 2] { return 0; }
        }
        wanted
    }

    pub(super) fn spawn(&mut self, i: usize, given: u32, l: &Look, near: &[u32]) -> (u32, u32) {
        let (me, own) = (self.number[i], self.minds[i].clone());
        let (mut brain, mut mate, mut island) = (own.clone(), NONE, self.more[i].island);
        if !self.r.islands || self.r.islands_births != IslandBirths::Joined {
            (brain, mate) = self.inherited(me, near);
            if !self.r.islands || self.r.islands_mutation != IslandMutation::Split { brain = self.mutated(&brain, false); }
            if self.r.islands {
                if self.r.islands_births == IslandBirths::Always || brain.name != own.name { island = self.new_island(); } else { brain = own; }
            }
        }
        self.first.counts.births += 1;
        self.first.counts.given += given as f64 / self.tokens[i] as f64;
        let child = self.register(given, brain, me, island);
        self.tokens[i] -= given;
        self.inherit_trade(i, self.spot(child));
        self.events.births += 1;
        self.moved(i as u32, self.at[child as usize], given, trace::BIRTH);
        let mut linked = vec![];
        if self.r.birth_links > 0 {
            if self.make_link(child, me) { linked.push(me); }
            if !near.is_empty() {
                for k in self.chance.order(near.len()).into_iter().take(self.r.birth_links) { if self.make_link(child, near[k]) { linked.push(near[k]); } }
            }
        }
        for (k, &v) in l.who.iter().enumerate() {
            if linked.contains(&v) || self.full(child) || self.full(v) { continue; }
            if yes_or_no(l.about(k, self.first.heads.all), LINK, LINK_MODE, &mut self.chance) && self.make_link(child, v) { linked.push(v); }
        }
        self.first.counts.child_links += linked.len() as u64;
        (child, mate)
    }

    /// Now and then, or for certain, a brain comes out changed, as a new kind.
    pub(super) fn mutated(&mut self, mind: &Mind, certain: bool) -> Mind {
        let Some(from) = &mind.brain else {
            let luck = self.chance.number();
            return mind.copy(if certain { 0 } else { self.spec.mu }, luck, &self.usage);
        };
        if from.hand.is_some() || !certain && self.chance.unit() > self.r.mutation_probability { return mind.clone(); }
        let mut brain = (**from).clone();
        if !brain.change(&self.r, &mut self.chance) { return mind.clone(); }
        brain.name = self.first.next_brain;
        self.first.next_brain += 1;
        if self.r.pool == Pool::Family && self.chance.unit() < self.r.tag_rate { brain.family = brain.name; }
        if self.r.locks { brain.refit(&mut self.chance); }
        Mind::of_brain(Arc::new(brain))
    }

    /// What a newborn's brain begins as: its parent's, or that mixed with a neighbour's. Also who the mate was.
    pub(super) fn inherited(&mut self, parent: u32, near: &[u32]) -> (Mind, u32) {
        let own = self.minds[self.spot(parent)].clone();
        if !self.r.mix_at_birth { return (own, NONE); }
        let mut mates = near.to_vec();
        if self.r.mix_mates == Mates::Parents {
            if self.first.parents.0 != self.first.phase { self.first.parents = (self.first.phase, self.live.iter().map(|&i| self.more[i as usize].parent).filter(|&p| p != NONE).collect()); }
            mates.retain(|m| self.first.parents.1.contains(m));
            self.first.parents.1.insert(parent);
        }
        if mates.is_empty() { return (own, NONE); }
        let mate = mates[self.chance.pick(mates.len())];
        let other = self.minds[self.spot(mate)].clone();
        let (Some(a), Some(b)) = (&own.brain, &other.brain) else {
            let luck = self.chance.number();
            return (own.mixed(&other, luck, &self.usage), mate);
        };
        let mut child = a.mixed(b, &mut self.chance);
        if child.same(a) { return (own, mate); }
        child.name = self.first.next_brain;
        self.first.next_brain += 1;
        (Mind::of_brain(Arc::new(child)), mate)
    }

    pub(super) fn choose_gifts(&mut self, me: u32, purse: u32, l: &Look, gifts: &mut Vec<(u32, u32, u32)>) {
        let (h, all) = (self.first.heads.gift, self.first.heads.all);
        if !self.r.allow_gifting || purse < 1 || l.who.len() < 2 { return; }
        let budget = ((share_of_first(l.mean(h, all), l.mean(h + 1, all)) * purse as f64).floor() as u32).min(purse);
        if budget < 1 { return; }
        let to: Vec<usize> = (1..l.who.len()).filter(|&k| yes_or_no(l.about(k, all), h + 2, h + 4, &mut self.chance)).collect();
        if to.is_empty() { return; }
        let liking: Vec<f64> = to.iter().map(|&k| { let y = l.about(k, all); y[h + 2] - y[h + 3] }).collect();
        gifts.extend(to.iter().zip(apportion(&liking, budget)).filter(|x| x.1 > 0).map(|(&k, n)| (me, l.who[k], n)));
    }

    pub(super) fn pay_gifts(&mut self, gifts: Vec<(u32, u32, u32)>) {
        for &i in &self.live { self.more[i as usize].gifts.clear(); }
        for (giver, taker, amount) in gifts {
            let amount = amount.min(self.held(giver));
            if amount == 0 || !self.linked(giver, taker) { continue; }
            *self.purse(giver) -= amount;
            *self.purse(taker) += amount;
            self.events.moved += amount;
            let to = self.spot(taker);
            let to = &mut self.more[to];
            match to.gifts.iter_mut().find(|g| g.0 == giver) { Some(g) => g.1 += amount, None => to.gifts.push((giver, amount)) }
            self.mark(giver, taker);
            self.first.counts.gifts += amount as u64;
        }
    }
}
