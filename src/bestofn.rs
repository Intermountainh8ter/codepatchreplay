//! SIMULATED best-of-n audit of a weak test oracle: n attempts per task, a
//! wrong attempt survives the tests with probability 1 - KILL_PROB.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const CORRECT_PROB: f64 = 0.4;
pub const KILL_PROB: f64 = 0.9;
pub const NS: [usize; 5] = [1, 2, 4, 8, 16];

/// Per seed and per n in `NS`: (tasks with a correct attempt, tasks with an
/// oracle-passing attempt).
pub fn simulate(seed: u64, tasks: usize) -> Vec<(usize, usize)> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut out = vec![(0, 0); NS.len()];
    for _ in 0..tasks {
        // Draw the largest n once; smaller n use the first attempts.
        let attempts: Vec<(bool, bool)> = (0..*NS.last().unwrap())
            .map(|_| {
                let correct = rng.gen_bool(CORRECT_PROB);
                let survives = correct || !rng.gen_bool(KILL_PROB);
                (correct, survives)
            })
            .collect();
        for (i, &n) in NS.iter().enumerate() {
            out[i].0 += attempts[..n].iter().any(|a| a.0) as usize;
            out[i].1 += attempts[..n].iter().any(|a| a.1) as usize;
        }
    }
    out
}

/// Analytic inflation at n: (1 - q^n) - (1 - (1-p)^n), q = 1 - p - (1-p)(1-k).
pub fn analytic_inflation(n: usize) -> f64 {
    let q = (1.0 - CORRECT_PROB) * KILL_PROB;
    (1.0 - CORRECT_PROB).powi(n as i32) - q.powi(n as i32)
}
