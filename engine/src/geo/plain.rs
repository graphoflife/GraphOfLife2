//! Mathematics from plain arithmetic only. The functions of the standard
//! library may differ in the last digit between a laptop and a browser, and
//! then one number would name two graphs.

use crate::rng::{ln, mix};

/// A number of at least 0 and below 1.
#[inline(always)]
pub fn unit(h: u64) -> f64 { (h >> 11) as f64 / (1u64 << 53) as f64 }
/// The same, but above 0 and at most 1, so that it has a logarithm.
#[inline(always)]
pub fn part(h: u64) -> f64 { ((h >> 11) + 1) as f64 / (1u64 << 53) as f64 }
/// The next number of a row that begins with a hash.
#[inline(always)]
pub fn next(h: &mut u64) -> u64 { *h = h.wrapping_add(0x9E37_79B9_7F4A_7C15); mix(*h) }

pub fn exp(x: f64) -> f64 {
    if x < -700.0 { return 0.0; }
    let x = x.min(700.0);
    let k = (x * std::f64::consts::LOG2_E + if x < 0.0 { -0.5 } else { 0.5 }) as i64;
    let r = x - k as f64 * std::f64::consts::LN_2;
    let (mut term, mut sum) = (1.0, 1.0);
    for n in 1..16 { term *= r / n as f64; sum += term; }
    sum * f64::from_bits(((1023 + k) as u64) << 52)
}

pub fn pow(x: f64, y: f64) -> f64 { if x <= 0.0 { 0.0 } else { exp(y * ln(x)) } }

/// −ln(1 − p), also where p is tiny.
pub fn lost(p: f64) -> f64 { if p < 1e-4 { p * (1.0 + p * (0.5 + p / 3.0)) } else { -ln(1.0 - p) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_is_the_same_mathematics() {
        for k in -3000..3000 {
            let x = k as f64 / 41.0;
            assert!((exp(x) / x.exp() - 1.0).abs() < 1e-12, "{x}");
        }
        for k in 1..500 { let x = k as f64 / 17.0; assert!((pow(x, 1.0 / 3.0) - x.cbrt()).abs() < 1e-12 && (pow(x, -2.7) / x.powf(-2.7) - 1.0).abs() < 1e-11); }
        for k in 0..60 { let p = 0.9 / (1u64 << k) as f64; assert!((lost(p) / -(-p).ln_1p() - 1.0).abs() < 1e-9, "{p}"); }
    }
}
