# Pre-registration additions

## 2026-11-30T01:04:13Z oracle-audit proposal:f57b743d56baefaa57538aee271be66f3794817c03f4a08ee99b7375b1040d26

Hypothesis: in a model-free simulation with 200 tasks per seed, a per-sample
correct-patch probability of 0.4 and every wrong patch being a mutant killed
by the test suite with probability 0.9, the false-accept share of passing
patches is about 0.13 (0.06 / 0.46), and an always-pass patch row scores
pass@1 of 1.0 under a kill probability of 0.0, so pass@k alone cannot
separate correct from accepted patches.

Metric: `/false_accept_share/mean` in `results/1058-oracle-audit.json`.

Expected: mean false-accept share within 0.10 to 0.16.

Falsifier: a mean false-accept share outside 0.10 to 0.16 at kill probability
0.9, or an always-pass row with kill probability 0.0 scoring pass@1 below 1.0.

Command: `cargo run --locked -q --release -- oracle-audit --seeds 7 --tasks 200 --out results/1058-oracle-audit.json`

This is SIMULATED: no model, no real tests, no external data.

## 2026-12-01T05:53:26Z hunkbench proposal:44d2529f7b00932ff1161ff30def3632eeee0c22a2a10f883b43f1a9024d23be

Hypothesis: on seeded multi-hunk patches (3 to 6 hunks, all hunks distinct),
the whitespace-normalised patch hash flags 0 of every hunk-reordered patch as
identical, while an order-insensitive hunk-set hash flags all of them, so the
existing leak signal undercounts reordered copies completely.

Metric: `/identity_share_by_edit/hunk_reorder/mean` in `results/1345-hunkbench.json`.

Expected: mean identity share at or below 0.05 (expected 0.0) for the
canonical hash; `whitespace_only` stays at 1.0.

Falsifier: a mean identity share above 0.05 for hunk_reorder under the
canonical hash.

Command: `cargo run --locked -q --release -- hunkbench --seeds 7,8,9 --patches 200 --boot 2000 --out results/1345-hunkbench.json`

This is SIMULATED: no model, no real tests, no external data.

## 2026-12-01T06:41:03Z patchdrift proposal:93bbe26d9569c8f5747d4ee1a13e7dc6a22ad859e29e3a41cb23d92d2f6103af

Hypothesis: with seeds 7, 8, 9 and 200 synthetic files per seed, a
whitespace-tolerant applier that normalises line endings applies CRLF-drifted
diffs at the correct place every time (misplaced rate at most 0.01), while the
strict applier fails on every CRLF-drifted file.

Metric: `/apply_outcomes/crlf_drift/misplaced_rate` in `results/1352-patchdrift.json`.

Expected: tolerant misplaced rate under CRLF drift in 0.0 to 0.01.

Falsifier: a tolerant misplaced rate above 0.01 under CRLF drift, or a strict
failure rate below 1.0 under CRLF drift (`strict_failure_rate`).

Command: `cargo run --locked -q -- patchdrift --seeds 7,8,9 --files 200 --boot 1000 --out results/1352-patchdrift.json`

This is SIMULATED: no model, no real diffs, no external data.

## 2026-12-01T06:59:45Z editformat proposal:89248a418fa66d6cdfbb1643340ccbaa39b8eb37ffa17445a01a8dc77e126130

Hypothesis: with seeds 7, 8, 9 and 200 synthetic files per seed, when 1 to 5
unrelated lines are inserted above the edit site, a strict exact-block
search-replace applier succeeds more often than a strict unified-diff applier
that trusts the stated start line, by at least 0.9 in apply-success rate,
while under CRLF drift both strict appliers fail and the difference is 0.

Metric: `/apply_success/line_offset/search_replace_minus_unified_diff` in `results/1357-editformat.json`.

Expected: difference at least 0.90 (range 0.9 to 1.0).

Falsifier: a line_offset difference below 0.90, or a CRLF-drift difference
different from 0.0.

Command: `cargo run --locked -q -- editformat --seeds 7,8,9 --files 200 --boot 1000 --out results/1357-editformat.json`

This is SIMULATED: no model, no real diffs, no external data.

