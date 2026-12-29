---
id: small-frictions-a-rust-kernel-caller-meets-in-the-tour
kind: issue
title: Three small frictions of a kernel caller: no y-axis constructor for RevolveAxis, no owning unwrap of a BooleanResult, no way to run one check only
status: open
opened: 2026-12-26
priority: P3
cost: E
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run).

- `RevolveAxis { origin: p2(0, 0), dir: (0, 1) }` is written out at ten places in eight scenes.
- `BooleanResult` offers `body() -> Option<&_>` and nothing that gives the body away (`curvedcut`, `bossplate`, `snowman`, `booleans`).
- To run one advisory, `chain.rs` and `assembly.rs` switch each of the others off. `ChecksConfig::only(..)` would say it.
