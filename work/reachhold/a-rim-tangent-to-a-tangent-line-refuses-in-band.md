---
id: a-rim-tangent-to-a-tangent-line-refuses-in-band
kind: issue
title: A round bore whose rim is tangent to the line its face touches a wall along refuses Census(Touch), since the rim leaves the wall past second order
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Left by `reachhold/line-touch-end-confirm`.

## What

A boss whose flat cap is tangent to the unit disc's wall along a ruling
is bored by a round hole `r = 0.1` whose rim is tangent to that ruling.
The union with the disc is right, and refuses at the result gate:
`Escalated { decision: Census(Touch) }`, on `PointTouchRead::KappaOnLine`.

The rim meets the ruling at one point and leaves the wall there to fourth
order, so its own `κ_rel` against the wall is zero. C3
(`crates/topo/README.md`) asks a point touch with a face for a `κ_rel`
clearly positive. The record is true, and nothing at second order shows
it. The same holds of a straight edge that crosses the ruling so nearly
along it that it never leaves the band of the wall.

The union's pin is `a_bore_rim_beside_the_glued_line_refuses_within_the_strip`
at `s = 0`, in
`sweep/tests/a_touch_on_a_glued_tangent_line_reads_the_glues_decision.rs`.
The records' is `an_edge_that_leaves_the_face_past_second_order_is_left_in_band`
in `sweep/tests/a_touch_beside_its_face_record_is_confirmed_on_the_line.rs`.

## Owed

The union builds. What would show the touch isolated is the edge meeting
the line at one point, beside a face–face record that says the two
carriers meet on the line alone. **To accept that in place of `κ_rel` is
a change to C3, so it is Ev's to decide.**
