//! The number of a world, and its settings in words. Both are read here:
//! `Ocbud-C2w1-T4096-S1`, `contest=places,winner=lottery`, or a number (or the
//! name of an example) followed by words. A comma means: it must fit. A
//! semicolon means a wish: what means nothing beside it is left out.

use super::table::{find, Law, Setting, TABLE};
use crate::rng::{below, mix2};

/// Worlds that show what can be done. They are worlds like any other.
pub const EXAMPLES: &[(&str, &str, &str)] = &[
    ("grown", "Grown from three founders", "Ocfmbnuid-I0n10g11-F0-C2s2i4k0.5l3-B1q1a2c20-H1g1-N0q1r0.67c1-U0n0-K2c2p1t6-D0o50t11p2-M2u0.046875l0.005859375-W3r6-T16384-S3569"),
    ("chain", "A ring of thick places", "Ocfbd-F1a1-C2s2i4k0.5w1-B1q1a2c5-H2-K1c1-D3h1-M2u0.046875-W1:100l4r2-T16384-S763"),
    ("arms", "Rich ones in the middle, with arms", "Obmuid-I0n100g9-B1a2c5m1p1-H3n3-U0n2-K0m32p1-D1o300b1t9p2-M5u0.125l0.00390625-W1:100l20m0.05-T16384-S6541"),
    ("start", "Places", "Ocbud-C2-B0-H0n1-U0-K0-D0-M1-W1:4-T4096-S1"),
    ("river", "A river", "Ofbdfnd-F2m1-B0-H0-N0c0-K0p1-D0-W32-T4096-S1"),
    ("space", "A living space", "Ofbd-F0a1-B4c60-H5-K0p5-D4a0.01-W8l6-T131072-S1"),
    ("skin", "A living skin", "Ofbd-F0a1-B4c60-H5-K0p5-D4a0.01-W6l4-T65536-S1"),
    ("circle", "Three kinds in a circle", "Ocbud-C0-B0-H0n1-U0-K0-D0-M0-W1:4-T4096-S1"),
];

impl Setting {
    /// A question of its own: one capital letter. It is always answered, if it means something.
    pub fn question(&self) -> bool { self.at.len() == 1 }
}

/// Cuts `C2w1.5` into `C`=`2` and `Cw`=`1.5`. The order of a step is written in small letters itself.
///
/// Once there was one order for births, new links and the end of links. It stood as `t` behind the order of a step, and is still read.
fn pieces(text: &str) -> Result<Vec<(&'static Setting, String)>, String> {
    let mut out = vec![];
    let mut capital = ' ';
    let all: Vec<char> = text.chars().filter(|c| *c != '-' && !c.is_whitespace()).collect();
    let mut k = 0;
    while k < all.len() {
        let c = all[k];
        k += 1;
        let at = if c.is_ascii_uppercase() {
            capital = c;
            // `Cw1` may stand alone, without its question.
            if c != 'O' && all.get(k).is_some_and(|c| c.is_ascii_lowercase()) { k += 1; format!("{c}{}", all[k - 1]) } else if c == 'O' && all.get(k) == Some(&'t') { k += 1; "Ot".into() } else { c.to_string() }
        } else if c.is_ascii_lowercase() && capital != ' ' { format!("{capital}{c}") } else { return Err(format!("{c} stands where a letter should be")); };
        let from = k;
        let wide = at == "O";
        while k < all.len() && (all[k].is_ascii_digit() || all[k] == '.' || all[k] == ':' || wide && all[k].is_ascii_lowercase() && all[k] != 't') { k += 1; }
        if at == "Ot" && k > from { for name in ["birth_turns", "search_turns", "end_turns"] { out.push((find(name).unwrap(), all[from..k].iter().collect())); } continue; }
        let setting = TABLE.iter().find(|s| s.at == at).ok_or_else(|| format!("no setting is called {at}"))?;
        if from == k { return Err(format!("{at} needs a value")); }
        if wide && all[from..k].iter().any(char::is_ascii_digit) {
            // Until 30 December 2026 a phase could come in some steps only.
            let phases: String = all[from..k].iter().filter(|c| c.is_ascii_lowercase()).collect();
            return Err(format!("a phase comes in every step now, and O{} asks for one that comes only in some. With all of them in every step it is O{phases}", all[from..k].iter().collect::<String>()));
        }
        out.push((setting, all[from..k].iter().collect()));
    }
    Ok(out)
}

