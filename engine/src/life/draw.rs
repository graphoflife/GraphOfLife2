//! Worlds by chance, for the button "Random world".
//!
//! Drawing one of all numbers would be unfair: a kind of mind with many settings
//! stands in many more numbers than one with few, so nearly all worlds would have
//! brains. So the large questions come first, and every combination of their
//! answers is as likely as every other one. Whether a phase is played at all is
//! one of these answers. Then all other settings get any of their answers, each
//! as likely, until the rules make a world in which each phase can do something.
//! Whoever asks can give an answer a weight, and then it comes so many times as often.

use super::order::{Order, Phase};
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
/// How often the small settings, and all of them, are drawn again before it is given up.
const AGAIN: u64 = 48;
const TRIES: u64 = 200;

pub fn question(p: Phase) -> Option<&'static str> { if p == Phase::Minds { Some(LIVING) } else { LARGE.iter().find(|l| l.1 == Some(p)).map(|l| l.0) } }
fn phase_of(name: &str) -> Option<Phase> { Phase::ALL.into_iter().find(|&p| question(p) == Some(name)) }

/// What may come for one setting, as it stands in a number, and how often each answer against the others, in hundredths.
/// `must`: it has to mean something.
struct Limit { of: &'static Setting, may: Vec<String>, weights: Vec<u32>, must: bool }

/// The weight of an answer that has none of its own, and the largest that can be asked for.
const ONE: u32 = 100;
const HEAVIEST: f64 = 1000.0;

/// `1*5`: the answer 1, five times as likely as one without a weight.
fn weighted(text: &str) -> Result<(String, u32), String> {
    let Some((code, weight)) = text.split_once('*') else { return Ok((text.to_string(), ONE)) };
    match weight.trim().parse::<f64>() {
        Ok(w) if (1.0 / ONE as f64..=HEAVIEST).contains(&w) => Ok((code.trim().to_string(), (w * ONE as f64).round() as u32)),
        _ => Err(format!("{weight} is no weight: it must lie between 0.01 and {HEAVIEST}")),
    }
}

/// One of them by luck, each as often as its weight says. `next(n)` gives a number below n. If all weigh the same, it is asked as if there were none.
fn pick(weights: &[u32], next: &mut impl FnMut(usize) -> usize) -> usize {
    if weights.windows(2).all(|w| w[0] == w[1]) { return next(weights.len()); }
    let mut at = next(weights.iter().sum::<u32>() as usize);
    weights.iter().position(|&w| { let here = at < w as usize; if !here { at -= w as usize; } here }).unwrap()
}

/// Reads `winner=1!;births=-|2;order=1|2`: chance must pick the winner, nobody is born or a child is born if ..., and phases come in every step or every second one.
/// `births=1*5|2`: the first answer comes five times as often as the second.
fn limits(text: &str) -> Result<Vec<Limit>, String> {
    text.split(';').filter(|p| !p.trim().is_empty()).map(|p| {
        let (name, may) = p.trim().split_once('=').ok_or_else(|| format!("{p} is no limit"))?;
        let of = find(name).filter(|s| s.name != "order").ok_or_else(|| format!("there is no setting called {name}"))?;
        let (may, must) = match may.strip_suffix('!') { Some(m) => (m, true), None => (may, false) };
        let (may, weights): (Vec<String>, Vec<u32>) = may.split('|').map(weighted).collect::<Result<Vec<_>, _>>()?.into_iter().unzip();
        for m in &may {
            let good = m == NONE && phase_of(name).is_some() || Law::usual().put(name, m).is_ok();
            if !good { return Err(format!("{name} cannot be {m}")); }
        }
        Ok(Limit { of, may, weights, must })
    }).collect()
}

/// The setting of a rule that can never do anything. The table calls such a world whole, but nobody would draw it on purpose.
fn idles(l: &Law) -> Option<&'static str> {
    let has = |p| l.order.has(p);
    [
        ("births", !has(Phase::Contest) && has(Phase::Births) && l.births == When::Won),
        ("dowry", !has(Phase::Contest) && has(Phase::Births) && l.dowry == Dowry::Gain),
        ("seekers", !has(Phase::Contest) && has(Phase::Search) && l.seekers == Seeks::Losers),
        ("seekers", has(Phase::Search) && l.seekers == Seeks::Lonely && l.finds != Finds::Anybody),
        ("ends", has(Phase::Ends) && l.ends == Ends::Never && l.minds_cut == Cuts::No),
        ("tax", has(Phase::Income) && l.tax == Tax::No && l.new_tokens == 0 && (l.regrow == 0.0 || !l.to_ground())),
        ("living", has(Phase::Minds) && (l.living == 0.0 || !l.asks())),
    ].into_iter().find(|x| x.1).map(|x| x.0)
}

