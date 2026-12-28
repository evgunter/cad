---
id: a-curved-faces-loop-that-crosses-itself-passes-tier-3
kind: issue
title: tier 3's self-meeting arm reads no loop of a face on a curved surface
status: closed
closed: 2026-12-28
opened: 2026-12-23
priority: P0
cost: M
refs: [the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges, validate-tier3-curved-boundary-containment]
---

Split from `the-loop-crossing-arm-skips-spiric-nurbs-and-periodic-edges`,
which keeps the planar half.

Tier 3's self-meeting arm (`crates/topo/src/loop_crossing.rs`, called from
`loop_crossing_errors` in `crates/topo/src/validate.rs`) runs on planes
alone. DESIGN `[topology.tiers]`, "one region per face", states the rule
for every face. `validate-tier3-curved-boundary-containment` named this
half and is closed (PR 6163, the region arm), which reads a loop's side
and not whether it meets itself away from a shared vertex.

What would close it: the sector reading about the surface's normal at the
meeting, which the corner arm already does at a pinch. A row: a cylinder
wall whose loop passes through one of its own vertices. A verb has made
such a body (the note of 2026-12-25 below).

- 2026-12-25 — **A verb reached it.** A triangular prism's whole top rim,
  filleted past the triangle's incircle, built until `band/round-rim-corner-carve`
  closed that at the blend
  (`a-triangles-whole-rim-filleted-past-its-incircle-builds-a-body-that-no-mesh-accepts`):
  each of the three bands is a face on a cylinder whose trim ran backwards,
  so its two seams crossed, and `validate_geometric` accepted the body where
  the mesh refused it. The chamfer of the same rim, whose bands are planes,
  was refused at the finish by this arm. The right triangle with legs of 1,
  1.5 high, at a radius of 0.3 is the witness: take out
  `closing::stay_open`'s call in `blend/surgery.rs` and it builds.
  It is P1 for that: the check that should have caught a wrong body said
  nothing of it.

**Evidence from SECTARMS' lane (2026-12-24).** A box with a pocket whose
mouth crosses itself, on a plane top and on a flat spline top, built by hand
through topo's Euler operators, passes `topo::finish` with a volume on both.
STEP import refuses both, `UnrecordedContact`, from the census it runs after
tier 3. A curved spline face has not been tried. The loop on a spline surface
stays here with the rest, by agreement with them.

## On a spline face (SECTARMS, PR 10291, 2026-12-24)

A spline face whose one loop crosses itself, or whose ring does, passes
every check there is and is given a volume and an area.

On a body: the block `[0.4, 1.6]² × [0, 1]` with its top a spline face,
and a face planted in the top over the closed walk (0.7, 0.6), (0.7, 1.1),
(1.2, 1.1), (1.2, 0.8), (0.5, 0.8), (0.5, 0.6), which crosses itself at
(0.7, 0.8). `topo::validate_geometric` answers `Ok(())` at ε = 1e-6, 1e-9
and 1e-12, and the measure answers a volume of 1.44 and an area of 7.68:
Green's sum counts the walk's two lobes with opposite signs, so each of the
two faces has a wrong area and the errors cancel in the body's. (The other
way round the walk, check 6 reads the ring's role inverted.)

The proof that a face's loops bound one region
(`crates/topo/src/spline_trim/loops.rs`, `loops_bound_a_region`) reads each
loop against every other and each loop's way round, not a loop against
itself. Its reader is the volume lane, for faces with rings; a face of one
loop is measured without it.

No verb is known to build such a loop on a spline face. The planar half is
in main (PR 9830).

### Owed

A typed refusal, in tier 3, of a spline face's loop that meets itself off
its shared vertices. `LoopsApart` reads two trees of pieces clear of each
other; a loop against itself is the same walk with each pair of neighbours
read at the corner they share.

- The block above is the row, for a ring and for the outer loop.

## What check 6 reads of it now (2026-12-24)

