---
id: a-boxed-wedge-drops-its-plane-where-a-point-may-stand-over-it
kind: issue
title: Over a box a link's wedge drops its plane where the point may stand over it, and an offset misses a member
status: closed
opened: 2026-12-27
priority: P0
cost: M
closed: 2026-12-27
branch: boxfinish/a-boxed-wedge-keeps-its-plane
---


`Link::wedge` (`crates/topo/src/link.rs`) reads a point's distance from a wedge as its plane's where the point stands
over it, and as its two rays' elsewhere. Where the side of a ray reads zero or undecided and the point is decidedly
behind the apex along that ray, it answers `Some(false)`, off the wedge, and the plane is dropped. Its reason is that
such a reading puts the point within the band of the ray's line. That holds of a point, and not of an enclosure, whose
undecided side may be any width: where the wedge is wider than a right angle a member can still stand over it.

**Measured by the review of PR 11849** (2026-12-27, on 931f935483b; the function is main's). `Link::offset` over boxes
of point and body, members drawn, cones with vertices and with edges:

| | read | miss | with the cure |
|---|---|---|---|
| vertex cones, two seeds | 55,905 and 55,839 | 15 and 16 | 0 of 56,244 and 0 of 56,237 |
| edge links | 47,318 | 34 | 0 of 47,553 |

One reads `[0.5245, 0.5498]` where a member is at 0.2142. `Link::lowest_on` reads through it too: the high end of one
box stands 5.3e-4 under a member. By the review's argument it takes a wide box or a wedge near a straight angle.

**A document reaches it** (2026-12-27, on main's function). A slab extruded 1 m with slide (2.5, 0), of the quad (0, 0),
(-4, s), (-4, -1), (0, -1), s in ±0.1, and a cube with a corner at (1.27, 0.25, 0.508). The gap of the slab's leaning
edge to that corner reads [0.249975, 0.25] over the box, and 0.249436 at its high end. `drive::assertion_at` answers
`Holds` for "at least 0.2497" over the box, and `Violated` there. The drive refuses it, and no drive's certificate has
been shown false. Of 797 such documents drawn, 24 miss. It takes a wall that turns about the measured edge, its far
corners both to one side of the edge's middle, and a vertex nearly square off the edge near its middle. Upright prisms,
exact: none in 2.8 million offsets.

## Closed (2026-12-27)

`Link::wedge` keeps the plane, hulled with the rays, where the side of a ray is open and the scalar holds a box. A point
is read as before. Rows: `a_boxed_wedge_keeps_its_plane_where_the_side_is_open` in `topo`, and
`an_assertion_on_a_vertexs_gap_does_not_hold_over_a_box_whose_member_violates_it` in `editor-core`.
