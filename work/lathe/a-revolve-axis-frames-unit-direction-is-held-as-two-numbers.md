---
id: a-revolve-axis-frames-unit-direction-is-held-as-two-numbers
kind: issue
title: The revolve's axis frame holds its unit sketch direction and its radial as bare Vec2s
status: open
opened: 2026-12-05
---


Found by the sweep of `boxfinish/unit-vec2` (the unit that made a
profile's recorded direction a `geom_core::UnitVec2` and typed
`RigidMotion::spun_onto`'s argument). In `crates/sweep/src/revolve/axis.rs`
`AxisFrame::dir_sk` is documented "Unit axis direction, sketch
coordinates" and held as a `Vec2`; `radial_of` turns it a quarter turn
("the unit radial direction ... for a unit axis direction") and
`AxisFrame::e_r` hands that out, and `turn_past` takes `toward` "a unit
vector" as a `Vec2`. The frame is turned with `spun_toward`, which
normalizes, so nothing builds wrong today; the claim is a comment.
`editor-core`'s `eval::wire::axis_heading` ("Unit by construction, up
to the rounding of the sine and cosine") is the authored side of the
same direction, `(cos h, sin h)`, which is `UnitVec2::of_angle`.

Repair shape: `dir_sk: UnitVec2<T>`, `radial_of` its quarter turn
(`UnitVec2::quarter_turn` reversed), `turn_past` taking `UnitVec2`, and
the frame turned with `spun_onto`.
