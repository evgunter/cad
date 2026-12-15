---
id: a-two-solid-union-finishes-without-its-cap-circles-point-touch-records
kind: issue
title: A plate-and-rod union finishes with its cap circles' point touches on the plate unrecorded: the census lets an unrecorded curved point touch between two solids through
status: open
opened: 2026-12-15
priority: P1
cost: M
refs: [the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid, the-gate-has-no-tie-reading-for-a-curved-edge-touching-a-face-at-a-point-inside-a-solid]
---

## Finding

The touch-line spec's "to check" item (`the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid`) turns out true. Every record of an operation's result must be stated (D1: every pair whose interiors meet is recorded). Yet the plate ∪ rod union of `face_face_touch.rs` (`:157`) finishes holding only its face–face record:

- `u = plate ∪ rod` holds three records. Two are edge–face, the rod's cap circles `19v1` and `20v1`, each touching the plate's face `y = 2` at one point. The third is the face–face touch line.
- `keeping(&u.body, face_face(u.contacts()))` finishes `u`'s body again holding the face–face record alone (`face_face_touch.rs` `keeping`, which panics where the finish refuses). Both `a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it` (`:277`) and `a_cut_reads_the_records_its_tools_solids_hold` (`:957`) get past it and refuse only later, at the bridge union. So that finish passes.
- The two cap circles' point touches on the plate are then unrecorded, and they are between two solids, the plate and the rod. The census's search for touches between solids does not find a circle touching a plane at a point inside both cells, and the finish passes a meeting no record states.

P1: if true, it is a false Ok. The finish passes a body whose owed contact record is missing, which the ratified rule forbids: it never reads Ok on something unread (orchestrator 2026-12-15).

Seen through the test helper only: it was not dumped beyond the finish passing.

## Next

Confirm with a direct pin: finish `u` with the face–face record alone, and assert the census reports the two unrecorded point touches. Then find which census lane owns a curved edge touching another solid's face at an interior point.
