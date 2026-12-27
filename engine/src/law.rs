//! The number of a world: nine digits for its law, then the game, the mind,
//! the mutation rate, the tokens and the seed.
//!
//! Some digits mean nothing beside others (who wins, when nothing is
//! contested). `canonical` sets those to one fixed value, so two addresses of
//! the same world are never played twice.

use crate::games;

pub const DIGITS: usize = 9;
pub const OPTIONS: [u8; DIGITS] = [5, 3, 4, 4, 3, 5, 4, 8, 3];
pub const LETTERS: [char; DIGITS] = ['C', 'D', 'F', 'P', 'B', 'H', 'X', 'L', 'K'];

/// What is contested.
pub const NOTHING: u8 = 0;
pub const LINK_MOVES: u8 = 1;
pub const LINK_STAKES: u8 = 2;
pub const PLACE_STAKES: u8 = 3;
/// Nobody fights. Tokens wear off, fall to the ground as food, and run downhill (tree I).
pub const FLOW: u8 = 4;
/// Who wins.
pub const LARGER: u8 = 0;
pub const LOTTERY: u8 = 1;
pub const COALITION: u8 = 2;
/// Where what was lost goes.
pub const BACK: u8 = 0;
pub const WINNER: u8 = 1;
pub const GROUND: u8 = 2;
pub const AROUND: u8 = 3;
/// What happens around an agent that dies.
pub const JOIN_HANDS: u8 = 0;
pub const ONE_HEIR: u8 = 1;
pub const LARGEST_PIECE: u8 = 2;
/// As with one heir. Besides, who hangs on a single link is taken in by that
/// neighbour. And who only passes between two that are strangers, and is poorer
/// than both, goes too: the two are linked and share its tokens.
pub const NO_PASSAGE: u8 = 3;
/// Trials with "only the largest piece lives on": a piece that breaks off is
/// tied on again; or its tokens fall to those it broke off from.
const NONE: u8 = u8::MAX;
pub const SEWN: u8 = 1;
pub const IN_PLACE: u8 = 2;
/// Trials of local rules that may drop an agent. None was good enough for a
/// digit (tree A6 and A7). In a world they stand in the digit's place, as 10
/// more than their number.
/// 3: a link that has to go but may not makes its two ends one.
pub const MERGE: u8 = 13;
/// 4: who hangs on a single link is taken in by that neighbour.
pub const TWO_LINKS: u8 = 14;
/// 5: who stands in no triangle and is poorer than all its neighbours is taken in by the richest.
pub const TRIANGLE: u8 = 15;
/// 6: the same agent dies, its neighbours join hands and share its tokens.
pub const TRIANGLE_SHARED: u8 = 16;
/// 7 was good enough: it is `NO_PASSAGE`.
/// 8: where a mind chooses links, chance picks whom. The mind only says how many (tree C).
pub const BLIND: u8 = 8;
/// Trials in the place of "only the largest piece lives on" (tree I7): links
/// are cut as freely, but nobody is dropped. Every piece lives on by itself.
pub const PIECES: u8 = 9;
/// As before. Besides, who has no link left meets a stranger: one agent out of
/// all, by chance, and the two are linked.
pub const STRANGERS: u8 = 10;
/// Beside two trades: they are only names. All food is of one kind and feeds
/// everybody, as in a world without trades (tree H).
pub const NAMES: u8 = 11;
/// Beside minds made of rules: nobody has looks, so a rule that asks for a
/// pattern never fits (tree Q).
pub const PLAIN: u8 = 12;
pub const TRIALS: u8 = 12;
/// Which links a child gets: those its parent's mind says yes to.
pub const CHOSEN: u8 = 4;
/// What a link costs.
pub const ROOM: u8 = 0;
pub const LOCKED: u8 = 1;
pub const FREE: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Law {
    pub contest: u8,
    pub decide: u8,
    pub lost: u8,
    pub pass: u8,
    pub birth: u8,
    pub child: u8,
    pub death: u8,
    pub links: u8,
    pub cost: u8,
}

impl Law {
    pub fn from_digits(d: [u8; DIGITS]) -> Option<Law> {
        if d.iter().zip(OPTIONS).any(|(&v, n)| v >= n) {
            return None;
        }
        Some(Law { contest: d[0], decide: d[1], lost: d[2], pass: d[3], birth: d[4],
                   child: d[5], death: d[6], links: d[7], cost: d[8] })
    }

