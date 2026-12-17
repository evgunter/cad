---
id: the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for two edges of one solid meeting at a point no vertex names (crossing or touching), and refuses SelfContactUnread (EdgeCrossing)
status: closed
opened: 2026-12-07
priority: P1
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
closed: 2026-12-17
---



## Finding

The gate reads an edge–edge record inside one solid as a tie only where the two are line edges end to end on one segment (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). Two edges whose interiors cross at a point refuse `SelfContactUnread { kind: EdgeCrossing }`. No boundary names the crossing point, so the question has no shared vertex to read it as.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 0.
- Lane C's census counted edge–edge records together, about 23 workspace-wide, most in `sweep::all`. That number does not split crossings from spans.

## Measured: the two landing blockers (2026-12-15)

Two valid bodies, `face_face_touch::a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it` and `a_cut_reads_the_records_its_tools_solids_hold`, hold this kind: a line and a half circle tangent at (0, 2, 0.6), inside both edges. The diagnosis is in `the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid` (PR 9394 retypes their refusal from `EdgeCurve` to `EdgeCrossing`). HELDRECORDS' carry fix (`work/heldrecords/a-bridge-union-carries-a-touch-line-onto-two-edges-tangent-at-a-point-no-vertex-names.md`, branch `heldrecords/bridge-touch-end`) makes the door decide that meeting and cite the decision. They are P1 landing blockers, hence P1.

## Spec

Branch `embedgate/edge-point-ties`, off `embedgate/edge-curve-ties` (PR 9394); PR into `embedgate/gate` after 9394 and HELDRECORDS' carry fix land.

**The rule** (ratified text; the orchestrator's revised ruling, 2026-12-15). A crossing of two edge interiors has no bound, and its edge–edge record backs it (`crates/topo/README.md`, D1). No door mints a vertex there: one would be refused `JoinableVertexAtRest`. An op that cuts with many surfaces decides each such meeting at its door and cites that decision beside the record (the carry paragraph). So the tie point is named by the record and the door's cited decision. The gate reads the point the decision was taken on. It never names a point by a position it computes on its own.

**What a decision holds, and what the gate can see.** HELDRECORDS' door decision for two minted edges is a `Relation::Meet` row on the two edges (`ops.rs` `minted_meeting`'s edge–edge arm). Its margin is the one `census::edges_meet_at_a_point` decided the meeting by. A row holds cells, relation, site and margin, and no point. At rest, the landing's citation is `Backing::Decided(i)`, an index into the operation's own coincidences, which go back beside the body. The finished body's gate sees only the citation, never the row. So the reading is in two parts:

1. **The tie is named by the citation.** A confirmed edge–edge record whose two edges meet at a point is a point tie only where its cites hold a `Backing::Decided` next to its carried backing. That is the door's meeting decision (the carry writes one only for a minted meeting). A record with no such citation refuses with a new kind, `EdgeMeetingUndecided` ("two edges meeting at a point, with no meeting decision the record cites"). The two bodies get that kind until HELDRECORDS lands.
2. **The point is the one the decision was taken on**, read by the reader that took it: the census's own meeting reading (`edges_meet_at_a_point`'s readers, `ee_meeting` and `curved::interiors_meeting`). It is the one function the door decided with, on the same two edges. That reading gives the point and each edge's parameter there. The curved one already does (`Interior { point, params, overlap: false }`); the line one returns only a margin for `Meeting::Cross` and is to return its parameters as well.
   - The reading checks the decision. Where it does not find exactly one meeting inside both edges, off one carrier, the record refuses `EdgeMeetingUnread`: the decision is stale or false.
   - It never supplies a tie the record and citation do not state.
   - **The gate's reader is the door's reader: one function both call, not a copy**, pinned as one. The door's edge–edge arm (`ops.rs` `minted_meeting`) and the gate read the pair through the same `census` function, `edges_meet_at_a_point`. That function is extended to return the meeting's point and each edge's parameter beside its margin. A pin asserts that both callers reach that one function.
   - The point is no position the gate invents. It is the record's own cells' meeting, as tier 3′'s confirm reads it: tier 3′ already confirms every record by reading where its cells meet. The same reader at the same scalar is deterministic. So the decision row carries no point, and no schema change is needed (orchestrator, 2026-12-15).

