---
id: a-crossing-on-an-edge-flat-at-its-lofts-knot-refuses-on-its-slope
kind: issue
title: An upright plane clipping a symmetric four-station barrel refuses SplineCrossingUnsettled: the corner edge is flat at the wall's knot, and the crossing walk refuses the piece in place of halving it
status: open
opened: 2026-12-24
priority: P0
cost: M
---


Found by SECTARMS (2026-12-24) while driving cuts of lofts.

## Finding

The loft is a square barrel, half-widths 1, 1.3556, 1.3556, 1 at z = 0, 1,
2, 3, v-degree 2 (`sweep::loft_body`): `r(z) = 1 + 0.4 (1 − (z − 1.5)²/2.25)`
at the stations. Four stations at degree 2 put its one inner knot at the
middle. Cut by a box whose face is `x = c`, it refuses, in about 20 ms and
before any section is read:

`SplineCrossingUnsettled { operand: A, face_of: B, why: Meter { row: "geom_brep::CompositeRead::Posed" } }`

- At c = 1.05, 1.1, 1.15, 1.19, 1.2, 1.21, 1.3 and 1.36, at ε 1e-9, every
  one; at c = 1.2 at ε 1e-6 and 1e-12 too.
- `x = 0.3`, which meets no corner edge, builds, and so does the leaning
  plane of normal (1, 0, 0.2) through (1.2, 0, 1.5).
- The three-station barrel (1, 1.4, 1), which has no inner knot, builds at
  c = 1.0, 1.001, 1.1 and 1.39, at the volume of its clipped sections.

An upright cut of a barrel is a normal operation on normal geometry, so P0
(`work/README.md`, Priority).

## Cause, read from the code and not yet tried

By symmetry the corner edge's `x` is flat at the knot, so the slope row of
the piece that ends there has a last coefficient that is zero but for
rounding. In `geom_brep::curve_face::composite::walk::read`, `one_signed`
may read that row as one-signed; `slope_lever` divides by the rounding, is
past the box, and the visit answers `Unsettled::Meter` where a row of mixed
sign would go to `cut` and be halved. The crossing itself stands well off
the knot, where the slope is ordinary.

## What would close it

A slope whose sign is not posed is no monotone verdict: the piece is cut,
as one of mixed sign is, and only a piece at the floor refuses. The rows
that pin `CompositeRead::Posed` for a curve that is shallow all along
(`enclosure_rows.rs`) would then say what such a curve refuses with.

PR 10365's head (`walk.rs`, "A piece too short for its own slope row is
read off its knot span") keeps this refusal: a one-signed row whose lever is
not posed is still a window there, by reading; its earlier head was run and
refuses all eight. PRs 10397 and 10186 change nothing in this reading.