## 2026-12-02T10:36:05Z oracle-ladder proposal:2a99a599c7f4def548351fecfcd8c22eb5fd592c8e4739ecdad0ab0085b17575

Hypothesis: with seeds 7, 8, 9, 200 tasks per seed, correct-patch probability
0.4, original-rung kill probability 0.9 and extra-rung kill probability 0.5, an
extra test rung with independent kill draws rejects between 0.04 and 0.09 of
originally passing patches (analytic value about 0.065), and a correlated
model in which mutants surviving the original rung survive the extra rung with
probability 0.9 rejects fewer, below 0.03.

Metric: `/rejected_share_independent/mean` in `results/1568-oracle-ladder.json`.

Expected: independent rejected share in 0.04 to 0.09; correlated share lower.

Falsifier: independent rejected share outside 0.04 to 0.09, or correlated
rejected share not below the independent one.

Command: `cargo run --locked -q -- oracle-ladder --seeds 7,8,9 --tasks 200 --boot 1000 --out results/1568-oracle-ladder.json`

This is SIMULATED: no model, no real patches, no external data.

## 2026-12-04T11:01:27Z rank-sweep proposal:59260535770b88d0fce0c98c9b5b4dbcbe162714b0ac4f52f08bdf18cede911c

Hypothesis: with seeds 7 to 26, 200 tasks per seed, agent A true-correct
probability 0.45 whose wrong patches are killed with probability q, and agent B
true-correct probability 0.40 whose wrong patches are killed with probability
q/2, the share of seeds in which B's pass@1 exceeds A's (a rank flip against
true correctness) is at least 0.90 at q = 0.9, and is 0.0 at q = 0 (both pass
everything, a tie, not a flip).

Metric: `/rank_flip_share/kill_0_9` in `results/1666-ranksweep.json`.

