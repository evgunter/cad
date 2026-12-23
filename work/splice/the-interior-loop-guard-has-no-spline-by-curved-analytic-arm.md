---
id: the-interior-loop-guard-has-no-spline-by-curved-analytic-arm
kind: issue
title: The interior-loop guard reads a spline wall against its partner's whole carrier, so a touch past the partner face's edge refuses the pair
status: open
opened: 2026-10-31
priority: P0
cost: H
---


## What

The guard has an arm for a spline face against a plane, cylinder, sphere
or torus (`topo/src/boolean/section_cert.rs`, `spline_implicit`; PR 9817
adds the cone). It asks for the section of the wall's whole knot
rectangle with the partner's unbounded carrier. Where the two carriers
touch anywhere, the pair refuses `CurvedPairUnsupported { site:
InteriorLoopGuard }`, though the touch lies on no point of the partner
face.

The row was opened in October for the missing arm, from the class sweep
of the NURBS × NURBS arm (`splice/nurbs-nurbs-guard-arm`). Main has since
gained that arm; the slug keeps the old name.

## Klein wall 4 rests on it

Traced 2026-12-23 on a local merge of `inside/ruled-face-spline-bounds`
(47b1c9146f) with PR 9817's head (56a62cdf8b). The bulb less the loop
(`demos/tour`, `klein::bottle`) refuses at A `4v1`, the neck's outer
cylinder (r 0.275, z from 2.58 to 3.00), against B `3v3`, a quarter of
the loop's outer wall.

- **Where.** `geom_brep::pair_section`'s curved arm
  (`spline_implicit/curved.rs`, `section`) refuses in the boundary pass:
  `BoundaryGraze`, side U high, `v = 0.0068733`, its slope margin exactly
  0. It maps to `Pinched { ssi_boundary_crossing }`, and the guard reads
  that as a tangency. The graze and its margin are the same at eps 1e-6
  and 1e-9, so no tighter band clears it. The regularity sweep and its
  cell budget are not reached.
- **Why.** The wall starts on the neck's rim, its whole `v = 0` side on
  the cylinder, and leaves it tangent at the crown. The fitted wall's
  centre line drifts about 0.35 mm off the axis and returns to it at
  `v = 0.0068733`, so the crown side touches the cylinder there. That is
  z = 3.053, past the neck face's rim at z = 3.
- **The faces do not touch there.** Sampled at 4000 × 61 parameters, the
  wall has no point off the shared rim within 5 cm of the neck's face.
- **It is not one pair.** All four of A's cylinder faces refuse the same
  way against the four walls of their own radius, 16 pairs. The guard
  names the first in arena order.

## What is open

A reading of the pair over what the two faces can share, not over the
whole carriers. Cutting the wall to the partner face's extent may not be
enough: the shared rim stays in the cut, and at its crown corner the wall
is tangent to the cylinder, which reads as a node by its net (not seen
from the kernel). A candidate that needs no section: clear a pair whose
faces are proved to meet only within the band of an edge they share. Not
built or tested.

Lily's wall 8 (NURBS × torus) was an instance of the missing arm; it
has not been re-read since the arm landed.
