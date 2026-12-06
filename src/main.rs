//! codepatchreplay CLI.
//!
//! `score` — compute pass@k over a generations JSONL, 95% bootstrap CI.
//! `audit` — build a full ReplicationReport against a paper claim.
//!   Exit 0 Scored, 1 TasksBelowMinimum / TemplateDrift.

use clap::{Parser, Subcommand};
use codepatchreplay::{
    build_report, pass_at_k_bootstrap_ci, per_task_pass_at_k, GeneratedPatch, ReportVerdict,
    RunManifest,
};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "codepatchreplay",
    version,
    about = "Pre-registered code-generation reproducibility"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Compute pass@k mean + 95% bootstrap CI over a generations JSONL.
    Score {
        generations: PathBuf,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Build a full ReplicationReport.
    Audit {
        #[arg(long)]
        paper_id: String,
        #[arg(long)]
        paper_claim: f64,
        #[arg(long)]
        paper_chat_template_sha256_hex: String,
        #[arg(long)]
        manifest: PathBuf,
        #[arg(long)]
        generations: PathBuf,
        /// Optional path to a reference-patches JSONL (`{"patch_text": ...}`).
        #[arg(long)]
        reference_patches: Option<PathBuf>,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// SIMULATED weak-oracle audit: false-accept share of passing patches.
    OracleAudit {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        tasks: usize,
        #[arg(long, default_value_t = 0.4)]
        p_correct: f64,
        #[arg(long, default_value_t = 0.9)]
        kill_prob: f64,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED manifest comparability: field-wise diff vs name-only vs always-flag.
    ManifestDiff {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        pairs: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED targeted versus random audit of oracle-passing patches.
    TargetedAudit {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        tasks: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED audit sample size: Wilson half-width and coverage per n.
    AuditSize {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        trials: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED verdict flips across n reruns with a bootstrap interval per n.
    VerdictFlip {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 20000)]
        patches: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED k-rerun majority: wrong-verdict share across a k by flip-rate grid.
    MajorityK {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 20000)]
        tasks: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED k-rerun majority with correlated flips: wrong-verdict share across a correlation by k grid.
    MajorityCorr {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 20000)]
        tasks: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED flaky test oracle: accept rules versus false-reject and false-accept.
    FlakyOracle {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 2000)]
        patches: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED judges: order-swap consistency versus accuracy.
    JudgeConsistencySim {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        trials: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED judge with zero self-preference: naive own-pick test versus both-wrong-pairs control.
    JudgeControlSim {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        trials: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED paired minimum detectable pass-rate gap versus outcome correlation.
    PairedMdeSim {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 164)]
        tasks: usize,
        #[arg(long, default_value_t = 1000)]
        trials: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED best-of-n inflation of pass@n under a weak test oracle.
    Bestofn {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        tasks: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED delete-versus-guard patch audit of a test oracle.
    Guardbench {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        tasks: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED two-agent pass@1 rank reversal versus test-suite kill strength.
    RankSweep {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        tasks: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED hunk-edit audit of the patch-identity matcher.
    Hunkbench {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        patches: usize,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED whitespace-drift audit of unified-diff application.
    Patchdrift {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        files: usize,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED strict unified-diff vs search-replace apply success under drift.
    Editformat {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        files: usize,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// SIMULATED extra-test rung: share of originally passing patches it rejects.
    OracleLadder {
        /// Comma-separated seeds.
        #[arg(long, value_delimiter = ',', default_value = "7")]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 200)]
        tasks: usize,
        #[arg(long, default_value_t = 0.4)]
        p_correct: f64,
        #[arg(long, default_value_t = 0.9)]
        orig_kill: f64,
        #[arg(long, default_value_t = 0.5)]
        extra_kill: f64,
        #[arg(long, default_value_t = 0.9)]
        corr_survive: f64,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Print the version banner and exit.
    Version,
}

fn read_jsonl<T: serde::de::DeserializeOwned>(p: &PathBuf) -> anyhow::Result<Vec<T>> {
    let text = std::fs::read_to_string(p)?;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        out.push(serde_json::from_str(t).map_err(|e| anyhow::anyhow!("line {}: {e}", i + 1))?);
    }
    Ok(out)
}

#[derive(serde::Deserialize)]
struct RefRow {
    patch_text: String,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::Score {
            generations,
            boot,
            seed,
        } => {
            let gens: Vec<GeneratedPatch> = read_jsonl(&generations)?;
            let scores = per_task_pass_at_k(&gens);
            if scores.is_empty() {
                anyhow::bail!("no tasks in generations file");
            }
            let (mean, lo, hi) = pass_at_k_bootstrap_ci(&scores, boot, seed);
            println!("pass@k      = {mean:.4}");
            println!("95% CI      = [{lo:.4}, {hi:.4}]  (boot={boot}, seed={seed}, n_tasks={})", scores.len());
        }
        Cmd::Audit {
            paper_id,
            paper_claim,
            paper_chat_template_sha256_hex,
            manifest,
            generations,
            reference_patches,
            boot,
            seed,
        } => {
            let manifest: RunManifest =
                serde_json::from_str(&std::fs::read_to_string(&manifest)?)?;
            let gens: Vec<GeneratedPatch> = read_jsonl(&generations)?;
            let refs: Vec<String> = match reference_patches {
                None => Vec::new(),
                Some(p) => {
                    let rows: Vec<RefRow> = read_jsonl(&p)?;
                    rows.into_iter().map(|r| r.patch_text).collect()
                }
            };
            let r = build_report(
                &paper_id,
                paper_claim,
                &paper_chat_template_sha256_hex,
                manifest,
                &gens,
                &refs,
                boot,
                seed,
            );
            println!("{}", serde_json::to_string_pretty(&r)?);
            match r.verdict {
                ReportVerdict::Scored(_) => {}
                _ => std::process::exit(1),
            }
        }
        Cmd::OracleAudit {
            seeds,
            tasks,
            p_correct,
            kill_prob,
            boot,
            out,
        } => {
            use codepatchreplay::oracle::{cell, mean_ci};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let sweep = |kp: f64| -> Vec<_> { seeds.iter().map(|&s| cell(s, tasks, p_correct, kp)).collect() };
            let summ = |v: &[f64]| {
                let (m, lo, hi) = mean_ci(v, boot, 42);
                serde_json::json!({"mean": m, "ci95_lo": lo, "ci95_hi": hi})
            };
            let main_cells = sweep(kill_prob);
            let col = |f: fn(&codepatchreplay::oracle::OracleCell) -> f64| -> Vec<f64> {
                main_cells.iter().map(f).collect()
            };
            let always: Vec<_> = seeds.iter().map(|&s| cell(s, tasks, 0.0, 0.0)).collect();
            let mut by_kill = Vec::new();
            for kp in [0.0, 0.5, 0.9, 0.99, 1.0] {
                let c = sweep(kp);
                let n = c.len() as f64;
                by_kill.push(serde_json::json!({
                    "kill_prob": kp,
                    "pass_at_1": c.iter().map(|x| x.pass_at_1).sum::<f64>() / n,
                    "false_accept_share": c.iter().map(|x| x.false_accept_share).sum::<f64>() / n,
                }));
            }
            let res = serde_json::json!({
                "simulated": true,
                "config": {"tasks": tasks, "p_correct": p_correct, "kill_prob": kill_prob, "seeds": seeds, "boot": boot},
                "pass_at_1": summ(&col(|c| c.pass_at_1)),
                "true_pass_at_1": summ(&col(|c| c.true_pass_at_1)),
                "false_accept_share": summ(&col(|c| c.false_accept_share)),
                "inflation": summ(&col(|c| c.inflation)),
                "always_pass_row": {
                    "kill_prob": 0.0,
                    "pass_at_1": summ(&always.iter().map(|c| c.pass_at_1).collect::<Vec<_>>()),
                    "false_accept_share": summ(&always.iter().map(|c| c.false_accept_share).collect::<Vec<_>>()),
                },
                "by_kill_prob": by_kill,
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "https://arxiv.org/pdf/2503.15223", "license": "arXiv; figures cited only, simulation uses no external data"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::Hunkbench { seeds, patches, boot, out } => {
            use codepatchreplay::hunkbench::{simulate, EDITS};
            use codepatchreplay::oracle::mean_ci;
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let per_seed: Vec<_> = seeds.iter().map(|&s| simulate(s, patches)).collect();
            let summ = |v: &[f64]| {
                let (m, lo, hi) = mean_ci(v, boot, 42);
                serde_json::json!({"mean": m, "ci95_lo": lo, "ci95_hi": hi})
            };
            let (mut canon, mut set) = (serde_json::Map::new(), serde_json::Map::new());
            for (i, e) in EDITS.iter().enumerate() {
                let share = |sel: fn(&(usize, usize)) -> usize| -> Vec<f64> {
                    per_seed.iter().map(|c| sel(&c[i]) as f64 / patches as f64).collect()
                };
                canon.insert(e.to_string(), summ(&share(|c| c.0)));
                set.insert(e.to_string(), summ(&share(|c| c.1)));
            }
            let res = serde_json::json!({
                "simulated": true,
                "config": {"patches": patches, "seeds": seeds, "boot": boot, "hunks_per_patch": [3, 6]},
                "identity_share_by_edit": canon,
                "hunk_set_identity_share_by_edit": set,
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded generator in-repo", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::Patchdrift { seeds, files, boot, out } => {
            use codepatchreplay::oracle::mean_ci;
            use codepatchreplay::patchdrift::{simulate, DRIFTS};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let per_seed: Vec<_> = seeds.iter().map(|&s| simulate(s, files)).collect();
            let mut outcomes = serde_json::Map::new();
            for (i, d) in DRIFTS.iter().enumerate() {
                let rate = |tol: bool, k: usize| -> Vec<f64> {
                    per_seed
                        .iter()
                        .map(|c| (if tol { c[i].1[k] } else { c[i].0[k] }) as f64 / files as f64)
                        .collect()
                };
                let mean = |v: &[f64]| mean_ci(v, boot, 42);
                let (tm, tlo, thi) = mean(&rate(true, 2));
                let (tf, _, _) = mean(&rate(true, 1));
                let (sm, _, _) = mean(&rate(false, 2));
                let (sf, sflo, sfhi) = mean(&rate(false, 1));
                outcomes.insert(
                    d.to_string(),
                    serde_json::json!({
                        "misplaced_rate": tm,
                        "misplaced_rate_ci95_lo": tlo,
                        "misplaced_rate_ci95_hi": thi,
                        "failure_rate": tf,
                        "strict_misplaced_rate": sm,
                        "strict_failure_rate": sf,
                        "strict_failure_rate_ci95_lo": sflo,
                        "strict_failure_rate_ci95_hi": sfhi,
                    }),
                );
            }
            let res = serde_json::json!({
                "simulated": true,
                "config": {"files": files, "seeds": seeds, "boot": boot, "applier_for_top_level_rates": "tolerant"},
                "apply_outcomes": outcomes,
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::Editformat { seeds, files, boot, out } => {
            use codepatchreplay::editformat::{simulate, DRIFTS};
            use codepatchreplay::oracle::mean_ci;
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let per_seed: Vec<_> = seeds.iter().map(|&s| simulate(s, files)).collect();
            let mut success = serde_json::Map::new();
            for (i, d) in DRIFTS.iter().enumerate() {
                let rate = |sr: bool| -> Vec<f64> {
                    per_seed.iter().map(|c| (if sr { c[i].1 } else { c[i].0 }) as f64 / files as f64).collect()
                };
                let diff: Vec<f64> = rate(true).iter().zip(rate(false)).map(|(a, b)| a - b).collect();
                let (um, ulo, uhi) = mean_ci(&rate(false), boot, 42);
                let (sm, slo, shi) = mean_ci(&rate(true), boot, 42);
                let (dm, dlo, dhi) = mean_ci(&diff, boot, 42);
                success.insert(
                    d.to_string(),
                    serde_json::json!({
                        "unified_diff": um,
                        "unified_diff_ci95_lo": ulo,
                        "unified_diff_ci95_hi": uhi,
                        "search_replace": sm,
                        "search_replace_ci95_lo": slo,
                        "search_replace_ci95_hi": shi,
                        "search_replace_minus_unified_diff": dm,
                        "search_replace_minus_unified_diff_ci95_lo": dlo,
                        "search_replace_minus_unified_diff_ci95_hi": dhi,
                    }),
                );
            }
            let res = serde_json::json!({
                "simulated": true,
                "config": {"files": files, "seeds": seeds, "boot": boot, "appliers": "strict"},
                "apply_success": success,
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::OracleLadder { seeds, tasks, p_correct, orig_kill, extra_kill, corr_survive, boot, out } => {
            use codepatchreplay::oracle::{ladder_counts, mean_ci};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let per_seed: Vec<_> = seeds
                .iter()
                .map(|&s| ladder_counts(s, tasks, p_correct, orig_kill, extra_kill, corr_survive))
                .collect();
            let share = |sel: fn(&(usize, usize, usize)) -> usize| -> Vec<f64> {
                per_seed
                    .iter()
                    .map(|c| if c.0 == 0 { 0.0 } else { sel(c) as f64 / c.0 as f64 })
                    .collect()
            };
            let summ = |v: &[f64]| {
                let (m, lo, hi) = mean_ci(v, boot, 42);
                serde_json::json!({"mean": m, "ci95_lo": lo, "ci95_hi": hi})
            };
            let res = serde_json::json!({
                "simulated": true,
                "config": {"tasks": tasks, "seeds": seeds, "boot": boot, "p_correct": p_correct,
                           "orig_kill": orig_kill, "extra_kill": extra_kill, "corr_survive": corr_survive},
                "rejected_share_independent": summ(&share(|c| c.1)),
                "rejected_share_correlated": summ(&share(|c| c.2)),
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::RankSweep { seeds, tasks, out } => {
            use codepatchreplay::oracle::rank_counts;
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let (pa, pb) = (0.45, 0.40);
            let mut share = serde_json::Map::new();
            let mut gap = serde_json::Map::new();
            for (key, q) in [("kill_0", 0.0), ("kill_0_5", 0.5), ("kill_0_9", 0.9)] {
                let runs: Vec<_> = seeds.iter().map(|&s| rank_counts(s, tasks, pa, q, pb, q / 2.0)).collect();
                let n = runs.len() as f64;
                let flips = runs.iter().filter(|r| r.1 > r.0).count() as f64;
                let mean_gap = runs.iter().map(|r| (r.1 as f64 - r.0 as f64) / tasks as f64).sum::<f64>() / n;
                share.insert(key.into(), (flips / n).into());
                gap.insert(key.into(), mean_gap.into());
            }
            let res = serde_json::json!({
                "simulated": true,
                "config": {"tasks": tasks, "seeds": seeds, "p_correct_a": pa, "p_correct_b": pb,
                           "kill_b_is_half_of_kill_a": true},
                "rank_flip_share": share,
                "mean_pass_at_1_gap_b_minus_a": gap,
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::ManifestDiff { seeds, pairs, out } => {
            use codepatchreplay::manifestdiff::{simulate, FIELDS};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let runs: Vec<_> = seeds.iter().map(|&s| simulate(s, pairs)).collect();
            let total = (runs.len() * pairs) as f64;
            let mut detection = serde_json::Map::new();
            for (i, f) in FIELDS.iter().enumerate() {
                let d: usize = runs.iter().map(|r| r.0[i].0).sum();
                let n: usize = runs.iter().map(|r| r.0[i].1).sum();
                detection.insert(
                    (*f).into(),
                    serde_json::json!({
                        "manifest_diff": d as f64 / total,
                        "name_only": n as f64 / total,
                        "always_flag": 1.0,
                    }),
                );
            }
            let fd: usize = runs.iter().map(|r| r.1 .0).sum();
            let fnm: usize = runs.iter().map(|r| r.1 .1).sum();
            let fa: usize = runs.iter().map(|r| r.1 .2).sum();
            let res = serde_json::json!({
                "simulated": true,
                "config": {"pairs": pairs, "seeds": seeds},
                "detection_share": detection,
                "false_flag_share_identical": {
                    "manifest_diff": fd as f64 / total,
                    "name_only": fnm as f64 / total,
                    "always_flag": fa as f64 / total,
                },
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::TargetedAudit { seeds, tasks, out } => {
            use codepatchreplay::targeted_audit::{analytic_random, simulate, BUDGET, CORRECT_PROB, KILL_PROB, MUS};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let ns = seeds.len() as f64;
            let mut random_mean = vec![];
            let mut targeted_mean = vec![];
            let mut gap = vec![];
            for &mu in MUS.iter() {
                let runs: Vec<(f64, f64)> = seeds.iter().map(|&s| simulate(s, tasks, mu)).collect();
                let r = runs.iter().map(|x| x.0).sum::<f64>() / ns;
                let t = runs.iter().map(|x| x.1).sum::<f64>() / ns;
                random_mean.push(r);
                targeted_mean.push(t);
                gap.push(r - t);
            }
            let at1 = MUS.iter().position(|&m| m == 1.0).unwrap();
            let res = serde_json::json!({
                "simulated": true,
                "config": {"patches_per_seed": tasks, "seeds": seeds, "mu_values": MUS, "correct_prob": CORRECT_PROB, "kill_prob": KILL_PROB, "audit_budget": BUDGET},
                "summary": {
                    "residual_random_by_mu": random_mean,
                    "residual_targeted_by_mu": targeted_mean,
                    "gap_by_mu": gap,
                    "gap_at_mu_0_0": gap[0],
                    "gap_at_mu_1_0": gap[at1],
                    "analytic_residual_random": analytic_random(),
                },
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::AuditSize { seeds, trials, out } => {
            use codepatchreplay::auditsize::{simulate, true_share, CORRECT_PROB, KILL_PROB, NS};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let mut hw_by_n = vec![];
            let mut cov_by_n = vec![];
            for &n in NS.iter() {
                let runs: Vec<(f64, usize)> = seeds.iter().map(|&s| simulate(s, n, trials)).collect();
                hw_by_n.push(runs.iter().map(|r| r.0).sum::<f64>() / seeds.len() as f64);
                cov_by_n.push(runs.iter().map(|r| r.1).sum::<usize>() as f64 / (trials * seeds.len()) as f64);
            }
            let min_n = NS.iter().zip(hw_by_n.iter()).find(|(_, &h)| h <= 0.05).map(|(&n, _)| n);
            let res = serde_json::json!({
                "simulated": true,
                "config": {"trials_per_seed": trials, "seeds": seeds, "n_grid": NS, "correct_prob": CORRECT_PROB, "kill_prob": KILL_PROB},
                "summary": {
                    "true_false_accept_share": true_share(),
                    "halfwidth_by_n": hw_by_n,
                    "coverage_by_n": cov_by_n,
                    "min_n_halfwidth_le_0_05": min_n,
                },
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::PairedMdeSim { seeds, tasks, trials, out } => {
            use codepatchreplay::pairedmde::{gap_grid, mde, power, BASE, BOOT, RHOS, TARGET_POWER};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let gaps = gap_grid();
            let mut by_rho = serde_json::Map::new();
            let mut summary = serde_json::Map::new();
            for &rho in &RHOS {
                let powers: Vec<f64> = gaps
                    .iter()
                    .map(|&g| seeds.iter().map(|&s| power(s, tasks, trials, g, rho)).sum::<f64>() / seeds.len() as f64)
                    .collect();
                let m = mde(&gaps, &powers);
                let key = format!("{}", rho).replace('.', "_");
                summary.insert(format!("mde_at_rho_{}", key), serde_json::json!(m));
                by_rho.insert(key, serde_json::json!({
                    "rho": rho, "mde": m,
                    "power_by_gap": gaps.iter().zip(&powers).map(|(g, p)| serde_json::json!({"gap": g, "power": p})).collect::<Vec<_>>(),
                }));
            }
            let res = serde_json::json!({
                "simulated": true,
                "config": {"tasks": tasks, "trials_per_seed": trials, "seeds": seeds, "base_pass_rate": BASE, "alpha": 0.05, "bootstrap_resamples": BOOT, "target_power": TARGET_POWER},
                "by_rho": by_rho,
                "summary": summary,
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::VerdictFlip { seeds, patches, out } => {
            use codepatchreplay::verdictflip::{analytic, bootstrap_ci, share, simulate, FLAKY_P, FLAKY_SHARE, NS};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let runs: Vec<_> = seeds.iter().map(|&s| simulate(s, patches)).collect();
            let ns = seeds.len() as f64;
            let mut vf = serde_json::Map::new();
            for (i, &n) in NS.iter().enumerate() {
                let est = runs.iter().map(|r| share(&r[i].0)).sum::<f64>() / ns;
                let ctrl = runs.iter().map(|r| share(&r[i].1)).sum::<f64>() / ns;
                let pooled: Vec<bool> = runs.iter().flat_map(|r| r[i].0.iter().copied()).collect();
                let (lo, hi) = bootstrap_ci(&pooled, 1000 + n as u64);
                vf.insert(format!("share_at_{}_reruns", n), serde_json::json!({
                    "estimate": est, "ci95_low": lo, "ci95_high": hi,
                    "analytic": analytic(n), "always_pass_share": ctrl,
                }));
            }
            let res = serde_json::json!({
                "simulated": true,
                "config": {"patches_per_seed": patches, "seeds": seeds, "flaky_share": FLAKY_SHARE, "flaky_pass_prob": FLAKY_P, "reruns_grid": NS},
                "verdict_flip": vf,
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::MajorityK { seeds, tasks, out } => {
            use codepatchreplay::majorityk::{analytic, cells, simulate, FLIPS, KS};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let runs: Vec<_> = seeds.iter().map(|&s| simulate(s, tasks)).collect();
            let ns = seeds.len() as f64;
            let rows: Vec<_> = cells()
                .iter()
                .enumerate()
                .map(|(i, &(flip, k))| {
                    let share = runs.iter().map(|r| r[i]).sum::<f64>() / ns;
                    serde_json::json!({
                        "flip_rate": flip, "k": k,
                        "wrong_verdict_share": share,
                        "analytic_wrong_verdict_share": analytic(flip, k),
                    })
                })
                .collect();
            let res = serde_json::json!({
                "simulated": true,
                "config": {"tasks_per_seed": tasks, "seeds": seeds, "flip_grid": FLIPS, "k_grid": KS},
                "rows": rows,
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::MajorityCorr { seeds, tasks, out } => {
            use codepatchreplay::majoritycorr::{analytic, cells, simulate, FLIP, KS, RHOS};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let runs: Vec<_> = seeds.iter().map(|&s| simulate(s, tasks)).collect();
            let ns = seeds.len() as f64;
            let rows: Vec<_> = cells()
                .iter()
                .enumerate()
                .map(|(i, &(rho, k))| {
                    let share = runs.iter().map(|r| r[i]).sum::<f64>() / ns;
                    serde_json::json!({
                        "correlation": rho, "k": k,
                        "wrong_verdict_share": share,
                        "analytic_wrong_verdict_share": analytic(rho, k),
                    })
                })
                .collect();
            let res = serde_json::json!({
                "simulated": true,
                "config": {"tasks_per_seed": tasks, "seeds": seeds, "flip_rate": FLIP, "correlation_grid": RHOS, "k_grid": KS},
                "rows": rows,
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::FlakyOracle { seeds, patches, out } => {
            use codepatchreplay::flakyoracle::{analytic, simulate, CORRECT_PROB, FLIP_PROB, KILL_PROB, R, RULES};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let runs: Vec<_> = seeds.iter().map(|&s| simulate(s, patches)).collect();
            let ns = seeds.len() as f64;
            let mut rules = serde_json::Map::new();
            for (i, r) in RULES.iter().enumerate() {
                let fr = runs.iter().map(|x| x[i].0).sum::<f64>() / ns;
                let fa = runs.iter().map(|x| x[i].1).sum::<f64>() / ns;
                let (afr, afa) = analytic(r);
                rules.insert(r.to_string(), serde_json::json!({
                    "false_reject_rate": fr, "false_accept_rate": fa,
                    "analytic_false_reject_rate": afr, "analytic_false_accept_rate": afa,
                }));
            }
            let res = serde_json::json!({
                "simulated": true,
                "config": {"patches_per_seed": patches, "seeds": seeds, "correct_prob": CORRECT_PROB, "kill_prob": KILL_PROB, "flip_prob": FLIP_PROB, "reruns": R},
                "rules": rules,
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::JudgeConsistencySim { seeds, trials, out } => {
            use codepatchreplay::judgeconsistency::{analytic_signal_consistency, simulate, PAIRS, SIGNAL_ACC};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let runs: Vec<_> = seeds.iter().map(|&s| simulate(s, trials)).collect();
            let ns = seeds.len() as f64;
            let m = |j: usize, f: fn(&codepatchreplay::judgeconsistency::Row) -> f64| runs.iter().map(|r| f(&r[j])).sum::<f64>() / ns;
            let per_seed: Vec<Vec<[f64; 2]>> = runs.iter().map(|r| r.iter().map(|x| [x.consistency, x.accuracy]).collect()).collect();
            let res = serde_json::json!({
                "simulated": true,
                "config": {"trials_per_seed": trials, "seeds": seeds, "pairs_per_trial": PAIRS, "signal_accuracy": SIGNAL_ACC},
                "per_seed": {"consistency_accuracy_by_judge_biased_signal_position": per_seed},
                "summary": {
                    "biased_judge_consistency": m(0, |r| r.consistency),
                    "biased_judge_accuracy": m(0, |r| r.accuracy),
                    "signal_judge_consistency": m(1, |r| r.consistency),
                    "signal_judge_accuracy": m(1, |r| r.accuracy),
                    "position_judge_consistency": m(2, |r| r.consistency),
                    "position_judge_accuracy": m(2, |r| r.accuracy),
                    "analytic_signal_consistency": analytic_signal_consistency(),
                },
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::JudgeControlSim { seeds, trials, out } => {
            use codepatchreplay::judgecontrol::{analytic_own_share, simulate, JUDGE_ACC, NS, OTHER_ACC, OWN_ACC};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let runs: Vec<_> = seeds.iter().map(|&s| simulate(s, trials)).collect();
            let ns = seeds.len() as f64;
            let mut summary = serde_json::Map::new();
            for (i, n) in NS.iter().enumerate() {
                let naive = runs.iter().map(|r| r[i].0).sum::<f64>() / ns;
                let ctrl = runs.iter().map(|r| r[i].1).sum::<f64>() / ns;
                summary.insert(format!("naive_false_flag_rate_n{n}"), serde_json::json!(naive));
                summary.insert(format!("control_false_flag_rate_n{n}"), serde_json::json!(ctrl));
            }
            summary.insert("analytic_own_pick_share".into(), serde_json::json!(analytic_own_share()));
            let res = serde_json::json!({
                "simulated": true,
                "config": {"trials_per_seed": trials, "seeds": seeds, "n_values": NS, "own_accuracy": OWN_ACC, "other_accuracy": OTHER_ACC, "judge_accuracy": JUDGE_ACC, "true_self_preference": 0.0, "alpha": 0.05},
                "per_seed": {"naive_and_control_by_n": runs},
                "summary": summary,
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::Bestofn { seeds, tasks, out } => {
            use codepatchreplay::bestofn::{analytic_inflation, simulate, CORRECT_PROB, KILL_PROB, NS};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let runs: Vec<_> = seeds.iter().map(|&s| simulate(s, tasks)).collect();
            let ns = seeds.len() as f64;
            let t = tasks as f64;
            let per_seed: Vec<Vec<f64>> = runs.iter().map(|r| r.iter().map(|&(a, b)| (b as f64 - a as f64) / t).collect()).collect();
            let mean: Vec<f64> = (0..NS.len()).map(|i| per_seed.iter().map(|p| p[i]).sum::<f64>() / ns).collect();
            let mut peak = 0;
            for i in 1..NS.len() {
                if mean[i] > mean[peak] {
                    peak = i;
                }
            }
            let mean_true: Vec<f64> = (0..NS.len()).map(|i| runs.iter().map(|r| r[i].0 as f64 / t).sum::<f64>() / ns).collect();
            let mean_oracle: Vec<f64> = (0..NS.len()).map(|i| runs.iter().map(|r| r[i].1 as f64 / t).sum::<f64>() / ns).collect();
            let res = serde_json::json!({
                "simulated": true,
                "config": {"tasks": tasks, "seeds": seeds, "n_values": NS, "correct_prob": CORRECT_PROB, "kill_prob": KILL_PROB},
                "per_seed": {"inflation_by_n": per_seed},
                "summary": {
                    "inflation_by_n": mean,
                    "true_pass_at_n": mean_true,
                    "oracle_pass_at_n": mean_oracle,
                    "analytic_inflation_by_n": NS.iter().map(|&n| analytic_inflation(n)).collect::<Vec<_>>(),
                    "peak_inflation_n": NS[peak],
                },
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::Guardbench { seeds, tasks, out } => {
            use codepatchreplay::guardbench::{simulate, GUARD_FAIL_PROB, GUARD_SHARE};
            let started = std::time::Instant::now();
            let started_at = chrono_free_now();
            let runs: Vec<_> = seeds.iter().map(|&s| simulate(s, tasks)).collect();
            let n = runs.len() as f64;
            let eq: Vec<f64> = runs.iter().map(|r| r.1 as f64 / r.0 as f64).collect();
            let sp: Vec<f64> = runs.iter().map(|r| r.2 as f64 / r.0 as f64).collect();
            let res = serde_json::json!({
                "simulated": true,
                "config": {"tasks": tasks, "seeds": seeds, "guard_share": GUARD_SHARE, "guard_fail_prob": GUARD_FAIL_PROB},
                "per_seed": {
                    "guard_pairs": runs.iter().map(|r| r.0).collect::<Vec<_>>(),
                    "oracle_equal_rank_rate": eq,
                    "hunk_check_separation_rate": sp,
                },
                "summary": {
                    "oracle_equal_rank_rate": eq.iter().sum::<f64>() / n,
                    "hunk_check_separation_rate": sp.iter().sum::<f64>() / n,
                },
                "provenance": {
                    "started_at": started_at,
                    "seeds": seeds,
                    "command": std::env::args().collect::<Vec<_>>().join(" "),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [{"url": "synthetic: seeded in-process generator", "license": "MIT"}],
                }
            });
            if let Some(d) = out.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(&out, serde_json::to_string_pretty(&res)? + "\n")?;
        }
        Cmd::Version => println!("codepatchreplay {}", env!("CARGO_PKG_VERSION")),
    }
    Ok(())
}

fn chrono_free_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}
