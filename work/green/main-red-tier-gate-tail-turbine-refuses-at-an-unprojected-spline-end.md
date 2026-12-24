---
id: main-red-tier-gate-tail-turbine-refuses-at-an-unprojected-spline-end
kind: issue
title: Main red (slow set): tier_gate's TAIL_TURBINE now refuses at entity #170's unprojected spline end, not the edge #217 its table records
status: open
opened: 2026-12-19
---


Found by the admission-floor implementer (PR 9580). On a clean main at `02e8b146d`, at the default ε, `step-import::all tier_gate::every_corpus_import_passes_the_shared_gate` (`crates/step-import/tests/tier_gate.rs:1304`) fails:

```
tests/fixtures/wild/stepcode/TAIL_TURBINE.stp @ eps file: refused for a DIFFERENT reason than the table records (want a message reading as "edge #217: a built spline carrier whose end reads at or before its start"): step import: entity #170: a built spline carrier whose end does not project onto it
```

Command: `cargo nextest run --profile ci --ignore-default-filter -p step-import --test all -E 'test(/tier_gate::every_corpus_import_passes_the_shared_gate/)'`.

PR 9580's head fails the same way (hosted run 50454838302, slow set). The row is in the slow set and runs only when a diff touches it, so main's push CI does not show it.

The refusal moved with main's merges between `20ff6a4ca^2` and `02e8b146d`. Those rewrote the curve projection (`crates/geom/src/curves/projection.rs`, `crates/geom/src/projection_policy.rs`) and `crates/step-import/src/build.rs`.

Owed:
- Read whether the earlier refusal at #170 is the right one.
- Then re-record TAIL_TURBINE's row, or fix the projection.
