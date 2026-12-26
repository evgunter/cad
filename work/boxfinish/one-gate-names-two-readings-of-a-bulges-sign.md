---
id: one-gate-names-two-readings-of-a-bulges-sign
kind: issue
title: Gate::PathArcBulge names two readings of a bulge's sign, on two bands
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## What

`Gate::PathArcBulge` (`crates/profile/src/gate.rs`) names two readings of an
authored bulge's sign: `bulge_carrier` (`crates/profile/src/path/family.rs`)
decides it at the run's band, and `turn_of_bulge` (`crates/profile/src/seg.rs`)
at the least one. Telemetry and a pinned table cannot tell them apart. A name
for the second moves the refusal that a bulge boxed across zero gives, so it is
more than a rename.
