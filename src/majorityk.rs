//! SIMULATED k-rerun majority rule: a grader flips each run's verdict
//! independently with probability `flip` on identical code; the verdict is
//! the majority of k runs. Reports the wrong-verdict share per (flip, k).

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

/// Row 0 is the pre-registered cell (flip 0.3, k = 5).
pub const FLIPS: [f64; 4] = [0.3, 0.1, 0.2, 0.4];
pub const KS: [usize; 4] = [5, 1, 3, 9];

/// Grid cells in row order: flips outer, ks inner.
pub fn cells() -> Vec<(f64, usize)> {
    FLIPS.iter().flat_map(|&f| KS.iter().map(move |&k| (f, k))).collect()
}

/// Wrong-verdict share per cell for one seed.
pub fn simulate(seed: u64, tasks: usize) -> Vec<f64> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    cells()
        .iter()
        .map(|&(flip, k)| {
            let wrong = (0..tasks)
                .filter(|_| (0..k).filter(|_| rng.gen_bool(flip)).count() * 2 > k)
                .count();
            wrong as f64 / tasks.max(1) as f64
        })
        .collect()
}

/// P(Binomial(k, flip) > k/2) for odd k.
pub fn analytic(flip: f64, k: usize) -> f64 {
    let mut total = 0.0;
    let mut c = 1.0f64;
    for j in 0..=k {
        if j > 0 {
            c = c * (k - j + 1) as f64 / j as f64;
        }
        if j * 2 > k {
            total += c * flip.powi(j as i32) * (1.0 - flip).powi((k - j) as i32);
        }
    }
    total
}
