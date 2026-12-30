//! Worlds by chance, for the button "Random world".
//!
//! Drawing one of all numbers would be unfair: a kind of mind with many settings
//! stands in many more numbers than one with few, so nearly all worlds would have
//! brains. So the large questions come first, and every combination of their
//! answers is as likely as every other one. Whether a phase is played at all is
//! one of these answers. Then all other settings get any of their answers, each
//! as likely, until the rules make a world in which each phase can do something.

use super::order::Phase;
use super::table::*;
use crate::rng::{below, mix2};

/// The large questions, and the phase that is not played if the answer is `NONE`.
pub const LARGE: &[(&str, Option<Phase>)] = &[
    ("tax", Some(Phase::Income)), ("flow", Some(Phase::Flow)), ("gifts", Some(Phase::Gifts)), ("contest", Some(Phase::Contest)), ("births", Some(Phase::Births)),
    ("finds", Some(Phase::Search)), ("ends", Some(Phase::Ends)), ("gap", Some(Phase::Deaths)), ("minds", None),
];
/// The phase `Minds` has no large question. It is played in every second world, and this setting says so.
const LIVING: &str = "living";
/// Stands in place of an answer: the phase is not played.
pub const NONE: &str = "-";
/// Every how many steps a phase may come.
pub const RHYTHMS: &[&str] = &["1", "2", "3", "4", "8"];
/// How often the small settings, and all of them, are drawn again before it is given up.
const AGAIN: u64 = 48;
const TRIES: u64 = 200;

pub fn question(p: Phase) -> Option<&'static str> { if p == Phase::Minds { Some(LIVING) } else { LARGE.iter().find(|l| l.1 == Some(p)).map(|l| l.0) } }
fn phase_of(name: &str) -> Option<Phase> { Phase::ALL.into_iter().find(|&p| question(p) == Some(name)) }

