//! Every game of who beats whom, counted once.
//!
//! A game with `a` moves says for each pair of moves which one wins, or that
//! neither does. Renaming the moves gives the same game, so only the smallest
//! of its names is kept: 2 games with two moves, 7 with three, 42 with four.

use std::sync::OnceLock;

pub const COUNT: usize = 2 + 7 + 42;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Game {
    pub moves: u8,
    /// `beats[a][b]` is 1 if a beats b, -1 if b beats a, 0 if neither.
    pub beats: [[i8; 4]; 4],
}

fn table(moves: usize, mut code: u32) -> Game {
    let mut beats = [[0i8; 4]; 4];
    for a in 0..moves {
        for b in a + 1..moves {
            let v = (code % 3) as i8;
            code /= 3;
            let v = if v == 2 { -1 } else { v };
            beats[a][b] = v;
            beats[b][a] = -v;
        }
    }
    Game { moves: moves as u8, beats }
}

fn code_of(g: &[[i8; 4]; 4], order: &[usize]) -> u32 {
    let mut code = 0;
    let mut unit = 1;
    for a in 0..order.len() {
        for b in a + 1..order.len() {
            let v = g[order[a]][order[b]];
            code += unit * if v < 0 { 2 } else { v as u32 };
            unit *= 3;
        }
    }
    code
}

fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 { return vec![vec![]]; }
    let mut out = vec![];
    for rest in orders(n - 1) {
        for at in 0..n {
            let mut o = rest.clone();
            o.insert(at, n - 1);
            out.push(o);
        }
    }
    out
}

pub fn all() -> &'static [Game] {
    static ALL: OnceLock<Vec<Game>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out = vec![];
        for moves in 2..=4usize {
            let orders = orders(moves);
            for code in 0..3u32.pow((moves * (moves - 1) / 2) as u32) {
                let g = table(moves, code);
                if orders.iter().all(|o| code_of(&g.beats, o) >= code) { out.push(g); }
            }
        }
        out
    })
}

/// The index of rock-paper-scissors in `all`.
pub const ROCK_PAPER_SCISSORS: u16 = 8;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counted_once() {
        let count = |m| all().iter().filter(|g| g.moves == m).count();
        assert_eq!((count(2), count(3), count(4)), (2, 7, 42));
        assert_eq!(all().len(), COUNT);
    }

    #[test]
    fn rock_paper_scissors_is_where_it_should_be() {
        let ring: Vec<usize> = all().iter().enumerate().filter(|(_, g)| {
            g.moves == 3 && (0..3).all(|a| (0..3).map(|b| g.beats[a][b] as i32).sum::<i32>() == 0
                                       && (0..3).any(|b| g.beats[a][b] == 1))
        }).map(|(i, _)| i).collect();
        assert_eq!(ring, vec![ROCK_PAPER_SCISSORS as usize]);
    }
}
