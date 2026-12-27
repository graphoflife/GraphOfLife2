//! What everybody sees, and what its mind says to it.
//!
//! Our minds are asked one question at a time and answer with a small number.
//! The brains of the first Graph of Life look at everybody around at once and
//! answer all questions with numbers. `answer_small` and `brains_mark` carry
//! the answers of the one kind over to the rules of the other.

use super::*;

pub(super) fn share_of_first(a: f64, b: f64) -> f64 {
    let (a, b) = (a.max(0.0), b.max(0.0));
    if a + b > 0.0 { a / (a + b) } else { 0.5 }
}

/// Yes or no. The brain says too whether its answer is a chance or a plain "more".
pub(super) fn yes_or_no(y: &[f64], at: usize, mode: usize, luck: &mut Luck) -> bool {
    let (yes, no) = (y[at], y[at + 1]);
    if y[mode] > y[mode + 1] { return luck.unit() < share_of_first(yes, no); }
    if yes == no { return luck.unit() < 0.5; }
    yes > no
}

/// Adds in the order in which the old program's library adds, since the last digit can decide who gets a token.
pub(super) fn sum_up(n: usize, v: &dyn Fn(usize) -> f64) -> f64 {
    if n < 8 { return (0..n).fold(0.0, |s, k| s + v(k)); }
    if n > 128 {
        let half = n / 2 - n / 2 % 8;
        return sum_up(half, v) + sum_up(n - half, &|k| v(half + k));
    }
    let whole = n - n % 8;
    let s: [f64; 8] = std::array::from_fn(|lane| (lane + 8..whole).step_by(8).fold(v(lane), |s, k| s + v(k)));
    (whole..n).fold(((s[0] + s[1]) + (s[2] + s[3])) + ((s[4] + s[5]) + (s[6] + s[7])), |s, k| s + v(k))
}

/// Splits tokens by weights: the whole parts first, then one each to the largest rests.
pub(super) fn apportion(weights: &[f64], total: u32) -> Vec<u32> {
    let sum = sum_up(weights.len(), &|k| weights[k].max(0.0));
    let raw: Vec<f64> = weights.iter().map(|w| if sum > 0.0 { w.max(0.0) / sum } else { 1.0 / weights.len() as f64 } * total as f64).collect();
    let mut got: Vec<u32> = raw.iter().map(|x| x.floor() as u32).collect();
    let left = total.saturating_sub(got.iter().sum()) as usize;
    let mut order: Vec<usize> = (0..raw.len()).collect();
    order.sort_by(|&a, &b| (raw[b] - raw[b].floor()).total_cmp(&(raw[a] - raw[a].floor())));
    for &k in order.iter().take(left) { got[k] += 1; }
    got
}


/// Six numbers for a sorted list: the least, the greatest, and four between.
pub(super) fn six(v: &[f64]) -> [f64; 6] {
    if v.is_empty() { return [0.0; 6]; }
    [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].map(|q| {
        let x = (v.len() - 1) as f64 * q;
        let (a, b) = (x.floor() as usize, x.ceil() as usize);
        let w = x - a as f64;
        if a == b { v[a] } else { (1.0 - w) * v[a] + w * v[b] }
    })
}

/// What everybody can see of an agent, as it was when the phase began.
#[derive(Clone, Copy)]
pub(super) struct Seen { pub tokens: f64, pub links: f64, pub around: [f64; 12] }
const UNSEEN: Seen = Seen { tokens: 0.0, links: 0.0, around: [0.0; 12] };

pub(super) struct View {
    each: Vec<Seen>,
    /// Links that end soon if nothing goes over them. Only looked for where gifts can save them.
    risk: HashSet<(u32, u32)>,
    islands: HashMap<u32, [f64; 4]>,
}

impl View {
    /// Who was born since looks like nothing yet.
    fn of(&self, i: usize) -> &Seen { self.each.get(i).unwrap_or(&UNSEEN) }
}

/// One look of one agent: its candidates by number, itself first, and the answers about each.
#[derive(Default)]
pub(super) struct Look { pub who: Vec<u32>, pub said: Vec<f64>, noise: Vec<f64>, x: Vec<f64>, z: Vec<f64> }

