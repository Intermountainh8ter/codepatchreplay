//! SIMULATED targeted versus random audit of oracle-passing patches: a strong
//! verifier labels a budgeted share, either lowest selector score first or
//! uniformly at random, and the residual false-accept share is compared.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const CORRECT_PROB: f64 = 0.4;
pub const KILL_PROB: f64 = 0.9;
pub const BUDGET: f64 = 0.1;
pub const MUS: [f64; 5] = [0.0, 0.5, 1.0, 1.5, 2.0];

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Residual false-accept shares (random, targeted) among oracle-passing
/// patches for one seed and one mu. Audited false accepts are removed.
pub fn simulate(seed: u64, patches: usize, mu: f64) -> (f64, f64) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    // (score, is_false_accept) for oracle-passing patches.
    let mut passing: Vec<(f64, bool)> = Vec::new();
    for _ in 0..patches {
        let correct = rng.gen_bool(CORRECT_PROB);
        let score = normal(&mut rng) + if correct { mu } else { 0.0 };
        if correct {
            passing.push((score, false));
        } else if !rng.gen_bool(KILL_PROB) {
            passing.push((score, true));
        }
    }
    let m = passing.len();
    if m == 0 {
        return (0.0, 0.0);
    }
    let budget = (BUDGET * m as f64).floor() as usize;
    let total_fa = passing.iter().filter(|p| p.1).count();
    // Random audit: partial Fisher-Yates over indices.
    let mut idx: Vec<usize> = (0..m).collect();
    let mut caught_random = 0;
    for i in 0..budget {
        let j = rng.gen_range(i..m);
        idx.swap(i, j);
        caught_random += passing[idx[i]].1 as usize;
    }
    // Targeted audit: lowest score first.
    let mut sorted = passing.clone();
    sorted.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let caught_targeted = sorted[..budget].iter().filter(|p| p.1).count();
    (
        (total_fa - caught_random) as f64 / m as f64,
        (total_fa - caught_targeted) as f64 / m as f64,
    )
}

/// Analytic residual share under random audit: f * (1 - budget), f = false-accept share.
pub fn analytic_random() -> f64 {
    let fa = (1.0 - CORRECT_PROB) * (1.0 - KILL_PROB);
    fa / (CORRECT_PROB + fa) * (1.0 - BUDGET)
}
