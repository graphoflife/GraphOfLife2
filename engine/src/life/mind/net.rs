//! Neural nets, small and large. Both kinds are the same thing: they differ in
//! what they see (`Shape`), and in whether their numbers are real or whole.
//!
//! One net answers all questions. About a neighbour it sees itself, the
//! neighbour, and what is between the two. About itself it sees nobody there.
//!
//! Only + - * / and roots are used, one after another in a fixed order. So the
//! same world comes out bit for bit the same on every machine. With whole
//! numbers nothing is ever rounded, so there the order does not matter either.

use super::*;
use crate::rng::{below, mix2};

/// Units are worked out eight at a time, so that the compiler can use wide instructions. Layers are filled up with empty units.
const WIDE: usize = 8;
/// The most units in a layer, and the most inputs: 256 is the limit of `layers`, and messages and dices have at most 64 numbers.
const MOST: usize = 256;

/// The answers of a net: first those about itself and the sign it shows, filled up to whole blocks, then the four moves, the other answers about a neighbour, the message, and the answers to questions that came later.
const ITSELF: usize = (OWN + 1).next_multiple_of(WIDE);
const MOVES: usize = 4;
const ABOUT: usize = MOVES + FIRST - 1;
/// The unit for a question about itself, or for the sign. Later questions stand behind the sign.
pub(in crate::life) fn output(q: usize) -> usize { match TICKET[q] { t @ 9..=17 => t - 9, t => t - 13 } }

/// The most numbers that describe one agent.
pub const FACE: usize = 12;

/// What nets of one kind see in this world, and how large they are.
#[derive(Clone, Copy)]
pub struct Shape<'a> {
    kind: Kind,
    /// Whole numbers and rough steps, in place of real numbers.
    pub whole: bool,
    /// Units give out nothing below 0.
    pub(in crate::life) positive: bool,
    /// So many inputs describe an agent.
    pub face: usize,
    /// All inputs: the own face, filled up to fours, then the other face and what is between, filled up to fours.
    inputs: usize,
    deeds: usize,
    pub(in crate::life) memory: bool,
    pub says: usize,
    /// How many questions that came later it answers.
    pub(in crate::life) more: usize,
    pub(in crate::life) dice: usize,
    pub(in crate::life) noise: f32,
    hidden: &'a [usize],
}

/// The weights from `at` on, from so many inputs to so many units. Empty units are not counted, and their weights stay 0.
#[derive(Clone, Copy)]
pub(in crate::life) struct Layer { pub(in crate::life) at: usize, pub(in crate::life) from: usize, pub(in crate::life) to: usize }
impl Layer {
    fn wide(&self) -> usize { self.to.next_multiple_of(WIDE) }
    /// The weight from an input to a unit. A block has all weights into eight units.
    #[inline(always)]
    fn place(&self, unit: usize, input: usize) -> usize { self.at + (unit / WIDE * self.from + input) * WIDE + unit % WIDE }
    fn places(self) -> impl Iterator<Item = (usize, usize)> { (0..self.to).flat_map(move |u| (0..self.from).map(move |k| (self.place(u, k), self.from))) }
}

impl<'a> Shape<'a> {
    pub fn of(law: &'a Law, kind: Kind, sight: &Sight) -> Shape<'a> {
        let brain = kind == Kind::Brain;
        let memory = !brain || law.memory;
        let face = if !brain { 4 } else if memory { 10 } else { 8 };
        let (says, dice) = if brain { (law.message as usize, law.chance_inputs as usize) } else { (0, 0) };
        let deeds = if memory { 2 * (sight.deeds - 1) } else { 0 };
        let between = 1 + deeds + if !brain { 1 } else if memory { 6 + says + dice } else { says + dice };
        Shape { kind, whole: !brain || law.digits == Digits::Signs, positive: brain && law.passes == Passes::Positive, face, inputs: face.next_multiple_of(4) + (face + between).next_multiple_of(4), deeds: sight.deeds, memory, says, more: if law.asks_more() { TOWARDS - FIRST } else { 0 }, dice, noise: law.noise as f32, hidden: &law.layers.0 }
    }

    pub(in crate::life) fn layers(&self) -> impl Iterator<Item = Layer> + 'a {
        let (mut at, mut from, hidden, out) = (0, self.inputs, self.hidden, ITSELF + ABOUT + self.says + self.more);
        (0..=hidden.len()).map(move |k| {
            let l = Layer { at, from, to: hidden.get(k).copied().unwrap_or(out) };
            (at, from) = (at + from * l.wide(), l.wide());
            l
        })
    }

    pub fn kind(&self) -> Kind { self.kind }

