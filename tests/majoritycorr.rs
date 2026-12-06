use codepatchreplay::majoritycorr::*;

#[test]
fn deterministic() {
    assert_eq!(simulate(7, 2000), simulate(7, 2000));
}

#[test]
fn row0_is_preregistered_cell() {
    assert_eq!(cells()[0], (0.4, 5));
}

#[test]
fn analytic_values() {
    assert!((analytic(0.4, 5) - 0.2706).abs() < 1e-3);
    assert!((analytic(0.0, 5) - 0.16308).abs() < 1e-9);
    assert!((analytic(0.4, 1) - 0.3).abs() < 1e-12);
    assert!(analytic(0.6, 9) > 0.25);
}

#[test]
fn simulation_near_analytic() {
    let s = simulate(9, 40000);
    for (i, (r, k)) in cells().iter().enumerate() {
        assert!((s[i] - analytic(*r, *k)).abs() < 0.02);
    }
}
