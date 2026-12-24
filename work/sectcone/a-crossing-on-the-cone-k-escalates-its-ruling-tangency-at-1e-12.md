---
id: a-crossing-on-the-cone-k-escalates-its-ruling-tangency-at-1e-12
kind: issue
title: A rod's crossing on the cone K's side, moved or near the generator, escalates ruling_tangency at ε 1e-12, so its section is not built there
status: closed
opened: 2026-12-22
closed: 2026-12-24
priority: P2
cost: M
---

Filed from `the-join-mints-no-node-at-a-cone-faces-crossing-tangency` (branch `sectcone/crossing-node`), a narrowing of that row at the finest band.

At ε 1e-12 the ruling sweep's ceiling over the crossing's core reads in band on three poses of `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`: the rod along `z` with `K` moved off every frame (`1.03e-12`), the rod turned `0.6` with both moved (`1.13e-12`), and the rod at `π/3` (`1.33e-12`). So `pair_section` escalates `ruling_tangency` before any march (hosted probe 50945085229, the first run of each, `K` first, ∪). At 1e-6 and 1e-9 all three build every run, held to the oracle. The unmoved rod along `z` builds at 1e-12 (7 179 s on that probe). The rod turned `0.6` unmoved, and the narrow cone, ran past the probe's 180 minutes, unread.

This is the shape of `a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band` at the other end of the band: the ceiling reads about one zero of the band at both ends, which suggests it is meant in ε rather than in the crossing's own scale. The three rows pin this escalation in every run at 1e-12 (`escalates_at_the_finest`), and a build at the coarser bands.

**It reaches well past these rows** (PR 9749's first review, 2026-12-22, a scan added to topo's `boolean::node::crossing_rows` on branch `sectcone/review-9749-r1`, hosted probes 50986240539 at the default ε and 50991036166 at 1e-12): over 59 crossing poses in both orders (rods of radius `0.05` to `1e10` at two turns, a ladder toward the generator from `0.5` down to `1e-8`, cones of half-angle `0.1`, `1.2` and `1.5` as `K`, narrow cone partners of half-angle `0.05` to `0.7`, two balls), 58 rows build at 1e-9 and 34 at 1e-12. Among those that escalate in the ruling sweep at 1e-12: the rod of radius `0.5` at `0.3` and at `0.5` off the generator, and the rod of radius `10` at `0.6`. The escalation predates PR 9749 (it is the section's, before any node is read).

## Closed (2026-12-24, tracker clean-up): merged into `a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band`

One lane would do both in one change. What this row asks is carried there.
