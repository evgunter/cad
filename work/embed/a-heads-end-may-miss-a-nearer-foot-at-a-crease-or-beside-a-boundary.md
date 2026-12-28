---
id: a-heads-end-may-miss-a-nearer-foot-at-a-crease-or-beside-a-boundary
kind: issue
title: A head's end is judged by one foot, which may be a local one beside a crease, a nearly collapsed side or a boundary, and the valid body then refuses
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`Feet::off_face` (`crates/topo/src/clearance/part_distance.rs`) tells how far
a head's end stands from the face by the boundary and by one foot, the one a
search came to. A nearer point of the face that the search missed leaves the
end inside the band. The rest is then read from there, does not clear, and
the valid body refuses. Nothing is admitted by it.

**The shape that did it** was a side of a spline's chart that is a point: the
search had no step there and stayed where it was. Lofts of a lune about their
own hinge, their sections more than about 1.1 radians apart, refused from 3.5
radians up with the rest ask on. That is mended (`Feet::out_of_a_point`): each
of the chart's cells about the point is searched.

**A shape that does it on random fans**, and was not seen on a body: **a side
of the chart that is nearly a point**. Its places are many points, so it is
none of the chart's singular set (`geom_brep::chart_singularity`), and a search
that starts on it hardly moves along it. On fans of two to four rays from a
short side, 288 heads for each length at an `ε` of `1e-9`, by the distance to
the triangles themselves:

| the side is | heads that end inside the band |
|---|---|
| a point, before it was mended | 61 of 384 |
| `1e-7` long | 12 of 288 |
| `1e-5` long | 11 of 288 |

At `1e-9` and `3e-9` the fixture does not build. The numbers did not move with
the mend, nor when a side as long as the head's level was taken for a point.

**A third shape, seen on a body (2026-12-28): the other nappe of a cone, from
its apex.** Two 45° cones of heights 1 and 2 at one apex, the taller turned 1.1
rad about it, the taller less the shorter. The taller's wrap seam leaves the
shorter's face from the apex over the face's interior. At 11.15 ε from the apex
it stands 9.94 ε off the face and 5.06 ε off the other nappe. The search comes to
the other nappe's foot, which is placed `Outside`, so the head takes the distance
to the boundary, 10.94 ε, and ends there as at its leave, inside the band. The
valid body refuses, at 1e-9, 1e-6 and 1.37e-12
(`the-seam-of-a-wide-cone-leaving-a-narrow-one-at-their-shared-apex-has-its-rest-refused-in-the-band`,
"The cause").

**Two shapes that were not ruled out**, neither seen on a body:
- **a crease of the chart through the shared vertex**: the face has two sheets
  there, each with a foot, and a search stays on the sheet that it starts on.
  Where the vertex is also a side of the chart that is a point, the cells on
  either side of the crease are both searched
  (`path_rows::a_head_from_a_point_side_ends_at_its_leave_beside_any_cell`);
- **two feet that compete beside the boundary**: on a boundary edge that is a
  conic or a spline, or between the boundary and the surface.

**A path at a corner is led on along one axis at a time**
(`cell_region::path_on_face`), and such a lead never gets off the corner's
other side. Seen once: a head from the corner (0.1, 0.1) of the wall
`z = 0.6·x·y`, along (1, 1) at a sine of 0.8, at an `ε` of 1.37e-12 to
2.5e-12, stopped at 9.7 `ε`. No place within 1.23e-11 of a side was placed
then, and the foot stood 7.8e-12 from both. With places held off by the cuts'
own rounding (`cell_region::CHART_ROUNDING`) it ends at its leave
(`path_rows::a_head_leaving_a_spline_faces_corner_ends_at_its_leave`). A face
whose places are still held to the whole band, one with a side that is a
point or with an edge that it uses twice, was not tried at a corner. A lead
along both axes at once would answer it.

**Why P2**: one body is known to refuse, by the other nappe's foot, and what a
user would meet is a refusal. The refusal that names a rest starting inside the band stays
reachable because of them, and so its text stays.

**Done when** a row reads a head beside each shape and it ends at its leave,
or each is shown not to happen.
