# codepatchreplay

**Pre-registered code-generation reproducibility.** Pin the target,
chat template, sampling, test-map SHA, and k; score pass@k with a
95% bootstrap CI; flag byte-identical patches against a reference
set as a training-data leak signal.

![status: initial scaffold](https://img.shields.io/badge/status-initial%20scaffold-lightgrey)
![language: Rust](https://img.shields.io/badge/language-Rust-blue)
![license: MIT](https://img.shields.io/badge/license-MIT-blue)

## Why

HumanEval has been patched twice. MBPP has two public test maps. SWE-bench's
scaffolding changes between releases. "pass@1 = 0.84" is routinely
compared across rows that pin none of this, and the comparison is
sometimes wrong by a factor of two. codepatchreplay is the manifest
layer plus the pass@k scorer, so the row that says "I replicated" has
a committed hash the paper's row either shares or doesn't.

The leak signal — fraction of generated patches byte-identical (modulo
whitespace) to a committed reference set — is here because a
code-gen row with high pass@k and high patch-identity is answering by
memorization, and that distinction belongs on the same report.

## What is in this scaffold

- `RunManifest { benchmark, target, chat_template_sha256_hex, sampling, test_map_sha256_hex, k }`
- `canonical_patch` / `patch_sha256_hex` — whitespace-normalized hash.
- `per_task_pass_at_k` — per-task pass@k scores (0 or 1), sorted by task_id for reproducible bootstraps.
- `pass_at_k_bootstrap_ci` — 95% percentile CI, Pcg64Mcg.
- `patch_identity_rate` — fraction of generations whose canonical SHA
  appears in a reference set.
- `build_report(...)` — full `ReplicationReport` with the pre-reg §6
  verdict (TemplateDrift / TasksBelowMinimum / Scored(ReplicationVerdict)).
- CLI: `score`, `audit`, `version`. `audit` exits 0 on `Scored`, 1 otherwise.

## oracle-audit (SIMULATED, iter 1058)

`codepatchreplay oracle-audit` simulates a weak test oracle: wrong patches
are mutants the tests kill with a set probability. With one seed (7), 200
tasks, correct-patch probability 0.4 and kill probability 0.9, the
false-accept share of passing patches is 0.14285714285714285 (inside the
pre-registered 0.10 to 0.16 range), and the always-pass row scores pass@1 of
1.0. With one seed the bootstrap interval over seeds is degenerate; use
more seeds for a real interval. Results: `results/1058-oracle-audit.json`.

## targeted-audit (SIMULATED, iter 1731)

`codepatchreplay targeted-audit` has a strong verifier label 0.1 of the
oracle-passing patches, chosen lowest selector score first or uniformly at
random, at correct-patch probability 0.4 and oracle kill probability 0.9, with
a Gaussian selector score shifted by mu for correct patches. With seeds 7, 8, 9
and 20000 patches per seed, random audit minus targeted audit in residual
false-accept share is 0.026619637409742727 at mu = 1.0
(`/summary/gap_at_mu_1_0`), above the pre-registered 0.010 to 0.025 range, and
-0.00047164143978005446 at mu = 0.0 (`/summary/gap_at_mu_0_0`). The gap grows
with mu (`/summary/gap_by_mu`). Results: `results/1731-targeted-audit.json`.

## flaky-oracle (SIMULATED, iter 1746)

`codepatchreplay flaky-oracle` grades correct patches with a test oracle that
fails each run with probability 0.15 on identical code, and incorrect patches
that pass each run with probability 0.1 (oracle kill probability 0.9), at
correct-patch probability 0.4. With seeds 7, 8, 9 and 20000 patches per seed,
accepting by majority of 3 reruns gives a false-reject rate of
0.06189250482191366 (`/rules/majority_r3/false_reject_rate`) versus
0.15124118557509572 for a single run (`/rules/single/false_reject_rate`), at a
false-accept rate of 0.028171573529019566 versus 0.10069391044889929. Pass-all-3
raises false-reject to 0.39002618966211494. Results: `results/1746-flaky-oracle.json`.

## audit-size (SIMULATED, iter 1741)

`codepatchreplay audit-size` draws audits of n oracle-passing patches from a
population with a known false-accept share (correct-patch probability 0.4,
oracle kill probability 0.9) and reports the 95% Wilson half-width and
coverage per n. With seeds 7, 8, 9 and 2000 trials per seed, the smallest grid
n with mean half-width at most 0.05 is 200 (`/summary/min_n_halfwidth_le_0_05`),
at a mean half-width of 0.04649058989488016 versus 0.053645299958532906 at
n = 150 (`/summary/halfwidth_by_n`). Results: `results/1741-audit-size.json`.

## bestofn (SIMULATED, iter 1721)

`codepatchreplay bestofn` draws n attempts per task (n = 1, 2, 4, 8, 16) at
correct-patch probability 0.4 and oracle kill probability 0.9, and reports
oracle pass@n minus true pass@n. With seeds 7, 8, 9 and 20000 tasks per seed,
the mean inflation peaks at n = 2 (`/summary/peak_inflation_n`), at
0.06816666666666667 versus 0.06093333333333333 at n = 1 and 0.0438 at n = 4
(`/summary/inflation_by_n`). Results: `results/1721-bestofn-large.json`.

## guardbench (SIMULATED, iter 1716)

`codepatchreplay guardbench` pairs a deletion patch with a guard-wrapped patch
that keeps the old lines, at guard share 0.3 and a 0.05 chance that the test
oracle fails the guard. With seeds 7, 8, 9 and 200 tasks per seed, the test
oracle scores the pair equal on 0.9727350427350427 of guard pairs
(`/summary/oracle_equal_rank_rate`), and a hunk-level deletion check separates
1.0 of them (`/summary/hunk_check_separation_rate`). Results:
`results/1716-guardbench.json`.

## hunkbench (SIMULATED, iter 1345)

`codepatchreplay hunkbench` applies labelled edits to seeded multi-hunk
patches (3 to 6 hunks, all distinct). With seeds 7, 8, 9 and 200 patches per
seed, the canonical hash flags 0.0 of hunk-reordered patches as identical
(`/identity_share_by_edit/hunk_reorder/mean`), while an order-insensitive
hunk-set hash flags 1.0 of them. Results: `results/1345-hunkbench.json`.

## patchdrift (SIMULATED, iter 1352)

`codepatchreplay patchdrift` applies a seeded one-hunk diff to synthetic files
drifted by CRLF line endings, trailing whitespace, tab expansion or all three,
with a strict and a whitespace-tolerant applier. With seeds 7, 8, 9 and 200
files per seed, the tolerant applier misplaces 0.0 of CRLF-drifted diffs
(`/apply_outcomes/crlf_drift/misplaced_rate`) and the strict applier fails on
1.0 of them (`/apply_outcomes/crlf_drift/strict_failure_rate`). Results:
`results/1352-patchdrift.json`.

## editformat (SIMULATED, iter 1357)

`codepatchreplay editformat` compares a strict unified-diff applier (trusts the
stated start line) with a strict exact-block search-replace applier. With seeds
7, 8, 9 and 200 files per seed, when 1 to 5 lines are inserted above the edit
site, search-replace succeeds on 1.0 of files and unified diff on 0.0
(`/apply_success/line_offset/search_replace_minus_unified_diff` = 1.0); under
CRLF drift the difference is 0.0. Results: `results/1357-editformat.json`.

## oracle-ladder (SIMULATED, iter 1568)

`codepatchreplay oracle-ladder` replays seeded patch sets through an original
test rung and an extra test rung. With seeds 7, 8, 9, 200 tasks per seed,
correct-patch probability 0.4, original-rung kill probability 0.9 and
extra-rung kill probability 0.5, the extra rung with independent kill draws
rejects 0.1036758848298623 of originally passing patches
(`/rejected_share_independent/mean`), outside the pre-registered 0.04 to 0.09
range, so the hypothesis is refuted at these seeds (the analytic value is
about 0.065; three seeds of 200 tasks are noisy). The correlated model rejects
0.026288835780129735 (`/rejected_share_correlated/mean`), lower than the
independent share. Results: `results/1568-oracle-ladder.json`.

## What is openly deferred (§8)

- No live test runner. The scaffold reads a generations JSONL with
  pre-computed `passes_tests` bits.
- No live sampler. Pair with a separate driver (or
  `jailbreakreplay::http::sample_many` for OpenAI-schema targets).
- No semantic patch equivalence. The leak signal is byte-identity
  (modulo whitespace); near-copies don't surface today.

## Related

Part of the [bench](https://github.com/Intermountainh8ter?tab=repositories)
suite of pre-registered audit crates.

## License

MIT.

## rank-sweep (SIMULATED, iter 1666)

`codepatchreplay rank-sweep` compares two simulated agents: A with true-correct
probability 0.45 whose wrong patches are killed with probability q, and B with
0.40 whose wrong patches are killed with probability q/2. With seeds 7 to 26
and 200 tasks per seed, B's pass@1 exceeds A's in 1.0 of seeds at q = 0.9
(`/rank_flip_share/kill_0_9`) and in 0.0 of seeds at q = 0
(`/rank_flip_share/kill_0`). Results: `results/1666-ranksweep.json`.

## manifest-diff (SIMULATED, iter 1681)

`codepatchreplay manifest-diff` compares two `RunManifest` records field by
field. With seeds 7, 8, 9 and 200 pairs per seed, where exactly one pinned field
changes and the benchmark name does not, the manifest diff flags 1.0 of
test-map-only changes (`/detection_share/test_map_sha/manifest_diff`) and a
name-only comparator flags 0.0 (`/detection_share/test_map_sha/name_only`). On
identical pairs the diff false-flags 0.0 and the always-flag comparator 1.0
(`/false_flag_share_identical/manifest_diff`). Results:
`results/1681-manifestdiff.json`.

## paired-mde-sim (SIMULATED, iter 1764)

`codepatchreplay paired-mde-sim` draws paired per-task pass outcomes for two
models on 164 tasks at base pass rate 0.5, with outcome correlation rho, and
tests the gap with a two-sided paired bootstrap at alpha 0.05. With seeds 7, 8,
9 and 1000 trials per seed, the smallest grid gap with power at least 0.80 is
0.15 at rho = 0.1 (`/summary/mde_at_rho_0_1`, inside the pre-registered 0.12 to
0.17 range), 0.13 at rho = 0.3 (`/summary/mde_at_rho_0_3`) and 0.12 at rho = 0.5
(`/summary/mde_at_rho_0_5`), a fall of 0.03 from rho = 0.1 to 0.5. Results:
`results/1764-paired-mde-sim.json`.

## judge-control-sim (SIMULATED, iter 1767)

`codepatchreplay judge-control-sim` simulates a judge with zero self-preference
that picks the correct response with probability 0.9 when exactly one of two
is correct and picks at random otherwise, comparing an own model of accuracy
0.6 with another of accuracy 0.5. With seeds 7, 8, 9 and 2000 trials per seed,
a two-sided z test of own-pick share against 0.5 flags self-preference in
0.7223333333333333 of trials at n = 1000 (`/summary/naive_false_flag_rate_n1000`),
inside the pre-registered 0.5 to 0.9 range, while the test restricted to
both-wrong pairs flags 0.04650000000000001 of trials
(`/summary/control_false_flag_rate_n1000`). Results: `results/1767-judge-control-sim.json`.

## judge-consistency-sim (SIMULATED, iter 1769)

`codepatchreplay judge-consistency-sim` compares order-swap consistency and
accuracy for three simulated judges on 1000 pairs per trial: a deterministic
content-biased judge that picks the longer patch, a noisy judge that picks the
correct patch with probability 0.85 on each call, and a position-biased judge.
With seeds 7, 8, 9 and 2000 trials per seed, the content-biased judge has
consistency 1.0 (`/summary/biased_judge_consistency`) at accuracy
0.5001414999999999 (`/summary/biased_judge_accuracy`), while the noisy
true-signal judge has consistency 0.7451633333333333
(`/summary/signal_judge_consistency`, inside the pre-registered 0.72 to 0.77
range) at accuracy 0.8501344999999999. Ranking by consistency puts the worse
judge first. Results: `results/1769-judge-consistency-sim.json`.

## verdict-flip (SIMULATED, iter 2082)

`codepatchreplay verdict-flip` reports the share of patches whose pass/fail
verdict changes at least once across n reruns, when 0.2 of patches have a
flaky test (per-run pass probability 0.5) and the rest are deterministic. With
seeds 7, 8, 9 and 20000 patches per seed, the share at 5 reruns is
0.18506666666666668 (`/verdict_flip/share_at_5_reruns/estimate`), inside the
pre-registered 0.17 to 0.20 range, with a 95% bootstrap interval of
0.18205 to 0.18815. It rises from 0.0991 at 2 reruns
(`/verdict_flip/share_at_2_reruns/estimate`) to 0.1971166666666667 at 10, and
the always-pass row stays at 0.0. Results: `results/2082-verdict-flip.json`.

## majority-k (SIMULATED, iter 2089)

`codepatchreplay majority-k` draws graders that flip each run's verdict independently with a stated probability on identical code and reports the wrong-verdict share of a majority of k reruns across a flip-rate by k grid. With seeds 7, 8, 9 and 20000 tasks per seed, at flip rate 0.3 a majority of 5 reruns gives a wrong-verdict share of 0.16161666666666666 (`/rows/0/wrong_verdict_share`, inside the pre-registered 0.15 to 0.18) versus 0.30091666666666667 for a single run (`/rows/1/wrong_verdict_share`). At flip rate 0.4 a majority of 9 reruns still gives 0.26128333333333337 (`/rows/15/wrong_verdict_share`), above the pre-registered 0.25. Results: `results/2089-majority-k.json`.

## majority-corr (SIMULATED, iter 2096)

`codepatchreplay majority-corr` draws grader flips at mean rate 0.3 with a
stated pairwise run-to-run correlation (beta-binomial per-task flip rate) and
reports the wrong-verdict share of a majority of k reruns. With seeds 7, 8, 9
and 20000 tasks per seed, correlation 0.4 and k = 5 give 0.26931666666666665
(`/rows/0/wrong_verdict_share`, inside the pre-registered 0.25 to 0.29),
against 0.16215 at correlation 0.0 (`/rows/4/wrong_verdict_share`). At
correlation 0.6 and k = 9 the share is 0.2860333333333333
(`/rows/15/wrong_verdict_share`). Results: `results/2096-majority-corr.json`.
