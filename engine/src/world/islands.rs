//! Neighbours with the same brain can play as one (`islands=on`): the rules of the first Graph of Life.

use super::*;

impl World {
    pub(super) fn new_island(&mut self) -> u32 { self.first.next_island += 1; self.first.next_island - 1 }

    /// The places of each island's agents.
    pub(super) fn islands(&self) -> BTreeMap<u32, Vec<usize>> {
        let mut all: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for &i in &self.live { all.entry(self.more[i as usize].island).or_default().push(i as usize); }
        all
    }

    /// Who takes a place where islands play: an agent to name, whether by a revolt, and the island.
    pub(super) fn island_winner(&mut self, place: u32, offers: &[(u32, u32)], revolts: &[(u32, u32)]) -> (u32, bool, u32) {
        let own = self.more[self.spot(place)].island;
        if self.r.islands_stakes == IslandStakes::Alone {
            let (winner, by) = self.winner(place, offers, revolts);
            let island = self.more[self.spot(winner)].island;
            return (if island == own { place } else { winner }, by, island);
        }
        let mut sorted = offers.to_vec();
        sorted.sort_unstable_by_key(|o| o.0);
        // Island, what it stakes, and its largest staker with his stake.
        let mut stakes: Vec<(u32, u32, (u32, u32))> = vec![];
        for (u, n) in sorted {
            let island = self.more[self.spot(u)].island;
            match stakes.iter_mut().find(|s| s.0 == island) {
                Some(s) => { s.1 += n; if n > s.2 .1 { s.2 = (u, n); } }
                None => stakes.push((island, n, (u, n))),
            }
        }
        if stakes.len() == 1 && stakes[0].0 == own { return (place, false, own); }
        let mut sorted = revolts.to_vec();
        sorted.sort_unstable_by_key(|o| o.0);
        let mut flagged: Vec<(u32, u32)> = vec![];
        for (u, n) in sorted {
            let island = self.more[self.spot(u)].island;
            match flagged.iter_mut().find(|s| s.0 == island) { Some(s) => s.1 += n, None => flagged.push((island, n)) }
        }
        let separate = self.r.revolt_tokens == RevoltTokens::Separate;
        let claims = stakes.iter().map(|s| (s.0, (s.1 - if separate { amount_of(&flagged, s.0) } else { 0 }) as f64 * if s.0 == own { self.r.incumbency } else { 1.0 })).collect();
        let (island, by) = self.decide(claims, &flagged);
        (if island == own { place } else { stakes.iter().find(|s| s.0 == island).unwrap().2 .0 }, by, island)
    }

    /// An island in several parts falls apart: one part stays, every other becomes an island with a copy of the brain.
    pub(super) fn settle_islands(&mut self) {
        for (island, members) in self.islands() {
            if members.len() < 2 { continue; }
            let mut seen = HashSet::new();
            let mut parts: Vec<Vec<usize>> = vec![];
            for &start in &members {
                if !seen.insert(start) { continue; }
                let (mut part, mut todo) = (vec![start], vec![start]);
                while let Some(i) = todo.pop() {
                    for v in self.near(i) {
                        let j = self.spot(v);
                        if self.more[j].island == island && seen.insert(j) { part.push(j); todo.push(j); }
                    }
                }
                part.sort_unstable();
                parts.push(part);
            }
            if parts.len() < 2 { continue; }
            let weight: Vec<(u64, u64)> = parts.iter().map(|p| {
                let (size, held): (u64, u64) = (p.len() as u64, p.iter().map(|&i| self.tokens[i] as u64).sum());
                if self.r.islands_keeps == IslandKeeps::Tokens { (held, size) } else { (size, held) }
            }).collect();
            let best = weight.iter().max().unwrap();
            let tied: Vec<usize> = (0..parts.len()).filter(|&k| weight[k] == *best).collect();
            let keeps = if tied.len() > 1 { tied[self.chance.pick(tied.len())] } else { tied[0] };
            let brain = self.minds[members[0]].clone();
            for (k, part) in parts.into_iter().enumerate() {
                if k == keeps { continue; }
                let copy = self.mutated(&brain, self.r.islands_split == IslandSplit::Changed);
                let fresh = self.new_island();
                for i in part { (self.more[i].island, self.minds[i]) = (fresh, copy.clone()); }
            }
        }
    }

    /// After a game each place's copy of its island's brain may change, and then it leaves.
    pub(super) fn leave(&mut self) {
        for members in self.islands().into_values() {
            let brain = self.minds[members[0]].clone();
            let alone = members.len() == 1;
            for i in members {
                let copy = self.mutated(&brain, false);
                if copy.name == brain.name { continue; }
                if !alone { self.more[i].island = self.new_island(); }
                self.minds[i] = copy;
            }
        }
    }
}
