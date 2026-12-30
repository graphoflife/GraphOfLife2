//! What must hold for the text of every program. Whether it plays the same
//! world as the engine is asked by `tests/life_program.py`.

use super::names;
use crate::life::number::tests::drawn;
use crate::life::table::Law;
use std::collections::BTreeSet;

/// The functions and classes of a program that nobody uses.
fn unused(program: &str) -> Vec<String> {
    let lines: Vec<&str> = program.lines().collect();
    let defined = lines.iter().filter_map(|l| l.trim_start().strip_prefix("def ").or(l.strip_prefix("class "))).map(|l| l.split(['(', ':']).next().unwrap()).filter(|n| *n != "__init__");
    let mut used = BTreeSet::new();
    names(&lines.iter().map(|l| match l.trim_start().strip_prefix("def ").or(l.strip_prefix("class ")) { Some(d) => d.split_once('(').map_or("", |d| d.1), None => l }).collect::<Vec<_>>().join("\n"), &mut used);
    defined.filter(|n| !used.contains(*n) && !used.contains(&format!(".{n}"))).map(String::from).collect()
}

#[test]
fn programs_have_no_function_that_nobody_uses() {
    for k in 0..600 {
        let law = drawn(k);
        let program = law.program();
        assert_eq!(unused(&program), Vec::<String>::new(), "{}", law.number());
        assert!(!program.contains(['$', '@']) && !program.contains("<<|"), "{}: something was not filled in", law.number());
    }
}

#[test]
fn simple_worlds_have_short_programs() {
    let lines = |text: &str| Law::read(text).unwrap().program_lines();
    assert!(lines("river") < lines("start") + 40, "{} {}", lines("river"), lines("start"));
    // A rule more makes it longer.
    for more in ["price=1", "room=tokens", "union=tokens", "side=relatives", "by_chance=0.01", "minds=rules", "second_parent=any", "lost_to=ground"] { assert!(lines(&format!("start,{more}")) > lines("start"), "{more}"); }
}