    /// No unit gives more than this, nor less than the same below 0 (or 0, if it is `positive`).
    #[inline(always)]
    pub(in crate::life) fn limit(&self) -> f32 { if self.whole && !self.positive { 4.0 } else { 1.0 } }
    /// Whole weights lie between this and the same below 0.
    pub(in crate::life) fn most(&self) -> i32 { if self.kind == Kind::Net { 3 } else { 1 } }
    /// So many of 4,096 weights change when a mind changes.
    pub(in crate::life) fn bar(&self) -> u64 {
        let share = if !self.whole { 0.1 } else if self.kind == Kind::Net { 1.0 / 64.0 } else { 0.1 * self.noise.min(1.0) };
        (share * 4096.0) as u64
    }
    /// All weights of a brain that change also shrink by this much.
    pub(in crate::life) fn shrink(&self) -> f32 { (1.0 + self.noise * self.noise).sqrt() }

    /// How often something doubled from 1 on: 0 for 0, 1 for 1, 2 for 3, 3 for 7. Straight lines between, which is close to a logarithm and needs none. It ends at 65,535, or for rough eyes at 15.
    #[inline(always)]
    fn doubled(&self, x: f32) -> f32 {
        let bits = (1.0 + x).to_bits();
        let whole = (bits >> 23) as i32 - 127;
        if self.whole { whole.min(4) as f32 } else { (whole as f32 + (f32::from_bits(bits & 0x7F_FFFF | 0x3F80_0000) - 1.0)).min(16.0) }
    }
    /// How large something is that is usually there. Around 0 for some tokens.
    #[inline(always)]
    fn size(&self, x: f32) -> f32 { let d = self.doubled(x) - 2.0; if self.whole { d } else { d * 0.5 } }
    /// How much there is of something that is often not there: 0 for nothing.
    #[inline(always)]
    fn some(&self, x: f32) -> f32 { let d = self.doubled(x); if self.whole { d } else { d * 0.5 } }

    /// An agent in numbers, for itself and for all who look at it. The first is 1, so all are 0 only where nobody is.
    pub(super) fn draw_face(&self, f: &Face, out: &mut [f32]) {
        out[..3].copy_from_slice(&[1.0, self.size(f.tokens as f32), self.size(f.links as f32)]);
        let won = f.gain.signum() as f32;
        if self.kind == Kind::Net { out[3] = won; return; }
        let mean = |sum: u64| if f.links == 0 { 0.0 } else { sum as f32 / f.links as f32 };
        out[3..8].copy_from_slice(&[self.size(f.poorest as f32), self.size(f.richest as f32), self.size(mean(f.tokens_around)), self.size(mean(f.links_around)), self.some(f.ground as f32)]);
        if self.memory { out[8..10].copy_from_slice(&[self.some(f.age as f32), won * self.some(f.gain.unsigned_abs() as f32)]); }
    }

    /// What is between two: behind the other face. For an agent itself all of it is empty but what it hears from all, and the dices.
    #[inline(always)]
    fn draw_between(&self, c: &Case, b: &Between, luck: impl Fn(u64) -> u64, out: &mut [f32]) {
        out[0] = c.rich as f32 - 1.0;
        let mut at = 1;
        if self.memory {
            // One input for each deed.
            for did in [b.its_deed, b.my_deed] {
                for k in 1..self.deeds { out[at + k - 1] = (did as usize == k) as u32 as f32; }
                at += self.deeds - 1;
            }
        }
        if self.kind == Kind::Net { out[at] = [0.0, 1.0, -1.0][c.sign as usize]; return; }
        if self.memory {
            out[at] = b.took;
            for (o, n) in out[at + 1..].iter_mut().zip([b.it_staked, b.i_staked, b.it_gave, b.i_gave, b.idle]) { *o = self.some(n as f32); }
            at += 6;
        }
        for (o, w) in out[at..].iter_mut().zip(b.heard) { *o = *w as f32 / LOUD; }
        at += self.says;
        for (k, o) in out[at..at + self.dice].iter_mut().enumerate() {
            let l = luck(k as u64);
            *o = if self.whole { (l & 1) as f32 * 2.0 - 1.0 } else { (l >> 40) as f32 / (1 << 23) as f32 - 1.0 };
        }
    }
}

/// What a link knows, seen from one end.
#[derive(Default)]
pub struct Between<'a> { pub its_deed: u8, pub my_deed: u8, /** 1 if it won my place, -1 if I won its. */ pub took: f32, pub it_staked: u32, pub i_staked: u32, pub it_gave: u32, pub i_gave: u32, pub idle: u32, pub heard: &'a [i8] }

