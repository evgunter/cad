---
id: a-vanishing-sine-is-posed-at-the-band-before-any-division
kind: unit
title: A quotient by a vanishing sine decides its pose at the band first and divides only on the definite arm
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/sine-pose
refs: [8299]
closed: 2026-12-15
pr: 9005
---


## The unit

U5 of the re-posing census (`analysis/oneround/reposing-census/units.md`
and `sites.tsv` on `oneround/reposing-census` at `a2addf0122`), under
Ev's answer on PR 8299, less two groups: `topo::census::{gap_from_ends,
reach_from_end}` (`census.rs` is under PR 8333; they went to the
span-projection unit, which found them not re-posable: they stay charged,
and the question is
`a-quotient-by-a-decided-sine-rounds-past-the-floor-on-the-definite-arm`) and `pair_section::ruling::RuledCylinders`'s four
(they go with the pair-section unit, which holds the rest of
`ruling.rs`). What is left: `topo::vertex_section::{read_sections,
section_sine, Offset, skew}`, `topo::validate::resolved_as`,
`topo::boolean::fan::conditioned`, `geom::frame::plane_offset_rounded`,
`pair_section::torus_arms::{square_pose, square_folds}`.

The tangent, parallel or crossing pose is decided at the band on the
sine itself, levered at the consumed extent, before any division; the
quotient divides only on the definite arm. `skew` is geometric (the
door's normal against the table's) and stays as what it is.
`two-doors-decide-a-vertexs-plane-side-on-the-plain-offset-and-charge-its-rounding`
(P2, M) is this unit's `vertex_section` row and is folded in.

What could newly refuse, by the census's reading and unmeasured: a
vertex section whose sine is within the band at its lever reads as the
tangent pose, a refusal where the pair has no tangent arm; a
near-coaxial fan crossing, if the apex meeting has no form free of the
sine. The lane measures both; a class of valid bodies that newly
refuses is reported to Ev before the unit lands.

## Tier

M. A single FULL review on Fable 5.2: a pose decided at the band is a
new decision at each site, and its lever has to be the consumed extent.

## Closed

Merged as PR 9005 on 2026-12-15. The row was left open on the tracker by an oversight and closed on 2026-12-18 (found by the definite-sign re-scoping).