impl Look {
    pub fn about(&self, k: usize, all: usize) -> &[f64] { &self.said[k * all..(k + 1) * all] }
    pub fn mean(&self, answer: usize, all: usize) -> f64 { sum_up(self.who.len(), &|k| self.said[k * all + answer]) / self.who.len() as f64 }
}

pub(super) type Post = Vec<(usize, Vec<u32>, Vec<f64>)>;
/// Who staked how much on a place, in the order in which the stakes were made.
pub(super) type Offers = Vec<Vec<(u32, u32)>>;

impl More {
    fn wrote(&self, to: u32, m: usize) -> Option<&[f64]> {
        let k = if self.told.first() == Some(&to) { 0 } else { 1 + self.told.get(1..)?.binary_search(&to).ok()? };
        Some(&self.words[k * m..(k + 1) * m])
    }
}

impl World {
    /// Everyone sees its neighbours as they were, and settles what to do to each.
    pub(super) fn look(&mut self) {
        let listens = self.law.signals();
        if listens {
            for &i in &self.live {
                let i = i as usize;
                self.signal[i] = self.minds[i].table[mind::SIGNAL + means(self.tokens[i], self.links[i].len())];
            }
        }
        if self.r.parts.minds { self.brains_mark(true); }
        let rivals = self.spec.rival.is_some();
        let contest = self.law.fights();
        for &i in &self.live {
            let i = i as usize;
            let mine = self.tokens[i];
            let kind = if rivals { self.minds[i].kind } else { self.spec.mind };
            for k in 0..self.links[i].len() {
                let l = self.links[i][k];
                let j = l.to as usize;
                let next = if contest {
                    let did = if kind >= mind::REMEMBER { self.links[j][l.rev as usize].did as usize } else { 0 };
                    let signal = if listens { self.signal[j] as usize } else { 0 };
                    if kind == mind::BRAIN {
                        l.next
                    } else if kind == mind::RULES {
                        let look = self.look_of(j);
                        self.minds[i].rules.as_ref().unwrap().towards(mine, compare(mine, self.tokens[j]), did, look)
                    } else if kind == mind::WIDE {
                        let me = mind::Side { tokens: mine, links: self.links[i].len() as u32, did: l.did as usize };
                        let other = mind::Side { tokens: self.tokens[j], links: self.links[j].len() as u32, did };
                        self.minds[i].net.as_ref().unwrap().towards(0, me, other, signal, self.usage.answers[mind::TOWARDS])
                    } else {
                        self.minds[i].table[mind::towards(kind, compare(mine, self.tokens[j]), did, signal)]
                    }
                } else { 0 };
                let l = &mut self.links[i][k];
                l.next = next;
                l.used = false;
                l.stake = 0;
            }
        }
        for &i in &self.live {
            for l in &mut self.links[i as usize] { l.did = l.next; }
        }
    }

    /// How an agent looks to minds made of rules. Who has none looks like nothing.
    pub fn look_of(&self, i: usize) -> u128 {
        match &self.minds[i].rules { Some(r) if self.spec.trial != law::PLAIN => r.look(self.tokens[i]), _ => 1 }
    }

    // ---------------------------- the rules of the first Graph of Life

    pub(super) fn view(&self) -> View {
        let mut each = vec![UNSEEN; self.id.len()];
        for &i in &self.live { let i = i as usize; (each[i].tokens, each[i].links) = ((self.tokens[i] as f64).ln_1p(), (self.links[i].len() as f64).ln_1p()); }
        let mut v = vec![];
        for &i in &self.live {
            let i = i as usize;
            for part in 0..2 {
                v.clear();
                v.extend(self.links[i].iter().map(|l| { let s = &each[l.to as usize]; if part == 0 { s.tokens } else { s.links } }));
                v.sort_by(f64::total_cmp);
                each[i].around[6 * part..6 * part + 6].copy_from_slice(&six(&v));
            }
        }
        let risk = if self.r.allow_gifting { self.stale().into_iter().collect() } else { HashSet::new() };
        let mut islands = HashMap::new();
        if self.r.islands {
            let mut all: HashMap<u32, (u64, u32, HashSet<u32>, HashSet<u32>)> = HashMap::new();
            for &i in &self.live {
                let (i, own) = (i as usize, self.more[i as usize].island);
                let e = all.entry(own).or_default();
                e.0 += self.tokens[i] as u64;
                e.1 += 1;
                for v in self.near(i) {
                    let other = self.more[self.spot(v)].island;
                    if other != own { e.2.insert(other); e.3.insert(v); }
                }
            }
            islands = all.into_iter().map(|(k, e)| (k, [e.0 as f64, e.1 as f64, e.2.len() as f64, e.3.len() as f64].map(f64::ln_1p))).collect();
        }
        View { each, risk, islands }
    }

