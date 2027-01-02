---
id: a-smooth-seam-between-spline-walls-has-no-second-order-reading
kind: issue
title: A seam between two spline walls that reads smooth refuses at the must-carry rule, whose second-order jet and arm read implicit forms
status: dispatched
opened: 2026-10-27
priority: P0
cost: M
---


Filed by the SPLICE lane that gave the result's seam a spline reading
(`the-results-seam-between-two-spline-walls-is-read-by-no-dihedral`).

## What

`topo::boolean::ops::describe_edges` now reads a seam between two
spline faces through `geom_brep::classify_seam`, so such a seam
classifies `Transverse` or `Smooth`. A `Smooth` one goes on to the D6
smooth ladder, `must_carry_reading` → `geom_brep::must_carry_over_edge`,
which re-reads the first order through `classify_dihedral` at the
edge's interior stations and the second order through
`tangent_second_order` (`folded_lever_arm`, `crate::tangent_jet`). Both
read implicit forms, poison on a spline surface, so the seam refuses
typed (`DihedralReading::Lever(Arm)`, an invalid margin) rather than
reading which description it must carry.

The unit row `dihedral::seam_rows::two_spline_walls_read_transverse_or_smooth`
shows the first order reading `Smooth` on such a pair; nothing past it
reads.

## The likely shape

The stations' chart parameters off each face's pcurve, as
`pcurves::seam_face` reads the witness's; the first order through
`classify_seam`; the second order's relative normal curvature from the
two charts' jets at those parameters, levered over the same bracket the
first order reads (`classify_seam`): an arm between `NurbsLane::chart_arm`'s
certified lower bound and the reach. The lower bound's slack has no bound,
so each verdict is taken only at the end that cannot flip it: a sagitta
decided past the band at the lower end is jet-determinate at every arm in
the bracket, one reading Zero at the upper end is under-determined at
every arm, and between them the rule escalates.

Moved from SPLICE to SPLICESEAM on 2026-10-28, by `git mv` in SPLICE's split along its seams (Track size; Ev, in chat, 2026-10-28).

Moved from SPLICESEAM to SPLICE on 2026-11-02, by `git mv`, when SPLICESEAM merged back into SPLICE: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so the four tracks of SPLICE's 2026-10-28 split came in under one budget.

## 2026-12-24: two square lofts stacked with matching slopes stop here (P0)

An ordinary union. Two lofts of square sections, one standing on the other
with the same square at the rim, their walls running on smoothly:

- below, squares of half-width 1, 1.2, 1 at `z = 0, 0.5, 1`; above, 1, 0.8,
  1 at `z = 1, 1.5, 2`, both quadratic along `z`. Each middle section halves
  its loft's parameter, so both walls have slope −0.8 at the rim.

On main at `18fccdcb6`:

| ε | union, both orders |
|---|---|
| 1e-6, 1e-9 | `Escalated { decision: LeverArm(Seam), WedgeRead::Arm, margin: Invalid }` |
| 1e-12 | `CurvedPierceEscalated { decision: BoundaryMeeting }`, an earlier stop of its own |

The refusal is the same with the straight rim certified as the walls' shared
row (`a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary`), since
the seam's class is read before its description is chosen. Traced at 1e-9:
all four rim edges read `Smooth` at `seam_reading`, rightly, and both images
of each are side rows of their walls; `describe_edges` asks for the shared
row in its `Transverse` arm alone, and its `Smooth` arm asks
`must_carry_reading`, which has no reading of a spline wall.

**A row of both walls owes no second-order reading.** Its curve is known in
advance, and the shared row's certificate reads the touch over the whole
row. In a scratch copy that states the shared row in the `Smooth` arm too,
on PR 10458's head, the union builds at 1e-6 and 1e-9 in both orders, of
the two volumes' sum. What is left for this row's reading is a smooth seam
that is no row of both walls.

The stop at 1e-12 was before any describing, at the meeting of the two
walls' corner edges at the rim's vertex: the walk's polish refused its one
step where the two are parallel to a rounding. The same stop came at 1e-9
for walls 1e-16 to 3e-12 off smooth. The polish now takes the least-norm step
there (`crates/geom-brep/src/curve_pair/polish.rs`, `pair_held`), and with
the describer's cure and PR 10458's guard all three ops build at 1.37e-12
too, in both orders, exactly smooth.

With the interior-loop guard that reads a side two spline walls share (PR
10458), the difference and the intersection of the pair build at 1e-9; the
union stops here all the same. On main those two refuse at that guard
(`FallbackExtentUnsupported`).

## A pose of the side read at a smooth seam (from the touch lane; not re-run here)

