---
id: a-plane-a-few-eps-clear-of-a-bodys-nearest-vertex-refuses
kind: issue
title: A plane a few eps clear of a body refuses where the body's nearest point is a vertex
status: open
opened: 2026-12-29
priority: P1
cost: E
---

A split by a plane that stands 3 ε clear of a body refuses `SliverVertex`
where the body's nearest point is a vertex: that vertex's offset is in the
band. Every point of the body is on one side, by more than nothing, so the
whole body there is the right answer. Where the nearest point is inside an
edge or a wall the split gives it: a gap on the clear side is held
(`one_side::held`, `crates/topo/src/census/stands_on/one_side.rs`).

`classify::vertex_offsets` decides each vertex both ways and refuses before
`classify::on_one_side` is asked. Owed: the vertices are read there as the
edges and walls are, nowhere past the plane by more than the band's zero, and
the refusal is kept for a body that this doesn't show whole. A vertex on the
side past the plane by a gap still refuses.
