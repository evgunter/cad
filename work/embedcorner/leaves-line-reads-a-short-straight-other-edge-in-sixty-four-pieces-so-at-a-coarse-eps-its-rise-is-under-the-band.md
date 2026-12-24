---
id: leaves-line-reads-a-short-straight-other-edge-in-sixty-four-pieces-so-at-a-coarse-eps-its-rise-is-under-the-band
kind: issue
title: leaves_line reads a short straight other edge in 64 pieces, each levered by its own width, so at a coarse eps a ruling a hundred eps long rises under the band in every piece
status: closed
opened: 2026-12-04
closed: 2026-12-24
priority: P2
cost: E
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/coordinate-line-corner`
(PR 8159). `leaves_line` (`crates/topo/src/injective.rs`, through
`walk_from_vertex`) cuts the other edge's span into `PIECES` = 64 and
decides each piece's rise, its rate on the held axis times the piece's
width and the rectangle's speed, at `SELF_INTERSECTION_CORNER_DEPARTS`;
a piece not told is halved, which halves its rise too. A straight
other edge's rate is one value, so its rise per piece is its length
over 64: a ruling `1.08e-4` long rises `1.7e-6` per piece, about the
band at ε = `1e-6`, and no piece is told.

## Evidence

`self_intersection_proves_injectivity::a_rounded_cylinder_cut_clear_of_its_torus_is_embedded_in_every_pose`
at `CAD_TOLERANCE_EPS=1e-6`: all ten legs refuse `Uncertified`, torus
`4v1` against the cylinder `8v3` across the parallel `7v1`; the
cylinder's cell holds the parallel, the ruling `11v1` (`1.08e-4` long)
and the ellipse `23v1`, and `present_line_corner` refuses at
`leaves_line` (`Local`). At `1e-9` and `1e-12` the legs certify (two
pinned at `Interval` for another exit). The row pins the `1e-6` legs
refusing here.

## What a fix needs

A segment's rise over its whole span is the decided quantity: read a
straight path as one piece (its rate is one value, so the sign read on
the whole span is the sign on every part of it), or lever the decision
by the whole span's width. `far_corner`'s straight `O′` goes through
the same walk. Check the curved case is untouched.

## 2026-12-10 — under the per-cell depth floor (EMBEDCONE, PR 8930)

Evidence only. With the walk's depth floor read per cell on area (`topo::clearance::at_floor`), `a_rounded_cylinder_cut_clear_of_its_torus_is_embedded_in_every_pose` reads `Embedded` in every leg at ε `1e-6`, at both scalars (hosted probe 48718996064; main `9007f10902` passes its refusing pin there, 48719016601). The walk now certifies past the torus–wall departure this row describes. PR 8930 drops the leg's pin; coarser than `1e-6` is not measured.

## Closed (2026-12-24, tracker clean-up): fixed

`injective::leaves_line` now reads the height's rate by its sign alone over each piece
(`enclosure_sign_as` at `InjectiveRead::CornerDeparts`). Neither the piece's width nor the
reach's speed multiplies the rate, so a short edge or a halved piece reads the same sign.
`a_rounded_cylinder_cut_clear_of_its_torus_is_embedded_in_every_pose` holds in every leg,
with no pin at ε 1e-6.