impl Law {
    /// A world by chance. It has as many tokens as this one, unless there is a limit for them.
    pub fn any(&self, limits_: &str, luck: u64) -> Result<Law, String> {
        let limits = limits(limits_)?;
        let limit = |name: &str| limits.iter().find(|l| l.of.name == name);
        let mut count = 0;
        let mut next = |n: usize| { count += 1; below(mix2(luck, count), n as u32) as usize };
        // The answers that may come and their weights, with `NONE` for a phase that may be left out.
        let may = |s: &Setting| -> Vec<(String, u32)> {
            let all = phase_of(s.name).map(|_| NONE.to_string()).into_iter().chain(s.codes());
            match limit(s.name) { Some(l) => l.may.iter().cloned().zip(l.weights.iter().copied()).collect(), None => all.map(|a| (a, ONE)).collect() }
        };
        let all: Vec<(&Setting, Vec<(String, u32)>)> = TABLE.iter().filter(|s| !matches!(s.name, "seed" | "order") && (s.name != "tokens" || limit("tokens").is_some())).map(|s| (s, may(s))).collect();
        let answers = |name: &str| &all.iter().find(|a| a.0.name == name).unwrap().1;
        let (large, small): (Vec<_>, Vec<_>) = all.iter().partition(|a| LARGE.iter().any(|l| l.0 == a.0.name));
        let mut failed: Vec<(&str, u32)> = vec![];
        for _ in 0..TRIES {
            let mut first = Law { tokens: self.tokens, ..Law::usual() };
            let mut phases = vec![];
            for (s, list) in &large {
                let one = &list[pick(&list.iter().map(|a| a.1).collect::<Vec<_>>(), &mut next)].0;
                let phase = phase_of(s.name);
                if one == NONE { continue; }
                first.put(s.name, one)?;
                phases.extend(phase);
            }
            let living = answers(LIVING);
            let (still, moving) = (living.iter().find(|a| a.0 == NONE).map(|a| a.1), living.iter().any(|a| a.0 != NONE));
            // All that says it is played counts as one answer here.
            if moving && still.is_none_or(|w| pick(&[ONE, w], &mut next) == 0) { phases.push(Phase::Minds); }
            if phases.is_empty() { continue; }
            for k in (1..phases.len()).rev() { phases.swap(k, next(k + 1)); }
            first.order = Order(phases);
            let mut why = None;
            for _ in 0..AGAIN {
                let mut law = first.clone();
                for (s, list) in &small {
                    let (list, weights): (Vec<&str>, Vec<u32>) = list.iter().filter(|a| a.0 != NONE).map(|a| (a.0.as_str(), a.1)).unzip();
                    if !list.is_empty() { law.put(s.name, list[pick(&weights, &mut next)])?; }
                }
                law.seed = 1 + next(9999) as u64;
                why = idles(&law);
                if why.is_some() || law.wrong().is_some() { continue; }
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
            assert!(law.tokens == usual.tokens && idles(&law).is_none(), "{}", law.number());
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
    fn a_weight_makes_an_answer_so_many_times_as_likely() {
        let (usual, worlds) = (Law::usual(), 6000);
        let ratio = |limits: &str, heavy: &dyn Fn(&Law) -> Option<bool>| {
            let (mut a, mut b) = (0, 0);
            for k in 0..worlds { match heavy(&usual.any(limits, k).unwrap()) { Some(true) => a += 1, Some(false) => b += 1, None => {} } }
            a as f64 / b as f64
        };
        // A large question, a phase that is left out, a small setting, and whether minds change.
        let large = ratio("minds=2*5|3", &|l| (find("minds").unwrap().idle)(l).is_none().then_some(l.code("minds") == "2"));
        let out = ratio("contest=-*5|1", &|l| Some(!l.has(Phase::Contest)));
        let small = ratio("winner=1*5|0;contest=1;births=0", &|l| (find("winner").unwrap().idle)(l).is_none().then_some(l.code("winner") == "1"));
        let still = ratio("living=-*5|0.1|0.5", &|l| Some(!l.has(Phase::Minds)));
        for (name, r) in [("large", large), ("out", out), ("small", small), ("still", still)] { assert!((4.0..6.25).contains(&r), "{name}: {r:.2} times as often, not 5"); }
        // Without a difference the weights say nothing, and the same luck gives the same world.
        for k in 0..50 { assert_eq!(usual.any("births=1*3|2*3", k), usual.any("births=1|2", k)); }
        for bad in ["births=1*0", "births=1*x", "births=1*-2", "births=1*NaN", "births=1*9999"] { assert!(usual.any(bad, 1).is_err(), "{bad}"); }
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
            let law = Law::usual().any("contest=-|1;tokens=1024;births=1", k).unwrap();
            assert!((!law.has(Phase::Contest) || law.contest == Fight::Links) && law.births == When::Mind && law.has(Phase::Births) && law.tokens == 1024);
        }
        assert!(Law::usual().any("contest=-;winner=1!", 1).unwrap_err().contains("Who wins?"));
        assert!(Law::usual().any("contest=9", 1).is_err() && Law::usual().any("minds=-", 1).is_err() && Law::usual().any("nonsense=1", 1).is_err() && Law::usual().any("order=c", 1).is_err());
    }
}
