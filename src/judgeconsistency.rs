//! SIMULATED judges compared on order-swap consistency and accuracy: a
//! deterministic content-biased judge, a noisy true-signal judge and a
//! position-biased judge.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const PAIRS: usize = 1000;
pub const SIGNAL_ACC: f64 = 0.85;

/// (consistency, accuracy) for one judge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub consistency: f64,
    pub accuracy: f64,
}

/// Rows for (content-biased, signal, position-biased), averaged over `trials`.
pub fn simulate(seed: u64, trials: usize) -> [Row; 3] {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut cons = [0usize; 3];
    let mut acc = [0usize; 3];
    for _ in 0..trials {
        for _ in 0..PAIRS {
            // Patch 0 is correct in the first presentation with prob 0.5.
            let correct_first = rng.gen_bool(0.5);
            // Content bias: longer patch wins; length independent of correctness.
            let first_longer = rng.gen_bool(0.5);
            let picked_first_c1 = first_longer;
            let picked_first_c2 = !first_longer; // swapped order: longer patch now in other slot
            // Picks are "first slot" decisions; map to the same patch for consistency.
            let patch_c1 = if picked_first_c1 { 0 } else { 1 };
            let patch_c2 = if picked_first_c2 { 1 } else { 0 };
            cons[0] += (patch_c1 == patch_c2) as usize;
            acc[0] += ((patch_c1 == 0) == correct_first) as usize;
            // Signal judge: independent correct pick per call.
            let p1 = rng.gen_bool(SIGNAL_ACC);
            let p2 = rng.gen_bool(SIGNAL_ACC);
            cons[1] += (p1 == p2) as usize;
            acc[1] += p1 as usize;
            // Position bias: always first slot; swap flips the patch.
            cons[2] += 0;
            acc[2] += correct_first as usize;
        }
    }
    let t = (trials * PAIRS) as f64;
    let row = |i: usize| Row { consistency: cons[i] as f64 / t, accuracy: acc[i] as f64 / t };
    [row(0), row(1), row(2)]
}

/// Analytic signal-judge consistency.
pub fn analytic_signal_consistency() -> f64 {
    SIGNAL_ACC * SIGNAL_ACC + (1.0 - SIGNAL_ACC) * (1.0 - SIGNAL_ACC)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analytic_is_0745() {
        assert!((analytic_signal_consistency() - 0.745).abs() < 1e-12);
    }

    #[test]
    fn deterministic_and_biased_more_consistent() {
        let a = simulate(1, 20);
        assert_eq!(a, simulate(1, 20));
        assert_eq!(a[0].consistency, 1.0);
        assert_eq!(a[2].consistency, 0.0);
        assert!(a[0].consistency > a[1].consistency);
        assert!(a[1].accuracy > a[0].accuracy);
    }
}
