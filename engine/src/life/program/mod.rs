//! A world as a Python program: complete, readable, and with nothing in it that
//! this world does not use. So its length says how simple a law is.
//!
//! The text comes from a library of pieces, the files `*.py` here: a piece is a
//! function, a class, a table or a part of the state. `facts.rs` says what is
//! true in a world, and this file puts the text together:
//!
//! - `main` is in every program, and else only pieces that another one names.
//! - `@when gap-heir` above a piece: it is only for worlds in which this is so.
//! - `@price| code`: a line only for worlds in which links have a price.
//!   `@price{` and `@}` do the same for several lines. `&` is and, `/` is or, `!` is not.
//! - `@+gain| code`: this line writes down something that only counts if another
//!   line reads `gain`. So nothing is kept that nobody looks at.
//! - `$tokens` is a value, and `<<owe|lost_to|n|giver>>` is text that a function
//!   in `facts.rs` makes. `<<plan>>` is the piece that begins with `@partial plan`.
//!
//! A new answer to a setting stops the compiler in `facts.rs`: then the library
//! needs a text for it.

mod facts;
#[cfg(test)]
mod tests;

use super::table::Law;
use facts::Facts;
use std::collections::BTreeSet;

/// The library, in the order of a program. Each file has a title.
const LIBRARY: &[(&str, &str)] = &[
    ("", include_str!("start.py")),
    ("Luck", include_str!("luck.py")),
    ("The world", include_str!("world.py")),
    ("Where tokens go", include_str!("payees.py")),
    ("Minds", include_str!("minds.py")),
    ("Neural nets", include_str!("net.py")),
    ("Tokens come and go", include_str!("income.py")),
    ("Tokens run", include_str!("flow.py")),
    ("Gifts and shares", include_str!("gifts.py")),
    ("Contest", include_str!("contest.py")),
    ("Births", include_str!("births.py")),
    ("New links", include_str!("search.py")),
    ("Links end", include_str!("ends.py")),
    ("Deaths and changes", include_str!("deaths.py")),
    ("A step", include_str!("main.py")),
];

/// Names for longer rules. `fields`: the ends of a link remember something, else the neighbours of an agent are a plain set.
/// The others say what only counts if somebody reads it.
const RULES: &[(&str, &str)] = &[
    ("fields", "+\"held\"/+\"did\"/+\"staked\"/+\"gave\"/+\"idle\"/+\"width\"/+\"heard\""),
    ("loss_counts", "loses_something/+taken/+taker/+mind&moves_in/+\"did\"/+\"idle\"/+\"staked\""),
    ("losing_counts", "loses_something/+taken/+taker/+mind&moves_in"),
    ("contest_counts", "contest-places/contest-pot/loss_counts/+taker/+mind&moves_in/+gain/talk"),
    ("winner_counts", "+taken/!lost_to-winner"),
    ("mate_counts", "mate_pays/mate&+mind/mate&+parents"),
    ("births-each", "births-asks/second-mind&mate_counts"),
    ("births-look", "births-own/births-each"),
    ("link_says", "retry/+link_instead/price&has-deaths&gap-hands/price&has-deaths&gap-chain"),
];
/// What is known of each agent, and forgotten when it dies.
const KNOWN: &[&str] = &["near", "tokens", "ground", "mind", "parents", "born", "bred", "gain", "taker", "way"];

