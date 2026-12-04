//! SIMULATED flaky test oracle: correct patches fail each rerun with
//! probability q, incorrect patches pass each rerun with probability
//! 1 - kill. Compares accept rules on false-reject and false-accept rates.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const CORRECT_PROB: f64 = 0.4;
pub const KILL_PROB: f64 = 0.9;
pub const FLIP_PROB: f64 = 0.15;
pub const R: usize = 3;
pub const RULES: [&str; 4] = ["single", "any_r3", "all_r3", "majority_r3"];

/// Does `rule` accept given `passes` of R reruns (the first rerun is the single run)?
pub fn accepts(rule: &str, first: bool, passes: usize) -> bool {
    match rule {
        "single" => first,
        "any_r3" => passes >= 1,
        "all_r3" => passes == R,
        "majority_r3" => passes * 2 > R,
        _ => false,
    }
}

/// Per rule: (false-reject rate over correct patches, false-accept rate over incorrect patches).
pub fn simulate(seed: u64, patches: usize) -> Vec<(f64, f64)> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut fr = [0usize; 4];
    let mut fa = [0usize; 4];
    let (mut nc, mut ni) = (0usize, 0usize);
    for _ in 0..patches {
        let correct = rng.gen_bool(CORRECT_PROB);
        let p_pass = if correct { 1.0 - FLIP_PROB } else { 1.0 - KILL_PROB };
        let runs: Vec<bool> = (0..R).map(|_| rng.gen_bool(p_pass)).collect();
        let passes = runs.iter().filter(|&&b| b).count();
        if correct {
            nc += 1;
        } else {
            ni += 1;
        }
        for (i, rule) in RULES.iter().enumerate() {
            let acc = accepts(rule, runs[0], passes);
            if correct && !acc {
                fr[i] += 1;
            }
            if !correct && acc {
                fa[i] += 1;
            }
        }
    }
    (0..4).map(|i| (fr[i] as f64 / nc.max(1) as f64, fa[i] as f64 / ni.max(1) as f64)).collect()
}

/// Analytic (false-reject, false-accept) for a rule.
pub fn analytic(rule: &str) -> (f64, f64) {
    let q = FLIP_PROB;
    let a = 1.0 - KILL_PROB;
    match rule {
        "single" => (q, a),
        "any_r3" => (q.powi(3), 1.0 - (1.0 - a).powi(3)),
        "all_r3" => (1.0 - (1.0 - q).powi(3), a.powi(3)),
        _ => (
            3.0 * q * q * (1.0 - q) + q.powi(3),
            3.0 * a * a * (1.0 - a) + a.powi(3),
        ),
    }
}
