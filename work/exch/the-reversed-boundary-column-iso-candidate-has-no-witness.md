---
id: the-reversed-boundary-column-iso-candidate-has-no-witness
kind: issue
title: The reversed boundary-column iso candidate has no witness since dm1's l-bracket walls promote to cylinders
status: closed
opened: 2026-11-20
priority: P3
cost: E
closed: 2026-11-30
branch: strut/surface-reversal-through-zero
pr: 7918
---

Found while landing whole-patch promotion (`exch/promote-torus-sphere-cone`).

`build.rs`'s iso adoption takes an edge whose carrier runs AGAINST a
wall's boundary iso through the reversed net (`Running::Mirror`, the
`net.reversed_v()` / `reversed_u()` arm). Its executed witness was
`r1_dm1_probe::the_l_bracket_alone_adopts_its_reversed_slit`: dm1's slit
`#389` runs reversed against its wall `#382`'s column. Both l-bracket walls
are exact rational cylinders, which stage-1 recognition now promotes
whole, so the slit adopts on a cylinder and the reversed arm is no longer
reached there. No other row reaches it on purpose.

Owed: a fixture whose spline wall no kind promotes (a bowed or elliptic
wall) with an edge stated against the wall's boundary column, asserting
the `Running::Mirror` adoption and the chart image it gives.

## Closed

`crates/step-import/tests/an_edge_against_a_decimal_knot_column_is_carried_on_the_column_run_back.rs`
imports `fixtures/reversed-column/against_column.step`: the re-timed
straight seam of `fixtures/retimed-seam/seam_spline.step` on walls
with `knots_v = (0, 0, 0, 0.3, 1, 1, 1)`, printed from its top vertex
to its bottom one. It asserts the carrier is the wall's column on the
knots reflected through 0, the chart image `IsoLine` on the boundary
column with `v = −t`, and tier 3. With the reversed candidate
withheld the same file refuses at the Intersection lane (measured, by
making `column_carrier` answer `None` there).

The wall beside the seam is ruled between a straight column and a
bowed one, so no kind promotes it; the seam's other face is a wall the
import promotes to a plane. The circle arm's reversed reading through
the iso rung is
`work/exch/iso-rung-reversed-column-has-no-import-row.md`'s.
