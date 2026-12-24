---
id: a-near-tangent-two-run-pierce-union-does-not-build-on-the-gate
kind: issue
title: A near-tangent two-run pierce's union does not build on the gate
status: open
opened: 2026-12-17
priority: P2
cost: E
---

## Finding

CI's `test (kernel)` job on PR 9553 (run 50141295039, job 154615775132, head `dd8728c2c3`, default ε, `--profile ci`) reds
`sweep::all join_pierce_runs_sweep::a_near_tangent_two_run_pierce_builds_with_edges_in_band_only_at_its_copies`
(`crates/sweep/tests/join_pierce_runs_sweep.rs:1236`, "union: the near-tangent
pose did not build"). The test drops the error, so the refusal is not
known. No open row names this test. Its sibling
`the_outer_lane_prefers_a_clean_arc_at_an_exact_tie` refuses
`Uncertified { Departure }` and is held by
`work/embedcorner/a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation.md`.

The at-rest gate is the likely refuser: every other `join_pierce_runs_sweep`
red refuses there, and its refusal kinds are the gate's alone (none is
in `crates/` on main `2bc8597ba0`). Not traced.

## Fix

Print the refusal at `:1236`, then attach the test to the row that owns
that refusal, or file one.