    /// The brain of who lives here.
    pub(super) fn brain(&self, i: usize) -> &Brain { self.minds[i].brain.as_ref().unwrap() }

    /// Agent `i` looks at everybody in `l.who`, itself first. `board` gives rows of the game as it stands.
    pub(super) fn ask(&mut self, i: usize, view: &View, l: &mut Look, board: Option<&[[f64; BOARD]]>) {
        let (m, all, n) = (self.r.message_amount, self.first.heads.all, l.who.len());
        l.said.clear();
        if self.minds[i].kind != mind::BRAIN { return self.answer_small(i, l); }
        if self.r.random_decisions {
            let drawn = self.chance.normals(all * n, 1.0);
            l.said.extend((0..n * all).map(|k| drawn[(k % all) * n + k / all]));
            return;
        }
        if self.r.brain_kind == Kind::Binary { self.chance.coins(&mut l.noise, n * self.r.random_input_amount) } else { self.chance.noise(&mut l.noise, n * self.r.random_input_amount) }
        let (r, me, mine, brain) = (&self.r, &self.more[i], self.number[i], self.brain(i));
        let (own, silent) = (&view.each[i], vec![0.0; m]);
        let flag = |b: bool| b as u32 as f64;
        let size = |t: u32| (t as f64).ln_1p();
        if let Some(rule) = &brain.hand {
            // A rule sees the same rows as a brain, so it reads the sizes back out of them.
            let back = |t: u32| size(t).exp_m1();
            let cols: Vec<hand::Col> = l.who.iter().map(|&v| {
                let j = self.spot(v);
                let (it, other) = (&self.more[j], v != mine);
                hand::Col {
                    me: !other, tokens: view.of(j).tokens.exp_m1(),
                    mate: other && if hand::by_words(r) { hand::signed(it.wrote(mine, m)) } else { hand::by_side(r) && self.side(i) == self.side(j) },
                    hit_me: if r.sense_last_game { back(amount_of(&me.staked, v)) } else { 0.0 }, hit_it: if r.sense_last_game { back(amount_of(&it.staked, mine)) } else { 0.0 },
                    took_me: other && me.taker == v,
                }
            }).collect();
            rule.answer(r, &self.first.heads, own.tokens.exp_m1(), back(me.before), &cols, &mut l.said);
            return;
        }
        for (c, &v) in l.who.iter().enumerate() {
            let j = self.spot(v);
            let (it, its, other) = (&self.more[j], view.of(j), v != mine);
            let x = &mut l.x;
            x.clear();
            x.push(flag(!other));
            if r.allow_gifting { x.push(flag(other && view.risk.contains(&key(mine, v)))); }
            if r.islands { x.push(flag(other && it.island == me.island)); }
            if r.sense_time { x.push(flag(self.first.in_game)); }
            if r.sense_last_game { x.extend([flag(other && me.taker == v), flag(other && it.taker == mine)]); }
            if r.locks { x.extend([flag(!other || brain.opens(self.brain(j))), flag(!other || self.brain(j).opens(brain))]); }
            x.extend([own.tokens, its.tokens, own.links, its.links]);
            x.extend_from_slice(&own.around[..6]);
            x.extend_from_slice(&its.around[..6]);
            x.extend_from_slice(&own.around[6..]);
            x.extend_from_slice(&its.around[6..]);
            if r.islands { x.extend(view.islands[&me.island]); x.extend(view.islands[&it.island]); }
            if r.sense_time { x.push(size(self.clock - self.born[i])); }
            if r.sense_last_game { x.extend([size(me.before), size(amount_of(&me.staked, v)), size(amount_of(&it.staked, mine))]); }
            if r.sense_gifts { x.extend([size(amount_of(&me.gifts, v)), size(amount_of(&it.gifts, mine))]); }
            if r.allocation != Allocation::Full { x.extend(board.map_or([0.0; BOARD], |b| b[c])); }
            for (from, to) in [(me, mine), (me, v), (it, mine), (it, v)] { x.extend_from_slice(from.wrote(to, m).unwrap_or(&silent)); }
            x.extend_from_slice(&l.noise[c * r.random_input_amount..(c + 1) * r.random_input_amount]);
            if r.pool != Pool::Off { x.push(flag(other && self.side(i) == self.side(j))); }
            brain.think(r, x, &mut l.z);
            l.said.extend_from_slice(x);
        }
    }

