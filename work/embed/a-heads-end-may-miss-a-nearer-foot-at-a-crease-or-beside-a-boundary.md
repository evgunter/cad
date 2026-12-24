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

**Two shapes that were not ruled out**, neither seen on a body:
- **a crease of the chart through the shared vertex**: the face has two sheets
  there, each with a foot, and a search stays on the sheet that it starts on.
  Where the vertex is also a side of the chart that is a point, the cells on
  either side of the crease are both searched
  (`path_rows::a_head_from_a_point_side_ends_at_its_leave_beside_any_cell`);
- **two feet that compete beside the boundary**: on a boundary edge that is a
  conic or a spline, or between the boundary and the surface.

**Why P2**: no body is known to refuse by either, and what a user would meet
is a refusal. The refusal that names a rest starting inside the band stays
reachable because of them, and so its text stays.

**Done when** a row reads a head beside each shape and it ends at its leave,
or each is shown not to happen.
