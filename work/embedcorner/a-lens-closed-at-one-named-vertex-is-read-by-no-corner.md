---
id: a-lens-closed-at-one-named-vertex-is-read-by-no-corner
kind: issue
title: A lens whose two tangent edges' ends the gate's point-key naming makes one vertex, each edge a loop closed on it, is read by no corner on either face, so the pair refuses Departure at once
status: open
opened: 2026-12-15
priority: P0
cost: M
refs: [a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure, the-embedding-question-reads-two-vertices-on-one-point-key-as-one, a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner]
---


## Finding

Traced by EMBEDCHART's lane `embedchart/concave-crease` (2026-12-15) on
main `ae76a86e0f` merged with `embedgate/gate` `02521bcdfc`, `--profile ci`
at opt-level 1. The trace is measurement only:
`origin/embedchart/concave-crease-measure` `149da776e4`, `CC_TRACE=<face>`.
It is a gate-landing blocker. On main the witness never reaches
`departure`: zero calls with every face traced.

**Witness**:
`split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal`
(`crates/sweep/tests/common/bores.rs`, tilt 0.2, azimuth 0, s = 1). It is
refused `Uncertified { 1v9, 2v5, Edge(6v1), Departure }` at the split's
finish (`ResultNotAtRest`). That is Cylinder `1v9` against Plane `2v5`
across the rim circle `6v1`, classed `Crease(Convex)`. It was filed under
a concave crease by shape only; it is not one.

**The naming.** Clearance's `PointTies` / `Named` names the touch point's
two copies as one vertex on both faces: `5v3 ⊇ {5v3, 6v3}`. After that:
- on the bore wall `1v9`, the rim circle `6v1` and the section ellipse
  `16v1` are each a loop closed on `5v3`, tangent there;
- on the cap `2v5`, the circle `6v1` is closed on `5v3`, and the chord's
  two lines `14v1` and `18v1` both leave `5v3`.

Tier 3's ties are there: each face's facts list six ties at `5v3`.

**The exit.** The refusal is at the first cell (each face's whole
window), with no split. Both faces are
`Structural(Vertices([5v3]))` from `unread_corners` (through
`present_posed`, and `beside_curve`), so the two are `stuck_together`.
`lens` finds no two quadric faces between the same two arcs, and the pair
refuses `Departure`.

**Why no corner reads it.** PR 8188's reading (`lens_leaves`, through
`present_line_corner` / `lens_graph` on the cylinder's parallel and
`present_plane_corner` on the plane's line) reads this lens at its two
copies of the touch point `P`, one end at each. Once the copies are one
name, the corner at `5v3` is four wall ends at one vertex, and no corner
reading takes it.

## Fork

Which of these to build is the owners' call. It was not weighed here.
- **Read a lens closed at one named vertex** (EMBEDCORNER): the lens
  reading takes the two loops' ends at the one name as the lens's two
  ends, each read from its own tie.
- **Leave a lens's copies unnamed** (EMBEDGATE,
  `the-embedding-question-reads-two-vertices-on-one-point-key-as-one`):
  the point-key class does not join the two copies where they are a
  lens's two ends.

## Untraced

The other witnesses on the moved row: the second body of
`verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms`
(Plane `1v1` against Cylinder `10v7` across `32v1`), and the 30
editor-core readings (`intent_s6_d_tangency.rs`,
`intent_s6_e_traced_on_a_face.rs`). Whether any of them is this shape has
not been read.
