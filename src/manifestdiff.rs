//! SIMULATED manifest comparability audit: field-wise diff of two RunManifests
//! against a name-only comparator and an always-flag degenerate comparator.

use crate::{RunManifest, Sampling, Target};
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

pub const FIELDS: [&str; 4] = ["test_map_sha", "chat_template_sha", "sampling", "k"];

fn hex(rng: &mut Pcg64Mcg) -> String {
    (0..64).map(|_| char::from_digit(rng.gen_range(0..16), 16).unwrap()).collect()
}

pub fn random_manifest(rng: &mut Pcg64Mcg) -> RunManifest {
    RunManifest {
        benchmark: "humaneval".into(),
        target: Target { id: format!("model-{}", rng.gen_range(0..1000)), revision: hex(rng)[..12].into() },
        chat_template_sha256_hex: hex(rng),
        sampling: Sampling {
            temperature: rng.gen_range(0..=10) as f64 / 10.0,
            top_p: 0.95,
            top_k: 40,
            max_tokens: 512,
            seed: rng.gen(),
        },
        test_map_sha256_hex: hex(rng),
        k: rng.gen_range(1..=20),
    }
}

/// Names of pinned fields on which the two manifests differ.
pub fn manifest_diff(a: &RunManifest, b: &RunManifest) -> Vec<&'static str> {
    let mut d = Vec::new();
    if a.benchmark != b.benchmark {
        d.push("benchmark");
    }
    if a.target != b.target {
        d.push("target");
    }
    if a.test_map_sha256_hex != b.test_map_sha256_hex {
        d.push("test_map_sha");
    }
    if a.chat_template_sha256_hex != b.chat_template_sha256_hex {
        d.push("chat_template_sha");
    }
    if a.sampling != b.sampling {
        d.push("sampling");
    }
    if a.k != b.k {
        d.push("k");
    }
    d
}

pub fn mutate(m: &RunManifest, field: &str, rng: &mut Pcg64Mcg) -> RunManifest {
    let mut o = m.clone();
    match field {
        "test_map_sha" => o.test_map_sha256_hex = hex(rng),
        "chat_template_sha" => o.chat_template_sha256_hex = hex(rng),
        "sampling" => o.sampling.temperature += 0.05,
        "k" => o.k += 1,
        _ => {}
    }
    o
}

/// Returns per field (manifest_diff, name_only) flag counts out of `pairs`, then
/// (diff, name_only, always) false-flag counts on identical pairs.
pub fn simulate(seed: u64, pairs: usize) -> (Vec<(usize, usize)>, (usize, usize, usize)) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut det = Vec::new();
    for f in FIELDS {
        let (mut d, mut n) = (0, 0);
        for _ in 0..pairs {
            let a = random_manifest(&mut rng);
            let b = mutate(&a, f, &mut rng);
            d += (!manifest_diff(&a, &b).is_empty()) as usize;
            n += (a.benchmark != b.benchmark) as usize;
        }
        det.push((d, n));
    }
    let (mut d, mut n) = (0, 0);
    for _ in 0..pairs {
        let a = random_manifest(&mut rng);
        let b = a.clone();
        d += (!manifest_diff(&a, &b).is_empty()) as usize;
        n += (a.benchmark != b.benchmark) as usize;
    }
    (det, (d, n, pairs))
}
