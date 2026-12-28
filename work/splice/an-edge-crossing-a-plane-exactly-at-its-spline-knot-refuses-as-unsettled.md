---
id: an-edge-crossing-a-plane-exactly-at-its-spline-knot-refuses-as-unsettled
kind: issue
title: A lofted strut that crosses a plane exactly at its own interior knot refuses SplineCrossingUnsettled, Floor
status: closed
opened: 2026-12-24
priority: P0
cost: M
closed: 2026-12-24
refs: [an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses]
---

A loft of four stations, radii (or half-widths) 1, 1.4, 1.4, 1 at
`z = 0, 1, 2, 3`, degree 2, has one interior knot, at `z = 1.5`.
`topo::subtract` and `topo::intersect` with a brick whose lower face is
`z = 1.5` refuse, round and square alike, at ε 1e-9:

```
SplineCrossingUnsettled { operand: A, edge: EdgeKey(5v1), face: FaceKey(2v1), face_of: B, why: Floor }
```

A brick from `1.5 ± 1e-7` builds both, and `topo::split` on PR 10365's branch
cuts both at 1.5. The five-station loft (1, 1.4, 1, 1.4, 1) builds at its own
knot `z = 1.5`. The strut crosses the plane there at a slope and touches
nothing, so the refusal's words (`it may touch the face, run along it, or
cross it more than once`) do not describe it.

## Cause

Found on PR 10531's branch. The whole edge reads right, one crossing, at every
offset tried. The boolean then splits it there, and a spline edge **split
within some 10 ε of a knot of its carrier** has a half that reaches just past
the knot, with an end piece that lies wholly in the band. The walk of
`geom_brep::curve_face::composite` reads that piece alone and refuses. On the
rail by itself, at ε 1e-6, 1e-9 and 1e-12:

| the crossing stands off the knot by | the two halves |
|---|---|
| nothing | both read |
| one to four units of rounding | `Floor` on the half that holds the knot |
| 0.3 ε | `Tangency` (`Floor` at 1e-12) |
| 3 ε | `PastTheBand` |
| 30 ε | both read |

So whether a cut at the knot's height builds rests on how the crossing's
parameter rounds, and a cut at any angle that crosses an edge there should
refuse too.

**Repair:** read an end piece that lies in the band together with the piece
past the knot, as the walk does where two pieces meet at a knot inside the
span.

## Poses

By `subtract` and `intersect`, each with the brick on either side of the cut.

| loft (degree 2) | cut | answer |
|---|---|---|
| round, 4 stations as above, sections of 2, 4, 5, 6 or 8 arcs, first corner on +x; 4 arcs turned 0.3 rad | level, `z = 1.5`, ε 1e-9 | `Floor` |
| the same, 4 arcs | the same, ε 1e-6 | `Floor` |
| the same, 3 arcs | level, at the knot and one ulp above, ε 1e-9 | builds |
| the same, 3 arcs | one ulp below | `Floor` |
| the same, 3 arcs | 0.3 ε above or below | `Tangency` |
| the same, 4 arcs | some 10, 500 and 2000 ε above the knot, ε 1e-9 | builds |
| the same, 4 arcs | one ulp above or below | `Floor` |
| the same, 4 arcs | tilted, normal (0.3, 0, 1), through the knot, ε 1e-9 | `Floor` |
| square, 4 stations | level, at the knot, ε 1e-6 | `Floor` |
| square, 5 stations | level, at a knot, ε 1e-6 and 1e-9 | `Floor` |

The 5- and 6-arc sections, the turned one and the heights beside the knot
were read on main of 2026-12-23 or 24, and not all on one commit.

A pocket in the side of a straight barrel (`barrel_solid`, brick x 0.7..3,
z 0.3..0.7, y 0..0.3) stops at the same refusal with the operands the other
way (`operand: B, face_of: A`). It may be another cause. From y = -0.01 it
refuses `UnpairedLooseEnds { count: 4 }`, and from y = 0.02 it escalates at
`LeverArm(Seam)`, margin `Invalid`.

## Priority

P0: a level cut at mid-height of a loft that is the same above and below is a
normal cut of a normal body.

## Done when

Every loft of the table, cut at its knot at ε 1e-6, 1e-9 and 1.37e-12, gives
two halves whose volumes sum to the loft's.

**Closed** by PR 10365: the walk joins the pieces that lie within the band
whole to the run at the span's end, or at the knot, that they carry on the
same way (`curve_face/composite/walk.rs`, `EndRun`), and an edge's sliver of
a knot span is read or left out by choice (`contact.rs`, `spans_within`).
On main 1ac9d0096e every level cut of the table builds at the three ε, its
halves' volumes summing to the loft's. Rows: `composite::knot_run_rows`,
`a_leaning_wall_cut_a_few_eps_from_its_knot_is_two_halves`. Two poses go on
as rows of their own: a tilted cut through the knot
(`work/sectarms/a-tilted-cut-through-a-lofts-knot-refuses-at-the-least-eps.md`),
which refuses at 1.37e-12 alone, and the barrel's pocket
(`work/sectarms/a-brick-edge-on-a-closed-spline-walls-seam-or-beside-it-refuses.md`).
