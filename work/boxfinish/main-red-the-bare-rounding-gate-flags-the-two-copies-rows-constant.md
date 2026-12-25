---
id: main-red-the-bare-rounding-gate-flags-the-two-copies-rows-constant
kind: issue
title: main red: run-gates.sh fails on bare-rounding-allowlist, at ROUNDING in geom-brep's two_copies_rows
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-24
pr: 10893
---


Found by UX's orchestrator while landing PR 10701. On main `95e9e97374a`, `bash scripts/gates/bare-rounding-allowlist.sh` exits 1, and `scripts/run-gates.sh` with it:

```
UNMARKED crates/geom-brep/src/contact/tests/two_copies_rows.rs:179: const ROUNDING: f64 = 1024.0 * f64::EPSILON;
```

The line came with PR 10887 (`0d331502f2c`, merged 23:22Z). The file is test rows, but it stands under `src`, where the gate reads it as production code. Every PR that holds main from there on is red in its lint job.

**Owed.** Either the constant takes the gate's mark (`// bare-rounding: <class> — <reason>`), or it is posed without `f64::EPSILON`.
