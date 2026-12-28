---
id: equally-wide-leaned-posts-refuse-at-interval-under-1e-11
kind: issue
title: Two posts of one circle leaned apart refuse at the enclosure scalar at the least tolerance, where round rods build
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Found by `lathe/boolean-elliptic-wall` on 2026-12-28, building
`an-elliptic-wall-of-its-partners-width-has-no-bisector`.

Two posts of one circle leaned apart, at `Interval`: at ε 1e-11 and wider all four
operations build and hold the results at `f64`. At 5e-12, 2e-12 and 1.37e-12 they
refuse `CrossingInsertion`: a rim is split where it crosses a plane of the section,
and the piece's end reads up to about 1.4e-12 off its vertex, undecided in the band.
Four pairs of leans, three poses each, all 48 results at 1.37e-12. Two equal round
rods at 0.4, 0.9 and 1.3 rad build there.

**Where the width is.** The normals of the section's two planes
(`CylinderCylinderPose::node_planes`,
`crates/geom-brep/src/pair_section/cylinders.rs`) are 5e-14 to 6e-14 wide, and a
round pair's 2e-15 to 8e-15; the rim's crossing levers that by its distance from the
axes' meeting point and by its angle to the plane. Two shorter forms of the normals
were tried, from the slopes of the two linear forms and from the wall's own frame,
and are as wide: the width is in the leaned wall's frame and semi-axes as they come
in. The rim's crossing was read, and not traced.

`posts_of_one_circle_combine_at_the_enclosure_scalar`
(`crates/sweep/tests/walls_as_wide_as_each_other_cross_at_two_nodes.rs`) pins both.

**Done when** the row holds its results at 1.37e-12.