    pub fn digits(&self) -> [u8; DIGITS] {
        [self.contest, self.decide, self.lost, self.pass, self.birth, self.child,
         self.death, self.links, self.cost]
    }

    pub fn canonical(&self) -> Law {
        let mut l = *self;
        match l.contest {
            NOTHING => {
                l.decide = 0;
                l.lost = 0;
            }
            LINK_MOVES => {
                l.decide = 0;
                if l.lost == BACK {
                    l.lost = WINNER;
                }
            }
            LINK_STAKES if l.decide == COALITION => l.decide = LARGER,
            FLOW => {
                l.decide = 0;
                // What wears off always falls to the ground: at its own place, or at a neighbour's.
                if l.lost != AROUND { l.lost = GROUND; }
                // Nothing is staked, so nothing can be locked. And unused links go
                // slowly here, so links that cost nothing would have no bound.
                l.cost = ROOM;
                // Minds decide nothing about neighbours but links, so without
                // such a choice nobody listens to a signal.
                if !l.chooses() { l.pass &= 1; }
            }
            _ => {}
        }
        // Nobody can win where nothing is contested, so "after a win" never comes.
        if !l.fights() && l.birth == 2 {
            l.birth = 0;
        }
        // A link that costs nothing is allowed only where unused links are cut:
        // then a token has to pass it to keep it, which bounds their number.
        if l.cost == FREE && !l.cuts() {
            l.cost = ROOM;
        }
        l
    }

    pub fn is_canonical(&self) -> bool {
        self.canonical() == *self
    }

    pub fn signals(&self) -> bool { self.pass & 2 != 0 }
    pub fn gives(&self) -> bool { self.pass & 1 != 0 }
    pub fn steps(&self) -> bool { self.links & 1 != 0 }
    pub fn cuts(&self) -> bool { self.links & 2 != 0 }
    /// Whether agents may buy a link to a neighbour's neighbour.
    pub fn buys(&self) -> bool { self.links & 4 != 0 }
    /// Whether minds answer yes or no to links.
    pub fn chooses(&self) -> bool { self.child == CHOSEN || self.buys() }
    pub fn stakes(&self) -> bool { matches!(self.contest, LINK_STAKES | PLACE_STAKES) }
    pub fn flows(&self) -> bool { self.contest == FLOW }
    /// Whether anybody does anything to a neighbour.
    pub fn fights(&self) -> bool { self.contest == LINK_MOVES || self.stakes() }

    pub fn text(&self) -> String {
        self.digits().iter().map(|d| (b'0' + d) as char).collect()
    }
}

/// Every different law, in order.
pub fn all_laws() -> Vec<Law> {
    let total: u32 = OPTIONS.iter().map(|&n| n as u32).product();
    (0..total).filter_map(|mut v| {
        let mut d = [0u8; DIGITS];
        for i in (0..DIGITS).rev() {
            d[i] = (v % OPTIONS[i] as u32) as u8;
            v /= OPTIONS[i] as u32;
        }
        Law::from_digits(d).filter(Law::is_canonical)
    }).collect()
}

/// A whole world: what is needed to play it again, exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub law: Law,
    pub game: u16,
    pub mind: u8,
    /// A copy changes with a chance of 1 in 2^mu; 63 means never.
    pub mu: u8,
    pub tokens: u32,
    pub seed: u64,
    /// Trials take a law apart to see what makes it work. They are no laws of
    /// their own: 0 is the law as it is, and then the address does not name it.
    pub trial: u8,
    /// How many agents stand on the ring at the start. 0 is one for every four
    /// tokens, and then the address does not name it.
    pub founders: u32,
    /// Every second founder has this kind of mind instead: which one spreads?
    pub rival: Option<u8>,
    /// Where food runs downhill, a token wears off and an unused link withers
    /// with a chance of 1 in 2^wear. At `WEAR` the address does not name it.
    pub wear: u8,
    /// Where pieces live on, every agent meets a stranger with a chance of so
    /// many in 65,536 in a step. At 0 the address does not name it (tree K2).
    pub meet: u32,
    /// Where pieces live on, one that breaks off dies if it has at most so many
    /// agents. At 0 none does, and the address does not name it (tree I10).
    pub crumb: u32,
    /// Where food runs downhill: agents have one of two trades. What wears off
    /// one feeds only the other. A child takes up the other trade with a chance
    /// of 1 in 2^trades; 63 means never. At 0 there are no trades, and the
    /// address does not name them (tree H).
    pub trades: u8,
    /// The numbers behind the letters of `MORE`.
    pub more: [u8; MORE.len()],
}

