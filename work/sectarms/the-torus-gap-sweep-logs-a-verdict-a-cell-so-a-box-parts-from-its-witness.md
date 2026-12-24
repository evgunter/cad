---
id: the-torus-gap-sweep-logs-a-verdict-a-cell-so-a-box-parts-from-its-witness
kind: issue
title: The torus gap's sweep logs one verdict a cell, so a box of no width logs otherwise than the f64 build at the same pose
status: closed
opened: 2026-12-23
closed: 2026-12-23
branch: sectarms/graze-row-reference
---

A drive certifies a box by comparing its leaf's log of verdicts with the
witness's `f64` log. The torus gap's sweep
(`crates/geom-brep/src/pair_section/gap.rs`, `critical_gap`) logs through
`decide` in every cell it reads, and which cells it reads depends on its
scalar's rounding. So the two logs part though both read the same side.

## Measured (2026-12-23, main `bee7a05b6`)

`torus_gap::a_box_of_no_width_logs_what_the_f64_build_logs`
(`crates/geom-brep/tests/torus_gap.rs`) reads eight cylinder and torus
poses, all clear of tangency, at `f64` and at `Interval` over a box of no
width. Six part, at each of ε 1e-6, 1e-9 and 1e-12. At 1e-9, a pipe of
radius 0.35 along the core's tangent logs 4,195 verdicts at `f64` and
1,373 over the box.

## Done when

The gap logs one verdict, tangent or transverse, or its cells no longer
depend on the scalar's rounding, and that row passes. `within_band`
(`crates/geom-brep/src/within_band.rs`) logs one verdict and puts its
stages' readings back on a refusal. No committed K data
(`docs/k-report-data`, `m4` to `m7`) holds a sample of the gap's
rows.

## Closed (2026-12-23)

The gap logs one verdict where it answers, and puts its cells' readings
back where it refuses. The row is `a_box_logs_what_the_f64_build_logs`,
and reads boxes of width 0, 1e-6 and 1e-3 m in the pipe's radius and place.
