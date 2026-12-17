---
id: the-gate-has-no-tie-reading-for-a-curved-edge-touching-a-face-at-a-point-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for a curved edge of one solid touching one of its faces at a point, and refuses SelfContactUnread (EdgeFaceOffPlanes)
status: parked
opened: 2026-12-15
priority: P2
cost: M
refs: [the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid, the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid, the-gate-has-no-tie-reading-for-a-vertex-on-a-curved-or-tied-edge-inside-a-solid]
blocked_on: [the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point]
---

## Finding

An edge–face record of a curved edge that touches a face of its own solid at one point refuses at the gate as `SelfContactUnread { kind: EdgeFaceOffPlanes }`. `census::ties::slit_ends` reads only a line edge between planar faces (PR 8781's slit), and nothing reads a point touch of a curve on a face.

**Measured** (dumped on `embedgate/edge-point-ties`, from `cc4e2bca86` plus PR 9394). The rod on the plate is bridged holding every record of the first union. In `face_face_touch.rs` (`:157`), that union holds:
- `Edge(19v1)–Face(5v1)` and `Edge(20v1)–Face(5v1)`: the rod's two cap circles, each touching the plate's face `y = 2` at one point;
- `Face(5v1)–Face(10v1)`: the touch line.

The bridge swallows the top cap's point. The bottom cap's point, (0, 2, 0.25), is the touch line's other end. When this was dumped (before the crossing unit), the gate's unread kinds there were `[EdgeCrossing, EdgeFaceOffPlanes, FaceFace]`. With the crossing unit and HELDRECORDS' carry, the point meeting's kind is `EdgePointOffPlanes`. The gate reports one finding per solid (`validate::tie_refusals`), the point meeting's, so the other two are hidden.

The shape is a circle on a cylinder, touching a plane at a point inside the circle, with no vertex there. It is the edge–face analogue of the crossing row's point meeting: named, if at all, by the record and a door's decision.

## Parked

It waits on the circle widening (`blocked_on`). Orchestrator ruling, 2026-12-17.

## Spec

Branch `embedgate/edge-face-point`, off the gate after the crossing unit (PR 9545).

**The tie.** A confirmed edge–face record inside one solid whose edge touches the face at one point inside both is one shared vertex there, though no vertex is. This is the crossing unit's point meeting with a face in place of the second edge. The question cuts the edge's rim at its parameter on each of its faces, and punctures the face at the point. Both go under one minted name (`TiePoint::Meeting`). The sides are read over the edge's wedge and the face's disc, as at a vertex tied inside a face.

**The reading: one reader, widened.** Tier 3′ confirms such a record through `census::point::edge_face` (`crates/topo/src/census/point.rs:407`). It solves the touch's point and the edge's parameter (`Pose::Tangent`, the meeting's `place.solved()`), but returns only `Met`, `Stale` or `Pushed`. It is widened to return the point and the edge's parameter beside `Met`, and the gate takes them from it, solving nothing of its own. The confirm (`confirm_edge_face`) and the gate then read the pair through that one function, which a single-home pin holds, as for `edges_meet`.

**The name.** The record names the point, backed under D1 as every record is.
- **The decision.** The op that first makes an edge–face point record decides it at its door. In plate ∪ rod the record Edge(19v1)–Face(5v1) cites `Decided(1)`, a `VertexFusion` Meet of the face and the edge (HELDRECORDS' measurement, 2026-12-17).
- **Later ops carry it.** Every later op carries it as `Carried`, which D1 backs: no op mints a face (`Division::minted` holds only vertices and chords, and a division minting a face refuses in `ops.rs`), so an edge–face landing always keeps a piece that holds the old interior where the touch lies.

So the gate accepts a record that cites a decision of its own op or a record it carried in, and it checks the meeting by reading it again. It cannot follow a `Carried` citation back to the operand's decision: a body holds its own records, not its operands'. Whether the crossing unit's `EdgeMeetingUndecided` rule should do the same is an open question to the orchestrator (2026-12-17).

**The reader.** HELDRECORDS' widened `census::point::edge_face` and the free `census::edge_face_meeting(body, geo, (e, f), band, errors) -> Option<EdgeFaceMeeting<T>>` (`Nowhere | Along | AtVertex | Point(EdgeFaceTouch { point, at, margin })`, `point` and `at` in every build) are on `heldrecords/ef-point-meeting` at c9e37b3e09, not landed. This unit reads through them once they land, or takes them as a minimal reader PR.

**Refusals** (in `self_ties`'s edge–face arm, `crates/topo/src/census/ties.rs:230`, beside the slit), after the reading reads one point:
- `EdgeMeetingUnread`: the reading finds no touch, or not inside both (stale);
- `EdgeFacePointOffPlanes`: the edge is no line between planar faces, or the face is not a plane.

**Scope, and what builds.** Within the current cut and puncture (a line rim between planar faces; a planar face), **no valid point touch can build**:
- A curved edge touching a face bounds a curved face itself (the rod's cap circle bounds its cylinder wall). Its cut needs the circle widening, on a plane and on a cylinder (`the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point`).
- A line touching a face at one point is tangent to a curved face, which the question does not puncture.
- A line meeting a plane at one point crosses it: a self-intersection, whose sides refuse.

So this unit, on its own, gives the reading, the name and typed refusals, and builds nothing.

**Census bodies.** The two `face_face_touch` bodies hold the bottom cap's edge–face touch (0, 2, 0.25) behind the reported `EdgePointOffPlanes`. Its kind moves `EdgeFaceOffPlanes` → the reading's outcome there, and nothing visible moves.

**Pins.**
- A line tangent to a cylinder face at a point inside both: `EdgeFacePointOffPlanes`, decided or carried.
- The same moved off: `EdgeMeetingUnread`.
- The single-home pin: the confirm and the gate both read through `point::edge_face`.

**Mutants:**
- the scope before the reading;
- the gate solving its own point.

## Next

Spec it after the crossing unit, whose point-meeting reading it would share, on a curved edge touching a face rather than another edge. With the cylinder widening (`the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point`), the circle's pieces lift on the cylinder face. Until then it refuses typed.
