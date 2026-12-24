---
id: a-shared-ruling-beside-an-unshared-ellipse-at-a-right-angle-between-two-cylinder-faces-is-split-to-the-depth-floor
kind: issue
title: Two cylinder faces that share a ruling, each leaving its end along an unshared ellipse at a right angle, are refused at the ruling, and two section-end tests stop there
status: open
opened: 2026-12-23
priority: P1
cost: M
---

## Finding

Two tests of `crates/sweep/tests/section_end_poses.rs` build on main and are
refused by the at-rest gate (2026-12-23, `embedgate/merge-main-2`
`4f42b28a51` with PR 9967's change, f64, default ε):

- `a_section_end_reads_the_same_wherever_the_part_sits`
- `a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_split_and_its_lever_builds`

(`..._refuses_as_the_inputs_at_the_boolean_and_its_lever_builds` passes there.)

Each stops at two places:

| side | pair | shared | refusal |
|---|---|---|---|
| Above | 4v1 / 7v1, two cylinder faces | the edge 3v1, a ruling | `Uncertified`, `Departure` |
| Below | 2v1 / 6v1, two plane faces | the vertex 1v1 alone | `Uncertified`, `Departure` |

**The edge.** The landing census logged the corner of the first test
(`probes/landing-census/raw/corners-deep.tsv` on
`origin/embedgate/landing-census`): on each cylinder face the shared ruling
meets an unshared ellipse at 90 degrees, one face `Local` at every depth
there. The pair is not stuck together: a trace at `stuck_together`'s refusal
logs nothing for it. Which reading declines the corner was not traced.

**The vertex.** Two planes sharing a vertex alone, one with a closed circle
there and one with a closed ellipse, both presented. That is the shape PR
10025 is about; this row is the edge's.

## What it is not

`a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart`
is a shared section spline beside another. Here the shared edge is a
coordinate line and the other a harmonic curve, which `reading_in` does have a
reading for (`Reading::Line`), so what declines it is something else.
