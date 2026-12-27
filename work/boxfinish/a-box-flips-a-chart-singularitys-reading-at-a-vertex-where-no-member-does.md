---
id: a-box-flips-a-chart-singularitys-reading-at-a-vertex-where-no-member-does
kind: issue
title: A box on a filleted block flips the reading of a chart singularity at a vertex, at a width of 1e-12 too
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by the review of PR 11227 (2026-12-27), with the harness on `review/a-wider-ring-in-the-ladder`
(d0e871d13a1, never merge), `crates/editor-core/tests/rv_probe.rs`, the row `rv_draws`.

## What is so

Of 40 blocks with rounded edges (kind 3, seed 1), each with one quantity boxed by ±1e-6 to ±1e-3, three end in
`FlipCrossing` at `ChartSingularityRead::AtVertex`: the nominal reads it positive and the box zero. All three have
all twelve edges rounded.

**It is not the ring's.** They were left undecided before the drive's ladder had a ring attempt, and now run on
to that reading. Draw 11 ends in the same flip with no ring attempt at ±1e-12. No member of so narrow a box is
known to read zero there, and none was asked.

To run it: `RV_KIND=3 RV_SEED=1 RV_N=12 RV_ONLY=11 RV_HALF=1e-12`, on `rv_draws`.

Beside it: `work/boxfinish/a-box-certifies-a-lifted-ball-whose-members-part-at-a-chart-singularitys-reading.md`, the
same reading on another shape.

**Done** when draw 11 certifies at ±1e-12, or is refused with the reading said open and not flipped, and the other
two are looked at.
