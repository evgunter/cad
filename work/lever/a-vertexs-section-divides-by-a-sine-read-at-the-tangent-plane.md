---
id: a-vertexs-section-divides-by-a-sine-read-at-the-tangent-plane
kind: issue
title: vertex_section: whether a vertex's offset can be divided by the plane's sine to a face is read against the tangent plane there
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by the second review of PR 10639, 2026-12-24.

`crates/topo/src/vertex_section.rs` (`ApartSine::posed`,
`VertexSectionRead::Sine`) reads the split plane against a face's tangent
plane at a vertex. The answer licenses a division: past the band, the
vertex's offset from the plane over that sine is its distance from the
section the vertex would end. Zero refuses as a tangency, and in band it
refuses in band.

`[topo.split-face]` (`crates/topo/README.md`) says that how the plane stands
to the tangent plane at the vertex licenses no act by itself. PR 10639 read
the clause as not covering this one: it is about a vertex on the plane,
this decides whether the vertex is on it, and it sends no face to a side.
The review agreed. Neither found a wrong cut from it.

**The question** is whether the division's licence should be a claim about
the face too. A curved face can bend back to the plane within its reach, so
the section can run farther from the vertex than the offset over the sine
says. Not tried: a body where that puts a vertex on the wrong side of the
decision.
