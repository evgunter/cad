---
id: the-gate-has-no-tie-reading-for-a-curved-edge-touching-a-face-at-a-point-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for a curved edge of one solid touching one of its faces at a point, and refuses SelfContactUnread (EdgeFaceOffPlanes)
status: open
opened: 2026-12-15
priority: P2
cost: M
refs: [the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid, the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid, the-gate-has-no-tie-reading-for-a-vertex-on-a-curved-or-tied-edge-inside-a-solid]
---

## Finding

An edge–face record of a curved edge that touches a face of its own solid at one point refuses at the gate as `SelfContactUnread { kind: EdgeFaceOffPlanes }`. `census::ties::slit_ends` reads only a line edge between planar faces (PR 8781's slit), and nothing reads a point touch of a curve on a face.

**Measured** (dumped on `embedgate/edge-point-ties`, from `cc4e2bca86` plus PR 9394). The rod on the plate is bridged holding every record of the first union. In `face_face_touch.rs` (`:157`), that union holds:
- `Edge(19v1)–Face(5v1)` and `Edge(20v1)–Face(5v1)`: the rod's two cap circles, each touching the plate's face `y = 2` at one point;
- `Face(5v1)–Face(10v1)`: the touch line.

The bridge swallows the top cap's point. The bottom cap's point, (0, 2, 0.25), is the touch line's other end. When this was dumped (before the crossing unit), the gate's unread kinds there were `[EdgeCrossing, EdgeFaceOffPlanes, FaceFace]`. With the crossing unit and HELDRECORDS' carry, the point meeting's kind is `EdgePointOffPlanes`. The gate reports one finding per solid (`validate::tie_refusals`), the point meeting's, so the other two are hidden.

The shape is a circle on a cylinder, touching a plane at a point inside the circle, with no vertex there. It is the edge–face analogue of the crossing row's point meeting: named, if at all, by the record and a door's decision.

## Next

Spec it after the crossing unit, whose point-meeting reading it would share, on a curved edge touching a face rather than another edge. With the cylinder widening (`the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point`), the circle's pieces lift on the cylinder face. Until then it refuses typed.
