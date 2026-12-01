//! SIMULATED whitespace-drift audit of unified-diff application.
//!
//! A seeded hunk (3 context lines, one changed line, 3 context lines, stated
//! at its true line) is applied to a file that drifted by CRLF line endings,
//! trailing whitespace, tab expansion, or all three. A strict applier matches
//! the hunk's old lines byte for byte; a tolerant applier normalises both
//! sides first. Outcomes are scored against the known true position.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const DRIFTS: [&str; 5] = ["none", "crlf_drift", "trailing_ws", "tab_expansion", "combined"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Correct,
    Failed,
    Misplaced,
}

pub struct Case {
    pub original: Vec<String>,
    pub old_lines: Vec<String>,
    pub stated: usize,
    pub truth: usize,
}

const LINES: usize = 60;
const CTX: usize = 3;

pub fn make_case(seed: u64, idx: u64) -> Case {
    let mut rng = Pcg64Mcg::seed_from_u64(seed.wrapping_mul(1_000_003).wrapping_add(idx));
    let original: Vec<String> = (0..LINES)
        .map(|i| {
            let r: f64 = rng.gen();
            if r < 0.15 {
                "}".to_string()
            } else if r < 0.25 {
                String::new()
            } else {
                let depth = rng.gen_range(1..4);
                let nonce: u32 = rng.gen();
                format!("{}let v{i} = f({nonce});", "\t".repeat(depth))
            }
        })
        .collect();
    let p = rng.gen_range(CTX..LINES - CTX - 1);
    let start = p - CTX;
    Case {
        old_lines: original[start..start + 2 * CTX + 1].to_vec(),
        original,
        stated: start,
        truth: start,
    }
}

/// Render the file text after drift. Returns lines including their terminators.
pub fn drift_file(case: &Case, drift: &str, rng: &mut Pcg64Mcg) -> Vec<String> {
    let (crlf, tws, tabs) = match drift {
        "crlf_drift" => (true, false, false),
        "trailing_ws" => (false, true, false),
        "tab_expansion" => (false, false, true),
        "combined" => (true, true, true),
        _ => (false, false, false),
    };
    case.original
        .iter()
        .map(|l| {
            let mut s = if tabs { l.replace('\t', "    ") } else { l.clone() };
            if tws && rng.gen_bool(0.5) {
                s.push_str("  ");
            }
            s.push_str(if crlf { "\r\n" } else { "\n" });
            s
        })
        .collect()
}

pub fn normalise(line: &str) -> String {
    line.trim_end_matches(['\r', '\n']).trim_end().replace('\t', "    ")
}

/// Apply by searching outward from the stated start; returns the matched start.
pub fn find_hunk(file: &[String], old: &[String], stated: usize, tolerant: bool) -> Option<usize> {
    let key = |l: &str| if tolerant { normalise(l) } else { l.trim_end_matches('\n').to_string() };
    let old_k: Vec<String> = old.iter().map(|l| key(l)).collect();
    let file_k: Vec<String> = file.iter().map(|l| key(l)).collect();
    if file_k.len() < old_k.len() {
        return None;
    }
    let max = file_k.len() - old_k.len();
    let mut best: Option<usize> = None;
    for s in 0..=max {
        if file_k[s..s + old_k.len()] == old_k[..] {
            let better = match best {
                None => true,
                Some(b) => s.abs_diff(stated) < b.abs_diff(stated),
            };
            if better {
                best = Some(s);
            }
        }
    }
    best
}

pub fn classify(found: Option<usize>, truth: usize) -> Outcome {
    match found {
        None => Outcome::Failed,
        Some(s) if s == truth => Outcome::Correct,
        Some(_) => Outcome::Misplaced,
    }
}

/// Per drift: counts [correct, failed, misplaced] for (strict, tolerant).
pub fn simulate(seed: u64, files: usize) -> Vec<([usize; 3], [usize; 3])> {
    let mut out = vec![([0usize; 3], [0usize; 3]); DRIFTS.len()];
    for f in 0..files {
        let case = make_case(seed, f as u64);
        for (di, d) in DRIFTS.iter().enumerate() {
            let mut rng = Pcg64Mcg::seed_from_u64(seed ^ ((f as u64) << 8) ^ di as u64);
            let file = drift_file(&case, d, &mut rng);
            for (tolerant, slot) in [(false, 0usize), (true, 1)] {
                let o = classify(find_hunk(&file, &case.old_lines, case.stated, tolerant), case.truth);
                let idx = match o {
                    Outcome::Correct => 0,
                    Outcome::Failed => 1,
                    Outcome::Misplaced => 2,
                };
                if slot == 0 {
                    out[di].0[idx] += 1;
                } else {
                    out[di].1[idx] += 1;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(simulate(7, 20), simulate(7, 20));
    }

    #[test]
    fn no_drift_both_correct() {
        let c = simulate(7, 40);
        assert_eq!(c[0].0, [40, 0, 0]);
        assert_eq!(c[0].1, [40, 0, 0]);
    }

    #[test]
    fn crlf_strict_fails_tolerant_correct() {
        let c = simulate(8, 40);
        assert_eq!(c[1].0, [0, 40, 0]);
        assert_eq!(c[1].1, [40, 0, 0]);
    }

    #[test]
    fn tab_expansion_strict_fails() {
        let c = simulate(9, 40);
        assert_eq!(c[3].0[0], 0);
        assert_eq!(c[3].1[2], 0);
    }

    #[test]
    fn normalise_collapses_drift() {
        assert_eq!(normalise("\tx;  \r\n"), "    x;");
    }
}
