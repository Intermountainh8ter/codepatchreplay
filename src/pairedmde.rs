//! SIMULATED paired minimum detectable effect: two models on one task set,
//! per-task pass outcomes correlated at rho, paired-bootstrap test of the gap.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const BASE: f64 = 0.5;
pub const RHOS: [f64; 3] = [0.1, 0.3, 0.5];
pub const BOOT: usize = 200;
pub const TARGET_POWER: f64 = 0.80;

/// Gap grid: 0.02, 0.03, ..., 0.30.
pub fn gap_grid() -> Vec<f64> {
    (2..=30).map(|g| g as f64 / 100.0).collect()
}

/// Joint cell probabilities (both, only A, only B, neither) at correlation rho.
pub fn cells(pa: f64, pb: f64, rho: f64) -> [f64; 4] {
    let both = pa * pb + rho * (pa * (1.0 - pa) * pb * (1.0 - pb)).sqrt();
    [both, pa - both, pb - both, 1.0 - pa - pb + both]
}

/// Paired differences (B minus A) per task.
pub fn draw_diffs(rng: &mut Pcg64Mcg, tasks: usize, c: [f64; 4]) -> Vec<i8> {
    (0..tasks)
        .map(|_| {
            let u: f64 = rng.gen();
            if u < c[0] || u >= c[0] + c[1] + c[2] {
                0
            } else if u < c[0] + c[1] {
                -1
            } else {
                1
            }
        })
        .collect()
}

/// Two-sided paired bootstrap: reject when the 95% percentile CI of the mean difference excludes 0.
pub fn rejects(rng: &mut Pcg64Mcg, d: &[i8], boot: usize) -> bool {
    let n = d.len();
    let mut means: Vec<f64> = (0..boot)
        .map(|_| {
            let s: i32 = (0..n).map(|_| d[rng.gen_range(0..n)] as i32).sum();
            s as f64 / n as f64
        })
        .collect();
    means.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let lo = means[(0.025 * boot as f64) as usize];
    let hi = means[((0.975 * boot as f64) as usize).min(boot - 1)];
    lo > 0.0 || hi < 0.0
}

/// Power at (gap, rho) for one seed.
pub fn power(seed: u64, tasks: usize, trials: usize, gap: f64, rho: f64) -> f64 {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let c = cells(BASE, BASE + gap, rho);
    let hits = (0..trials)
        .filter(|_| {
            let d = draw_diffs(&mut rng, tasks, c);
            rejects(&mut rng, &d, BOOT)
        })
        .count();
    hits as f64 / trials as f64
}

/// Smallest grid gap whose power is at least the target, if any.
pub fn mde(gaps: &[f64], powers: &[f64]) -> Option<f64> {
    gaps.iter().zip(powers).find(|(_, &p)| p >= TARGET_POWER).map(|(&g, _)| g)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_sum_to_one_and_nonnegative() {
        for &rho in &RHOS {
            for g in gap_grid() {
                let c = cells(BASE, BASE + g, rho);
                assert!((c.iter().sum::<f64>() - 1.0).abs() < 1e-12);
                assert!(c.iter().all(|&x| x >= 0.0));
            }
        }
    }

    #[test]
    fn mde_picks_first_reaching_target() {
        assert_eq!(mde(&[0.1, 0.2, 0.3], &[0.5, 0.8, 0.9]), Some(0.2));
        assert_eq!(mde(&[0.1], &[0.5]), None);
    }

    #[test]
    fn power_deterministic_and_grows_with_gap() {
        let a = power(7, 100, 100, 0.2, 0.3);
        assert_eq!(a, power(7, 100, 100, 0.2, 0.3));
        assert!(a > power(7, 100, 100, 0.02, 0.3));
    }

    #[test]
    fn zero_diffs_never_reject() {
        let mut rng = Pcg64Mcg::seed_from_u64(1);
        assert!(!rejects(&mut rng, &vec![0i8; 50], 50));
    }
}