    /// Whose stakes count together with this agent's.
    pub(super) fn side(&self, i: usize) -> u64 { if self.r.pool == Pool::Family { self.brain(i).family as u64 } else { self.minds[i].name } }

    /// What the last look wrote to each candidate.
    pub(super) fn write(&self, i: usize, l: &Look, post: &mut Post) {
        let m = self.r.message_amount;
        if !self.r.exchange_messages || m == 0 || self.minds[i].kind != mind::BRAIN { return; }
        let binary = self.r.brain_kind == Kind::Binary;
        let mut words: Vec<f64> = l.said.chunks_exact(self.first.heads.all)
            .flat_map(|y| y[self.first.heads.says..].iter().map(|&v| if binary { (v > 0.0) as u32 as f64 } else { v.tanh() })).collect();
        if self.r.self_message == SelfMessage::Largest { for k in 0..m { words[k] = words[k..].iter().step_by(m).copied().fold(f64::MIN, f64::max); } }
        post.push((i, l.who.clone(), words));
    }

    pub(super) fn candidates(&self, i: usize, l: &mut Look) {
        l.who.clear();
        l.who.push(self.number[i]);
        l.who.extend(self.links[i].iter().map(|l| self.number[l.to as usize]));
    }

    /// Nobody reads what was written before everybody has written.
    pub(super) fn deliver(&mut self, post: Post) { for (i, to, words) in post { (self.more[i].told, self.more[i].words) = (to, words); } }

    /// A look in which everybody only writes.
    pub(super) fn talk(&mut self, view: &View, l: &mut Look) {
        if !self.r.message_prepass || self.r.message_amount == 0 { return; }
        let mut post = vec![];
        for a in 0..self.live.len() {
            let i = self.live[a] as usize;
            if self.minds[i].kind != mind::BRAIN { continue; }
            self.candidates(i, l);
            self.ask(i, view, l, None);
            self.write(i, l, &mut post);
        }
        self.deliver(post);
    }

    /// Words to who is no neighbour any more are forgotten.
    pub(super) fn forget_words(&mut self) {
        let m = self.r.message_amount;
        for at in 0..self.live.len() {
            let i = self.live[at] as usize;
            let mut a = std::mem::take(&mut self.more[i]);
            let mut to = 0;
            for k in 0..a.told.len() {
                if k > 0 && self.tie_of(i, a.told[k]).is_err() { continue; }
                a.told[to] = a.told[k];
                a.words.copy_within(k * m..(k + 1) * m, to * m);
                to += 1;
            }
            a.told.truncate(to);
            a.words.truncate(to * m);
            self.more[i] = a;
        }
    }

    // ---------------------------- between the two

