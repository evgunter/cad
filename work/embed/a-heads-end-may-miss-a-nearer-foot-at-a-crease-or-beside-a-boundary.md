---
id: a-heads-end-may-miss-a-nearer-foot-at-a-crease-or-beside-a-boundary
kind: issue
title: A head's end is judged by one foot, which may be a local one beside a crease or where two feet compete at a boundary, and the valid body then refuses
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
radians up with the rest ask on. That is mended (`Feet::off_a_point`).

**Two shapes that were not ruled out**, neither seen on a body:
- **a crease of the chart through the shared vertex**: the face has two sheets
  there, each with a foot, and a search stays on the sheet that it starts on.
  Where the vertex is also a side of the chart that is a point it is read
  (`path_rows::a_head_from_a_side_that_is_a_point_ends_at_its_leave`);
- **two feet that compete beside the boundary**: on a boundary edge that is a
  conic or a spline, or between the boundary and the surface.

**Why P2**: no body is known to refuse by either, and what a user would meet
is a refusal. The refusal that names a rest starting inside the band stays
reachable because of them, and so its text stays.

**Done when** a row reads a head beside each shape and it ends at its leave,
or each is shown not to happen.
