//! Chance without a shared stream. Every random number is a hash of the seed,
//! the step, who asks and what for, so no agent's luck depends on what happens
//! elsewhere, and two worlds that differ in one place keep the same luck
//! everywhere else.

#[inline(always)]
pub fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[inline(always)]
pub fn mix2(a: u64, b: u64) -> u64 {
    mix(a ^ mix(b))
}

/// A number below `n`, each as likely.
#[inline(always)]
pub fn below(h: u64, n: u32) -> u32 {
    (((h >> 32) * n as u64) >> 32) as u32
}

/// The natural logarithm from plain arithmetic only, so that the lab and the
/// browser agree to the last bit (their own `ln` need not).
pub fn ln(x: f64) -> f64 {
    let bits = x.to_bits();
    let mut e = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let mut m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    if m > 1.414_213_562_373_095_1 {
        m *= 0.5;
        e += 1;
    }
    let s = (m - 1.0) / (m + 1.0);
    let s2 = s * s;
    let mut term = s;
    let mut sum = 0.0;
    let mut k = 1.0;
    while k < 24.0 {
        sum += term / k;
        term *= s2;
        k += 2.0;
    }
    2.0 * sum + e as f64 * 0.693_147_180_559_945_3
}

/// The key of a ticket holder in a fair lottery: the lowest key wins, and a
/// holder of `weight` tickets wins with a chance in proportion to them.
#[inline]
pub fn race(h: u64, weight: u32) -> f64 {
    let u = ((h >> 11) as f64 + 0.5) / (1u64 << 53) as f64;
    -ln(u) / weight as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ln_is_a_logarithm() {
        for i in 1..2000 {
            let x = i as f64 / 37.0;
            assert!((ln(x) - x.ln()).abs() < 1e-12, "{x}");
        }
    }

    #[test]
    fn a_lottery_is_fair() {
        let mut wins = 0;
        for i in 0..40_000u64 {
            wins += (race(mix2(i, 1), 3) < race(mix2(i, 2), 1)) as u32;
        }
        assert!((wins as f64 / 40_000.0 - 0.75).abs() < 0.01);
    }
}