/// Rules of the older projects, and one new one. Each has a letter in the
/// address and a number behind it; 0 is without the rule, and is not named (tree P to R).
pub const MORE: [(&str, u8); 11] = [("a", 16), ("b", 2), ("c", 64), ("e", 255), ("h", 1), ("i", 16), ("l", 16), ("n", 1), ("v", 1), ("q", 254), ("p", 100)];
/// Old age: an agent dies with a chance of 1 in 2^a in each step, and its neighbours share its tokens.
pub const AGE: usize = 0;
/// Two parents: a child's mind is mixed from its parent's and that of one of
/// the parent's neighbours: 1 any of them, 2 the richest.
pub const MIX: usize = 1;
/// The fewest tokens a child is born with.
pub const LEAST: usize = 2;
/// So many springs: where food runs downhill, all that wears off comes up again there.
pub const SPRINGS: usize = 3;
/// Home counts more: three tenths of the stakes stay at home, and there a token counts one and a half times.
pub const HOMELY: usize = 4;
/// Who loses takes over the mind of the one it lost most to, with a chance of 1 in 2^i.
pub const CATCH: usize = 5;
/// A living mind changes, with a chance of 1 in 2^l in each step.
pub const LIVING: usize = 6;
/// Heads count: in a coalition everybody counts one, whatever they stake, and so does the largest stake. Two who join take a place from anybody.
pub const HEADS: usize = 7;
/// Veins: where food runs downhill, a link carries as many tokens as it is
/// wide. It grows wider when it is full, and narrower when nothing passes.
pub const VEINS: usize = 8;
/// The start: every founder is linked to the q nearest on the ring, half of
/// them on each side. At 0 to the two beside it, and then the address does not name it (tree S).
pub const NEAREST: usize = 9;
/// Beside it: so many of 100 links of that ring lead to a founder drawn by
/// chance instead. The first Graph of Life began with 4 links and 20 of 100.
pub const MOVED: usize = 10;

/// 1 in 32, close to the 0.03 of the older world this comes from (tree I).
pub const WEAR: u8 = 5;

impl Spec {
    /// `333331223-g5-m2-u4-t4096-s7`; every part after the law may be left out.
    pub fn parse(text: &str) -> Result<Spec, String> {
        let mut parts = text.trim().split('-');
        let digits: Vec<u8> = parts.next().unwrap_or("").bytes().map(|b| b.wrapping_sub(b'0')).collect();
        let digits: [u8; DIGITS] = digits.try_into().map_err(|_| format!("a law has {DIGITS} digits"))?;
        let law = Law::from_digits(digits).ok_or("a digit of the law is too large")?;
        let mut spec = Spec { law, ..Spec::plain() };
        for part in parts {
            let (key, value) = part.split_at(part.chars().next().map_or(0, char::len_utf8));
            spec.set(key, value.parse().map_err(|_| format!("not a number: {part}"))?)?;
        }
        spec.checked()
    }

    /// Our baseline, before anything is set.
    pub fn plain() -> Spec {
        Spec { law: Law::from_digits([3, 2, 1, 2, 1, 3, 2, 2, 2]).unwrap(), game: games::ROCK_PAPER_SCISSORS, mind: 2, mu: 4, tokens: 4096, seed: 1, trial: 0, founders: 0, rival: None, wear: WEAR, meet: 0, crumb: 0, trades: 0, more: [0; MORE.len()] }
    }

    /// Sets what a letter of the address stands for.
    pub fn set(&mut self, key: &str, number: u64) -> Result<(), String> {
        match key {
            "g" => self.game = number as u16,
            "m" => self.mind = number.min(255) as u8,
            "u" => self.mu = number.min(255) as u8,
            "t" => self.tokens = number.min(u32::MAX as u64) as u32,
            "s" => self.seed = number,
            "d" => self.trial = number.min(255) as u8,
            "f" => self.founders = number.min(u32::MAX as u64) as u32,
            "w" => self.wear = number.min(255) as u8,
            "j" => self.meet = number.min(u32::MAX as u64) as u32,
            "k" => self.crumb = number.min(u32::MAX as u64) as u32,
            "y" => self.trades = number.min(255) as u8,
            "r" => self.rival = Some(number.min(255) as u8),
            _ => {
                let k = MORE.iter().position(|m| m.0 == key).ok_or(format!("unknown part: {key}{number}"))?;
                if number > MORE[k].1 as u64 { return Err(format!("{key} goes up to {}", MORE[k].1)); }
                self.more[k] = number as u8;
            }
        }
        Ok(())
    }

