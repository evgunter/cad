---
id: the-line-torus-door-misses-silently-within-the-band
kind: issue
title: The line × torus root door answers a silent Miss on a line passing within the zero band of the torus: its count-0 Miss is decided on the quartic's discriminant, not on a clearance
status: closed
opened: 2026-11-23
priority: P1
cost: M
refs: [a-torus-touch-at-a-definite-non-elliptic-point-refuses-r-tan, line-torus-roots-may-certify-noise-when-the-line-origin-is-far]
closed: 2027-01-02
pr: 12486
---


Found by ORBIT's torus-touch build (branch `orbit/torus-touch-build`),
auditing the root doors the section certificate's touch leans on.

## What the touch needs of a door

The touch (`boolean::section_cert`, "A touch") clears a tangency on a
silent pair when one point of its locus places `Out` of a face. Its
argument needs the sweep to record or refuse every edge that comes
within about `2m` of the other carrier over the other face (`m` the
touch's decided margin, `2m ≤ 4ε`): premise S′. A door that answers
`Miss` (no event) on an edge that close breaks it. A door is safe when
its silent answer is a clearance decided past the band's escalation
`Kε`.

## Measured (ε = 1e-9, K = 10; donut `R = 2`, `r = 0.5` about y)

Lines passing a gap `g` above the outer equator's top `(0, 0, 2.5)`,
read by `geom_brep::curve_face::line_quadric::line_quadric_roots`:

| direction | g = 0 | 1e-11 | 5e-10 | 2e-9 | 4e-9 | 9e-9 | 2.4e-8 |
|---|---|---|---|---|---|---|---|
| along the axis (y) | Tangency | **Miss** | **Miss** | **Miss** | **Miss** | Miss | Miss |
| in the midplane (x) | Tangency | Tangency | escalates | escalates | **Miss** | Miss | Miss |
| generic (1, 0.6, 0) | Tangency | Tangency | **Miss** | **Miss** | **Miss** | Miss | Miss |

The count-0 `Miss` is read off `depressed_quartic_roots`'s sign algebra:
`Δ` decided `Positive` and `p` or `D` positive. `Δ/lever¹¹` scales as
the gap times the product of the other root separations, which for an
axis-parallel line is about `2300·g` here, so it is decided at a gap of
`ε/100`. It is a decision about the count, never a length of clearance.

A short segment 4ε to 9ε inside the solid below the top answers two
certified roots past its span, which `reduce.rs`'s both-ends-inside
torus arm reads as no event (`NoInterior`).

Every other door the touch leans on holds: circle × torus, circle ×
sphere, circle × wall and circle × plane answer a tangency within ε,
escalate in the sliver and miss only past `Kε` (2.4e-8 here); line ×
wall and line × sphere (the belly branch's doors) likewise, their `Miss`
a discriminant decided as a depth in metres.

## Why it matters

The merged elliptic torus touch already leans on S′ along the line ×
torus door (a brick's edge beside an off-face plane touch), and the
near-band touch leans on it more widely: at a saddle the carriers cross
along the touch's lobes, so the edge that parts a section component
from the touch's point may stand just outside the solid, where this door
goes silent.

## The fix it wants

The line × torus door's silent answers decided as a clearance in
metres: a `Miss` or a `NoInterior` that stands as a decided gap
between the segment and the tube past `Kε` (for example the residual's
extreme over the span, read as a length), with the count-0 sign algebra
kept for counting only.

## 2026-12-01 — a glued coaxial circle leans on S′ too (TANG, `tang/circle-locus-arm`)

The glue door now glues a coaxial pair tangent along the circle its
pose reading certifies, a torus against a sphere, a cylinder or a plane
among them, and the no-crossings section pass answers such a pair
without its section's R-tan. That answer needs S′ beside the circle.
Measured: a sleeve sector whose inner wall is the donut's outer
equator's coaxial tangent, moved `0.2ε` and `0.5ε` off coaxial, and the
D-pin poses of `torus_touch_off_faces::a_parallel_touch_off_its_exact_pose_refuses`,
built every op with the walls' face–face record and no edge–face record
of the sector's end ruling, which stands within the band of the torus.
So the glue door glues no circle whose torus face has a straight edge
(or any edge that is not a circle) of the other operand within reach of
its core (`boolean/glue.rs`, `decided_glue`, `curve_beside_a_torus`),
and those poses refuse typed as on main. When this row lands, the guard
can admit lines; an ellipse or a spline is still held by
`tang/an-elliptic-edge-beside-a-glued-torus-circle-refuses-as-a-classification-invariant`'s
finding.

## Read 2026-12-26 (nothing run)

- The cause reads the same on main. `depressed_quartic_roots`
  (`crates/geom-brep/src/quartic.rs`) returns `Roots::Miss` as soon as the
  count is 0, from the signs of `Δ`, `p` and `D`, with no length read.
- The pose does not catch it first. The line arm in `curve_face/pose.rs`
  answers `Pose::Isolated(Formed::LineTorus)` for every line and torus: it
  has no `Apart` and no `Tangent` there, as it has for a wall or a sphere.
- `curve_face::cross` has the gap as well as `line_quadric_roots`: both call
  `line_method`, whose torus arm turns the `Miss` into a closed, empty root
  list with no window (`Walked::of_core`). The sweep's `wall_crossing`
  (`reduce.rs`) now reads `cross`.
- `line_torus_roots` has other callers that this row does not name: the ray
  casts in `topo::solid_contain` (two places) and `spiric_plane.rs`. A
  clearance put in the shared core reaches them; one put in the line arm's
  pose or in `line_method` does not.
- The guard this row says can be lifted is still in `decided_glue`'s file, as
  the closure `curve_beside_a_torus` (`boolean/glue.rs`).
- Next step: choose where the clearance is read, with those callers in view.

## 2026-12-26: a boolean builds past it (SECTARMS)

Run on main `261d6812d4c`. A lofted solid's straight edge, 0.18 m long, stands
`k` ε outside a donut at its middle (ring radius 0.137 m, tube 0.1 m, the
nearest point 29° above the tube's equator), clear at both ends; the solids
overlap elsewhere, where the loft's wall crosses the tube.

| `k` | the six ops, at ε 1e-9, 1e-6 and 1.37e-12 |
|---|---|
| ±0.3, ±0.6, and −0.9 to −9 | refuse, `CurvedPierceEscalated`, `TorusRoots` |
| +0.9, +1.01, +3, +9 | all build |

The margin reads the gap about 16 times too long (at 1e-9, 9.5e-9 for a gap of
0.6 ε), so 0.9 ε is past the band. The volumes are right and tier 3′ passes, on
a body whose edge stands within ε of the torus with no contact on record
(`ContactRecords` is empty at +0.9 ε in ∪ and ∩). The same dip off a plane
puts its touch on record in ∪, and off a cone refuses.

## Closed 2027-01-02

A line's crossings of a torus are now read on the line's own distance to the
tube (`crates/geom-brep/src/curve_face/torus_turns.rs`): the places where it
turns, three at most, and the side of the tube at each, a decided length. No
quartic is formed.
So a silent answer is a clearance in metres, decided at the line's nearest turn.
Over the three directions of this row's first table, 400 lines each, a line
within 9 ε of the tube is refused on either side of it, and from 12 ε every one
is answered. The guard in `glue.rs` is not lifted here: that is
`the-line-torus-guard-refuses-buildable-coaxial-cylinder-torus-poses`.
