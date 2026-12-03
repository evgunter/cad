---
id: the-spline-face-arms-boundary-pass-with-its-reach-dropped-reddens-no-row
kind: issue
title: spline_interior's boundary pass with its reach dropped reddens no row
status: open
opened: 2026-12-03
---


Found by the crossing-parameter unit's mutants (`a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge`, PR 7746), 2026-12-03.

`crates/topo/src/boolean/reduce.rs` `spline_interior` reads each meeting the spline-face arm found against the face's boundary through `crate::contain::placed_within_reach(Some(m.reach), …)` (the call that binds `on_rim`). With `Some(m.reach)` replaced by `None` there, so the meeting's point is read at the band alone, these all stay green: `topo` `--lib` `end_rule_rows`, `face_reading_rows`, `reach_rows`, `spline_face_rows`, `curved_lane_spline_rows`, `planar_lane_carrier_rows` (110 rows, the slow-set ones included).

`contain::reach_rows` pins `placed_within_reach` itself, at `f64` and `Interval`, and `face_reading_rows::a_spline_crossing_within_its_reach_of_the_trim_refuses` pins the composite's caller. No row holds a spline FACE's meeting whose box reaches the face's boundary, so this caller can lose its reach unseen.

What a row needs: a spline face and an edge whose meeting `isolate` boxes within the box's length (`speed · width`) of a trim edge, read through `spline_interior`: with the reach it refuses or reads the boundary, with the reach dropped it reads interior.
