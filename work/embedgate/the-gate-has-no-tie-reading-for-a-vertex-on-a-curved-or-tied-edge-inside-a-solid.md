---
id: the-gate-has-no-tie-reading-for-a-vertex-on-a-curved-or-tied-edge-inside-a-solid
kind: issue
title: The at-rest gate cuts no edge off two planes and no edge tied end to end at a vertex resting inside it, and refuses SelfContactUnread (VertexEdgeOffPlanes, VertexTiedEdge)
status: open
opened: 2026-12-07
---


## Finding

The gate reads a confirmed vertex–edge record inside one solid as a tie only on a line edge between two planar faces that no record ties end to end to another (`census::self_ties`, `crates/topo/src/census/ties.rs`). The question cuts that edge's rim at the vertex's foot on its lifted line (`clearance::PointTies::cuts`, `crates/topo/src/clearance.rs`). Each piece is read off its carrier and span alone, as a plane reads a rim. It carries no chart image or row, and its face lists no outer-loop walk. Two cases still refuse:

- **An edge that is no line between planar faces** refuses `SelfContactUnread { kind: VertexEdgeOffPlanes }`. That covers a curved edge, and a line edge bounding a curved face (a ruling). `PointTies::cuts` reads the cut's parameter with `Line::param`. A curved face reads its rims' chart images and rows, so each piece would need its own image cut at the foot and its row restricted to its sub-span. It would also need the outer loop's walk to list the pieces in the loop's order. Each of these needs a pin on a curved face; topo has no solid fixture with a line edge on a cylinder.
- **A vertex inside a curved face** refuses `VertexCurvedFace`. That case is on `embedgate/vertex-face-ties`, the vertex–face unit. The question punctures a plane or a cylinder (`census::ties::reads_inside`; the cylinder since 2026-12-23, `the-gate-has-no-tie-reading-for-a-vertex-on-a-face-inside-a-solid`), so it is a sphere, a cone, a torus and a spline that still refuse. A puncture on a curved face needs no chart point. It is a vertex of the lifted boundary on no rim, so no chart walk passes through it. The pair is parted at it by the face's own carrier in space, which the face lies on whole, so the vertex's point in space is enough.
- **An edge lying in a face, either of them curved** (`embedgate/edge-face-ties`), refuses `EdgeFaceOffPlanes`. `sweep::all`'s `reach_continuation::a_covered_touch_no_vertex_splits_answers_in_both_orders` (the comb, A ∪ B) refuses this way, where it refused `EdgeFace` before.
- **An edge in a class of edges tied end to end** refuses `VertexTiedEdge`. `boundary_of` names the class by its least edge, one rim with each edge's uses. A cut would need the parameter on the least edge's carrier, and each piece would need to keep every member's uses.

## Count

Measured on `embedgate/vertex-edge-ties` (PR into `embedgate/gate`), 2026-12-07: 0 tests refuse either kind in `topo` + `editor-core`, across every `ci`-profile test and the slit, keel, pinch and one-line groups with the slow set. Both are pinned: `census::ties::kind_rows` (a vertex on a drum's rim; the curved-face case has no pin) and `record_ties::a_class_of_tied_edges_needs_a_record_for_every_pair`.
