---
id: a-critical-point-placed-out-leaves-the-boundary-is-spelled-four-times
kind: issue
title: The rule 'a carrier's critical point placed definitely Out leaves the boundary as the bound' is spelled four times in cover.rs
status: open
opened: 2026-12-06
priority: P3
refs: [8186]
---


Found by the review of PR 8186's axial pass (its S1).

`crates/topo/src/cover.rs` reads one fact four times: where a
carrier's critical point is placed definitely `Out` of a face
(`contain::curved_face_placement`), the face's extreme that way is on
its boundary. The four places are `face_nearest` (the pierce or foot
placement), `face_extreme_points` (the session box's inside read),
`pole_side` / `face_cover_toward` (a sphere's pole along an aim) and
`face_support_along` (a face's support, PR 8186). Each has its own
`matches!` on `CurvedPlacement::Trim(Some(FaceContainment::…))` inside
`constraint(…)`. `face_support_along` generalises `pole_side` (any
crest, any direction) and did not replace it.

The class to check beside them: `separating::support_along`
(`crates/topo/src/separating.rs`), the crate's other "support along a
direction", which reads covers; and `boolean/reduce.rs`
`vertex_face_side`.

## What would close it

One reading of "a crest placed off the face" that the four call, or a
written reason each needs its own; and a verdict on the two other
readers.
