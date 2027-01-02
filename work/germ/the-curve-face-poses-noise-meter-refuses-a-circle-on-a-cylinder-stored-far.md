---
id: the-curve-face-poses-noise-meter-refuses-a-circle-on-a-cylinder-stored-far
kind: issue
title: The curve × face pose's noise meter refuses a circle on a cylinder only because the wall's origin is stored 1 km off
status: closed
opened: 2026-12-01
closed: 2027-01-02
priority: P2
cost: M
---


## Finding

Found by GERM U4c (PR 7818), whose `slit` reads every built analytic
curve × face pair through the pose (`crates/topo/src/boolean/slit.rs`,
`carrier_pose`).

`sweep::all parallel_cylinder_join::a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings`
(`crates/sweep/tests/parallel_cylinder_join.rs:684`) cuts a rod of
radius 0.2 from one 2 km long, so its wall's origin is stored up to
1 km off its faces, and tips it a fifth of the zero band. Asked whether
the rim circle of one rod lies on the other's wall, the pose refuses
`Meter { rung: Noise, row: "curve_face_pose_noise" }`
(`crates/geom-brep/src/curve_face/pose.rs:1871`, `first_harmonic`):
the error bound of the first-harmonic residual's extremes is read in
the wall's stored frame, where the 1 km offset swamps it. The circle
plainly crosses the wall at two points; main read it off from five
sampled points.

The pose is not translation-invariant: it reads a carrier against a
surface in the surface's stored frame. A pose read in a frame local to
the conic (the wall's axis moved to its foot nearest the conic's
centre) would decide this pair.

## Interim

`slit::off_by_a_point` (U4c): where the pose refuses `Meter`, a line's
two span ends or five points of a conic's turn (nine on a torus) are
read on the surface's variety by `bool_rider_on_curved`; one decided
off reads the carrier off, and any other reading stays
`Unread(CarrierUnread)`. It answers `Off` only.

## What is needed

The pose read in a frame local to the carrier, so its noise meter does
not read the stored origin's offset, with the far-rod row as its row.
When that lands, `off_by_a_point` retires: a `Meter` refusal is then
`Unread` again.

## Closed 2027-01-02 (ONEROUND, `oneround/conic-distance-pose`)

A conic's pose against a sphere or a round wall is read from its distance, about
a point of the axis beside the conic, and carries no noise meter. `slit`'s
`off_by_a_point` keeps its arm for a cone alone
(`off-by-a-points-meter-arm-has-no-witness-since-the-polynomials-bounds`).