impl Law {
    pub fn number(&self) -> String {
        let (mut law, usual, mut out, mut last) = (self.clone(), Law::usual(), String::new(), ' ');
        law.quiet();
        for s in TABLE {
            let value = law.code(s.name);
            if (s.idle)(&law).is_some() || !s.question() && value == usual.code(s.name) { continue; }
            let capital = s.at.chars().next().unwrap();
            if capital != last && !out.is_empty() { out.push('-'); }
            // Without its question a detail names it itself.
            out.push_str(if capital == last { &s.at[s.at.len() - 1..] } else { s.at });
            last = capital;
            out.push_str(&value);
        }
        out
    }

    /// All that means something here, in words.
    pub fn words(&self) -> String {
        let usual = Law::usual();
        TABLE.iter().filter(|s| (s.idle)(self).is_none() && (s.question() || self.code(s.name) != usual.code(s.name))).map(|s| format!("{}={}", s.name, self.word(s.name))).collect::<Vec<_>>().join(",")
    }

    /// Reads a world. The answer has every setting at rest and makes a world, or says why not.
    pub fn read(text: &str) -> Result<Law, String> {
        let mut law = Law::usual();
        let mut asked: Vec<&str> = vec![];
        let mut from = 0;
        let ends = text.char_indices().filter(|(_, c)| matches!(c, ',' | ';')).map(|(k, c)| (k, c)).chain([(text.len(), ',')]);
        let mut wish = false;
        for (end, sign) in ends {
            let part = text[from..end].trim();
            from = end + 1;
            if let Some((name, value)) = part.split_once('=') {
                let (name, value) = (name.trim(), value.trim());
                law.put(name, value)?;
                if !wish { asked.push(find(name).unwrap().name); }
            } else if let Some(e) = EXAMPLES.iter().find(|e| e.0 == part) {
                law = Law::read(e.2)?;
            } else if !part.is_empty() {
                for (s, value) in pieces(part)? { law.put(s.name, &value).map_err(|why| format!("{}: {why}", s.at))?; }
            }
            wish = wish || sign == ';';
        }
        for name in asked { if let Some(why) = (find(name).unwrap().idle)(&law) { return Err(format!("{name} means nothing here, because {why}")); } }
        law.quiet();
        if let Some(why) = law.wrong() { return Err(why); }
        Ok(law)
    }

    /// Every setting of this world for a page: its value, and why it means nothing, if so.
    pub fn told(&self) -> String {
        let usual = Law::usual();
        let all: Vec<String> = TABLE.iter().map(|s| format!("\"{}\":{{\"is\":{:?},\"word\":{:?},\"says\":{:?},\"usual\":{},\"turn\":{},\"idle\":{}}}", s.name, self.code(s.name), self.word(s.name), s.says(&self.code(s.name)), self.code(s.name) == usual.code(s.name), self.in_turn(s), (s.idle)(self).map_or("null".into(), |w| format!("{w:?}")))).collect();
        format!("{{{}}}", all.join(","))
    }
}

impl Law {
    /// What the large questions have for an answer, in their order. `-`: its phase is not played.
    pub fn large(&self) -> Vec<String> {
        super::draw::LARGE.iter().map(|&(name, phase)| if phase.is_some_and(|p| !self.order.has(p)) { "-".into() } else { self.code(name) }).collect()
    }
}

