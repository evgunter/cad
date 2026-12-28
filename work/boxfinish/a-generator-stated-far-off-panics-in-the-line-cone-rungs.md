---
id: a-generator-stated-far-off-panics-in-the-line-cone-rungs
kind: issue
title: A cone's generator stated a thousand kilometres from its run panics in line_cone_roots at the least epsilon: two readings of it contradict
status: open
opened: 2026-12-27
priority: P3
cost: E
---

**Found** drawing generators for `a_slope_of_rounding_is_not_read_to_go_one_way`
(`crates/geom-brep/src/curve_face/cone_one_way_rows.rs`). No body is known to reach it.

`line_cone_roots` (`crates/geom-brep/src/curve_face/line_quadric.rs`) ends in `unreachable!("the cone's rungs refuse
in band only")`. `line_cone_read` can hand it a `PoseRefusal::Fault`: the rungs read the line on the cone
(`EdgeFacePose::ConeOnSurface` in the zero band), and the within-band reader reads it off.

**The pose.** The cone of slope 1 about `+z` from the origin, at the band (1.37e-12, 1.37e-11), and its generator
`(695037.7026829805, 0, 695037.7026829806) + t (0.7071067811865475, 0, 0.7071067811865476)`, read over `t` in
[-982008.4126273363, -981546.6364654162]. In a draw of two million such generators, stated 1 to 1000 km from a run
of 1 to 1000 m, 28 panic, on main at 19e6194f885 too.

**No document is known to reach it.** The session box is 1 km each way, so no line is stated there, but a needle's apex may
be that far off a wall drawn inside the box. Twelve million walls drawn so, radius 1 cm to 1 km, taper 1e-7 to 10,
their own rulings read against them at three ε: none panics.

At that distance a place rounds by more than the band is wide, so the two readings may part with neither at
fault. An answer in `Unsettled` would do.

**Done when** the pose is refused and nothing panics.
