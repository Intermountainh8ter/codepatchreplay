use codepatchreplay::guardbench::*;
use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;

#[test]
fn deterministic() {
    assert_eq!(simulate(7, 100), simulate(7, 100));
}

#[test]
fn hunk_check_separates_guard_from_delete() {
    let mut rng = Pcg64Mcg::seed_from_u64(1);
    let old = old_hunk(0, &mut rng);
    assert!(retains_deleted_code(&old, &guard_patch(&old)));
    assert!(!retains_deleted_code(&old, &delete_patch(&old)));
}

#[test]
fn separation_is_total_and_counts_bounded() {
    let (pairs, equal, sep) = simulate(8, 200);
    assert!(pairs > 0 && equal <= pairs);
    assert_eq!(sep, pairs);
}
