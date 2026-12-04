use codepatchreplay::flakyoracle::*;

#[test]
fn deterministic() {
    assert_eq!(simulate(7, 2000), simulate(7, 2000));
}

#[test]
fn rates_are_shares() {
    for (a, b) in simulate(8, 3000) {
        assert!((0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b));
    }
}

#[test]
fn analytic_values() {
    assert!((analytic("majority_r3").0 - 0.0608).abs() < 1e-3);
    assert!((analytic("all_r3").0 - 0.385875).abs() < 1e-6);
    assert!((analytic("single").0 - 0.15).abs() < 1e-12);
}

#[test]
fn simulation_near_analytic() {
    let s = simulate(9, 40000);
    for (i, r) in RULES.iter().enumerate() {
        assert!((s[i].0 - analytic(r).0).abs() < 0.02);
    }
}