    /// What a letter of the address stands for now.
    pub fn get(&self, key: &str) -> u64 {
        match key {
            "g" => self.game as u64, "m" => self.mind as u64, "u" => self.mu as u64, "t" => self.tokens as u64, "s" => self.seed, "d" => self.trial as u64, "f" => self.founders as u64,
            "w" => self.wear as u64, "j" => self.meet as u64, "k" => self.crumb as u64, "y" => self.trades as u64, "r" => self.rival.map_or(u64::MAX, |r| r as u64),
            _ => MORE.iter().position(|m| m.0 == key).map_or(0, |k| self.more[k] as u64),
        }
    }

    /// The same in its plain form, or what is wrong with it.
    pub fn checked(self) -> Result<Spec, String> {
        let spec = self;
        if spec.game as usize >= games::COUNT { return Err("no such game".into()); }
        if spec.mind.max(spec.rival.unwrap_or(0)) > crate::mind::LAST { return Err("no such mind".into()); }
        if spec.mu > 63 { return Err("the rate is 1 in 2^u, u up to 63".into()); }
        if !(1..=16).contains(&spec.wear) { return Err("tokens wear off with 1 in 2^w, w from 1 to 16".into()); }
        if spec.trades > 63 { return Err("a child changes its trade with 1 in 2^y, y up to 63".into()); }
        if spec.meet > 1 << 16 { return Err("agents meet with a chance of j in 65,536".into()); }
        if spec.founders != 0 && !(3..=spec.tokens / 4).contains(&spec.founders) { return Err("3 founders, or up to a quarter of the tokens".into()); }
        if spec.trial > TRIALS { return Err("no such trial".into()); }
        if !(16..=1 << 24).contains(&spec.tokens) { return Err("16 to 16,777,216 tokens".into()); }
        Ok(spec.canonical())
    }

    /// Whether there are two kinds of food, one for each trade.
    pub fn two_foods(&self) -> bool { self.trades > 0 && self.trial != NAMES }

    pub fn has(&self, rule: usize) -> bool { self.more[rule] > 0 }

    /// Whether the network may lie in several pieces.
    pub fn apart(&self) -> bool { matches!(self.trial, PIECES | STRANGERS) }

    pub fn canonical(mut self) -> Spec {
        self.law = self.law.canonical();
        if self.law.contest != LINK_MOVES { self.game = 0; }
        if !self.law.signals() {
            if self.mind == 3 { self.mind = 2; }
            if self.rival == Some(3) { self.rival = Some(2); }
        }
        if self.rival == Some(self.mind) { self.rival = None; }
        if self.trial == 7 && self.law.death == ONE_HEIR { self.law.death = NO_PASSAGE; }
        if !self.law.flows() { (self.trades, self.more[SPRINGS], self.more[VEINS]) = (0, 0, 0); }
        // What comes up at the springs falls nowhere else.
        if self.more[SPRINGS] > 0 { self.law.lost = GROUND; }
        if self.law.contest != PLACE_STAKES { self.more[HOMELY] = 0; }
        if self.law.contest != PLACE_STAKES || self.law.decide != COALITION { self.more[HEADS] = 0; }
        if !matches!(self.law.contest, LINK_MOVES | LINK_STAKES) { self.more[CATCH] = 0; }
        if self.more[LEAST] == 1 { self.more[LEAST] = 0; }
        // Founders need a token for each link, and others to be linked with.
        let founders = if self.founders > 0 { self.founders } else { (self.tokens / 4).max(3) };
        self.more[NEAREST] = (self.more[NEAREST] as u32).min(founders - 1).min(self.tokens / founders) as u8 & !1;
        if self.more[NEAREST] < 4 { (self.more[NEAREST], self.more[MOVED]) = (0, 0); }
        // Rules are about what to do to a neighbour.
        if !self.law.fights() {
            if self.mind == crate::mind::RULES { self.mind = 2; }
            if self.rival == Some(crate::mind::RULES) { self.rival = Some(2); }
        }
        let meant_for = match self.trial { SEWN | IN_PLACE | PIECES | STRANGERS => LARGEST_PIECE, 3..=5 => ONE_HEIR, 6 => JOIN_HANDS, _ => NONE };
        if self.law.death != meant_for && !(self.trial == BLIND && self.law.chooses()) && !(self.trial == NAMES && self.trades > 0)
            && !(self.trial == PLAIN && (self.mind == crate::mind::RULES || self.rival == Some(crate::mind::RULES))) { self.trial = 0; }
        if self.founders == (self.tokens / 4).max(3) { self.founders = 0; }
        if !self.law.flows() { self.wear = WEAR; }
        if self.trial != PIECES { (self.meet, self.crumb) = (0, 0); }
        self
    }

