---
id: the-interior-loop-guard-has-no-spline-by-curved-analytic-arm
kind: issue
title: The interior-loop guard reads a spline wall against its partner's whole carrier, so a touch past the partner face's edge refuses the pair
status: closed
opened: 2026-10-31
closed: 2026-12-23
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

P0 by `work/README.md`'s "A blocker does inherit the band of what waits
on it": `curved-demo-joins-build` is parked at P0 and names this row in
its `blocked_on`, since wall 4's join stops here.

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

- **The graze is not the only stop.** Run past the refused pass, the
  regularity sweep declines too, at the shared rim's corner `(1, 0)`
  (`Declined::Floor`), at both eps. Read by the cone arm's lane on the
  same two surfaces, alone in `geom-brep`.

## A loop beside a tangent rim

A pair can be tangent along a rim both faces share and still hold a small
closed loop of the section inside both, just off it. On a unit cylinder
and a spline wall tangent to it along the rim, with a loop 0.1 down to
1e-7 from it, and on the same walls with no loop, `pair_section` refuses
every pose at eps 1e-6, 1e-9 and 1e-12, on the sweep's 200,000-cell
budget. The same loop on a wall leaving the rim at a slope of 0.1 is
listed, and its loopless twin is read loop-free. So the guard tells the
two apart only away from a tangent rim, and a reading that clears klein's
pair has to go on refusing the loop.

## What is open

A reading of the pair over what the two faces can share, not over the
whole carriers, that holds at a shared rim the two are tangent along.

Lily's wall 8 (NURBS × torus) was an instance of the missing arm; it
has not been re-read since the arm landed.

**2026-12-23, klein no longer rests on this row.** The scene's loop is exact now (`path_sweep`), so its walls are tori and wall 4 stops at `sectarms/the-interior-loop-guard-reads-two-whole-tori-where-the-faces-are-far-apart`. The fitted loop this row traced is a test fixture, `demos/tour/tests/common/rim_tangent_loft.rs`, whose joins with the bulb `demos/tour/tests/rim_tangent_loft.rs` pins. The band above was inherited from the scene.

## Closed: the guard asks about the two faces first (PR 10060)

`geom_brep`'s `pair_section::spline_implicit::faces` reads the wall where
the partner's face can be, before the boundary pass, and clears a pair whose
surfaces touch only past the face's end. The bulb less the
rim-tangent loft builds at ε 1e-6, 1e-9 and 1e-12, and their union at 1e-6
and 1e-9 (`demos/tour/tests/rim_tangent_loft.rs`). A loop just off a shared
tangent rim still refuses. What the reading does not read yet is
`sectarms/the-two-faces-reading-leaves-some-ends-of-a-face-unread`.
