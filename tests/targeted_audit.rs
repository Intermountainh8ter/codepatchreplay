use codepatchreplay::targeted_audit::*;

#[test]
fn deterministic() {
    assert_eq!(simulate(7, 2000, 1.0), simulate(7, 2000, 1.0));
}

#[test]
fn residuals_are_shares() {
    for &mu in MUS.iter() {
        let (r, t) = simulate(8, 3000, mu);
        assert!((0.0..=1.0).contains(&r) && (0.0..=1.0).contains(&t));
    }
}

#[test]
fn targeted_beats_random_with_signal() {
    let (r, t) = simulate(9, 20000, 2.0);
    assert!(t < r);
}

#[test]
fn analytic_random_value() {
    assert!((analytic_random() - 0.11739).abs() < 1e-4);
}
