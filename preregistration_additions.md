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
