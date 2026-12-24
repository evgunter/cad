---
id: sweeps-chamfer-probes-import-unused-names-without-the-probe-feature
kind: issue
title: Clippy over sweep's tests without the probe feature fails on two unused imports
status: open
opened: 2026-12-24
priority: P3
cost: C
---

Found while merging main `458085c7a7` into PR 10377. `cargo clippy -p sweep
--all-targets -- -D warnings` fails; with `--all-features` it passes.

```
error: unused import: `geom_core::decision::Decision as _`
  --> crates/sweep/tests/review_chamfer_r1_probes.rs:44:5
error: unused import: `BlendDecision`
  --> crates/sweep/tests/review_chamfer_r1_probes.rs:48:20
```

Their readers in the file are under `#[cfg(feature = "probe")]`, and the
imports are not.