Expected: flip share at q=0.9 in 0.90 to 1.0 (analytic pass@1 gap about 0.22 in
B's favour).

Falsifier: a flip share at q=0.9 below 0.90, or a nonzero flip share at q=0.

Command: `cargo run --locked -q -- rank-sweep --seeds 7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26 --tasks 200 --out results/1666-ranksweep.json`

This is SIMULATED: no model, no real patches, no external data.

## 2026-12-04T12:05:54Z manifestdiff proposal:2fd84c6e2b64323167be1ef797a0248708bfcd78743e290d3c9f97944d6c8c86

Hypothesis: over seeded manifest pairs where exactly one pinned field
(test_map_sha256_hex, chat_template_sha256_hex, sampling or k) differs while
the benchmark name is unchanged, a field-wise manifest diff flags every pair as
non-comparable, a name-only comparator flags none, and on identical pairs the
diff has a false-flag share of 0.0 against 1.0 for the always-flag comparator.

Metric: `/detection_share/test_map_sha/manifest_diff` in `results/1681-manifestdiff.json`.

Expected: detection share of test-map-only changes by the manifest diff equals
1.0, name-only comparator 0.0.

Falsifier: a manifest-diff detection share below 1.0 on any single-field
change, a nonzero false-flag share on identical pairs, or a name-only
detection share above 0.0 on test-map-only changes.

Command: `cargo run --locked -q -- manifest-diff --seeds 7,8,9 --pairs 200 --out results/1681-manifestdiff.json`

This is SIMULATED: no model, no real patches, no external data.

## 2026-12-04T15:56:34Z guardbench proposal:df874b0d56f4abde7453b0eadabbe4ab024a093ff2dccdde32a7727d9d6fc90d

Hypothesis: with seeds 7,8,9, 200 tasks per seed, guard-style patches at share
0.3 and a test oracle that fails a guard-wrapped patch with probability 0.05,
the share of delete/guard pairs the test oracle scores equal (both pass) is at
least 0.90, while a hunk-level deletion check separates 1.0 of guard patches
from true deletions.

Metric: `/summary/oracle_equal_rank_rate` in `results/1716-guardbench.json`.

Expected: mean over seeds at least 0.90 (analytic about 0.95).

Falsifier: an oracle_equal_rank_rate below 0.90, or a hunk-level deletion check
separating less than 1.0 of guard patches from deletions.

Command: `cargo run --locked -q -- guardbench --seeds 7,8,9 --tasks 200 --out results/1716-guardbench.json`

This is SIMULATED: no model, no real patches, no external data.

## 2026-12-04T16:31:04Z bestofn-large proposal:8805b923fe2cf9182ea19d45aba1a41b93a47e28acbb69b12bdfbc42eaae9ffc

Hypothesis: with correct-patch probability 0.4 and oracle kill probability
0.9, over seeds 7,8,9 and 20000 tasks per seed, the mean inflation (oracle
pass@n minus true pass@n) for n = 1, 2, 4, 8, 16 peaks at n = 2 (analytic
0.0684 versus 0.06 at n = 1 and 0.0446 at n = 4) and shrinks toward zero by
n = 16.

Metric: `/summary/peak_inflation_n` in `results/1721-bestofn-large.json`.

Expected: peak_inflation_n equals 2.

Falsifier: the mean inflation across the three seeds peaks at n = 1 or at
n >= 3, or is monotone in n.

Command: `cargo run --locked -q -- bestofn --seeds 7,8,9 --tasks 20000 --out results/1721-bestofn-large.json`

This is SIMULATED: no model, no real patches, no external data.

## 2026-12-04T17:26:25Z targeted-audit proposal:70140182ad0bff3559c5a1036109bbb68caf9fc502a7390f1f5c6167d10e6ecd

Hypothesis: with correct-patch probability 0.4, weak-oracle kill probability
0.9, a Gaussian selector score with mean shift mu for correct patches (unit
variance), an audit budget of 10% of oracle-passing patches, and seeds 7,8,9
with 20000 patches per seed, a lowest-score-first audit leaves a residual
false-accept share about 0.017 below a random audit at mu = 1.0 (analytic:
random 0.117, targeted 0.100); the gap is about 0 at mu = 0 and grows with mu.

Metric: `/summary/gap_at_mu_1_0` in `results/1731-targeted-audit.json`.

Expected: mean residual false-accept share of random audit minus targeted
audit at mu = 1.0 is positive, about 0.017 (range 0.010 to 0.025).

Falsifier: gap_at_mu_1_0 outside 0.010 to 0.025, or a gap at mu = 0 whose
magnitude exceeds 0.005, or a gap that does not increase from mu = 0 to mu = 1.0.

Command: `cargo run --locked -q -- targeted-audit --seeds 7,8,9 --tasks 20000 --out results/1731-targeted-audit.json`

This is SIMULATED: no model, no real patches, no external data.

## 2026-12-04T18:10:59Z audit-size proposal:bcc91b1671a9be937fba1d916e8bb10dfe74f18a6f8f5617428fecd91200194c

Hypothesis: at correct-patch probability 0.4 and oracle kill probability 0.9
(true false-accept share of passing patches about 0.13), auditing n
oracle-passing patches gives a mean 95% Wilson half-width at or below 0.05
first at n = 200 on the grid 25, 50, 100, 150, 200, 300, 400, 800, with
empirical coverage between 0.93 and 0.97 at every n of 100 or more.

Metric: `/summary/min_n_halfwidth_le_0_05` in `results/1741-audit-size.json`.

Expected: smallest grid n with mean half-width at most 0.05 is 200 (range 150 to 300).

Falsifier: the smallest grid n with mean half-width at most 0.05 falls outside
150 to 300, or coverage at n >= 100 falls outside 0.93 to 0.97 in any cell.

Command: `cargo run --locked -q --release -- audit-size --seeds 7,8,9 --trials 2000 --out results/1741-audit-size.json`

This is SIMULATED: no model, no real patches, no external data.

## 2026-12-04T18:35:25Z flaky-oracle proposal:efa73bd7cac22aacb0b44415e46d832ec9391c7c55d6840dfae214cc914019f6

Hypothesis: at correct-patch probability 0.4, per-run flip probability q = 0.15
on correct patches (each run fails independently) and per-run pass probability
0.1 on incorrect patches (oracle kill probability 0.9), accepting by majority of
r = 3 reruns gives a false-reject rate of correct patches near
3q^2(1-q)+q^3 = 0.0608, versus 0.15 for a single run; pass-all-3 raises
false-reject to about 0.386.

Metric: `/rules/majority_r3/false_reject_rate` in `results/1746-flaky-oracle.json`.

Expected: falls to about 0.061, below the single-run rate of about 0.15 (range 0.05 to 0.07).

Falsifier: mean majority_r3 false-reject rate over seeds outside 0.05 to 0.07,
or not below the single-run false-reject rate.

Command: `cargo run --release --locked -q -- flaky-oracle --seeds 7,8,9 --patches 20000 --out results/1746-flaky-oracle.json`

This is SIMULATED: no model, no real patches, no external data.

## 2026-12-04T19:57:41Z paired-mde-sim proposal:884c3d472a6c85547f61634beeaa737ce3244987b50b9ce0ed080d6dc4b61672

Hypothesis: with 164 tasks, base pass rate 0.5, a two-sided paired bootstrap test at alpha 0.05, and seeds 7, 8, 9, the smallest grid pass-rate gap with power at least 0.80 is between 0.12 and 0.17 at rho = 0.1, and falls by at least 0.02 when rho rises from 0.1 to 0.5.

Metric: `/summary/mde_at_rho_0_1` in `results/1764-paired-mde-sim.json`.

Expected: about 0.15, inside 0.12 to 0.17, and lower at rho = 0.5.

Falsifier: mde_at_rho_0_1 outside 0.12 to 0.17, or mde_at_rho_0_5 not at least 0.02 below mde_at_rho_0_1.

Command: `cargo run --release --locked -q -- paired-mde-sim --seeds 7,8,9 --tasks 164 --trials 1000 --out results/1764-paired-mde-sim.json`

This is SIMULATED: no model, no real patches, no external data. Gap grid 0.02 to 0.30 in steps of 0.01; rho grid 0.1, 0.3, 0.5; 200 bootstrap resamples per trial.

## 2026-12-04T20:28:52Z judge-control-sim proposal:8f221dfeaf6c666fe896a12e036c96beafbda95c41f734a67e7081854223a1d3

Hypothesis: with own-model accuracy 0.6, other-model accuracy 0.5 (independent), a judge that picks the correct response with probability 0.9 when exactly one is correct and picks at random otherwise (true self-preference zero), n = 1000 pairs, a two-sided z test of own-pick share against 0.5 at alpha 0.05, and seeds 7, 8, 9, the naive test flags self-preference in between 0.5 and 0.9 of trials, while the test restricted to both-wrong pairs flags in between 0.03 and 0.08 of trials.

Metric: `/summary/naive_false_flag_rate_n1000` in `results/1767-judge-control-sim.json`.

Expected: about 0.7, inside 0.5 to 0.9; control-test rate (`/summary/control_false_flag_rate_n1000`) about 0.05.

Falsifier: naive_false_flag_rate_n1000 outside 0.5 to 0.9, or control_false_flag_rate_n1000 outside 0.03 to 0.08.

Command: `cargo run --release --locked -q -- judge-control-sim --seeds 7,8,9 --trials 2000 --out results/1767-judge-control-sim.json`

This is SIMULATED: no model, no real judge, no external data. n grid 100, 300, 1000, 3000.

## 2026-12-04T20:41:20Z judge-consistency-sim proposal:e470a6f03abde72ea5e4b69b36afe4b1bd4c9c2c4d0d360a8420fd8140036e40

Hypothesis: with 1000 pairs per trial, a deterministic content-biased judge that ignores correctness (picks the longer patch, length independent of correctness) has order-swap consistency 1.0 and accuracy between 0.45 and 0.55, while a true-signal judge that picks the correct patch with probability 0.85 independently on each call has accuracy between 0.83 and 0.87 and order-swap consistency between 0.72 and 0.77, i.e. lower than the content-biased judge; ranking judges by consistency therefore puts the worse judge first. Seeds 7, 8, 9.

Metric: `/summary/signal_judge_consistency` in `results/1769-judge-consistency-sim.json`.

Expected: about 0.745, inside 0.72 to 0.77; content-biased judge consistency 1.0 with accuracy about 0.5.

Falsifier: signal_judge_consistency outside 0.72 to 0.77, or content-biased judge accuracy (`/summary/biased_judge_accuracy`) outside 0.45 to 0.55, or content-biased consistency below signal-judge consistency.

Command: `cargo run --release --locked -q -- judge-consistency-sim --seeds 7,8,9 --trials 2000 --out results/1769-judge-consistency-sim.json`

This is SIMULATED: no model, no real judge, no external data. A position-biased judge (always picks the first slot) is a third row.

## 2026-12-06T09:05:50Z verdict-flip proposal:8f09886c60557c8e7afa6875bc052aa69108a40a0f0adffd1ea74c6664ae074b

Hypothesis: with a pool where 20% of patches have a flaky test (per-run pass probability 0.5, independent) and the rest are deterministic, 20000 patches per seed and seeds 7, 8, 9, the share of patches with a verdict change across 5 reruns is 0.2*(1-2*0.5^5)=0.1875 (within 0.17 to 0.20), it rises from about 0.10 at 2 reruns to that value at 5 reruns, and the always-pass row stays at 0.

Metric: `/verdict_flip/share_at_5_reruns/estimate` in `results/2082-verdict-flip.json`.

Expected: about 0.1875, inside 0.17 to 0.20, above the 2-rerun share of about 0.10.

Falsifier: mean 5-rerun flip share over seeds outside 0.17 to 0.20, or not above the 2-rerun share, or a nonzero always-pass flip share.

Command: `cargo run --release --locked -q -- verdict-flip --seeds 7,8,9 --patches 20000 --out results/2082-verdict-flip.json`

This is SIMULATED: no model, no real tests, no external data. Rerun grid 2, 3, 5, 10; bootstrap interval over pooled patches.

## 2026-12-06T09:42:37Z majority-k proposal:19f0019a72f002d54e715bee9407838920edc68a845a11b0718ac0a7c999606e

Hypothesis: with a grader that flips each run's verdict independently with probability 0.3 on identical code, 20000 tasks per seed and seeds 7, 8, 9, a majority of 5 reruns gives a wrong-verdict share inside 0.15 to 0.18 (analytic 0.16308), below the single-run share of 0.3, but at flip rate 0.4 a majority of 9 reruns still gives a wrong-verdict share above 0.25, so reruns alone do not remove grader noise at high flake rates.

Metric: `/rows/0/wrong_verdict_share` in `results/2089-majority-k.json` (row 0 is flip rate 0.3, k = 5).

Expected: about 0.163, inside 0.15 to 0.18; flip 0.4 with k = 9 stays above 0.25.

Falsifier: mean wrong-verdict share at flip rate 0.3 and k = 5 outside 0.15 to 0.18, or share at flip rate 0.4 and k = 9 at or below 0.25, or k = 5 not below the single-run share.

Command: `cargo run --release --locked -q -- majority-k --seeds 7,8,9 --tasks 20000 --out results/2089-majority-k.json`

This is SIMULATED: no model, no real tests, no external data. Grid: flip rates 0.3, 0.1, 0.2, 0.4; k in 5, 1, 3, 9 (odd k, no ties).

## 2026-12-06T10:23:56Z majority-corr proposal:c450b64f65231c0f773178f652f59f49aa0f0286db701a34ea78b17404e3bd06

Hypothesis: with mean grader flip rate 0.3, pairwise run-to-run flip correlation 0.4 (beta-binomial per-task flip rate), 20000 tasks per seed and seeds 7, 8, 9, a majority of 5 reruns gives a wrong-verdict share inside 0.25 to 0.29 (analytic 0.2706), above the independent-flip majority-k value at the same k and rate, and at correlation 0.6 a majority of 9 reruns stays above 0.25.

Metric: `/rows/0/wrong_verdict_share` in `results/2096-majority-corr.json` (row 0 is correlation 0.4, k = 5).

Expected: inside 0.25 to 0.29.

Falsifier: mean wrong-verdict share at correlation 0.4 and k = 5 outside 0.25 to 0.29 or below 0.20, or share at correlation 0.6 and k = 9 at or below 0.25.

Command: `cargo run --release --locked -q -- majority-corr --seeds 7,8,9 --tasks 20000 --out results/2096-majority-corr.json`

This is SIMULATED: no model, no real tests, no external data. Grid: correlation 0.4, 0.0, 0.2, 0.6; k in 5, 1, 3, 9; flip rate fixed at 0.3.
