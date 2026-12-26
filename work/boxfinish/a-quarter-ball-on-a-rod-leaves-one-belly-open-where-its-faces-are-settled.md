---
id: a-quarter-ball-on-a-rod-leaves-one-belly-open-where-its-faces-are-settled
kind: issue
title: A quarter ball on a rod leaves one belly reading open over a box, where the Boolean settles an edge's point in a face
status: closed
opened: 2026-12-25
closed: 2026-12-26
pr: 11260
priority: P1
cost: E
---

**Measured** with a rod of radius 1 and a quarter turn of a unit ball on its cap, joined as a
document, the rod's length 2 free within a half-width `h`, at ε 1e-9.
`EdgeFacePose::BellyGraze` is open once at `h` of 1e-6, 1e-4 and 1e-3, with the enclosure
`[-h/2, h/2]`. At `f64`, and at `Interval` with no width, nothing is open. A quarter bell does
not meet it.

**Who asks**, by trace: `settle_in_face` (`crates/topo/src/boolean/reduce.rs`) asks whether
the ball's flat side holds the middle of an edge of the rod in its plane, by a test ray
(`containment::carrier_walk`, `arc_crossings`). The rod is 2 long, so the middle is 1 under the
rim, and the ray's line grazes the circle that the side's quarter arc is part of. The arc is a
radius away, so the answer does not rest on it. It is one reading. Rods of 1.9, 2.1 and 3 leave
none open; at 1 one is open with `[-h, h]`, by the same walk from the edge's far end
(`boolean_placed`).

**To do**: ask first how far the arc itself stands from the plane, and record that alone where
it is clear (`clear_first`, `crates/geom-brep/src/curve_face/pose.rs`, PR 11138).

**Closes when** the document leaves none open and certifies a leaf of positive width, or the
reading is shown to be one that the answer needs.

## Done (PR 11260)

An arc's own heights over a plane are asked first (`arc_off_the_plane`), and a clear arc is one
verdict. Driven as the document, one leaf: with the length free by 1e-6 and by 1e-4 nothing is open
and the leaf certifies, where main left the belly open at both. At 1e-3 the belly is gone and one
`SeparatingRead::Apart` is left, which is
`a-separating-gap-left-open-splits-a-rod-and-half-balls-box` by its name.
Row: `a_ray_past_an_arc_leaves_no_belly_open::a_rod_two_long_and_a_quarter_ball_leave_nothing_open`.
