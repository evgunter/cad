---
id: two-walls-in-one-tangent-plane-each-holding-half-their-ruling-need-a-leaned-separator
kind: issue
title: Two walls tangent along a ruling, each holding half of it from the vertex they share, are parted by neither surface nor any plane
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [fourteen-bodies-refused-where-two-faces-meet-at-one-vertex]
---

## Finding

Cause 10 of `fourteen-bodies-refused-where-two-faces-meet-at-one-vertex`, measured at `85793e605a`, `f64`, default ε. The body is
valid.

**Tests:** `crates/sweep/tests/sheets_part_on_slanted_rims.rs`,
`rims_crossing_on_tangent_walls_build_every_op` (9 pairs, one per tilt) and
`no_body_at_the_crossing_rims_is_told_it_crosses`.

Rods of radius 1 and 2 touch inside along a ruling. One wall holds the half of
it below the shared vertex and the other the half above. The corners are 123°
to 177° against 180° and do not overlap. Each wall runs along the other's
surface on the ruling, so neither surface separates them; and both rims bend
the same way off the tangent plane, so no plane does.

## Next

A separator that should do, derived and not built: `ψ = S + λP`, with `S` one
wall's surface and `P` the plane of its rim. On the other wall it is of order
two along the common ray (0.15 to 0.46 per metre) and order one across it.
On the wall it is made from it is `λP`, zero along that wall's whole rim. So
as it stands it touches that wall off what is shared, and the ruling asks for
one that does not: it needs a bend of its own along the rim. Must refuse: the
walls exchanged across the rim, and a relative curvature within the band.