/// What may come for one setting, as it stands in a number. `must`: it has to mean something.
struct Limit { of: &'static Setting, may: Vec<String>, must: bool }

/// Reads `winner=1!;births=-|2;order=1|2`: chance must pick the winner, nobody is born or a child is born if ..., and phases come in every step or every second one.
fn limits(text: &str) -> Result<Vec<Limit>, String> {
    text.split(';').filter(|p| !p.trim().is_empty()).map(|p| {
        let (name, may) = p.trim().split_once('=').ok_or_else(|| format!("{p} is no limit"))?;
        let of = find(name).ok_or_else(|| format!("there is no setting called {name}"))?;
        let (may, must) = match may.strip_suffix('!') { Some(m) => (m, true), None => (may, false) };
        let may: Vec<String> = may.split('|').map(str::to_string).collect();
        for m in &may {
            let good = if name == "order" { m.parse::<u32>().is_ok_and(|n| n > 0 && n <= 1000) } else { m == NONE && phase_of(name).is_some() || Law::usual().put(name, m).is_ok() };
            if !good { return Err(format!("{name} cannot be {m}")); }
        }
        Ok(Limit { of, may, must })
    }).collect()
}

/// Whether some rule can never do anything. The table calls such a world whole, but nobody would draw it on purpose.
fn idles(l: &Law) -> bool {
    let has = |p| l.order.has(p);
    !has(Phase::Contest) && (has(Phase::Births) && (l.births == When::Won || l.dowry == Dowry::Gain) || has(Phase::Search) && l.seekers == Seeks::Losers)
        || has(Phase::Search) && l.seekers == Seeks::Lonely && l.finds != Finds::Anybody
        || has(Phase::Ends) && l.ends == Ends::Never && l.minds_cut == Cuts::No
        || has(Phase::Income) && l.tax == Tax::No && l.new_tokens == 0 && (l.regrow == 0.0 || !l.to_ground())
        || has(Phase::Minds) && (l.living == 0.0 || !l.asks())
}

impl Law {
    /// A world by chance. It has as many tokens as this one, unless there is a limit for them.
    pub fn any(&self, limits_: &str, luck: u64) -> Result<Law, String> {
        let limits = limits(limits_)?;
        let limit = |name: &str| limits.iter().find(|l| l.of.name == name);
        let mut count = 0;
        let mut next = |n: usize| { count += 1; below(mix2(luck, count), n as u32) as usize };
        // The answers that may come, with `NONE` for a phase that may be left out.
        let may = |s: &Setting| -> Vec<String> {
            let all = phase_of(s.name).map(|_| NONE.to_string()).into_iter().chain(if s.name == "order" { RHYTHMS.iter().map(|r| r.to_string()).collect() } else { s.codes() });
            match limit(s.name) { Some(l) => l.may.clone(), None => all.collect() }
        };
        let all: Vec<(&Setting, Vec<String>)> = TABLE.iter().filter(|s| s.name != "seed" && (s.name != "tokens" || limit("tokens").is_some())).map(|s| (s, may(s))).collect();
        let answers = |name: &str| &all.iter().find(|a| a.0.name == name).unwrap().1;
        let (large, small): (Vec<_>, Vec<_>) = all.iter().filter(|a| a.0.name != "order").partition(|a| LARGE.iter().any(|l| l.0 == a.0.name));
        let mut failed: Vec<(&str, u32)> = vec![];
        for _ in 0..TRIES {
            let mut first = Law { tokens: self.tokens, ..Law::usual() };
            let mut phases = vec![];
            for (s, list) in &large {
                let one = &list[next(list.len())];
                let phase = phase_of(s.name);
                if one == NONE { continue; }
                first.put(s.name, one)?;
                phases.extend(phase);
            }
            let living = answers(LIVING);
            let (still, moving) = (living.iter().any(|a| a == NONE), living.iter().any(|a| a != NONE));
            if moving && (!still || next(2) == 0) { phases.push(Phase::Minds); }
            if phases.is_empty() { continue; }
            for k in (1..phases.len()).rev() { phases.swap(k, next(k + 1)); }
            let rhythms = answers("order");
            let order: String = phases.iter().map(|p| {
                let every = &rhythms[next(rhythms.len())];
                format!("{}{every}.{}", p.letter(), next(every.parse().unwrap_or(1)))
            }).collect();
            first.put("order", &order)?;
            let mut why = None;
            for _ in 0..AGAIN {
                let mut law = first.clone();
                for (s, list) in &small {
                    let list: Vec<&String> = list.iter().filter(|a| *a != NONE).collect();
                    if !list.is_empty() { law.put(s.name, list[next(list.len())])?; }
                }
                law.seed = 1 + next(9999) as u64;
                if idles(&law) || law.wrong().is_some() { continue; }
                law.quiet();
                // A question that means nothing here is not answered, so only a limit that wants it to mean something can be broken.
                why = limits.iter().find(|l| l.must && (l.of.idle)(&law).is_some()).map(|l| l.of.name);
                if why.is_none() { return Ok(law); }
            }
            if let Some(name) = why { match failed.iter_mut().find(|f| f.0 == name) { Some(f) => f.1 += 1, None => failed.push((name, 1)) } }
        }
        failed.sort_by_key(|f| std::cmp::Reverse(f.1));
        let hard: Vec<String> = failed.iter().take(3).map(|f| format!("“{}”", find(f.0).unwrap().ask)).collect();
        Err(if hard.is_empty() { "No world was found that keeps to all your limits.".into() } else { format!("No world was found that keeps to all your limits. Hard to bring together: {}", hard.join(" ")) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_questions_get_every_answer_as_often() {
        let (usual, worlds) = (Law::usual(), 12_000);
        let mut seen = std::collections::HashMap::new();
        for k in 0..worlds {
            let mut law = usual.any("", k).unwrap();
            assert_eq!(Law::read(&law.number()).unwrap(), law, "{}", law.number());
            // Who has no link can only meet anybody. So nobody asks how the lonely search.
            if law.has(Phase::Search) && law.seekers == Seeks::Lonely { law.finds = Finds::Anybody; }
            assert!(law.tokens == usual.tokens && !idles(&law), "{}", law.number());
            for (name, phase) in LARGE {
                let answer = if phase.is_some_and(|p| !law.has(p)) { NONE.into() } else { law.code(name) };
                // Where no mind is asked, its kind is not answered.
                if *name != "minds" || (find(name).unwrap().idle)(&law).is_none() { *seen.entry((*name, answer)).or_insert(0) += 1; }
            }
        }
        for (name, phase) in LARGE {
            let answers = find(name).unwrap().codes().len() + phase.is_some() as usize;
            let all: u32 = seen.iter().filter(|s| s.0 .0 == *name).map(|s| *s.1).sum();
            for ((_, answer), n) in seen.iter().filter(|s| s.0 .0 == *name) {
                let share = *n as f64 * answers as f64 / all as f64;
                assert!((0.75..1.25).contains(&share), "{name}={answer} came {share:.2} times as often as it should");
            }
            assert_eq!(seen.keys().filter(|s| s.0 == *name).count(), answers, "{name}");
        }
    }

    #[test]
    fn limits_are_kept() {
        for s in TABLE.iter().filter(|s| !matches!(s.name, "seed" | "order")) {
            for code in s.codes() {
                let law = Law::usual().any(&format!("{}={code}!", s.name), 7).unwrap_or_else(|e| panic!("{} {code}: {e}", s.name));
                assert!(law.code(s.name) == code && (s.idle)(&law).is_none(), "{} {code}: {}", s.name, law.number());
            }
        }
        for k in 0..200 {
            let law = Law::usual().any("contest=-|1;order=2;tokens=1024;births=1", k).unwrap();
            assert!((!law.has(Phase::Contest) || law.contest == Fight::Links) && law.births == When::Mind && law.has(Phase::Births) && law.tokens == 1024 && law.order.0.iter().all(|b| b.every == 2));
        }
        assert!(Law::usual().any("contest=-;winner=1!", 1).unwrap_err().contains("Who wins?"));
        assert!(Law::usual().any("contest=9", 1).is_err() && Law::usual().any("minds=-", 1).is_err() && Law::usual().any("nonsense=1", 1).is_err());
    }
}
