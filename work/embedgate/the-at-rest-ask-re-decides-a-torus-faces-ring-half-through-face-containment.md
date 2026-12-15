---
id: the-at-rest-ask-re-decides-a-torus-faces-ring-half-through-face-containment
kind: issue
title: The at-rest ask's on-face stations place a point on a torus face through face containment, which decides the ring's half again inside the boolean
status: open
opened: 2026-12-15
priority: P2
cost: M
---


## Finding

`bool3_torus_doors::a_boolean_on_a_torus_decides_no_ring`
(`crates/sweep/tests/bool3_torus_doors.rs:771-779`) watches the margin
`R − r` of a turned donut's torus. Inside the boolean, only
`on_surface_circle_frame` may classify it. On `embedgate/gate`
`2cbeae2f3a` the subtract of "a brick through the donut's tube" classifies
it again, in hits main does not make: `curve_face_pose_belly_graze` 222,
`bool_torus_frame_radius` 42, `chart_point_on_axis` 42 and
`curve_face_pose_plane_parallel` 28. The same row is green on main
`adb627477f`.

A backtrace taken at the first `bool_torus_frame_radius` hit (a
probe-only print in `geom_core::k_stats::margin_watch::note`, reverted)
reads the chain
`boolean_op_with` → `AtRestBody::embedded` → `clearance::embedded_asking`
→ a pair's `on_face_stations` → `LocalMemo::station`
(`crates/topo/src/clearance.rs:4120`) → `station_region` →
`contain::place` → `torus_face_containment`
(`crates/topo/src/contain.rs:1359`) → the torus region's `contains` →
`decide_positive("bool_torus_frame_radius")`
(`crates/topo/src/torus_region.rs:1129`).

The body builds and is valid. Nothing is refused. The fault is the
one-decision discipline the row pins: the gate's point placement on a
torus face classifies the ring's half afresh, where the ring was decided
once at the face's frame. Only the first `bool_torus_frame_radius` hit
was traced; that the other three predicates' hits come from the same ask
is read from main making none, not traced.

## Asked first

Whether the station's containment should read the ring's stored
decision, or the row's named list should admit the gate's placement as
one reader. The row is red until one of the two.