/// Messages are kept as whole numbers from -`LOUD` to `LOUD`. So all that an agent hears can be added up in any order.
pub const LOUD: f32 = 64.0;

/// Where a net thinks: numbers of the step before last and of the last one. One is enough for all agents.
pub struct Desk { x: [f32; MOST], /** What the own face alone does to the first layer. It is the same for all neighbours. */ start: [f32; MOST], y: [f32; MOST], z: [f32; MOST] }
impl Desk { pub fn new() -> Desk { Desk { x: [0.0; MOST], start: [0.0; MOST], y: [0.0; MOST], z: [0.0; MOST] } } }

/// Adds what the inputs `first..` send to the units. `w` holds the weights into these units.
#[inline(always)]
fn send(w: &[f32], from: usize, first: usize, x: &[f32], start: &[f32], out: &mut [f32]) {
    for (u, (out, start)) in out.chunks_exact_mut(WIDE).zip(start.chunks_exact(WIDE)).enumerate() {
        let mut sum: [f32; WIDE] = start.try_into().unwrap();
        let w = &w[(u * from + first) * WIDE..][..x.len() * WIDE];
        for (w, x) in w.chunks_exact(4 * WIDE).zip(x.chunks_exact(4)) {
            let (w, x): (&[f32; 4 * WIDE], &[f32; 4]) = (w.try_into().unwrap(), x.try_into().unwrap());
            for k in 0..WIDE { sum[k] += (w[k] * x[0] + w[WIDE + k] * x[1]) + (w[2 * WIDE + k] * x[2] + w[3 * WIDE + k] * x[3]); }
        }
        out.copy_from_slice(&sum);
    }
}

/// Plays a piece of code with wide instructions where the machine has them. The numbers are the same.
macro_rules! wide {
    ($name:ident, $inner:ident, ($($arg:ident: $type:ty),*)) => {
        fn $name($($arg: $type),*) {
            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx2")]
                unsafe fn fast($($arg: $type),*) { $inner($($arg),*) }
                if std::is_x86_feature_detected!("avx2") { return unsafe { fast($($arg),*) }; }
            }
            $inner($($arg),*)
        }
    };
}
wide!(sit, sit_plainly, (net: &Net, s: &Shape, desk: &mut Desk));
wide!(think, think_plainly, (net: &Net, s: &Shape, itself: bool, desk: &mut Desk));

const EMPTY: [f32; MOST] = [0.0; MOST];

/// The own face lies in `x`. What it does to the first layer goes to `start`.
#[inline(always)]
fn sit_plainly(net: &Net, s: &Shape, desk: &mut Desk) {
    let first = s.layers().next().unwrap();
    send(&net.weights, first.from, 0, &desk.x[..s.face.next_multiple_of(4)], &EMPTY, &mut desk.start[..first.wide()]);
}
/// All else lies in `x`. The answers go to `y`, from their first block on: about itself, or about another one.
#[inline(always)]
fn think_plainly(net: &Net, s: &Shape, itself: bool, desk: &mut Desk) {
    let (mine, last, limit) = (s.face.next_multiple_of(4), s.hidden.len(), s.limit());
    let Desk { x, start, y, z } = desk;
    let mut units = 0;
    for (k, l) in s.layers().enumerate() {
        let w = &net.weights[l.at..];
        if k == 0 { send(w, l.from, mine, &x[..l.from - mine], &start[..], &mut y[..l.wide()]); units = l.to; continue; }
        // What the layer before gives out has a limit.
        let (low, middle, part) = if !s.positive { (-limit, 0.0, 1.0) } else if s.whole { (0.0, 0.0, 1.0) } else { (0.0, 0.5, 0.25) };
        for (z, y) in z[..l.from].iter_mut().zip(&y[..l.from]) { *z = (middle + y * part).max(low).min(limit); }
        // Empty units say nothing, also where a silent one says a half.
        z[units..l.from].fill(0.0);
        units = l.to;
        let (from, to) = if k < last { (0, l.wide()) } else if itself { (0, ITSELF) } else { (ITSELF, l.wide()) };
        send(&w[from * l.from..], l.from, 0, &z[..l.from], &EMPTY, &mut y[..to - from]);
    }
}

#[derive(Clone, Debug)]
pub struct Net { weights: Vec<f32> }

/// The usual size of a real weight.
fn usual(from: usize) -> f32 { 2.0 / (from as f32).sqrt() }
/// A number around 0, mostly between -1 and 1 and never beyond 3.5: four dices together.
fn bell(luck: u64) -> f32 { (0..4).map(|k| (luck >> (13 * k) & 0x1FFF) as f32).sum::<f32>() * (1.732_050_8 / 8192.0) - 2.0 * 1.732_050_8 }

