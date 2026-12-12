---
id: the-gated-body-import-determinism-row-runs-twice-as-slow-as-on-11-22
kind: issue
title: the gated-body import determinism row runs 2.1x slower than on 11-22 and left the fast set
status: open
opened: 2026-12-10
priority: P3
cost: M
refs: [fast-set-drift-12-10-the-outliers-moved-to-the-slow-set]
---

## Finding

`step-import::all review_r1_tier_gate_probes::r1_import_is_deterministic_for_a_gated_body`
(`crates/step-import/tests/review_r1_tier_gate_probes.rs:767`) imports
`composed_die.step` and `band_a.stp` twice each and compares the two
bodies' `Debug` renderings. The drift check's run 48491900934 (main
`47fbdfc8`, 2026-12-10) read it at 0.509 s alone on the median runner.
Its PR-run median was 0.715 s over 45 runs (0.526-26.861 s). On 11-22
its PR-run median was 0.343 s, so it is now 2.08x that. The other
step-import rows moved with it are at 0.91-1.06x: `probe_vol`,
`onb_wild_normal_census` and `wild::eps_in_scales…`. The 26.9 s
maximum matches the binary's other spikes in the window (9.3 s and
4.8 s on two other rows), so it reads as a slow run and is not this
row's own cost.

Candidates, all unsure, since none is timed:

- `composed_die.step` was regenerated in `b5a35b27e7` (PR 7414,
  `8b164f8e9c`, 11-26: a full revolve's curved wall written as one
  band), so the body imported since then is different.
- PR 7941 (`641b6f38f1`, 12-02: tier 3 checks maximal faces; the import
  merges to comply).
- PR 8389 (`125a9c6eeb`, 12-05, `importgate/tier-gate-ulp`).

## Context

GREEN's drift sitting moved these rows to the slow set (PR
`green/fast-set-drift-1210`; the readings and method are in
`work/green/fast-set-drift-12-10-the-outliers-moved-to-the-slow-set.md`). They now run nightly, and per PR only on a PR
that edits their file or spells their names. That keeps the fast gate
fast, but it means a further slowdown here is seen only by the nightly.
The baseline is the 11-22 PR-run medians in
`docs/perf-data/fast-set-times/2026-11-22-gate-p90-over-0.3.tsv`. 58
of the 90 moved rows have one, and their median grew by 1.32x since
then (`geom-core`'s by 0.97-1.00x). Only three grew by more than
1.57x. Nothing was run to produce this row: it is a reading of the
drift check's log and the history.

## What is needed

Time the row alone on a main from before the window and on today's
main (`probe.yml` with a filter on the test, at both refs). If the
gap holds, bisect the merges named above and decide whether the cost
is earned. If it is earned, close this row. If not, fix it and move
the row back to the fast set.