/// The whole table for a page or the lab.
pub fn table() -> String {
    let usual = Law::usual();
    let all: Vec<String> = TABLE.iter().map(|s| {
        let answers: Vec<String> = s.answers.iter().filter(|a| s.offers.is_empty() || s.offers.contains(&a.0)).map(|a| {
            let code = s.answers.iter().position(|b| b.0 == a.0).unwrap();
            format!("{{\"code\":\"{code}\",\"word\":{:?},\"text\":{:?},\"about\":{:?}}}", a.0, a.1, a.2)
        }).collect();
        let offers = |f: &dyn Fn(&str) -> String| if s.answers.is_empty() { s.offers.iter().map(|o| format!("{:?}", f(o))).collect::<Vec<_>>().join(",") } else { String::new() };
        format!("{{\"at\":{:?},\"name\":{:?},\"ask\":{:?},\"about\":{:?},\"mark\":{:?},\"usual\":{:?},\"answers\":[{}],\"offers\":[{}],\"says\":[{}],\"kind\":{:?},\"range\":{:?},\"group\":{}}}", s.at, s.name, s.ask, s.about, format!("{:?}", s.mark), usual.code(s.name), answers.join(","), offers(&|o| o.into()), offers(&|o| s.says(o)), s.kind(), [s.range.0, s.range.1], s.group())
    }).collect();
    format!("[{}]", all.join(",\n"))
}

/// A small world drawn by chance: every setting anew, among what a menu offers. The tests play many of these.
pub fn drawn(luck: u64) -> Law {
    let mut law = Law::usual();
    let mut order = String::new();
    for k in 0..2 + below(mix2(luck, 1), 8) as u64 {
        order.push(b"ifgcbnudm"[below(mix2(luck, 100 + k), 9) as usize] as char);
    }
    law.put("order", &order).unwrap();
    for (k, s) in TABLE.iter().enumerate() {
        let words: Vec<&str> = if !s.offers.is_empty() { s.offers.to_vec() } else { s.answers.iter().map(|a| a.0).collect() };
        if words.is_empty() || matches!(s.name, "tokens" | "founders") { continue; }
        law.put(s.name, words[below(mix2(luck, 1000 + k as u64), words.len() as u32) as usize]).unwrap();
    }
    law.put("tokens", "600").unwrap();
    law.put("founders", ["1:4", "40", "1:10"][below(mix2(luck, 2), 3) as usize]).unwrap();
    law.put("seed", &(luck % 1000).to_string()).unwrap();
    if law.wrong().is_some() { law.put("ring", "2").unwrap(); }
    law.quiet();
    law
}

#[cfg(test)]
pub mod tests {
    pub use super::drawn;
    use super::*;

    #[test]
    fn every_world_has_one_number() {
        let mut seen = std::collections::HashMap::new();
        for k in 0..20_000 {
            let law = drawn(k);
            let number = law.number();
            assert_eq!(Law::read(&number).unwrap_or_else(|e| panic!("{number}: {e}")), law, "{number}");
            assert_eq!(Law::read(&law.words()).unwrap(), law, "{}", law.words());
            if let Some(other) = seen.insert(number.clone(), law.clone()) { assert_eq!(other, law, "{number}"); }
        }
    }

    #[test]
    fn letters_and_names_are_used_once() {
        for (k, a) in TABLE.iter().enumerate() {
            for b in &TABLE[..k] { assert!(a.at != b.at && a.name != b.name, "{} {}", a.name, b.name); }
            for o in a.offers { let mut l = Law::usual(); l.put(a.name, o).unwrap_or_else(|e| panic!("{e}")); }
            assert!(a.ask.ends_with(|c: char| c == '?' || c.is_alphabetic()), "{}", a.ask);
        }
    }

    #[test]
    fn examples_are_whole() { for e in EXAMPLES { assert_eq!(Law::read(e.0).unwrap().number(), e.2); } }

    #[test]
    fn what_means_nothing_is_refused_in_words_and_left_out_as_a_wish() {
        assert!(Law::read("winner=lottery").is_ok());
        assert!(Law::read("contest=pot,winner=lottery").unwrap_err().contains("common pot"));
        assert_eq!(Law::read("contest=pot;winner=lottery").unwrap(), Law::read("contest=pot").unwrap());
        assert!(Law::read("nonsense=1").is_err() && Law::read("C9").is_err() && Law::read("Zz1").is_err());
    }
}