- The loft: degree 2 in v, circles of radius 1, 1.4, 1 at z = 0, 1, 2 on
  the axis, each of two half circles from (r, 0) to (−r, 0). Its walls meet
  at smooth seams at x = ±r and y = ±r.
- The block: y from 1.4 to 3, x from −3 to 3, z from −1 to 5. Its face
  touches the seam at (0, 1.4, 1), where the seam turns back from it.
- All three ops at ε 1e-9: `Escalated { BisectorSide }` on
  `EntersRead::Enters`, margin −6.0e-17. A bisector of a spline face has no
  bend (`topo::bound_side`, `BoundSupport::Bisector`), so its tie with the
  plane is not read one order down.
- On main the seam edge refuses first, on `CompositeRead::PastTheBand`: a
  spline edge that touches a plane has no reading. The touch lane has one,
  not yet on a branch.
- The answer: the loft stands on the block's face at one point. The
  intersection is empty, the difference is the loft (volume about 10.1704),
  and the union is two solids that touch there.

Certifying a shared row in the describer does not reach this pose.

- 2026-12-24 — dispatched: SECTARMS gave it to a lane (its log, 17:43Z), stacked on PR 10458. (SPLICE orchestrator)

## 2026-12-25: a cylinder standing under a loft that leans off its rim

From LATHE's lofted-wall lane
(`work/lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections.md`).
Here one wall is a cylinder and the other a spline, and the seam is smooth at
one point and a corner on either side of it.

- The loft: circles of radius 0.275 and 0.225 (two half turns each), swept by
  `sweep_body` at 13 stations and v-degree 2 along the tour's Klein spine
  (`demos/tour/tests/common/rim_tangent_loft.rs`), from z = 3.
- The cylinder: radius 0.275, z 2.5 to 3, on the same axis.
- The loft leaves the rim 1.24° off the axis, so its wall is tangent to the
  cylinder at the rim's (0, ±0.275).

`union` at ε 1e-9:

| Where the circles start | Main `33f0eec76`, a wall a quarter turn | One wall a half turn |
|---|---|---|
| 0° | builds, 13 faces | `LeverArm(Seam)`, `WedgeRead::Arm`, invalid |
| 90° | builds, 13 faces | builds, 9 faces |
| 45° | `LeverArm(Seam)`, `WedgeRead::Arm`, invalid | `EdgeUndescribed`, `TransversalityTube` |

It builds where a vertex stands on the tangent point, and refuses where that
point is inside an edge. Traced on main at 45°: the seam's middle is the
tangent point, both normals read parallel there, so the seam reads `Smooth`
and `describe_minted_edges` asks the must-carry rule, which reads no spline.

A second-order reading at that point does not settle this seam by itself: the
rest of the edge is a corner. The rim is a row of both walls.

- 2026-12-26 — still open on main at f6317dfb8d. The two stacked lofts of
  2026-12-24 refuse at the seam's lever arm, which
  `square_lofts_a_rounding_off_smooth_are_not_refused_at_the_rims_vertices`
  (`crates/sweep/tests/straight_lofts_stacked_on_a_shared_rim.rs`) holds.
  What is left is all of this row: the second-order reading, and the shared
  row stated for a seam that reads smooth.

## 2026-12-29: the stacked lofts build; what is left

`describe_edges`' `Smooth` arm describes a seam that is a side of both spline
walls' charts as the row they share, and asks it no second order. The stacked
pair of 2026-12-24 builds with that: every op, both orders, at 1e-6, 1e-9 and
1.37e-12, the upper loft turned over too, and the union is cut again across
its seam, leans, and stands as a void in a block. The row of 2026-12-26 that
held the refusal is gone, and `two_square_lofts_stacked_smoothly_unite` holds
the body in its place (`crates/sweep/tests/straight_lofts_stacked_on_a_shared_rim.rs`).

This row keeps the seams that are no such row:

- **A seam inside one wall's chart**, or along no side of it. It refuses at
  the must-carry rule as before, and
  `a_smooth_edge_inside_one_walls_chart_refuses`
  (`crates/topo/src/boolean/shared_row_smooth_rows.rs`) holds that.
- **A cylinder under a loft that leans off its rim** (2026-12-25, above): one
  wall is no spline, and the seam is smooth at one point alone. An ordinary
  body reaches it, so the row stays P0.
- **A block that touches a loft's smooth seam at a point**: a side read at a
  corner, which no description reaches.

Not run again here: the last two.

**Cured on `lathe/loft-exact-wall`** by neither: the seam turns there from
convex to concave, so it ends there. The Boolean cuts it before it is
described (`part_at_turns`, `crates/topo/src/boolean/ops.rs`), and all three
poses build. This row keeps the seams that are smooth all along.
