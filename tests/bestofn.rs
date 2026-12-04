use codepatchreplay::bestofn::*;

#[test]
fn deterministic() {
    assert_eq!(simulate(7, 100), simulate(7, 100));
}

#[test]
fn oracle_never_below_truth_and_counts_bounded() {
    for (t, o) in simulate(8, 500) {
        assert!(t <= o && o <= 500);
    }
}

#[test]
fn analytic_values() {
    assert!((analytic_inflation(1) - 0.06).abs() < 1e-12);
    assert!((analytic_inflation(2) - 0.0684).abs() < 1e-12);
    assert!(analytic_inflation(16) < 0.001);
}
