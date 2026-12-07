---
id: the-gate-has-no-tie-reading-for-a-vertex-on-a-curved-or-tied-edge-inside-a-solid
kind: issue
title: The at-rest gate cuts no curved edge and no edge tied end to end at a vertex resting inside it, and refuses SelfContactUnread (VertexCurvedEdge, VertexTiedEdge)
status: open
opened: 2026-12-07
---


## Finding

The gate reads a confirmed vertex–edge record inside one solid as a tie only on a line edge that no record ties end to end to another (`census::self_ties`, `crates/topo/src/census/ties.rs`). The question cuts that edge's rim at the vertex's foot on its lifted line (`clearance::PointTies::cuts`, `crates/topo/src/clearance.rs`). Two cases still refuse:

- **A curved edge** refuses `SelfContactUnread { kind: VertexCurvedEdge }`. `PointTies::cuts` reads the cut's parameter with `Line::param`, and has no parameter for a point on a circle, ellipse or spline.
- **An edge in a class of edges tied end to end** refuses `VertexTiedEdge`. `boundary_of` names the class by its least edge, one rim with each edge's uses. A cut would need the parameter on the least edge's carrier, and each piece would need to keep every member's uses.

## Count

Measured on `embedgate/vertex-edge-ties` (PR into `embedgate/gate`), 2026-12-07: 0 tests refuse either kind in `topo` + `editor-core`, across every `ci`-profile test and the slit, keel, pinch and one-line groups with the slow set. Both are pinned: `census::ties::kind_rows` (a vertex on a drum's rim) and `record_ties::a_class_of_tied_edges_needs_a_record_for_every_pair`.
