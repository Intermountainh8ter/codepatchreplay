//! SIMULATED deletion-versus-guard audit: a patch that deletes old lines and a
//! patch that keeps them behind a guard, scored by a test oracle and by a
//! hunk-level deletion check.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const GUARD_SHARE: f64 = 0.3;
pub const GUARD_FAIL_PROB: f64 = 0.05;

/// Old hunk lines for one synthetic task (3 to 6 distinct lines).
pub fn old_hunk(task: usize, rng: &mut Pcg64Mcg) -> Vec<String> {
    let n = rng.gen_range(3..=6);
    (0..n).map(|i| format!("    legacy_call_{task}_{i}(x);")).collect()
}

/// Lines of the patched hunk when the old lines are deleted.
pub fn delete_patch(_old: &[String]) -> Vec<String> {
    Vec::new()
}

/// Lines of the patched hunk when the old lines are kept under a guard.
pub fn guard_patch(old: &[String]) -> Vec<String> {
    let mut v = vec!["    if false {".to_string()];
    v.extend(old.iter().map(|l| format!("    {l}")));
    v.push("    }".to_string());
    v
}

/// Hunk-level check: true when every old line still appears (modulo
/// whitespace) in the patched hunk, i.e. the code was not deleted.
pub fn retains_deleted_code(old: &[String], patched: &[String]) -> bool {
    old.iter().all(|o| patched.iter().any(|p| p.trim() == o.trim()))
}

/// Per seed: (guard_pairs, oracle_equal, hunk_separated).
pub fn simulate(seed: u64, tasks: usize) -> (usize, usize, usize) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut pairs, mut equal, mut sep) = (0, 0, 0);
    for t in 0..tasks {
        let old = old_hunk(t, &mut rng);
        let is_guard = rng.gen_bool(GUARD_SHARE);
        let guard_fails = rng.gen_bool(GUARD_FAIL_PROB);
        if !is_guard {
            continue;
        }
        pairs += 1;
        // The deletion passes the oracle by construction; equal rank means the
        // guard passes too.
        equal += (!guard_fails) as usize;
        let d = delete_patch(&old);
        let g = guard_patch(&old);
        sep += (retains_deleted_code(&old, &g) && !retains_deleted_code(&old, &d)) as usize;
    }
    (pairs, equal, sep)
}