**Tier 3′.**
- It confirms the record as now (`confirm_edge_edge`; a point meeting is read for its meeting alone).
- It reads the sides at the point as at a tied point: the solid's whole link there, for one material (`sweep_self_touch_points`, through the pointwise records, as PR 8729 does at a vertex on an edge).
- It keeps each face's run from the point, as at a vertex tie.
- New refusals:
  - `EdgeMeetingUndecided`, above;
  - `EdgeMeetingUnread` where the reading disagrees with the decision;
  - `EdgePointOffPlanes` for a decided point meeting where either edge is no line or circle, or bounds a face that is not a plane. The cut stays planar for this unit (lines and circles on planar faces, the standing scope; PR 8729's cut lifts pieces on planar faces only). The measured bodies' arc `42v1` bounds the rod's cylinder wall, so they go `EdgeMeetingUndecided` → `EdgePointOffPlanes`, not → build. The widening is its own row and the next unit: a circle rim on a cylinder face, its pieces lifted on carrier and span.

**The question.**
- It cuts each edge's rim at the decided point, for itself alone (the body keeps both edges whole), on each of the edge's faces.
- Both cuts go under one fresh class name, the pair's point name: a piece key's sibling, a vertex name past 2³¹ as `piece_key` mints edge names.
- The point is a shared vertex cell of the two edges' four faces (three here: the bridge's floor holds both).
- The pieces, the name and the cuts' order are 8729's `Cut`/`Lined`, with the cut's parameter taken from the reading above, never from a foot computed by the question.
- Two faces that hold the point with no edge of it in common (the bridge's floor against itself, pinched) meet at a shared vertex: the fan runs and the one-shared-vertex arm, as at a pinch.

**What else holds these two bodies** (dumped, 2026-12-15). The gate reports one finding per solid (`validate::tie_refusals`), so `EdgeCrossing` hides the solid's other unread kinds:
- with only the face–face record carried, the unread kinds are `[EdgeCrossing, FaceFace]`;
- with every record carried, `[EdgeCrossing, EdgeFaceOffPlanes, FaceFace]`.

The landed plate/rod touch line, `FaceFace` (a plane and a cylinder tangent along a line), has no tie reading at all (`the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid`). So **this unit, and the cylinder widening after it, do not build these bodies**. They also need a face–face tangent-line reading. This unit's pins on them assert the unread set, not the first finding.

**The edge–face end (the touch line's other end, (0, 2, 0.25)).** Not specced here. Dumped: it refuses `EdgeFaceOffPlanes`. It is filed as `the-gate-has-no-tie-reading-for-a-curved-edge-touching-a-face-at-a-point-inside-a-solid`.

**Typed refusals kept.**
- `EdgeCurve` for two edges along one carrier.
- `EdgeCrossing` keeps PR 9394's meaning only until this lands. Then it splits into `EdgeMeetingUndecided` (no cited decision) and the reading above. So `EdgeCrossing` can be retired, or kept for a decided meeting that fails the planar or circle restriction.

**Pins.**
- **Retired: PR 9394's pin** `face_face_touch::a_bridges_floor_pinched_at_the_rods_touch_refuses_as_an_unnamed_point_meeting` (now `…_refuses_its_decided_meeting_off_planes`). It asserted `[EdgeCrossing]`, an outcome this unit replaces. The unit moves it to `EdgeMeetingUndecided`, then to `EdgePointOffPlanes` once HELDRECORDS cites the decision. It asserts the finding the gate reports, `[EdgePointOffPlanes]`, not the solid's whole unread set (`FaceFace` is behind it): the gate reports one finding per solid, and a sweep test has no hook to the unfinished body.
- `face_face_touch`'s two bodies:
  - first pinned to `EdgeMeetingUndecided` (no cited decision on the gate);
  - with HELDRECORDS' fix merged, to `EdgePointOffPlanes` (the arc bounds a cylinder);
  - and to building once the cylinder widening lands. The original two tests go green then.
- A straight crossing: two line edges of one solid crossing inside a planar face, with a cited decision. Built by a Boolean whose tool's cut makes it, or set by hand at the question with the cut given. It reads `Embedded`, and with a block through the face elsewhere, `Crosses`.
- A fold at the decided point: two faces meeting there on one side. It must not read `Embedded`.
- A stale or false decision: the citation kept while the edges are moved so that the reading finds no meeting, or a meeting along one carrier. It refuses `EdgeMeetingUnread`.
- A record with no decision cited: `EdgeMeetingUndecided` (`kind_rows`).

- **One reader:** a pin that the door's edge–edge arm and the gate call the same `edges_meet_at_a_point`. It can be a test that a door-decided meeting and the gate's reading agree on point and parameters, or a single-home check.

**Mutants**, each red on a named pin:
- the citation unchecked: the undecided pin goes red;
- the point taken from a foot the question computes, in place of the reading: the stale pin goes red;
- the cut on one edge only;
- the sides unread at the point.

**Census to report.** Before = the gate head at branching; after = this branch:
- the ci profile, the named groups with the slow set, and `union_flush`;
- `sweep::all` `face_face_touch::` run whole, and the closure's 33 `sweep::all` gate reds, re-run;
- the kinds that move;
- no test moving from built to refused.