`topo::spline_trim::side` reads the side at a clear point, and before it
takes one it asks what the loops wind round at the other clear points **of
the same level of its search**. One that they wind round otherwise ends the
reading as `ChartSideUnread::NoOneRegion` (`side_rows`'
`loops_that_cross_read_no_side`, `one_edge_that_crosses_itself_reads_no_side`
and `a_bodys_loop_that_crosses_itself_reads_no_side`). **Check 6 refuses such
a face** (2026-12-25), as a defect: `ValidationError::SplineSideUnread` with
`SplineSideWhy::NoOneRegion`, whichever way its bit says
(`check_6_refuses_a_side_that_it_does_not_read`).

The first level is all that most faces are asked. Its points stand beside
the middle of each edge, or beside four places of a loop of one edge, on
either side, half way to the rest of the loops. The loops of a face share
256 such places.

**It is evidence and no certificate**, so this row stands. Not seen:

- **a narrow lobe.** Its point is half way into it, so a lobe under some 4ε
  wide has no clear one: a figure of eight whose second lobe is a square 4ε
  across reads the side of the first;
- **a lobe that holds none of the points**, being beside no place looked
  from;
- **two lobes that wind alike** (a loop run through itself the same way
  round), but where they overlap, by a winding of 2.

## On a cylinder, a cone and a sphere (OVOID, 2026-12-27)

**P0 for this**: a body that is wrong passes tier 3 and is given a volume, on
main (`82484eb79a`).

One face of one loop, planted by topo's Euler operators in the wall of a
solid between two rims, on iso lines of the wall's chart. `ε = 1e-9`, `f64`.
Two loops that cross themselves once:

- **the walk above**, whose lobes wind opposite ways, and
- **a loop run through itself the same way round**, over the corners (0, 0),
  (3, 0), (3, 3), (1, 3), (1, 1), (2, 1), (2, 2), (0, 2) of a chart's grid. It
  crosses at (1, 2), and winds twice round the square from (1, 1) to (2, 2).

| Wall | Lobes opposite | The same way round |
|---|---|---|
| cylinder | refused, `CycleOffFaceSide` | **`validate_geometric` answers `Ok(())`, the finish passes, volume π** |
| cone | refused, `CycleOffFaceSide` and `ChartSingularityNotAVertex` | **`Ok(())`, the finish passes, with a volume** |
| sphere | refused, `VolumeUncomputable` (`HoleArea`) one way round, by the sides the other | refused, `VolumeUncomputable` (`FaceArea` undecided) |

Each loop was run both ways round, and the better answer is in the table. A
plain loop beside them passes on all three. So the third case under "Not
seen" is met on a cylinder and on a cone: the face counts its square twice and
the wall about it leaves it out twice, and the body's volume is the sum. What
refuses the rest is a side or a measure that comes out wrong, and none of it
says that a loop crosses itself.

**A method that could serve these kinds is written.** A spheroid's measure asks
that no two edges of a face meet but at a vertex
(`crates/geom-brep/src/props/curved/spheroid/apart.rs`, PR 11774): two arcs of
circles are parted by a plane, or halved until one parts them, and a crossing
that is shown refuses as one. It reads circles of a sphere. A cylinder's and a
cone's edges are rulings and plane sections, which planes part alike. What it
would need there is an arc type for a ruling and an ellipse, and the length
that its band is asked in.

## Closed (2026-12-28)

The arm reads every face (`crates/topo/src/loop_crossing.rs`): two edges are
read in space, and the surface gives the normal alone. A seam is read against
the other edges too, with the face all round it. A crossing refuses
`LoopCrossesItself` on a cylinder, a cone, a sphere, a torus and a spline
wall (sweep's `edges_of_a_curved_face_that_meet`,
`a_body_with_a_ringed_spline_face_is_usable`). With `closing::stay_open`'s
call out, the triangular prism above is refused at the finish, each of its
three bands by name. Both loops of the table above are refused by name, on
every round wall.

Left, each refused undecided and none passed:
`two-edges-of-a-curved-face-that-leave-a-corner-along-one-ray-may-be-undecided`,
`a-loop-that-meets-itself-where-no-normal-is-read-is-undecided`.
