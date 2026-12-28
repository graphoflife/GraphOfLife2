//! One table of all settings, and the number of a world that is made from it.
//!
//! Every setting stands in the number the same way. A capital letter asks a
//! question about the world: `C` what is contested, `X` what happens when an
//! agent dies. Behind it stands the answer: `C3`. Small letters behind a
//! capital say more about it: `C3i1.5` is a contest over places in which a
//! token at home counts one and a half times. Behind each letter stands the
//! place of a word in its list (from 0), or an amount. Questions are always
//! answered, if they have a meaning in this world. A small letter with its
//! usual value is left out, and so is what nothing in this world asks for.
//! The dashes are only there for the eye.
//!
//! In words a world is `contested=places,winner=coalition,seed=3`. A number
//! can stand in front: `C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1,seed=3`.

use crate::law::{self, Law, Spec};
use crate::rules::{Allocation, Contest, Mates, Parts, Rules, Says, WealthGuard};

pub struct Setting {
    pub name: &'static str,
    /// Its capital letter, and the small one behind it, if it is no question of its own.
    pub at: &'static str,
    /// The words for its values. Where there are none, the value is an amount.
    pub words: &'static [&'static str],
    pub usual: &'static str,
}

const NO: &[&str] = &["off", "on"];
const fn s(at: &'static str, name: &'static str, words: &'static [&'static str], usual: &'static str) -> Setting { Setting { name, at, words, usual } }

/// Every setting of a world, in the order of its number.
pub const SETTINGS: [Setting; 91] = [
    s("C", "contested", &["nothing", "moves", "links", "places", "food", "shares"], "places"),
    s("Ca", "allocation", Allocation::ALL, "full"),
    s("Cc", "catch_minds", &[], "0"),
    s("Ce", "springs", &[], "0"),
    s("Cg", "game_of_moves", &[], "8"),
    s("Ci", "incumbency", &[], "1"),
    s("Ck", "keep_home", &[], "0"),
    s("Cv", "veins", NO, "off"),
    s("Cw", "wear", &[], "5"),
    s("Cy", "trades", &[], "0"),
    s("D", "winner", &["larger", "lottery", "coalition"], "larger"),
    s("Dk", "locks", NO, "off"),
    s("Dp", "pool", crate::rules::Pool::ALL, "off"),
    s("Dr", "revolt_tokens", crate::rules::RevoltTokens::ALL, "both"),
    s("Dt", "tag_rate", &[], "0"),
    s("Dw", "wealth_guard", WealthGuard::ALL, "off"),
    s("F", "lost", &["back", "winner", "ground", "neighbours"], "winner"),
    s("P", "passes", &["nothing", "tokens", "signals", "both"], "nothing"),
    s("B", "births", &["enough", "choice", "win", "shares"], "enough"),
    s("Bc", "least_child", &[], "1"),
    s("Bf", "child_floor", crate::rules::ChildFloor::ALL, "fixed"),
    s("Bg", "allow_gifting", NO, "off"),
    s("Bh", "allow_handover", NO, "off"),
    s("Bk", "parent_keeps", NO, "off"),
    s("Bl", "birth_links", &[], "0"),
    s("Bm", "two_parents", &["no", "any", "richest", "parents"], "no"),
    s("Bp", "mate_pays", NO, "off"),
    s("H", "child_links", &["parent", "handed_over", "one_more", "many", "chosen"], "many"),
    s("X", "deaths", &["join_hands", "one_heir", "largest_piece", "no_passage", "estate"], "one_heir"),
    s("Xa", "die_by_chance", &[], "0"),
    s("Xb", "buy_life", NO, "off"),
    s("Xc", "cull", &["off", "largest"], "off"),
    s("Xh", "redistribution", crate::rules::Heirs::ALL, "uniform"),
    s("Xj", "strangers_meet", &[], "0"),
    s("Xk", "crumbs", &[], "0"),
    s("Xm", "mend_on_death", NO, "off"),
    s("Xn", "tokens_created_per_phase", &[], "0"),
    s("Xo", "max_age", &[], "0"),
    s("Xs", "source", crate::rules::Source::ALL, "off"),
    s("Xt", "trial", &[], "0"),
    s("L", "links", &["stay", "step_on", "cut", "step_on_and_cut", "buy", "buy_and_step_on", "buy_and_cut", "buy_step_on_and_cut", "lapse"], "stay"),
    s("Lc", "link_cut", crate::rules::LinkCut::ALL, "off"),
    s("Le", "upkeep_to", crate::rules::UpkeepTo::ALL, "end"),
    s("Lm", "link_consent", crate::rules::Consent::ALL, "mutual"),
    s("Ln", "prune_needs", &[], "0"),
    s("Lp", "prune_after", crate::rules::PruneAfter::ALL, "contest"),
    s("Lr", "link_steering", crate::rules::Steering::ALL, "random"),
    s("Ls", "link_search", crate::rules::Search::ALL, "off"),
    s("Lu", "link_upkeep", crate::rules::Upkeep::ALL, "off"),
    s("Lv", "valence", &[], "0"),
    s("Lw", "inactive_window", crate::rules::Window::ALL, "phase"),
    s("K", "link_cost", &["room", "locked", "nothing", "held"], "room"),
    s("M", "minds", &["0", "1", "2", "3", "4", "5", "6", "7", "brain"], "2"),
    s("Ma", "hidden_activation", crate::rules::Curve::ALL, "sigmoid"),
    s("Mb", "brain_bits", &[], "16"),
    s("Mc", "mutate_on_replication", NO, "on"),
    s("Md", "mutation_noise_std", &[], "0.2"),
    s("Me", "exchange_messages", NO, "on"),
    s("Mf", "message_prepass", NO, "off"),
    s("Mg", "sense_last_game", NO, "off"),
    s("Mh", "hidden_layers", &[], "16"),
    s("Mi", "inherited_step", NO, "off"),
    s("Mk", "brain_kind", crate::rules::Kind::ALL, "float16"),
    s("Ml", "living_minds", &[], "0"),
    s("Mm", "self_message", crate::rules::SelfMessage::ALL, "own"),
    s("Mn", "mutation_numbers", &[], "0"),
    s("Mo", "random_decisions", NO, "off"),
    s("Mp", "mutation_probability", &[], "0.2"),
    s("Mq", "sense_gifts", NO, "off"),
    s("Mr", "rival", &[], "none"),
    s("Ms", "mutation_sparsity", &[], "0.1"),
    s("Mt", "sense_time", NO, "off"),
    s("Mu", "mistakes", &[], "4"),
    s("Mw", "message_amount", &[], "8"),
    s("Mz", "random_input_amount", &[], "5"),
    s("R", "round", &["contest_first", "births_first", "births_only"], "contest_first"),
    s("Re", "extinction_threshold", &[], "20"),
    s("Rf", "founders", &[], "1:4"),
    s("Rl", "ring_links", &[], "2"),
    s("Rn", "network", crate::rules::Network::ALL, "free"),
    s("Rp", "ring_moved", &[], "0"),
    s("Rs", "sink", crate::rules::Sink::ALL, "off"),
    s("I", "islands", NO, "off"),
    s("Ib", "islands_births", crate::rules::IslandBirths::ALL, "joined"),
    s("Ik", "islands_keeps", crate::rules::IslandKeeps::ALL, "nodes"),
    s("Im", "islands_mutation", crate::rules::IslandMutation::ALL, "island"),
    s("Is", "islands_stakes", crate::rules::IslandStakes::ALL, "summed"),
    s("It", "islands_tokens", crate::rules::IslandTokens::ALL, "node"),
    s("Ix", "islands_split", crate::rules::IslandSplit::ALL, "changed"),
    s("T", "total_tokens", &[], "4096"),
    s("S", "seed", &[], "1"),
];

