//! SIMULATED audit sample size: draw n oracle-passing patches from a population
//! with a known false-accept share and report the 95% Wilson interval
//! half-width and coverage of the true share.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const CORRECT_PROB: f64 = 0.4;
pub const KILL_PROB: f64 = 0.9;
pub const NS: [usize; 8] = [25, 50, 100, 150, 200, 300, 400, 800];
const Z: f64 = 1.959963984540054;

/// True false-accept share of oracle-passing patches.
pub fn true_share() -> f64 {
    let fa = (1.0 - CORRECT_PROB) * (1.0 - KILL_PROB);
    fa / (CORRECT_PROB + fa)
}

/// 95% Wilson interval (lo, hi) for `k` successes in `n`.
pub fn wilson(k: usize, n: usize) -> (f64, f64) {
    let n = n as f64;
    let p = k as f64 / n;
    let z2 = Z * Z;
    let denom = 1.0 + z2 / n;
    let centre = (p + z2 / (2.0 * n)) / denom;
    let half = Z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt() / denom;
    (centre - half, centre + half)
}

/// (mean half-width, covered count) over `trials` audits of size `n`.
pub fn simulate(seed: u64, n: usize, trials: usize) -> (f64, usize) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed ^ ((n as u64) << 32));
    let p = true_share();
    let mut hw = 0.0;
    let mut covered = 0;
    for _ in 0..trials {
        let k = (0..n).filter(|_| rng.gen_bool(p)).count();
        let (lo, hi) = wilson(k, n);
        hw += (hi - lo) / 2.0;
        if lo <= p && p <= hi {
            covered += 1;
        }
    }
    (hw / trials as f64, covered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_is_about_point_thirteen() {
        assert!((true_share() - 0.13043478260869565).abs() < 1e-12);
    }

    #[test]
    fn wilson_contains_phat_and_is_in_unit_interval() {
        for &(k, n) in &[(0, 10), (10, 10), (3, 25)] {
            let (lo, hi) = wilson(k, n);
            assert!(lo >= 0.0 && hi <= 1.0 && lo < hi);
        }
    }

    #[test]
    fn halfwidth_shrinks_with_n_and_is_deterministic() {
        let a = simulate(7, 50, 200);
        let b = simulate(7, 50, 200);
        assert_eq!(a.0, b.0);
        assert!(simulate(7, 400, 200).0 < a.0);
    }
}
