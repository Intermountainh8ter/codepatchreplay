//! SIMULATED edit-format audit: strict unified-diff vs strict search-replace.
//!
//! The unified-diff applier trusts the stated start line and requires the old
//! lines to match byte for byte there. The search-replace applier looks for the
//! exact old block anywhere in the file and succeeds only if exactly one match
//! exists at the true position. Drifts: lines inserted above the edit site,
//! CRLF, trailing whitespace, tab expansion.

use crate::patchdrift::{drift_file, make_case, Case};
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const DRIFTS: [&str; 5] = ["none", "line_offset", "crlf_drift", "trailing_ws", "tab_expansion"];

fn strip(l: &str) -> &str {
    l.trim_end_matches('\n')
}

pub fn unified_apply(file: &[String], old: &[String], stated: usize) -> Option<usize> {
    let end = stated.checked_add(old.len())?;
    if end > file.len() {
        return None;
    }
    file[stated..end].iter().map(|l| strip(l)).eq(old.iter().map(|l| l.as_str())).then_some(stated)
}

pub fn search_replace_apply(file: &[String], old: &[String]) -> Option<usize> {
    if file.len() < old.len() {
        return None;
    }
    let hits: Vec<usize> = (0..=file.len() - old.len())
        .filter(|&s| file[s..s + old.len()].iter().map(|l| strip(l)).eq(old.iter().map(|l| l.as_str())))
        .collect();
    if hits.len() == 1 {
        Some(hits[0])
    } else {
        None
    }
}

/// Returns the drifted file and the true start of the edit block in it.
pub fn build(case: &Case, drift: &str, seed: u64, f: usize, di: usize) -> (Vec<String>, usize) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed ^ ((f as u64) << 8) ^ ((di as u64) << 40) ^ 0xED17);
    let kind = if drift == "line_offset" { "none" } else { drift };
    let mut file = drift_file(case, kind, &mut rng);
    let mut truth = case.truth;
    if drift == "line_offset" {
        let n = rng.gen_range(1..=5usize);
        for j in 0..n {
            file.insert(0, format!("// inserted {j} {}\n", rng.gen::<u32>()));
        }
        truth += n;
    }
    (file, truth)
}

/// Per drift: success counts (unified_diff, search_replace).
pub fn simulate(seed: u64, files: usize) -> Vec<(usize, usize)> {
    let mut out = vec![(0usize, 0usize); DRIFTS.len()];
    for f in 0..files {
        let case = make_case(seed, f as u64);
        for (di, d) in DRIFTS.iter().enumerate() {
            let (file, truth) = build(&case, d, seed, f, di);
            if unified_apply(&file, &case.old_lines, case.stated) == Some(truth) {
                out[di].0 += 1;
            }
            if search_replace_apply(&file, &case.old_lines) == Some(truth) {
                out[di].1 += 1;
            }
        }
    }
    out
}
