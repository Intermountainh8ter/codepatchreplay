use codepatchreplay::manifestdiff::{manifest_diff, mutate, random_manifest, simulate, FIELDS};
use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;

#[test]
fn deterministic() {
    assert_eq!(simulate(7, 20), simulate(7, 20));
}

#[test]
fn diff_flags_every_single_field_change_name_only_none() {
    let (det, _) = simulate(7, 50);
    assert_eq!(det.len(), FIELDS.len());
    for (d, n) in det {
        assert_eq!((d, n), (50, 0));
    }
}

#[test]
fn identical_pairs_have_no_false_flag() {
    let (_, (d, n, always)) = simulate(8, 50);
    assert_eq!((d, n, always), (0, 0, 50));
}

#[test]
fn diff_names_the_changed_field() {
    let mut rng = Pcg64Mcg::seed_from_u64(1);
    let a = random_manifest(&mut rng);
    let b = mutate(&a, "k", &mut rng);
    assert_eq!(manifest_diff(&a, &b), vec!["k"]);
}