/// A piece of the library.
struct Piece { title: usize, when: String, partial: String, root: bool, lines: Vec<&'static str>, name: String }

impl Piece {
    fn all() -> Vec<Piece> {
        let mut out: Vec<Piece> = vec![];
        for (title, (_, text)) in LIBRARY.iter().enumerate() {
            let mut blank = true;
            for line in text.lines() {
                let starts = blank && !line.is_empty() && !line.starts_with(' ');
                blank = line.is_empty();
                if starts { out.push(Piece { title, when: String::new(), partial: String::new(), root: false, lines: vec![], name: String::new() }); }
                let piece = out.last_mut().unwrap();
                if let Some(c) = line.strip_prefix("@when ") { piece.when = c.into(); }
                else if let Some(n) = line.strip_prefix("@partial ") { piece.partial = n.into(); }
                else if line == "@root" { piece.root = true; }
                else { piece.lines.push(line); }
            }
        }
        for p in &mut out {
            while p.lines.last().is_some_and(|l| l.is_empty()) { p.lines.pop(); }
            // A partial is asked for by its own name.
            let Some(first) = p.lines.iter().find(|l| !l.starts_with(['#', '@'])) else { continue };
            let words: Vec<&str> = first.split(' ').collect();
            p.name = match words[0] { "import" => words[1], "from" => words[3], "def" | "class" => words[1].split(['(', ':']).next().unwrap(), name => name }.into();
        }
        out
    }
}

/// The names in a piece of code: `gain`, `.changed` behind a dot, and `"idle"` in quotes. Comments do not count.
fn names(code: &str, out: &mut BTreeSet<String>) {
    for line in code.lines() {
        let line = if line.trim_start().starts_with('#') { "" } else { line.split("  # ").next().unwrap() };
        let mut rest = line;
        while let Some(c) = rest.chars().next() {
            let end = match c {
                '"' => rest[1..].find('"').unwrap() + 2,
                '.' | 'a'..='z' | 'A'..='Z' | '_' | '0'..='9' => 1 + rest[1..].find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(rest.len() - 1),
                _ => c.len_utf8(),
            };
            if end > 1 || c.is_ascii_alphabetic() { out.insert(rest[..end].into()); }
            rest = &rest[end..];
        }
    }
}

/// Turns pieces into text for one world, as long as `live` is what somebody reads.
struct Printer<'a> { pieces: &'a [Piece], live: &'a BTreeSet<String> }

impl Printer<'_> {
    fn holds(&self, f: &Facts, rule: &str) -> bool {
        rule.is_empty() || rule.split('/').any(|all| all.split('&').all(|one| {
            let (not, name) = match one.strip_prefix('!') { Some(n) => (true, n), None => (false, one) };
            not != match name.strip_prefix('+') {
                Some(read) => self.live.contains(read),
                None => match RULES.iter().find(|r| r.0 == name) { Some(rule) => self.holds(f, rule.1), None => f.is(name) },
            }
        }))
    }

    fn print(&self, f: &Facts, lines: &[&str], indent: &str, out: &mut String) {
        // Which of the open blocks hold.
        let mut open: Vec<bool> = vec![];
        for line in lines {
            let text = line.trim_start();
            let inner = format!("{indent}{}", &line[..line.len() - text.len()]);
            if text == "@}" { open.pop().expect("a block ends that never began"); continue; }
            if let Some(rule) = text.strip_prefix('@').and_then(|t| t.strip_suffix('{')).filter(|t| !t.contains('|')) { open.push(self.holds(f, rule)); continue; }
            if open.contains(&false) { continue; }
            let text = match text.strip_prefix('@') {
                Some(t) => { let (rule, t) = t.split_once("| ").unwrap_or_else(|| panic!("no rule: {line}")); if !self.holds(f, rule) { continue; } t }
                None => text,
            };
            if text.is_empty() { out.push('\n'); continue; }
            // A line that is only a piece or a value may stand for many lines.
            if let Some(name) = text.strip_prefix("<<").and_then(|t| t.strip_suffix(">>")).filter(|t| !t.contains(['|', '<'])) {
                let part = self.pieces.iter().find(|p| p.partial == name).unwrap_or_else(|| panic!("no partial {name}"));
                self.print(f, &part.lines, &inner, out);
                continue;
            }
            if let Some(name) = text.strip_prefix('$').filter(|t| t.chars().all(|c| c.is_ascii_lowercase() || c == '_')) {
                self.print(f, &f.value(name, self).lines().collect::<Vec<_>>(), &inner, out);
                continue;
            }
            if let Some(text) = self.filled(f, text) { out.push_str(&inner); out.push_str(&text); out.push('\n'); }
        }
        assert!(open.is_empty(), "a block never ends: {}", lines[0]);
    }

    /// Puts in the values and the texts that depend on the world. Nothing, if the whole line means nothing here.
    fn filled(&self, f: &Facts, text: &str) -> Option<String> {
        let mut out = String::new();
        let mut rest = text;
        while let Some(at) = rest.find('$') {
            let end = at + 1 + rest[at + 1..].find(|c: char| !c.is_ascii_alphabetic() && c != '_').unwrap_or(rest.len() - at - 1);
            out.push_str(&rest[..at]);
            out.push_str(&f.value(&rest[at + 1..end], self));
            rest = &rest[end..];
        }
        out.push_str(rest);
        // In Python `<<` stands before a blank, here before a letter.
        while let Some(at) = out.match_indices("<<").map(|m| m.0).filter(|at| out[at + 2..].starts_with(|c: char| c.is_ascii_lowercase())).last() {
            let end = at + out[at..].find(">>").unwrap();
            let parts: Vec<&str> = out[at + 2..end].split('|').collect();
            out = format!("{}{}{}", &out[..at], f.call(parts[0], &parts[1..])?, &out[end + 2..]);
        }
        Some(out)
    }

