//! SIMULATED hunk-edit audit of the patch-identity matcher.
//!
//! Seeded multi-hunk reference patches get one labelled edit each (hunk
//! reorder, hunk drop, hunk add, whitespace-only). We report the share still
//! flagged identical by the canonical whitespace-normalised hash, beside an
//! order-insensitive hunk-set hash baseline.

use crate::patch_sha256_hex;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use sha2::{Digest, Sha256};

pub const EDITS: [&str; 4] = ["hunk_reorder", "hunk_drop", "hunk_add", "whitespace_only"];

fn make_hunk(rng: &mut Pcg64Mcg, idx: usize) -> String {
    let start = rng.gen_range(1..5000);
    let n = rng.gen_range(2..5);
    let mut s = format!("@@ -{start},{n} +{start},{n} @@\n");
    for l in 0..n {
        // The unique (idx, nonce) pair keeps every hunk distinct.
        let nonce: u32 = rng.gen();
        s.push_str(&format!("+    let v{idx}_{l} = f({nonce});\n"));
    }
    s
}

pub fn make_hunks(seed: u64, count: usize) -> Vec<String> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    (0..count).map(|i| make_hunk(&mut rng, i)).collect()
}

fn join(h: &[String]) -> String {
    format!("--- a/f.rs\n+++ b/f.rs\n{}", h.concat())
}

/// Order-insensitive hash: canonical hash of each hunk, sorted, hashed again.
pub fn hunk_set_hash(patch: &str) -> String {
    let mut hunks: Vec<String> = Vec::new();
    for line in patch.lines() {
        if line.trim_start().starts_with("@@") {
            hunks.push(String::new());
        }
        if let Some(h) = hunks.last_mut() {
            h.push_str(line);
            h.push('\n');
        }
    }
    let mut hs: Vec<String> = hunks.iter().map(|h| patch_sha256_hex(h)).collect();
    hs.sort();
    let d = Sha256::digest(hs.join(",").as_bytes());
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// One seed: for each edit, (canonical-identical, hunk-set-identical) counts over `patches`.
pub fn simulate(seed: u64, patches: usize) -> Vec<(usize, usize)> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut counts = vec![(0usize, 0usize); EDITS.len()];
    for p in 0..patches {
        let count = rng.gen_range(3..=6);
        let hunks = make_hunks(seed.wrapping_mul(1_000_003).wrapping_add(p as u64), count);
        let reference = join(&hunks);
        let (rc, rs) = (patch_sha256_hex(&reference), hunk_set_hash(&reference));
        for (ei, e) in EDITS.iter().enumerate() {
            let edited = match *e {
                "hunk_reorder" => {
                    let mut h = hunks.clone();
                    while h == hunks {
                        h.shuffle(&mut rng);
                    }
                    join(&h)
                }
                "hunk_drop" => {
                    let mut h = hunks.clone();
                    h.remove(rng.gen_range(0..h.len()));
                    join(&h)
                }
                "hunk_add" => {
                    let mut h = hunks.clone();
                    h.insert(rng.gen_range(0..=h.len()), make_hunk(&mut rng, 99));
                    join(&h)
                }
                _ => reference.replace(' ', "   ").replace('\n', " \r\n\n"),
            };
            if patch_sha256_hex(&edited) == rc {
                counts[ei].0 += 1;
            }
            if hunk_set_hash(&edited) == rs {
                counts[ei].1 += 1;
            }
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(simulate(7, 20), simulate(7, 20));
    }

    #[test]
    fn reorder_split_between_hashes() {
        let c = simulate(7, 50);
        assert_eq!(c[0], (0, 50));
    }

    #[test]
    fn drop_and_add_never_identical() {
        let c = simulate(8, 50);
        assert_eq!(c[1], (0, 0));
        assert_eq!(c[2], (0, 0));
    }

    #[test]
    fn whitespace_only_always_identical() {
        let c = simulate(9, 50);
        assert_eq!(c[3], (50, 50));
    }

    #[test]
    fn hunks_distinct() {
        let h = make_hunks(3, 6);
        for i in 0..h.len() {
            for j in i + 1..h.len() {
                assert_ne!(h[i], h[j]);
            }
        }
    }
}
