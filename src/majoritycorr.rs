//! SIMULATED k-rerun majority with correlated grader flips: each task has a
//! flip rate drawn from a Beta distribution with mean `FLIP` and pairwise
//! run-to-run correlation `rho` (beta-binomial, drawn by a Polya urn). The
//! verdict is the majority of k runs; reports the wrong-verdict share.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const FLIP: f64 = 0.3;
/// Row 0 is the pre-registered cell (rho 0.4, k = 5).
pub const RHOS: [f64; 4] = [0.4, 0.0, 0.2, 0.6];
pub const KS: [usize; 4] = [5, 1, 3, 9];

pub fn cells() -> Vec<(f64, usize)> {
    RHOS.iter().flat_map(|&r| KS.iter().map(move |&k| (r, k))).collect()
}

/// Beta parameters (a, b) with mean FLIP and pairwise correlation rho > 0.
fn beta_params(rho: f64) -> (f64, f64) {
    let s = (1.0 - rho) / rho;
    (FLIP * s, (1.0 - FLIP) * s)
}

fn count_flips(rng: &mut Pcg64Mcg, rho: f64, k: usize) -> usize {
    if rho <= 0.0 {
        return (0..k).filter(|_| rng.gen_bool(FLIP)).count();
    }
    let (a, b) = beta_params(rho);
    let mut flips = 0usize;
    for n in 0..k {
        if rng.gen_bool((a + flips as f64) / (a + b + n as f64)) {
            flips += 1;
        }
    }
    flips
}

/// Wrong-verdict share per cell for one seed.
pub fn simulate(seed: u64, tasks: usize) -> Vec<f64> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    cells()
        .iter()
        .map(|&(rho, k)| {
            let wrong = (0..tasks).filter(|_| count_flips(&mut rng, rho, k) * 2 > k).count();
            wrong as f64 / tasks.max(1) as f64
        })
        .collect()
}

/// P(BetaBinomial(k, a, b) > k/2) for odd k; rho = 0 is the binomial.
pub fn analytic(rho: f64, k: usize) -> f64 {
    let mut total = 0.0;
    let mut c = 1.0f64;
    for j in 0..=k {
        if j > 0 {
            c = c * (k - j + 1) as f64 / j as f64;
        }
        if j * 2 <= k {
            continue;
        }
        total += if rho <= 0.0 {
            c * FLIP.powi(j as i32) * (1.0 - FLIP).powi((k - j) as i32)
        } else {
            let (a, b) = beta_params(rho);
            let num: f64 = (0..j).map(|i| a + i as f64).product::<f64>()
                * (0..k - j).map(|i| b + i as f64).product::<f64>();
            let den: f64 = (0..k).map(|i| a + b + i as f64).product();
            c * num / den
        };
    }
    total
}
