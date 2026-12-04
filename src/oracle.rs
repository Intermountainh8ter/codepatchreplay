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


/// SIMULATED two-rung oracle ladder. Returns (passing_original, rejected_independent,
/// rejected_correlated) counts. The correlated model lets a mutant that survived
/// the original rung survive the extra rung with probability `corr_survive`;
/// the independent model kills it with probability `extra_kill`.
pub fn ladder_counts(
    seed: u64,
    tasks: usize,
    p_correct: f64,
    orig_kill: f64,
    extra_kill: f64,
    corr_survive: f64,
) -> (usize, usize, usize) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut pass, mut rej_ind, mut rej_cor) = (0, 0, 0);
    for _ in 0..tasks {
        let correct = rng.gen::<f64>() < p_correct;
        let survives_orig = correct || rng.gen::<f64>() >= orig_kill;
        let u_ind = rng.gen::<f64>();
        let u_cor = rng.gen::<f64>();
        if !survives_orig {
            continue;
        }
        pass += 1;
        if !correct {
            if u_ind < extra_kill {
                rej_ind += 1;
            }
            if u_cor >= corr_survive {
                rej_cor += 1;
            }
        }
    }
    (pass, rej_ind, rej_cor)
}

/// SIMULATED two-agent rank check. Agent A (`pa`, kill `qa`) uses `seed`, agent B
/// (`pb`, kill `qb`) uses an independent stream `seed + 1_000_003`. Returns
/// (pass_a, pass_b, correct_a, correct_b).
pub fn rank_counts(
    seed: u64,
    tasks: usize,
    pa: f64,
    qa: f64,
    pb: f64,
    qb: f64,
) -> (usize, usize, usize, usize) {
    let (pass_a, cor_a) = simulate_counts(seed, tasks, pa, qa);
    let (pass_b, cor_b) = simulate_counts(seed + 1_000_003, tasks, pb, qb);
    (pass_a, pass_b, cor_a, cor_b)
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
    fn ladder_rejects_only_mutants() {
        let (pass, ri, rc) = ladder_counts(3, 500, 1.0, 0.9, 0.5, 0.9);
        assert_eq!((pass, ri, rc), (500, 0, 0));
        let (pass, ri, rc) = ladder_counts(3, 500, 0.0, 0.0, 1.0, 0.0);
        assert_eq!((pass, ri, rc), (500, 500, 500));
    }

    #[test]
    fn ladder_deterministic_and_bounded() {
        let a = ladder_counts(7, 200, 0.4, 0.9, 0.5, 0.9);
        assert_eq!(a, ladder_counts(7, 200, 0.4, 0.9, 0.5, 0.9));
        assert!(a.1 <= a.0 && a.2 <= a.0);
    }

    #[test]
    fn rank_tie_when_nothing_is_killed() {
        let (pa, pb, _, _) = rank_counts(5, 200, 0.45, 0.0, 0.40, 0.0);
        assert_eq!((pa, pb), (200, 200));
    }

    #[test]
    fn rank_deterministic_and_flips_at_high_kill() {
        let a = rank_counts(7, 200, 0.45, 0.9, 0.40, 0.45);
        assert_eq!(a, rank_counts(7, 200, 0.45, 0.9, 0.40, 0.45));
        assert!(a.1 > a.0);
    }

    #[test]
    fn deterministic_per_seed() {
        assert_eq!(simulate_counts(7, 200, 0.4, 0.9), simulate_counts(7, 200, 0.4, 0.9));
    }
}
