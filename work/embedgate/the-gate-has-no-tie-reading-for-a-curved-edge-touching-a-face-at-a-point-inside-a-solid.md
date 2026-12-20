---
id: the-gate-has-no-tie-reading-for-a-curved-edge-touching-a-face-at-a-point-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for a curved edge of one solid touching one of its faces at a point, and refuses SelfContactUnread (EdgeFaceOffPlanes)
status: parked
opened: 2026-12-15
priority: P2
cost: M
refs: [the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point, the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid, the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid, the-gate-has-no-tie-reading-for-a-vertex-on-a-curved-or-tied-edge-inside-a-solid]
blocked_on: [a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body]
---

## Finding

An edge–face record of a curved edge that touches a face of its own solid at one point refuses at the gate as `SelfContactUnread { kind: EdgeFaceOffPlanes }`. `census::ties::slit_ends` reads only a line edge between planar faces (PR 8781's slit), and nothing reads a point touch of a curve on a face.

**Measured** (dumped on `embedgate/edge-point-ties`, from `cc4e2bca86` plus PR 9394). The rod on the plate is bridged holding every record of the first union. In `face_face_touch.rs` (`:157`), that union holds:
- `Edge(19v1)–Face(5v1)` and `Edge(20v1)–Face(5v1)`: the rod's two cap circles, each touching the plate's face `y = 2` at one point;
- `Face(5v1)–Face(10v1)`: the touch line.

The bridge swallows the top cap's point. The bottom cap's point, (0, 2, 0.25), is the touch line's other end. With the circle cut (PR 9562), the gate's reported finding on those bodies is the line–arc meeting's, `EdgeMeetingTangent` at (0, 2, 0.6). The gate reports one finding per solid (`validate::tie_refusals`), so the edge–face touch at (0, 2, 0.25), still `EdgeFaceOffPlanes`, and the touch line's `FaceFace` sit behind it.

The shape is a circle on a cylinder, touching a plane at a point inside the circle, with no vertex there. It is the edge–face analogue of the crossing row's point meeting: named, if at all, by the record and a door's decision.

## Parked

It waits on the second-order reading at a shared vertex (`blocked_on`: `a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body`). Every valid touch of an edge on a face at one point inside both is a tangency (below), so until the question reads a second-order parting, the unit would build the reading, the name and the typed refusals while every valid touch still refused. That alone is not worth landing (orchestrator ruling, 2026-12-20).

## Spec

Branch `embedgate/edge-face-point`, off the gate after the circle cut (PR 9562) and the second-order reading.

**The tie.** A confirmed edge–face record inside one solid whose edge touches the face at one point inside both is one shared vertex there, though no vertex is. This is the crossing unit's point meeting with a face in place of the second edge. The question cuts the edge's rim at its parameter on each of its faces, and punctures the face at the point. Both go under one minted name (`TiePoint::Meeting`). The sides are read over the edge's wedge and the face's disc, as at a vertex tied inside a face.

**Every valid touch is a tangency.** An edge that meets a face at one point inside both, crossing it at first order, passes through it: a self-intersection, whose sides refuse. So a valid touch is tangent, the edge and the face parting only to second order there. For the rod's cap, the cap disc parts from the plate as `x²/2`, as the drum's top parts from the tangent wedge's face. Granted as a tie, such a touch would be read by the question's shared-vertex departure, which reads first order only, and it would name a crossing that is not there: a false certified `Crosses` on a valid body (`work/embedgate/a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body.md`). So the tie refuses `EdgeFaceTangent` wherever the touch is not shown to part at first order, as `EdgeMeetingTangent` refuses a tangent meeting of two edges (`census::ties::crosses_at_first_order`). Once the second-order reading lands, the tangent touch is granted where that reading parts the faces.

**The reading: one reader, widened.** Tier 3′ confirms such a record through `census::point::edge_face` (`crates/topo/src/census/point.rs:407`). It solves the touch's point and the edge's parameter (`Pose::Tangent`, the meeting's `place.solved()`), but returns only `Met`, `Stale` or `Pushed`. It is widened to return the point and the edge's parameter beside `Met`, and the gate takes them from it, solving nothing of its own. The confirm (`confirm_edge_face`) and the gate then read the pair through that one function, which a single-home pin holds, as for `edges_meet`.

**The reader** is HELDRECORDS' widened `census::point::edge_face` and the free `census::edge_face_meeting(body, geo, (e, f), band, errors) -> Option<EdgeFaceMeeting<T>>` (`Nowhere | Along | AtVertex | Point(EdgeFaceTouch { point, at, margin })`, `point` and `at` in every build). It is on `heldrecords/ef-point-meeting` at `c9e37b3e09`, WIP and not landed. This unit reads through it once it lands, or takes it as a minimal reader PR first.

**The name.** The record names the point, backed under D1 as every record is: a decision of its own op, or a record of an input it carries in. The gate checks the meeting by reading it again, so a record whose edge and face no longer touch there names no tie. This is the rule PR 9551 settled for point meetings of two edges, which accepts a carried record whatever backs it.
- **The decision.** The op that first makes an edge–face point record decides it at its door. In plate ∪ rod the record Edge(19v1)–Face(5v1) cites `Decided(1)`, a `VertexFusion` Meet of the face and the edge (HELDRECORDS' measurement, 2026-12-17).
- **Later ops carry it** as `Carried`. No op mints a face (`Division::minted` holds only vertices and chords, and a division minting a face refuses in `ops.rs`), so an edge–face landing always keeps a piece that holds the old interior where the touch lies.

**The puncture at a minted name.** The question punctures a planar face only at a vertex today: `RecordTies::on_faces` is `Vec<(VertexKey, FaceKey)>` (`crates/topo/src/rest_facts.rs:203`), and `clearance::PointTies` and `boundary_of`'s puncture path read a vertex there. The touch has no vertex, so the puncture is keyed by a `TiePoint` (`TiePoint::Meeting`, minted as `MeetingTie`'s is), as the circle cut keys an edge's cut. This changes `rest_facts`, `PointTies` and the puncture in `boundary_of`, and depends on the reader above landing first.

**Refusals** (in `self_ties`'s edge–face arm, `crates/topo/src/census/ties.rs:230`, beside the slit), after the reading reads one point:
- `EdgeMeetingUnread`: the reading finds no touch, or not inside both (stale);
- `EdgeFacePointOffPlanes`: the edge is one the question cannot cut (`census::ties::cuttable`: a line or a circle whose faces are planes, or cylinders on which it is a coordinate line), or the face is not a plane (the question punctures only a plane);
- `EdgeFaceTangent`: the touch is not shown to part at first order, which until the second-order reading is every valid touch (above).

**Scope, and what builds.** The edge side is the circle cut's `cuttable`: the rod's cap circle passes (a circle on the cap plane, and a coordinate circle of the wall). The face side stays a plane. Within that scope:
- A line touching a face at one point is tangent to a curved face, which the question does not puncture: `EdgeFacePointOffPlanes`.
- A line or circle meeting a plane at one point at first order crosses it: a self-intersection, whose sides refuse.
- A circle tangent to a plane at one point inside it (the rod's cap) is the case the unit is for: `EdgeFaceTangent` until the second-order reading, then a tie.

**Census bodies.** The `face_face_touch` bodies hold the bottom cap's edge–face touch (0, 2, 0.25) behind the reported `EdgeMeetingTangent`. Its kind moves `EdgeFaceOffPlanes` → `EdgeFaceTangent` (or, with the second-order reading, a tie), and nothing visible moves until the line–arc meeting at (0, 2, 0.6) is read too.

**Pins.**
- A line tangent to a cylinder face at a point inside both: `EdgeFacePointOffPlanes`, decided or carried.
- A circle rim tangent to a plane at a point inside both (the rod's cap on the plate): `EdgeFaceTangent`, decided or carried; with the second-order reading, a tie that reads `Embedded`, and `Crosses` untied.
- The same moved off: `EdgeMeetingUnread`.
- The sides at such a point: the cap plane holds one curved edge there and the plate holds the point. The drum tangent's sides read clean with one edge held in each face (`record_ties`), but `link::FaceSector::cleared` refuses two edges held at once (`work/embedgate/tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face.md`), so pin that this one reads.
- The single-home pin: the confirm and the gate both read through `point::edge_face`.

**Mutants:**
- the scope before the reading;
- the gate solving its own point;
- the tangent check dropped.

## Next

Wait on the second-order reading. Then land HELDRECORDS' reader (or a minimal reader PR), then this unit: the reading, the name, the puncture at a minted name, and the tie where the second-order reading parts the faces.
