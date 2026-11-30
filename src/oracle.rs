//! SIMULATED weak-oracle audit: how much of pass@k is accepted-but-wrong.
//!
//! Each task draws one sample per attempt. A sample is correct with
//! probability `p_correct`; otherwise it is a mutant that the test suite
//! kills with probability `kill_prob`. A sample passes when it is correct or
//! its mutant survives.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct OracleCell {
    pub pass_at_1: f64,
    pub true_pass_at_1: f64,
    pub false_accept_share: f64,
    pub inflation: f64,
}

/// One seed: returns (passing, correct) counts over `tasks` single samples.
pub fn simulate_counts(seed: u64, tasks: usize, p_correct: f64, kill_prob: f64) -> (usize, usize) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut pass, mut correct) = (0, 0);
    for _ in 0..tasks {
        if rng.gen::<f64>() < p_correct {
            pass += 1;
            correct += 1;
        } else if rng.gen::<f64>() >= kill_prob {
            pass += 1;
        }
    }
    (pass, correct)
}

pub fn cell(seed: u64, tasks: usize, p_correct: f64, kill_prob: f64) -> OracleCell {
    let (pass, correct) = simulate_counts(seed, tasks, p_correct, kill_prob);
    let n = tasks as f64;
    OracleCell {
        pass_at_1: pass as f64 / n,
        true_pass_at_1: correct as f64 / n,
        false_accept_share: if pass == 0 { 0.0 } else { (pass - correct) as f64 / pass as f64 },
        inflation: (pass - correct) as f64 / n,
    }
}

/// Percentile 95% bootstrap CI over seeds-level values.
pub fn mean_ci(vals: &[f64], iters: usize, seed: u64) -> (f64, f64, f64) {
    codepatchreplay_boot(vals, iters, seed)
}

fn codepatchreplay_boot(vals: &[f64], iters: usize, seed: u64) -> (f64, f64, f64) {
    crate::pass_at_k_bootstrap_ci(vals, iters, seed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn always_pass_row_scores_one() {
        let c = cell(1, 100, 0.0, 0.0);
        assert_eq!(c.pass_at_1, 1.0);
        assert_eq!(c.true_pass_at_1, 0.0);
        assert_eq!(c.false_accept_share, 1.0);
    }

    #[test]
    fn perfect_oracle_has_no_false_accepts() {
        let c = cell(2, 500, 0.4, 1.0);
        assert_eq!(c.false_accept_share, 0.0);
        assert_eq!(c.pass_at_1, c.true_pass_at_1);
    }

    #[test]
    fn deterministic_per_seed() {
        assert_eq!(simulate_counts(7, 200, 0.4, 0.9), simulate_counts(7, 200, 0.4, 0.9));
    }
}