    /// The names of the state that is known of each agent here.
    fn known(&self, f: &Facts) -> String { KNOWN.iter().copied().filter(|k| self.live.contains(*k) && !(*k == "parents" && f.is("dead_parents"))).collect::<Vec<_>>().join(", ") }
}

impl Law {
    /// The whole program for this world.
    pub fn program(&self) -> String {
        let (pieces, facts) = (Piece::all(), Facts::all(self));
        let mut live = BTreeSet::new();
        // What is read may only grow, so this comes to rest.
        let chosen = loop {
            let printer = Printer { pieces: &pieces, live: &live };
            let mut chosen: Vec<Option<String>> = vec![None; pieces.len() * facts.len()];
            let mut read = BTreeSet::new();
            loop {
                let mut more = false;
                for (k, p) in pieces.iter().enumerate() { for (n, f) in facts.iter().enumerate() {
                    let at = k * facts.len() + n;
                    let name = f.named(&p.name);
                    if chosen[at].is_some() || !p.partial.is_empty() || p.root && n > 0 || !p.root && !read.contains(&name) || !printer.holds(f, &p.when) { continue; }
                    // Both kinds of nets may bring the same helper.
                    if (0..facts.len()).any(|m| m != n && chosen[k * facts.len() + m].is_some() && facts[m].named(&p.name) == name) { continue; }
                    let mut text = String::new();
                    printer.print(f, &p.lines, "", &mut text);
                    names(&text, &mut read);
                    chosen[at] = Some(text);
                    more = true;
                } }
                if !more { break; }
            }
            if read.is_subset(&live) { break chosen; }
            live.extend(read);
        };
        let chosen: Vec<(&Piece, String)> = chosen.into_iter().enumerate().filter_map(|(at, text)| text.map(|t| (&pieces[at / facts.len()], t))).collect();
        self.bound(&chosen)
    }

    /// Puts the chosen pieces together, with titles and blank lines.
    fn bound(&self, chosen: &[(&Piece, String)]) -> String {
        let mut out = facts::head(self);
        let mut imports: Vec<(String, Vec<String>)> = vec![];
        let (mut title, mut last) = (0, ' ');
        for (p, text) in chosen {
            let kind = if text.starts_with("import") || text.starts_with("from") { 'i' } else if text.contains("def ") || text.contains("class ") { 'd' } else if text.lines().count() > 1 || p.root { 'b' } else { 's' };
            if kind == 'i' {
                let words: Vec<&str> = text.split_whitespace().collect();
                match imports.last_mut().filter(|i| words[0] == "from" && i.0 == words[1]) { Some(i) => i.1.push(words[3].into()), None => imports.push((words[1].into(), words.get(3).map(|w| w.to_string()).into_iter().collect())) }
                continue;
            }
            if last == ' ' { for (from, what) in &imports { out.push_str(&if what.is_empty() { format!("import {from}\n") } else { format!("from {from} import {}\n", what.join(", ")) }); } }
            if p.title != title {
                title = p.title;
                out.push_str(&format!("\n\n# ---------------------------- {}\n", LIBRARY[title].0));
                last = 't';
            }
            out.push_str(match (last, kind) { ('s', 's') => "", ('d', _) | ('s' | 'b', 'd') => "\n\n", _ => "\n" });
            out.push_str(&tidy(text));
            last = kind;
        }
        let used: Vec<String> = facts::LUCK.iter().filter(|(name, _)| out.contains(&format!("luck(\"{name}\""))).map(|(name, why)| format!("\"{name}\": {}", *why as u64)).collect();
        out.replace("$lucks", &wrapped(&used))
    }

    /// So many lines of code it has, without blank lines and comments.
    pub fn program_lines(&self) -> usize { self.program().lines().map(str::trim_start).filter(|l| !l.is_empty() && !l.starts_with('#')).count() }
}

/// No two blank lines, and none at the end.
fn tidy(text: &str) -> String {
    let mut out: Vec<&str> = vec![];
    for line in text.lines() { if !(line.is_empty() && out.last().is_none_or(|l| l.is_empty())) { out.push(line); } }
    while out.last().is_some_and(|l| l.is_empty()) { out.pop(); }
    out.join("\n") + "\n"
}

/// Entries of a table: in one line, or in several if that would be too long.
fn wrapped(entries: &[String]) -> String {
    if entries.iter().map(|e| e.len() + 2).sum::<usize>() < 100 { return entries.join(", "); }
    entries.chunks(6).map(|c| format!("\n    {},", c.join(", "))).collect::<String>() + "\n"
}