/// Short names for three worlds that much was tried with. They are worlds like any other.
pub const EXAMPLES: [(&str, &str); 3] = [
    ("gol-1", "C5D2P0-B3h1-X4c1-L8K2-M8c0f1h50.45.40.35.30k0p0.5w5-R1f1:100l4p20-T10000-S1"),
    ("B1", "C5D2P0-B3h1-X4c1-L8K2-M8c0f1h50.45.40.35.30w30-R1f1:100l4p20-T10000-S1"),
    ("B2", "C5i1.5k0.3D2P0-B3c10k1l2-X4c1m1o100-L8n2v8K2-M8-R1f1:100l4p20-T10000-S1"),
];

/// What is wrong with a world, and the setting it hangs on, if it is one.
pub struct Wrong { pub why: String, pub name: Option<&'static str> }
impl From<String> for Wrong { fn from(why: String) -> Wrong { Wrong { why, name: None } } }

fn find(name: &str) -> Option<&'static Setting> { SETTINGS.iter().find(|s| s.name == name) }
impl Setting {
    fn question(&self) -> bool { self.at.len() == 1 }
    /// A value as it stands in the number.
    fn short(&self, value: &str) -> String { self.words.iter().position(|w| *w == value).map_or(value.replace('-', "."), |k| k.to_string()) }
    /// And back.
    fn long(&self, short: &str) -> Option<String> {
        if self.words.is_empty() { return Some(if self.name == "hidden_layers" { short.replace('.', "-") } else { short.into() }); }
        self.words.get(short.parse::<usize>().ok()?).map(|w| w.to_string())
    }
}
/// Which of the parts of a number stand together between two dashes.
const TOGETHER: [&str; 9] = ["CDFP", "BH", "X", "LK", "M", "R", "I", "T", "S"];

type Pairs = Vec<(&'static Setting, String)>;

/// Reads a number: every letter and what stands behind it.
fn from_number(text: &str) -> Result<Pairs, String> {
    let (mut pairs, mut capital, mut rest) = (vec![], None, text);
    loop {
        rest = rest.trim_start_matches('-');
        let Some(letter) = rest.chars().next() else { return Ok(pairs) };
        let end = rest[letter.len_utf8()..].find(|c: char| !c.is_ascii_digit() && !".:".contains(c)).map_or(rest.len(), |k| k + letter.len_utf8());
        let wrong = || format!("not understood in the number: {}", &rest[..end]);
        if letter.is_ascii_uppercase() { capital = Some(letter); }
        let at: String = if letter.is_ascii_uppercase() { letter.into() } else { [capital.ok_or_else(wrong)?, letter].iter().collect() };
        let setting = SETTINGS.iter().find(|s| s.at == at).ok_or_else(wrong)?;
        // A capital without an answer only says what the small letters behind it are about: `Xt9`.
        if end == letter.len_utf8() { if letter.is_ascii_uppercase() && rest[end..].starts_with(|c: char| c.is_ascii_lowercase()) { rest = &rest[end..]; continue; } return Err(wrong()); }
        put(&mut pairs, setting, setting.long(&rest[letter.len_utf8()..end]).ok_or_else(wrong)?);
        rest = &rest[end..];
    }
}

/// Reads a world: a number or an example, then settings in words, in any order. Without a number it is only words.
fn read(text: &str) -> Result<Pairs, String> {
    let mut words = text.split([' ', ',']).filter(|w| !w.is_empty()).peekable();
    let first = *words.peek().ok_or("a world needs a number or a setting")?;
    let mut pairs = match EXAMPLES.iter().find(|e| e.0 == first) {
        Some(e) => { words.next(); from_number(e.1)? }
        None if first.contains('=') => vec![],
        None if first.starts_with('C') => { words.next(); from_number(first)? }
        None => return Err(format!("the number of a world begins with C, not like {first:?}")),
    };
    // What is said later counts.
    for (setting, value) in said(words)? { put(&mut pairs, setting, value); }
    Ok(pairs)
}
fn put(pairs: &mut Pairs, setting: &'static Setting, value: String) { pairs.retain(|p| p.0.name != setting.name); pairs.push((setting, value)); }
fn said<'a>(words: impl Iterator<Item = &'a str>) -> Result<Pairs, String> {
    words.map(|word| {
        let (name, value) = word.split_once('=').ok_or(format!("{word:?} is no setting=value"))?;
        Ok((find(name).ok_or(format!("{name:?} is no setting"))?, value.to_string()))
    }).collect()
}

/// An amount with up to three digits behind the point, in thousandths.
fn thousandths(value: &str) -> Option<u32> { let v = value.parse::<f64>().ok()? * 1000.0; ((0.0..=1e6).contains(&v) && (v - v.round()).abs() < 1e-6).then_some(v.round() as u32) }
fn from_thousandths(v: u32) -> String { (v as f64 / 1000.0).to_string() }

impl Rules {
    /// A world by its number or in words. A setting that no part of this world reads is refused: it would only give the world a second name.
    pub fn parse(text: &str) -> Result<Rules, String> {
        let first = text.split([' ', ',']).find(|w| !w.is_empty()).unwrap_or("");
        let rest = text.split([' ', ',']).filter(|w| !w.is_empty()).skip(!first.contains('=') as usize);
        let asked: Vec<&str> = rest.filter_map(|w| w.split_once('=')).map(|w| w.0).collect();
        Rules::build(&read(text)?, &asked).map_err(|w| w.why)
    }

    /// Like `parse`, for menus: what follows a `;` is wished for, and what does
    /// not fit it any more is left out. `B2,prune_needs=0;links=stay` is `B2,links=stay`.
    pub fn fitted(text: &str) -> Result<Rules, String> {
        let Some((old, wishes)) = text.split_once(';') else { return Rules::parse(text) };
        let mut pairs = Rules::parse(old)?.pairs();
        let wishes = said(wishes.split([' ', ',']).filter(|w| !w.is_empty()))?;
        for (setting, _) in &wishes { pairs.retain(|p| p.0.name != setting.name); }
        // A usual value may be wished for even where nobody asks for it.
        let asked: Vec<&str> = wishes.iter().filter(|w| w.1 != w.0.usual).map(|w| w.0.name).collect();
        let build = |pairs: &Pairs| Rules::build(&pairs.iter().chain(&wishes).cloned().collect::<Vec<_>>(), &asked);
        loop {
            let wrong = match build(&pairs) { Ok(r) => return Ok(r), Err(w) => w };
            // If one setting is to blame, that one goes. Else any one without which there is a world.
            let blamed = wrong.name.and_then(|n| pairs.iter().position(|p| p.0.name == n));
            let less = |k: usize| { let mut p = pairs.clone(); p.remove(k); p };
            if let Some(k) = blamed { pairs = less(k); continue; }
            let details: Vec<usize> = (0..pairs.len()).filter(|&k| !pairs[k].0.question()).collect();
            for &k in &details { if let Ok(r) = build(&less(k)) { return Ok(r); } }
            // If no single one is enough, the details of the questions that are answered anew.
            let anew = |p: &(&Setting, String)| !p.0.question() && wishes.iter().any(|w| w.0.at[..1] == p.0.at[..1]);
            if pairs.iter().any(anew) { pairs.retain(|p| !anew(p)); continue; }
            return Err(wrong.why);
        }
    }

    /// Makes a world of these settings; the others have their usual values. `asked` are those somebody named in words.
    fn build(pairs: &[(&'static Setting, String)], asked: &[&str]) -> Result<Rules, Wrong> {
        let value = |name: &str| pairs.iter().find(|p| p.0.name == name).map_or(find(name).unwrap().usual, |p| &p.1);
        let mut r = Rules::frozen();
        r.parts = Parts { round: value("round") != "contest_first", contested: value("contested") == "shares" || value("round") == "births_only", births: value("births") == "shares",
                          links: value("links") == "lapse", deaths: value("deaths") == "estate", minds: value("minds") == "brain" };
        r.game = value("round") != "births_only";
        if !r.game && value("contested") != "nothing" { return Err(Wrong { why: "with births alone nothing is contested: contested=nothing".into(), name: Some("contested") }); }
        for s in &SETTINGS {
            let v = value(s.name);
            let known = s.words.is_empty() || s.words.contains(&v);
            if !known || r.put(s.name, v).is_none() {
                return Err(Wrong { why: if s.words.is_empty() { format!("{v:?} does not fit {}", s.name) } else { format!("{} is one of {}, not {v:?}", s.name, s.words.join(", ")) }, name: Some(s.name) });
            }
        }
        r.founding(value("founders")).ok_or(Wrong { why: format!("{:?} does not fit founders: a number, or 1:100 for one for every 100 tokens", value("founders")), name: Some("founders") })?;
        for name in asked {
            if !r.asks(name) { return Err(Wrong { why: format!("nothing in this world reads {name}"), name: Some(find(name).unwrap().name) }); }
        }
        // Some answers go only with some others.
        let (p, l) = (r.parts, r.spec.law);
        for (name, bad, why) in [
            ("wealth_guard", !p.contested && r.asks("wealth_guard") && matches!(value("wealth_guard"), "limit" | "level"), "wealth_guard=limit and level need contested=shares"),
            ("two_parents", if p.births { value("two_parents") == "richest" } else { value("two_parents") == "parents" }, "two_parents=parents needs births=shares, and richest goes with the other births"),
            ("link_cost", !r.whole() && value("link_cost") == "held", "link_cost=held needs round=births_first, contested=shares, births=shares, links=lapse and deaths=estate"),
            ("islands", r.islands && !r.whole(), "islands need round=births_first, contested=shares, births=shares, links=lapse and deaths=estate"),
            ("network", value("network") == "fixed" && !r.whole(), "network=fixed needs round=births_first, contested=shares, births=shares, links=lapse and deaths=estate"),
            ("keep_home", !p.contested && l.contest == law::PLACE_STAKES && self::thousandths(value("keep_home")).is_none_or(|k| k > 1000), "keep_home lies between 0 and 1, with three digits behind the point"),
            ("incumbency", !p.contested && l.contest == law::PLACE_STAKES && self::thousandths(value("incumbency")).is_none_or(|k| k == 0 || k as u64 * r.total_tokens as u64 >= 1 << 32), "incumbency is above 0, with three digits behind the point, and not that large in a world of that size"),
        ] { if bad { return Err(Wrong { why: why.into(), name: Some(name) }); } }
        // Without a contest no part of the number says how one is won. So it must be the same in all such worlds.
        if !r.game {
            for s in SETTINGS.iter().filter(|s| "CDF".contains(&s.at[..1]) && s.name != "contested") { if !r.counts(s.name) { r.put(s.name, s.usual); } }
            // The program of the first Graph of Life builds a brain with the question about coalitions, also where nobody ever asks it.
            r.allow_revolutions = true;
        }
        r.settled().map_err(Wrong::from)
    }

    /// Whether all but the minds follow the rules by which links can be held and islands live.
    fn whole(&self) -> bool { let p = self.parts; p.round && p.contested && p.births && p.links && p.deaths }

    /// Sets one setting. `None`: the value does not fit it.
    fn put(&mut self, name: &str, value: &str) -> Option<()> {
        let at = find(name)?.words.iter().position(|w| *w == value).unwrap_or(0) as u8;
        let p = self.parts;
        let (law, spec): (&mut Law, _) = (&mut self.spec.law, value.parse::<u64>());
        match name {
            "contested" => if !p.contested { law.contest = at },
            "births" => if !p.births { law.birth = at },
            "deaths" => if !p.deaths { law.death = at },
            "links" => if !p.links { law.links = at },
            "minds" => if !p.minds { self.spec.mind = at },
            "round" | "founders" => (),
            "winner" => { (self.contest, self.allow_revolutions) = (if at == 1 { Contest::Lottery } else { Contest::Largest }, at == 2); if !p.contested { law.decide = at; } }
            "lost" => law.lost = at,
            "passes" => law.pass = at,
            "child_links" => law.child = at,
            "link_cost" => { if at < 3 && [p.contested, p.births, p.links, p.deaths].contains(&false) { law.cost = at; } self.link_token = at == 3; }
            "least_child" => { self.min_child = value.parse().ok()?; self.spec.more[law::LEAST] = if p.births || self.min_child == 1 { 0 } else { u8::try_from(self.min_child).ok().filter(|v| (1..=law::MORE[law::LEAST].1).contains(v))? }; }
            "two_parents" => { (self.mix_at_birth, self.mix_mates) = (at > 0, if at == 3 { Mates::Parents } else { Mates::Any }); self.spec.more[law::MIX] = at.min(2); }
            "wealth_guard" => { self.set(name, value)?; self.spec.more[law::HEADS] = (value == "heads") as u8; }
            "veins" => self.spec.more[law::VEINS] = at,
            "keep_home" | "incumbency" => {
                self.set(name, value)?;
                let v = thousandths(value).unwrap_or(0);
                if name == "keep_home" { self.spec.keep = v } else { self.spec.weigh = v }
            }
            "ring_links" => { self.k_neighbors = value.parse().ok().filter(|k| *k >= 2)?; self.spec.more[law::NEAREST] = if self.k_neighbors < 4 { 0 } else { self.k_neighbors.min(law::MORE[law::NEAREST].1 as usize) as u8 }; }
            "ring_moved" => { let v: f64 = value.parse().ok().filter(|v| (0.0..=100.0).contains(v))?; self.rewire_p = v / 100.0; self.spec.more[law::MOVED] = v as u8; if !p.round && v.fract() > 0.0 { return None; } }
            "rival" => self.spec.rival = if value == "none" { None } else { Some(value.parse().ok()?) },
            "total_tokens" => { self.total_tokens = value.parse().ok()?; self.spec.tokens = self.total_tokens; }
            "seed" => { self.seed = spec.ok()?; self.spec.seed = self.seed; }
            _ => match KEYS.iter().find(|k| k.0 == name) { Some(k) => self.spec.set(k.1, spec.ok()?).ok()?, None => self.set(name, value)? },
        }
        Some(())
    }

    /// How many founders: a number, or `1:100`, one for every 100 tokens.
    fn founding(&mut self, value: &str) -> Option<()> {
        let each = value.strip_prefix("1:").map(|e| e.parse::<u32>().ok().filter(|e| *e > 0)).map_or(Some(None), |e| e.map(Some))?;
        let n = match each { Some(e) => self.total_tokens / e, None => value.parse().ok()? };
        self.n_nodes = if each == Some(4) { n.max(3) } else { n } as usize;
        self.spec.founders = if each == Some(4) || self.parts.round { 0 } else if n == 0 { return None } else { n };
        Some(())
    }

    /// What a setting is here, in words.
    pub fn say(&self, name: &str) -> String {
        let (p, s, l) = (self.parts, &self.spec, &self.spec.law);
        let own = |first: bool, at: u8| { let words = find(name).unwrap().words; if first { words.len() - 1 } else { at as usize } };
        let at = match name {
            "contested" => if !self.game { 0 } else { own(p.contested, l.contest) },
            "births" => own(p.births, l.birth),
            "deaths" => own(p.deaths, l.death),
            "links" => own(p.links, l.links),
            "minds" => own(p.minds, s.mind),
            "round" => p.round as usize + !self.game as usize,
            "winner" => if p.contested { if self.contest == Contest::Lottery { 1 } else { 2 * self.allow_revolutions as usize } } else { l.decide as usize },
            "lost" => l.lost as usize,
            "passes" => l.pass as usize,
            "child_links" => l.child as usize,
            "link_cost" => if self.whole() { 2 + self.link_token as usize } else { l.cost as usize },
            "two_parents" => if p.births { if self.mix_at_birth { 1 + 2 * (self.mix_mates == Mates::Parents) as usize } else { 0 } } else { s.more[law::MIX] as usize },
            "veins" => s.more[law::VEINS] as usize,
            "wealth_guard" if !p.contested => return if s.has(law::HEADS) { "heads" } else { "off" }.into(),
            "keep_home" if !p.contested => return from_thousandths(s.keep),
            "incumbency" if !p.contested => return from_thousandths(s.weigh),
            "least_child" => return if p.births { self.min_child } else { (s.more[law::LEAST] as u32).max(1) }.to_string(),
            "rival" => return s.rival.map_or("none".into(), |r| r.to_string()),
            "ring_links" => return if p.round { (self.k_neighbors & !1).to_string() } else { (s.more[law::NEAREST] as u32).max(2).to_string() },
            "ring_moved" => return if p.round { ((self.rewire_p * 1e8).round() / 1e6).to_string() } else { s.more[law::MOVED].to_string() },
            "founders" => {
                let n = if p.round { self.n_nodes as u32 } else if s.founders > 0 { s.founders } else { (s.tokens / 4).max(3) };
                return if n == (s.tokens / 4).max(3) { "1:4".into() } else if n == s.tokens / 100 { "1:100".into() } else { n.to_string() };
            }
            _ => return match KEYS.iter().find(|k| k.0 == name) { Some(k) => s.get(k.1).to_string(), None => self.is(name) },
        };
        find(name).unwrap().words[at].into()
    }

    /// Whether a setting makes a difference in this world as it is.
    pub fn counts(&self, name: &str) -> bool {
        let (p, l) = (self.parts, self.spec.law);
        let places = p.contested && self.game || !p.contested && l.contest == law::PLACE_STAKES;
        match name {
            "contested" | "births" | "deaths" | "links" | "minds" | "round" | "founders" | "ring_links" | "least_child" | "two_parents" | "total_tokens" | "seed" => true,
            "ring_moved" => p.round || self.spec.more[law::NEAREST] > 0,
            "winner" => if p.contested { self.game } else { self.matters("winner") },
            "wealth_guard" => if p.contested { self.game } else { self.matters("heads_count") },
            "keep_home" | "incumbency" => places,
            "link_cost" => self.whole() || self.matters("link_cost"),
            "mate_pays" => p.births && self.mix_at_birth,
            "allocation" | "revolt_tokens" | "pool" | "tag_rate" | "locks" | "source" | "sink" | "network" | "islands" if !self.game => false,
            _ => self.matters(name),
        }
    }
    /// The same, but by the questions alone: whether the part of the world it belongs to is there.
    fn asks(&self, name: &str) -> bool {
        match name { "winner" | "wealth_guard" | "keep_home" | "incumbency" => true, "ring_moved" | "mate_pays" => true, _ if self.counts(name) => true, "link_cost" => false, _ => self.reads(name) }
    }

    /// All that says which world this is: every question that has a meaning here, and every detail that is not usual.
    fn pairs(&self) -> Pairs {
        SETTINGS.iter().filter(|s| self.counts(s.name)).map(|s| (s, self.say(s.name))).filter(|(s, v)| v != s.usual || s.question() && !"RI".contains(s.at)).collect()
    }

    /// The number of this world.
    pub fn text(&self) -> String { self.write(&self.pairs(), &TOGETHER) }
    /// The part of the number that is the law alone: neither its minds and its start nor its size and seed.
    pub fn law_text(&self) -> String { self.write(&self.pairs(), &TOGETHER[..4]) }
    fn write(&self, pairs: &Pairs, together: &[&str]) -> String {
        together.iter().map(|letters| {
            let mut text = String::new();
            for letter in letters.chars() {
                let own: Vec<_> = pairs.iter().filter(|p| p.0.at.starts_with(letter)).collect();
                // Details never stand without their question.
                if own.first().is_some_and(|p| !p.0.question()) { let s = SETTINGS.iter().find(|s| s.at.starts_with(letter)).unwrap(); text += &format!("{letter}{}", s.short(&self.say(s.name))); }
                for (s, v) in own { text += &format!("{}{}", &s.at[s.at.len() - 1..], s.short(v)); }
            }
            text
        }).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("-")
    }

    /// This world in words.
    pub fn words(&self) -> String { self.pairs().iter().map(|(s, v)| format!("{}={v}", s.name)).collect::<Vec<_>>().join(",") }

    /// Every setting with its value, whether it matters here, whether it is unusual, and how it stands in the number, as JSON.
    pub fn told(&self) -> String {
        format!("{{\"explained\":{},\"is\":{{{}}}}}", !self.parts.any(), SETTINGS.iter().map(|s| {
            let (v, counts) = (self.say(s.name), self.counts(s.name));
            format!("\"{}\":[{v:?},{counts},{},\"{}{}\"]", s.name, counts && !s.question() && v != s.usual, s.at, s.short(&v))
        }).collect::<Vec<_>>().join(","))
    }
}

/// Settings that small minds and small steps read, by the key `Spec` knows them under.
const KEYS: [(&str, &str); 12] = [("game_of_moves", "g"), ("mistakes", "u"), ("wear", "w"), ("springs", "e"), ("trades", "y"), ("catch_minds", "i"), ("living_minds", "l"),
    ("die_by_chance", "a"), ("trial", "d"), ("strangers_meet", "j"), ("crumbs", "k"), ("tokens", "t")];

impl Spec {
    /// A world without the parts that only `Rules` can hold.
    pub fn parse(text: &str) -> Result<Spec, String> {
        let r = Rules::parse(text)?;
        if r.parts.any() { return Err("this command knows only worlds that are played by small steps: contested=shares, births=shares, links=lapse, deaths=estate, minds=brain and round=births_first are too much for it".into()); }
        Ok(r.spec)
    }
    pub fn text(&self) -> String { Rules::law(*self).text() }
}
impl Law { pub fn text(&self) -> String { Rules::law(Spec { law: *self, ..Spec::plain() }.canonical()).law_text() } }

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> String { Rules::fitted(text).unwrap_or_else(|e| panic!("{text}: {e}")).text() }

    #[test]
    fn what_makes_no_world_is_refused() {
        for text in ["B3", "321213222-g0-m3-u4-t4096-s1", "321213222", "", "C9", "C3Q1", "C3-Zt4", "C3i", "C", "x3", "B1 islands_births=on", "B2 valence=many", "B2 link_cost=held,contested=food", "B2 winner=lottery,wealth_guard=heads", "B2 islands=on",
                     "B2 lost=ground", "C3 valence=8", "C3 contested=foot", "C3 minds=9", "B2 islands=on mutate_on_replication=off contested=food", "B1 minds=4 allow_handover=on", "C3 wealth_guard=level", "C3 two_parents=parents",
                     "B2 two_parents=richest", "C3 ring_links=1", "C3 founders=0", "C3 founders=1:0", "C3 founders=2000", "C3 keep_home=0.12345", "C3 incumbency=0", "B2 round=births_only", "C3 mistakes=64", "C4 trades=64", "C3 rival=9", "C3 two_parents=3",
                     "C1Dw1 catch_minds=17", "C4X2t9j65537", "C4w0", "C3-T8"] { assert!(Rules::parse(text).is_err(), "{text} is {}", Rules::parse(text).unwrap().text()); }
    }

    /// Two texts with one number are one world, also in what the number does not name.
    #[test]
    fn what_is_not_named_changes_nothing() {
        for text in ["B2 contested=nothing,round=births_only,prune_after=births", "B1 contested=nothing,round=births_only,prune_after=births,passes=both", "B2 contested=nothing,round=births_only,prune_after=never,wealth_guard=off"] {
            let (said, read) = (name(text), Rules::parse(text).unwrap());
            assert_eq!(format!("{read:?}"), format!("{:?}", Rules::parse(&said).unwrap()), "{text} holds more than {said} says");
        }
    }

    #[test]
    fn what_means_nothing_is_not_named() {
        for (from, to) in [
            ("C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1", "C3D2F1P2-B1H3-X2-L2K2-M3-T4096-S1"),
            ("C3S9T2048M3K2L2X2H3B1P2F1D2", ""),
            ("C1g8F1P1-B0H3-X2-L0K1-R0f1024", "C1F1P1-B0H3-X2-L0K1-M2-T4096-S1"),
            ("C1F1P1-B0H3-X2-L0K1-R0f3", "C1F1P1-B0H3-X2-L0K1-M2-R0f3-T4096-S1"),
            ("C1F1P1-B0H3-X1t7", "C1F1P1-B0H3-X3-L0K0-M2-T4096-S1"),
            ("C1F1P1-B0H3-X2-Mr3", "C1F1P1-B0H3-X2-L0K0-M2-T4096-S1"),
            ("C1F1P1-B0H3-X2-Rf32-M4r5", "C1F1P1-B0H3-X2-L0K0-M4r5-R0f32-T4096-S1"),
            ("C1F1P1-B0H3-X2t8", "C1F1P1-B0H3-X2-L0K0-M2-T4096-S1"), ("C1F1P1-B0H4-X2t8", "C1F1P1-B0H4-X2t8-L0K0-M2-T4096-S1"),
            ("C4w4D2F1P2-B2H3-X2-L2K1", "C4w4F2P0-B0H3-X2-L2K0-M2-T4096-S1"), ("C1w4", "C1F1P0-B0H3-X1-L0K0-M2-T4096-S1"),
            ("C4F2-X2t9j64k8", "C4F2P0-B0H3-X2j64k8t9-L0K0-M2-T4096-S1"), ("C4F2-X2t10j64", "C4F2P0-B0H3-X2t10-L0K0-M2-T4096-S1"), ("C4F2-X1t9", "C4F2P0-B0H3-X1-L0K0-M2-T4096-S1"),
            ("C4y6F3-X2t11", "C4y6F3P0-B0H3-X2t11-L0K0-M2-T4096-S1"), ("C4F3-X2t11", "C4F3P0-B0H3-X2-L0K0-M2-T4096-S1"),
            ("C3i1.5k0.3D0F2P0-B1c10H2-X0a7-M4", "C3i1.5k0.3D0F2P0-B1c10H2-X0a7-L0K0-M4-T4096-S1"), ("C1i1.5k0.3e4v1c3", "C1c3F1P0-B0H3-X1-L0K0-M2-T4096-S1"), ("C3Dw1", "C3D0F1P0-B0H3-X1-L0K0-M2-T4096-S1"),
            ("C4e9v1F3-M7", "C4e9v1F2P0-B0H3-X1-L0K0-M2-T4096-S1"),
            ("C3-Rl5p20", "C3D0F1P0-B0H3-X1-L0K0-M2-R0l4p20-T4096-S1"), ("C3-Rl2p20", "C3D0F1P0-B0H3-X1-L0K0-M2-T4096-S1"), ("C3-Rf40", "C3D0F1P0-B0H3-X1-L0K0-M2-R0f1:100-T4096-S1"),
            ("B2,valence=8,minds=3,passes=nothing,contested=places,prune_needs=2", "B2,minds=2,contested=places"),
        ] { assert_eq!(name(from), name(if to.is_empty() { "C3D2F1P2-B1H3-X2-L2K2-M3-T2048-S9" } else { to }), "{from}"); if to.starts_with('C') { assert_eq!(name(from), to); } }
    }

    #[test]
    fn a_wish_is_fitted_in() {
        for (wish, world) in [("B2,prune_needs=0;links=stay,seed=3", "B2,links=stay,seed=3"), ("B2;seed=2", "B2,seed=2"), ("gol-1;contested=food", "gol-1,contested=food"), ("C4y6F2P0-B1H2-X2-L4K0-M4;contested=nothing", "C0P0-B1H2-X2-L4K0-M4"),
            ("C3D2F1P2-B1H3-X2-L2K2-M4;contested=shares,links=lapse", "C5D2P2-B1H3-X2-L8K2-M4"), ("C5i2D2P2-B1H3-X2-L2K2-M4;contested=places", "C3i2D2F1P2-B1H3-X2-L2K2-M4"),
            ("B2;contested=nothing,round=births_only,prune_after=births", "B2,contested=nothing,round=births_only,prune_after=births"), ("B2,link_cost=held;contested=food", "B2,contested=food"),
            // Links may be free where unused ones are cut, also if that is set by itself. If they are never cut, an agent needs room for each.
            ("C3D2F1P2-B1H3-X0-L2K2-M3;links=lapse", "C3D2F1P2-B1H3-X0-L8K2-M3"), ("C3D2F1P2-B1H3-X0-L8K2-M3;prune_after=never", "C3D2F1P2-B1H3-X0-L8K0-M3,prune_after=never"), ("C3D2F1P2-B1H3-X0-L8K2-M3;contested=food", "C4F1P2-B1H3-X0-L8K0-M3")] {
            assert_eq!(name(wish), name(world), "{wish}");
        }
    }

    #[test]
    fn a_number_and_its_words_say_the_same() {
        for text in ["gol-1", "B1", "B2", "B2,valence=0,seed=3", "B1,hidden_layers=16-8,mutation_probability=0.05,founders=77", "B2,contested=food,wear=6", "B2,minds=4,living_minds=8", "C5i1.5-M4-T2048", "B2,round=contest_first,deaths=largest_piece",
                     "B2,link_cost=held", "B2,two_parents=parents,mate_pays=on", "B1,islands=on,mutate_on_replication=off,islands_split=chance", "C3i0.25k0.125", "B2,ring_moved=2.5", "C4e8v1y6-R1"] {
            let r = Rules::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
            for other in [r.text(), r.words()] {
                let again = Rules::parse(&other).unwrap_or_else(|e| panic!("{text} is {other}: {e}"));
                assert_eq!((again.text(), again.words(), again.parts), (r.text(), r.words(), r.parts), "{text} is {other}");
                for s in SETTINGS.iter().filter(|s| r.counts(s.name)) { assert_eq!(again.say(s.name), r.say(s.name), "{} of {text}", s.name); }
            }
        }
    }

    /// The letters of a setting are its own, details follow their question in the order of the alphabet, and a usual value is one of its words.
    #[test]
    fn the_table_is_in_order() {
        let mut seen = std::collections::HashSet::new();
        for s in &SETTINGS {
            assert!(seen.insert(s.at) && seen.insert(s.name), "{}", s.name);
            assert!(s.words.len() <= 10 && (s.words.is_empty() || s.words.contains(&s.usual)), "{}", s.name);
        }
        for (a, b) in SETTINGS.iter().zip(&SETTINGS[1..]) { assert!(b.question() || a.at[..1] == b.at[..1] && a.at < b.at, "{} before {}", a.name, b.name); }
        for (example, number) in EXAMPLES { assert_eq!(name(example), number); }
    }
}
