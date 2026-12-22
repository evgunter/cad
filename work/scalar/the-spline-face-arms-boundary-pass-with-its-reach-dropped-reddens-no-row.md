---
id: the-spline-face-arms-boundary-pass-with-its-reach-dropped-reddens-no-row
kind: issue
title: spline_interior's boundary pass with its reach dropped reddens no row
status: closed
opened: 2026-12-03
priority: P1
closed: 2026-12-03
---


Found by the crossing-parameter unit's mutants (`a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge`, PR 7746), 2026-12-03.

`crates/topo/src/boolean/reduce.rs` `spline_interior` reads each meeting the spline-face arm found against the face's boundary through `crate::contain::placed_within_reach(Some(m.reach), …)` (the call that binds `on_rim`). With `Some(m.reach)` replaced by `None` there, so the meeting's point is read at the band alone, these all stay green: `topo` `--lib` `end_rule_rows`, `face_reading_rows`, `reach_rows`, `spline_face_rows`, `curved_lane_spline_rows`, `planar_lane_carrier_rows` (110 rows, the slow-set ones included).

`contain::reach_rows` pins `placed_within_reach` itself, at `f64` and `Interval`, and `face_reading_rows::a_spline_crossing_within_its_reach_of_the_trim_refuses` pins the composite's caller. No row holds a spline FACE's meeting whose box reaches the face's boundary, so this caller can lose its reach unseen.

What a row needs: a spline face and an edge whose meeting `isolate` boxes within the box's length (`speed · width`) of a trim edge, read through `spline_interior`: with the reach it refuses or reads the boundary, with the reach dropped it reads interior.

**Closed 2026-12-03 (PR 7746's fix pass).** The reading is factored out as `boolean::reduce::meeting_on_rim`, the one call `spline_interior` makes for each meeting, and `spline_face_rows::a_spline_face_meeting_is_read_against_the_rim_for_every_parameter_of_its_box` pins it: a meeting two escalations from the sheet's straight edge is clear with an `f64` walk's box and escalates with a box three escalations long. With the reach dropped in `meeting_on_rim` the long box reads clear and the row is red. The row states its reach through the solved door and not through `isolate`: an `f64` walk's box is some `10⁻¹⁵` m long, which no fixture brings to the band, so the shape this row first asked for (a real box within its own length of a trim edge) has no fixture at `f64`. The same pass made the arm's reach its check's: `spline_face::settle` admits no parameter outside the box (`admit_in_box`; row `spline_face::rows::a_meetings_check_admits_no_parameter_outside_its_box`).