    /// Our small minds answer what a brain is asked. They stake evenly on whom
    /// they marked, as in our own contest, and say yes or no to each link of a child.
    fn answer_small(&mut self, i: usize, l: &mut Look) {
        let h = self.first.heads;
        let (tokens, degree) = (self.tokens[i], self.links[i].len());
        let table = self.minds[i].table;
        let means = means(tokens, degree);
        let marks: Vec<Option<Link>> = l.who.iter().map(|&v| self.tie_of(i, v).ok().map(|k| self.links[i][k])).collect();
        let most = marks.iter().flatten().map(|l| l.did).max().unwrap_or(0).min(2);
        let home = table[mind::HOME + means];
        let mark = most.max(home).max(1);
        let at_home = home == mark || most < mark;
        // One token is too few for a child where children have a least size.
        let given = match table[mind::BREED + means] { 0 => 0.0, 1 => ((self.r.min_child.max(1) as f64 + 0.5) / tokens.max(1) as f64).min(1.0), _ => 0.5 };
        for (k, link) in marks.into_iter().enumerate() {
            let from = l.said.len();
            l.said.resize(from + h.all, 0.0);
            let mut share = |row: usize, s: f64| { l.said[from + row] = s; l.said[from + row + 1] = 1.0 - s; };
            share(GIVE, given);
            share(STAKE_MODE, 1.0);
            share(LINK_MODE, 0.0);
            let (mut yes, mut joins, mut stakes) = (k == 0, false, k == 0 && at_home);
            if let Some(link) = link {
                let j = link.to as usize;
                stakes = link.did == mark;
                joins = table[mind::JOIN + compare(tokens, self.tokens[j])] == 1;
                if self.r.parts.births && !self.first.in_game {
                    let did = self.links[j][link.rev as usize].did;
                    yes = self.says_yes(mind::CHILD, i as u32, tokens, degree as u32, link.did, link.to, did);
                }
            }
            share(LINK, yes as u32 as f64);
            if self.r.allow_revolutions { share(h.revolt, joins as u32 as f64); }
            l.said[from + STAKE] = stakes as u32 as f64;
        }
    }

    /// Brains answer what our rules ask. Whom a brain stakes on it marks 2, or
    /// where links are contested by moves it says a move. What else our rules
    /// ask is written into its table. Everybody looks before anybody acts.
    pub(super) fn brains_mark(&mut self, marks: bool) {
        let view = Arc::new(self.view());
        let l = &mut Look::default();
        let (h, mut post) = (self.first.heads, vec![]);
        self.talk(&view, l);
        for at in 0..self.live.len() {
            let i = self.live[at] as usize;
            if self.minds[i].kind != mind::BRAIN { continue; }
            self.candidates(i, l);
            self.ask(i, &view, l, None);
            self.write(i, l, &mut post);
            let scores: Vec<f64> = l.said.chunks_exact(h.all).map(|y| y[STAKE]).collect();
            let spread = l.mean(STAKE_MODE, h.all) > l.mean(STAKE_MODE + 1, h.all);
            let best = contest::first_best(&scores);
            let on = |k: usize| if spread { scores[k] > 0.0 } else { k == best };
            let none = !(0..scores.len()).any(on);
            let mut table = [0; mind::ENTRIES];
            table[mind::HOME..mind::HOME + 3].fill(if on(0) || none { 2 } else { 0 });
            let share = share_of_first(l.mean(GIVE, h.all), l.mean(GIVE + 1, h.all));
            table[mind::BREED..mind::BREED + 3].fill((share * 3.0).min(2.0) as u8);
            if self.r.allow_revolutions {
                let mut votes = [(0.0, 0u32); 3];
                for k in 1..l.who.len() {
                    let y = l.about(k, h.all);
                    let v = &mut votes[compare(self.tokens[i], self.held(l.who[k]))];
                    *v = (v.0 + share_of_first(y[h.revolt], y[h.revolt + 1]), v.1 + 1);
                }
                for (c, v) in votes.into_iter().enumerate() { table[mind::JOIN + c] = (v.0 > 0.5 * v.1 as f64) as u8; }
            }
            self.minds[i].table = table;
            if !marks { continue; }
            for k in 0..self.links[i].len() {
                self.links[i][k].next = if h.says > h.moves { contest::first_best(&l.about(k + 1, h.all)[h.moves..h.says]) as u8 } else if on(k + 1) { 2 } else { 0 };
            }
        }
        self.deliver(post);
        self.first.seen = Some(view);
    }

    /// Whether a brain says yes to a link with who lives there, asked by our rules.
    pub(super) fn brain_says_yes(&mut self, i: usize, to: usize) -> bool {
        let view = self.first.seen.take().unwrap_or_else(|| Arc::new(self.view()));
        let mut l = Look { who: vec![self.number[i], self.number[to]], ..Look::default() };
        self.ask(i, &view, &mut l, None);
        self.first.seen = Some(view);
        yes_or_no(l.about(1, self.first.heads.all), LINK, LINK_MODE, &mut self.chance)
    }
}
