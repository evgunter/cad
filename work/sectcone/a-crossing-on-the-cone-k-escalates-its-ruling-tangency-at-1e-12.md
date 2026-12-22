---
id: a-crossing-on-the-cone-k-escalates-its-ruling-tangency-at-1e-12
kind: issue
title: A rod's crossing on the cone K's side, moved or near the generator, escalates ruling_tangency at ε 1e-12, so its section is not built there
status: open
opened: 2026-12-22
priority: P2
cost: M
---

Filed from `the-join-mints-no-node-at-a-cone-faces-crossing-tangency` (branch `sectcone/crossing-node`), a narrowing of that row at the finest band.

At ε 1e-12 the ruling sweep's ceiling over the crossing's core reads in band on three poses of `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`: the rod along `z` with `K` moved off every frame (`1.03e-12`), the rod turned `0.6` with both moved (`1.13e-12`), and the rod at `π/3` (`1.33e-12`). So `pair_section` escalates `ruling_tangency` before any march (hosted probe 50945085229, the first run of each, `K` first, ∪). At 1e-6 and 1e-9 all three build every run, held to the oracle. The unmoved rod along `z` builds at 1e-12 (7 179 s on that probe). The rod turned `0.6` unmoved, and the narrow cone, ran past the probe's 180 minutes, unread.

This is the shape of `a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band` at the other end of the band: the ceiling reads about one zero of the band at both ends, which suggests it is meant in ε rather than in the crossing's own scale. The rows pin a build or this escalation at 1e-12 (`builds_or_escalates_at_the_finest`).
