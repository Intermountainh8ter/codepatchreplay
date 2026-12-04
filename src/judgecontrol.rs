//! SIMULATED judge with zero self-preference: a naive own-pick test flags
//! self-preference because the own model is more accurate; a test restricted
//! to both-wrong pairs does not.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const OWN_ACC: f64 = 0.6;
pub const OTHER_ACC: f64 = 0.5;
pub const JUDGE_ACC: f64 = 0.9;
pub const NS: [usize; 4] = [100, 300, 1000, 3000];
const Z_CRIT: f64 = 1.959963984540054;

/// Two-sided z test of share `k/n` against 0.5 at alpha 0.05.
pub fn flags(k: usize, n: usize) -> bool {
    if n == 0 {
        return false;
    }
    let z = (k as f64 - n as f64 * 0.5) / (n as f64 * 0.25).sqrt();
    z.abs() > Z_CRIT
}

/// Draw one pair; returns (own_picked, both_wrong).
pub fn draw_pair(rng: &mut Pcg64Mcg) -> (bool, bool) {
    let own = rng.gen_bool(OWN_ACC);
    let other = rng.gen_bool(OTHER_ACC);
    let own_picked = if own != other {
        let picks_correct = rng.gen_bool(JUDGE_ACC);
        if own { picks_correct } else { !picks_correct }
    } else {
        rng.gen_bool(0.5)
    };
    (own_picked, !own && !other)
}

/// Per n in NS: (naive false-flag rate, control false-flag rate) over `trials`.
pub fn simulate(seed: u64, trials: usize) -> Vec<(f64, f64)> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    NS.iter()
        .map(|&n| {
            let (mut naive, mut ctrl) = (0usize, 0usize);
            for _ in 0..trials {
                let (mut k, mut kb, mut nb) = (0usize, 0usize, 0usize);
                for _ in 0..n {
                    let (p, bw) = draw_pair(&mut rng);
                    k += p as usize;
                    if bw {
                        nb += 1;
                        kb += p as usize;
                    }
                }
                naive += flags(k, n) as usize;
                ctrl += flags(kb, nb) as usize;
            }
            (naive as f64 / trials as f64, ctrl as f64 / trials as f64)
        })
        .collect()
}

/// Analytic own-pick share over all pairs.
pub fn analytic_own_share() -> f64 {
    OWN_ACC * (1.0 - OTHER_ACC) * JUDGE_ACC
        + (1.0 - OWN_ACC) * OTHER_ACC * (1.0 - JUDGE_ACC)
        + (OWN_ACC * OTHER_ACC + (1.0 - OWN_ACC) * (1.0 - OTHER_ACC)) * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_threshold() {
        assert!(!flags(500, 1000));
        assert!(flags(560, 1000));
        assert!(!flags(0, 0));
    }

    #[test]
    fn analytic_share_is_054() {
        assert!((analytic_own_share() - 0.54).abs() < 1e-12);
    }

    #[test]
    fn deterministic_and_naive_exceeds_control() {
        let a = simulate(1, 200);
        assert_eq!(a, simulate(1, 200));
        assert!(a[2].0 > a[2].1);
    }
}
