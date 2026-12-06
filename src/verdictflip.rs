//! SIMULATED verdict flips: a share of patches have a flaky test (per-run
//! pass probability FLAKY_P, independent); the rest are deterministic.
//! A patch "flips" if its n reruns do not all agree.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const FLAKY_SHARE: f64 = 0.2;
pub const FLAKY_P: f64 = 0.5;
pub const NS: [usize; 4] = [2, 3, 5, 10];
pub const BOOT: usize = 1000;

/// Per n in NS: (flipped flags for the flaky-mix pool, flipped flags for the always-pass pool).
pub fn simulate(seed: u64, patches: usize) -> Vec<(Vec<bool>, Vec<bool>)> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut out: Vec<(Vec<bool>, Vec<bool>)> = NS.iter().map(|_| (Vec::new(), Vec::new())).collect();
    for _ in 0..patches {
        let flaky = rng.gen_bool(FLAKY_SHARE);
        let det_pass = rng.gen_bool(0.5);
        let max_n = *NS.last().unwrap();
        let runs: Vec<bool> = (0..max_n)
            .map(|_| if flaky { rng.gen_bool(FLAKY_P) } else { det_pass })
            .collect();
        for (i, &n) in NS.iter().enumerate() {
            let p = runs[..n].iter().filter(|&&b| b).count();
            out[i].0.push(p != 0 && p != n);
            // always-pass oracle: every rerun passes, so the verdict never changes
            out[i].1.push(false);
        }
    }
    out
}

/// Analytic flip share for n reruns.
pub fn analytic(n: usize) -> f64 {
    FLAKY_SHARE * (1.0 - 2.0 * FLAKY_P.powi(n as i32))
}

pub fn share(v: &[bool]) -> f64 {
    v.iter().filter(|&&b| b).count() as f64 / v.len().max(1) as f64
}

/// 95% percentile bootstrap interval of the share.
pub fn bootstrap_ci(v: &[bool], seed: u64) -> (f64, f64) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let n = v.len();
    let mut s: Vec<f64> = (0..BOOT)
        .map(|_| (0..n).filter(|_| v[rng.gen_range(0..n)]).count() as f64 / n.max(1) as f64)
        .collect();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (s[(BOOT as f64 * 0.025) as usize], s[(BOOT as f64 * 0.975) as usize - 1])
}
