---
id: a-lens-closed-at-one-named-vertex-is-read-by-no-corner
kind: issue
title: A lens whose two tangent edges' ends the gate's point-key naming makes one vertex, each edge a loop closed on it, is read by no corner on either face, so the pair refuses Departure at once
status: closed
opened: 2026-12-15
priority: P0
cost: M
refs: [a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure, the-embedding-question-reads-two-vertices-on-one-point-key-as-one, a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner]
branch: embedcorner/lens-one-vertex
pr: 9520
closed: 2026-12-19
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

## The fix is a reading here

The naming is ratified. `docs/DESIGN.md` `[topology.tiers]`, in the
finished-body paragraph (lines 992–996 as of `ae76a86e0f`), says: "Where
a solid meets itself away from its shared edges and vertices, the op that
made the meeting says so: two vertices it knows to be one point share a
point key, and any other touch is its contact record ([topology.records]);
the gate never infers one. These, with the shared edges and vertices, are
the solid's **ties**." The sentence was written by PR 8574 (merge
`07f17395cb`, 2026-12-06; Ev on the PR: "i think this makes sense").
`git log -S'to be one point share a point key'` turns up nothing on its
first parent and the sentence on the merge. So at the gate, the lens's two
copies on one point key are one vertex.

The fix is EMBEDCORNER's: read a lens closed at one named vertex, which is
four wall ends at one vertex, each loop's two ends read from its own tie
as `lens_leaves` reads the two copies today. Leaving the copies unnamed
would revise a ratified rule. That would be Ev's call, and it is not
proposed.

## Untraced

The other witnesses on the moved row: the second body of
`verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms`
(Plane `1v1` against Cylinder `10v7` across `32v1`), and the 30
editor-core readings (`intent_s6_d_tangency.rs`,
`intent_s6_e_traced_on_a_face.rs`). Whether any of them is this shape has
not been read.