impl Net {
    pub fn founder(s: &Shape, luck: u64) -> Net {
        let mut weights = vec![0.0; s.layers().map(|l| l.from * l.wide()).sum()];
        for (p, from) in s.layers().flat_map(Layer::places) {
            let l = mix2(luck, p as u64);
            weights[p] = if s.whole { (below(l, 2 * s.most() as u32 + 1) as i32 - s.most()) as f32 } else { bell(l) * usual(from) };
        }
        Net { weights }
    }

    /// Real numbers: one weight in ten moves a little, and all of these shrink so much that weights keep their usual size for ever.
    /// Whole numbers cannot move a little: fewer of them become another number, and at least one does.
    pub fn changed(&self, s: &Shape, luck: u64) -> Net {
        let mut net = self.clone();
        let (bar, shrink) = (s.bar(), s.shrink());
        let other = |w: f32, l: u64| (super::other((w as i32 + s.most()) as u8, 2 * s.most() as u32 + 1, l) as i32 - s.most()) as f32;
        for (p, from) in s.layers().flat_map(Layer::places) {
            let l = mix2(luck, p as u64);
            if l >> 52 >= bar { continue; }
            let w = &mut net.weights[p];
            *w = if s.whole { other(*w, mix2(l, 1)) } else { (*w + bell(l) * usual(from) * s.noise) / shrink };
        }
        if s.whole && net.weights == self.weights {
            let all: Vec<usize> = s.layers().flat_map(Layer::places).map(|p| p.0).collect();
            let p = all[below(mix2(luck, 1 << 40), all.len() as u32) as usize];
            net.weights[p] = other(net.weights[p], mix2(luck, 1 << 41));
        }
        net
    }

    /// Each unit, with all that goes into it, comes from the one or the other.
    pub fn mixed(&self, them: &Net, s: &Shape, luck: u64) -> Net {
        let mut net = self.clone();
        for (n, l) in s.layers().enumerate() {
            for u in (0..l.to).filter(|&u| mix2(luck, (n as u64) << 32 | u as u64) & 1 == 1) {
                for k in 0..l.from { let p = l.place(u, k); net.weights[p] = them.weights[p]; }
            }
        }
        net
    }

    /// The agent whose face this is begins to think.
    #[inline(always)]
    pub fn sit(&self, s: &Shape, face: &[f32], desk: &mut Desk) {
        desk.x[..FACE].fill(0.0);
        desk.x[..s.face].copy_from_slice(face);
        sit(self, s, desk);
    }

    #[inline(always)]
    fn about(&self, s: &Shape, face: &[f32], c: &Case, b: &Between, luck: impl Fn(u64) -> u64, itself: bool, desk: &mut Desk) {
        let x = &mut desk.x[..s.inputs - s.face.next_multiple_of(4)];
        x.fill(0.0);
        x[..face.len()].copy_from_slice(face);
        s.draw_between(c, b, luck, &mut x[s.face..]);
        think(self, s, itself, desk);
    }

    /// The answers about itself, and the sign it shows: 1 or 2.
    pub fn itself(&self, s: &Shape, c: &Case, b: &Between, luck: impl Fn(u64) -> u64, desk: &mut Desk) -> ([f32; OWN], u8) {
        self.about(s, &[], c, b, luck, true, desk);
        (std::array::from_fn(|q| desk.y[output(TOWARDS + q)]), if desk.y[output(SIGN)] > 0.0 { 1 } else { 2 })
    }

    /// The answers about another one, and the message to it.
    #[inline(always)]
    pub fn other(&self, s: &Shape, face: &[f32], c: &Case, b: &Between, luck: impl Fn(u64) -> u64, moves: usize, desk: &mut Desk, out: &mut [f32; TOWARDS], says: &mut [i8]) {
        self.about(s, face, c, b, luck, false, desk);
        let y = &desk.y;
        // The move with the highest number, of equal ones the first.
        out[To2::Move as usize] = (1..moves).fold(0, |best, k| if y[k] > y[best] { k } else { best }) as f32;
        out[1..FIRST].copy_from_slice(&y[MOVES..ABOUT]);
        if s.more > 0 { out[FIRST..].copy_from_slice(&y[ABOUT + s.says..][..s.more]); }
        for (w, &v) in says.iter_mut().zip(&y[ABOUT..ABOUT + s.says]) {
            *w = if s.whole { (v > 0.0) as i8 * LOUD as i8 - (v < 0.0) as i8 * LOUD as i8 } else { (v.max(-1.0).min(1.0) * LOUD) as i8 };
        }
    }
}