    pub fn text(&self) -> String {
        let trial = if self.trial > 0 { format!("-d{}", self.trial) } else { String::new() };
        let rival = self.rival.map_or(String::new(), |r| format!("-r{r}"));
        let start = if self.founders > 0 { format!("-f{}", self.founders) } else { String::new() };
        let wear = if self.wear != WEAR { format!("-w{}", self.wear) } else { String::new() };
        let meet = if self.meet > 0 { format!("-j{}", self.meet) } else { String::new() };
        let crumb = if self.crumb > 0 { format!("-k{}", self.crumb) } else { String::new() };
        let trades = if self.trades > 0 { format!("-y{}", self.trades) } else { String::new() };
        let more: String = MORE.iter().zip(self.more).filter(|m| m.1 > 0).map(|(m, v)| format!("-{}{v}", m.0)).collect();
        format!("{}-g{}-m{}-u{}-t{}-s{}{trial}{start}{rival}{wear}{meet}{crumb}{trades}{more}", self.law.text(), self.game, self.mind, self.mu, self.tokens, self.seed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_reads_back() {
        let s = Spec::parse("323313232-g0-m2-u4-t1024-s9").unwrap();
        assert_eq!(Spec::parse(&s.text()).unwrap(), s);
        assert_eq!(Spec::parse("101103201-g8-m2-u4-t4096-s2-f3").unwrap().text(), "101103201-g8-m2-u4-t4096-s2-f3");
        assert_eq!(Spec::parse("101103201-g8-m2-u4-t4096-s2-f1024").unwrap().text(), "101103201-g8-m2-u4-t4096-s2");
        assert!(Spec::parse("101103201-t4096-f2").is_err());
        let trial = "101103201-g8-m2-u4-t4096-s2-d1";
        assert_eq!(Spec::parse(trial).unwrap().text(), trial);
        assert_eq!(Spec::parse("101103001-g8-m3-u4-t4096-s2-d1").unwrap().trial, 0);
        for (law, trial, kept) in [("402103220", 9, 9), ("402103220", 10, 10), ("402103120", 9, 0), ("402103020", 10, 0)] {
            assert_eq!(Spec::parse(&format!("{law}-m2-d{trial}")).unwrap().trial, kept);
        }
        assert_eq!(Spec::parse("101103101-g8-m2-u4-t4096-s2-d7").unwrap().text(), "101103301-g8-m2-u4-t4096-s2");
        // Two kinds of mind in one world, unless they are the same.
        let two = "101103201-g8-m4-u4-t4096-s2-f32-r5";
        assert_eq!(Spec::parse(two).unwrap().text(), two);
        assert_eq!(Spec::parse("101103201-g8-m2-u4-t4096-s2-r3").unwrap().text(), "101103201-g8-m2-u4-t4096-s2");
        assert!(Spec::parse("101103201-r9").is_err());
        // Chance instead of choice, only where there is a choice.
        assert_eq!(Spec::parse("101103201-g8-m2-u4-t4096-s2-d8").unwrap().trial, 0);
        assert_eq!(Spec::parse("101104201-g8-m2-u4-t4096-s2-d8").unwrap().trial, BLIND);
        assert_eq!(Spec::parse("101103241-g8-m2-u4-t4096-s2-d8").unwrap().trial, BLIND);
        assert!(Spec::parse("9").is_err());
        assert!(Spec::parse("523313232").is_err());
        // Without fights it means nothing who wins, and nothing is staked.
        // How fast tokens wear off is only named where they do, and not at its usual value.
        for (from, to) in [("402103220-w4", "402103220-g0-m2-u4-t4096-s1-w4"), ("402103220-w5", "402103220-g0-m2-u4-t4096-s1"), ("101103201-g8-w4", "101103201-g8-m2-u4-t4096-s1")] {
            assert_eq!(Spec::parse(from).unwrap().text(), to);
        }
        assert!(Spec::parse("402103220-w0").is_err());
        // How often agents meet is only named where pieces live on.
        for (from, to) in [("402103220-d9-f32-w4-j64", "402103220-g0-m2-u4-t4096-s1-d9-f32-w4-j64"), ("402103220-d9-j0", "402103220-g0-m2-u4-t4096-s1-d9"), ("402103220-j64", "402103220-g0-m2-u4-t4096-s1"), ("402103220-d10-j64", "402103220-g0-m2-u4-t4096-s1-d10")] {
            assert_eq!(Spec::parse(from).unwrap().text(), to);
        }
        // So is the size up to which a piece that breaks off dies.
        for (from, to) in [("402103220-d9-k8-j64", "402103220-g0-m2-u4-t4096-s1-d9-j64-k8"), ("402103220-d9-k0", "402103220-g0-m2-u4-t4096-s1-d9"), ("402103220-k8", "402103220-g0-m2-u4-t4096-s1"), ("402103120-d9-k8", "402103120-g0-m2-u4-t4096-s1")] {
            assert_eq!(Spec::parse(from).unwrap().text(), to);
        }
        // Two trades only where food runs, and names alone only beside them.
        for (from, to) in [("403204300-y6-w7", "403204300-g0-m2-u4-t4096-s1-w7-y6"), ("403204300-y0", "403204300-g0-m2-u4-t4096-s1"), ("101103201-g8-y6", "101103201-g8-m2-u4-t4096-s1"), ("403204300-d11", "403204300-g0-m2-u4-t4096-s1"), ("403204300-d11-y6", "403204300-g0-m2-u4-t4096-s1-d11-y6")] {
            assert_eq!(Spec::parse(from).unwrap().text(), to);
        }
        // The rules of the older projects, only where they mean something.
        for (from, to) in [("321212020-m4-h1-c10-a7", "321212020-g0-m4-u4-t4096-s1-a7-c10-h1"), ("101103201-g8-e4-v1-h1-i3", "101103201-g8-m2-u4-t4096-s1-i3"),
                           ("403204300-v1-i3-e9-m7", "402204300-g0-m2-u4-t4096-s1-e9-v1"), ("403204300-a0-b0", "403204300-g0-m2-u4-t4096-s1"), ("321213222-i2-l9-b2", "321213222-g0-m2-u4-t4096-s1-b2-l9")] {
            assert_eq!(Spec::parse(from).unwrap().text(), to);
            assert_eq!(Spec::parse(to).unwrap().text(), to);
        }
        assert_eq!(Spec::parse("101103201-g8-m7-d12").unwrap().text(), "101103201-g8-m7-u4-t4096-s1-d12");
        // The start of the first Graph of Life. The usual ring is not named.
        for (from, to) in [("-f40-p20-q4", "-f40-q4-p20"), ("-f40-q5", "-f40-q4"), ("-q2-p20", ""), ("-p20", ""), ("-f4-q8", "-f4"), ("-q6-p1", "-q4-p1")] {
            assert_eq!(Spec::parse(&format!("321213222-m2{from}")).unwrap().text(), format!("321213222-g0-m2-u4-t4096-s1{to}"));
        }
        assert_eq!(Spec::parse("101103201-g8-m2-d12").unwrap().trial, 0);
        assert!(Spec::parse("321212020-b3").is_err());
        assert!(Spec::parse("403204300-y64").is_err());
        assert!(Spec::parse("402103220-d9-j65537").is_err());
        assert_eq!(Spec::parse("421323121-g8-m2").unwrap().law.text(), "402103120");
        assert_eq!(Spec::parse("403304100").unwrap().law.text(), "403304100");
        assert_eq!(Spec::parse("423310102").unwrap().law.text(), "403110100");
    }

    #[test]
    fn canonical_is_settled() {
        let laws = all_laws();
        println!("{} different laws", laws.len());
        for l in &laws { assert_eq!(l.canonical(), *l); }
        let mut set = std::collections::HashSet::new();
        assert!(laws.iter().all(|l| set.insert(*l)));
    }
}
