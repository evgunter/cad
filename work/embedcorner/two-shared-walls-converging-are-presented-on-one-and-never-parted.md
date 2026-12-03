---
id: two-shared-walls-converging-are-presented-on-one-and-never-parted
kind: issue
title: a cell holding two shared walls that converge with no vertex in reach is presented by one of them, its zero that one alone, so no separator parts the pair at any depth
status: parked
opened: 2026-12-02
priority: P0
cost: M
blocked_on: [a-plane-face-on-a-conics-plane-keeps-a-run-of-one-rounding-from-the-conics-arcs]
pr: 8064
branch: embedcorner/shared-walls
---

## Finding

Found by EMBEDCORNER's lane `embedcorner/converging-walls`
(2026-12-02), the remainder of
`a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes`.
That unit presents a cell holding two walls and no vertex by one of
them, the other decided on its face side (`beside_wall`,
`graph_beside`). Where both walls are shared with the partner, the
presentation's zero is the one read, and the other's points lie in the
part of `R` its sign is read strictly over; they are on the partner too,
so no separator takes opposite strict signs on the two faces there
(sound, never certified). The pair is presented on both sides and
splits unparted to depth 40.

## What a fix needs

The reading the unit's row named: the face's part of the cell between
two graphs over one axis, both of them its zero; for instance two
pieces cut by a level between the two graphs on the sheared axis
`graph_beside` reads (`Presentation::Pair`), each with one graph as its
zero, or a separator that vanishes on both.

## Evidence

Measured on `embedcorner/converging-walls-measure`:

- `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_builds_in_every_op`
  (11 E, 6 R): plane `7v5` × cylinder `10v1`, the ellipses `10v3` and
  `15v1` both shared; 2 asks unparted with both faces `Of(Curve)`, 4
  `Local` on both faces off the last arm.
- `split_section_rings::a_plane_through_a_seam_corner_is_one_section_face_per_half`
  (24 E, 4 R): the ellipses `11v3` and `17v1` both shared, unparted with
  both faces `Of(Curve)`.

## Trace (EMBEDCORNER's lane `embedcorner/shared-walls`, 2026-12-03)

Measured through the census door on main at `92d53f252` (harness
`embedcorner/shared-walls-measure`: each refusal's presentations and
local walls, the carrier arm's reads, each face's kept run, the step
`graph_read` refuses at), f64, opt-1 test build. Neither witness
refuses where this row says.

- **The seam corner** (24 Embedded, 4 Refused): one of its 4 refusals
  is a cell of this row's shape, the cylinder `7v1` against the plane
  `10v3`, both cells holding the arcs `11v3` and `17v1` of the cut's
  ellipse, both shared, no vertex. It is not unparted by the
  presentation: the plane's carrier signs the cylinder's one-wall
  presentation (`Departs::At(Negative, 0.16997)`; so the other arc is
  not in its `R`, where that carrier vanishes too), and `parts` refuses
  at an extent of `2.2e-16`, the plane section face's kept run. The
  other 3 refusals have a vertex in reach, and the plane face's kept
  run there is the same `2.2e-16`. All four are
  `a-plane-face-on-a-conics-plane-keeps-a-run-of-one-rounding-from-the-conics-arcs`.
- **The brick** holds no cell of this shape: in each of its 6
  refusals each face's cell holds one wall. 2 lever at the plane cap's
  kept run, `1.39e-17` (the same row); 4 meet no run of the arc in
  their columns on either axis
  (`a-cell-a-shared-curve-passes-beyond-its-corner-meets-no-run-in-its-columns`).

So "never certified" does not hold of the witnesses: the carrier arm
needs one face signed, and here each of the cylinder's columns is a
ruling, along which the plane's carrier is affine, so it vanishes at
most once in a column and the cylinder's one-wall reading is signed.

**The first shape this row names cannot be signed.** Two pieces cut by
a level between the walls on `graph_beside`'s sheared axis
(`Presentation::Pair`, each wall the zero of one) were built and pinned
on the branch (`da1124d17`, `05ee27b00`; reverted at `b5c5b68de`): the
pieces covered every sampled face point and held none of the other
wall, on a lune, on a periodic column axis with the wall stored a turn
off, and at a cell where only one wall's slope parts the two. But a
separator that vanishes on both walls vanishes twice in each column, so
by Rolle its derivative along the column vanishes between them, in one
piece or on the cut, and `sign_on` reads a curved zero by that
derivative over the whole piece. On a unit fixture (the floor's disc
between two arcs of one circle against the circle's cylinder) neither
piece was signed; on the seam witness the plane's two pieces read the
cylinder's rates `[−0.642, 4.4e-16]` and `[−0.642, 4.8e-16]`, unsigned,
and no verdict moved. The separators that vanish on both are every one
the departure lists for a cell near two shared edges: a carrier, a
conic's own plane; the graph separator reads one shared edge only.

**What remains, unwitnessed.** A pair in which both faces read both
walls across such a fold (a plane against a sphere or cone across two
arcs of one circle, no vertex in reach) is signed by no reading today.
Two shapes would read it, and the choice is a design question: three
pieces (one per wall, read by the derivative near it, and the middle
read by value, which needs a presentation of more than two pieces); or
one presentation between two curved zeros, signed by the separator's
second derivative along the columns being of one sign (strictly convex
along each column and zero at both walls, so of one sign strictly
between), which needs a margin argument the departure's lever does not
have yet. Parked on the run row: once it lands, the witnesses are
measured again, and this row closes if none is left.
