---
id: a-face-recharted-onto-a-spline-patch-under-the-lift-is-spelled-four-times
kind: issue
title: Rechart a face onto a spline patch under the lift, edges as they stand, is spelled four times in topo's rows
status: open
opened: 2026-12-13
priority: P3
---


Found by PR 9145's review.

Four row fixtures in `topo` take a face built on an analytic surface and
re-label it onto a spline patch through
`Body::lifting_rechart_refusals_for_tests` and
`set_face_surfaces_describing`, leaving its edges as they stand:

- `crates/topo/src/boolean/face_reading_rows.rs` `spline_wall_face`
  (~1242): the unit wall onto the exact rational arc.
- `crates/topo/src/boxes.rs` `relabel` (~712): any face onto a given
  surface, for the box arms.
- `crates/topo/src/boolean/reduce.rs` `spline_sheet` (~9871, lift at
  ~9886): a cylinder sheet onto a bilinear patch.
- `crates/topo/src/boolean/reduce.rs` (~10096): the same move in a
  second fixture of that module.

Each spells the `Rechart::new(surface, face, true)` call, its lift and
its `// Lifts` comment on its own. One `test_support_fixtures` door
taking the body, the face and the patch would say it once, and would be
the one place to note what such a face does not do: its trim reads only
on its boundary (the face reading's interior crossings read
`Placed::Unplaced`), since its edges are not vouched on the chart.

Checked and not this shape: `curved_lane_spline_rows.rs`
`twin_on_the_carrier` (~327) and `cone_frame_rows.rs` `apex_pair`
(~752) re-label onto an analytic carrier, not a spline patch.

- 2026-12-18 (`sectcone/plane-cone-on-the-value`): `cone_frame_rows.rs` is
  deleted; its `apex_pair` lives on in `plane_cone_carried_rows.rs`.
