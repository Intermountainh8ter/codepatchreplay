use codepatchreplay::verdictflip::*;

#[test]
fn deterministic() {
    assert_eq!(simulate(7, 500), simulate(7, 500));
}

#[test]
fn analytic_values() {
    assert!((analytic(2) - 0.1).abs() < 1e-12);
    assert!((analytic(5) - 0.1875).abs() < 1e-12);
}

#[test]
fn always_pass_never_flips_and_share_rises() {
    let s = simulate(9, 20000);
    let shares: Vec<f64> = s.iter().map(|x| share(&x.0)).collect();
    assert!(s.iter().all(|x| share(&x.1) == 0.0));
    assert!(shares.windows(2).all(|w| w[0] < w[1]));
    assert!((shares[2] - analytic(5)).abs() < 0.01);
}

#[test]
fn ci_brackets_estimate() {
    let s = simulate(8, 5000);
    let (lo, hi) = bootstrap_ci(&s[2].0, 1);
    let m = share(&s[2].0);
    assert!(lo <= m && m <= hi);
}
