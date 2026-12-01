use codepatchreplay::editformat::{simulate, DRIFTS};

fn idx(n: &str) -> usize {
    DRIFTS.iter().position(|d| *d == n).unwrap()
}

#[test]
fn deterministic() {
    assert_eq!(simulate(7, 30), simulate(7, 30));
}

#[test]
fn no_drift_both_succeed() {
    assert_eq!(simulate(7, 30)[idx("none")], (30, 30));
}

#[test]
fn line_offset_breaks_unified_only() {
    assert_eq!(simulate(8, 30)[idx("line_offset")], (0, 30));
}

#[test]
fn crlf_breaks_both() {
    assert_eq!(simulate(9, 30)[idx("crlf_drift")], (0, 0));
}
