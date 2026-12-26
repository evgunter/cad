---
id: a-drafted-wall-cannot-cut-a-cone-in-an-open-curve
kind: issue
title: A drafted wall that would cut a cone in a parabola or a hyperbola, or uncover a ball's pole, refuses
status: open
opened: 2026-12-26
priority: P2
cost: H
---


`topo::draft_faces` drafts a plane wall across a curved face that holds,
with two exceptions that a user can meet (`DraftError::NeighbourUnserved`,
`crates/topo/src/draft.rs`):

- **an open section of a cone.** A countersink's wall turned past the
  angle of the cone's own side meets the cone in a parabola or a
  hyperbola, and the reading an offset and a draft share makes an edge of
  neither (`SectionVerdict::OpenConic`,
  `crates/topo/src/offset_derive.rs`). The boolean does, as an exact arc
  over the parts' region (`geom_brep::ConicBranch::arc_over`), so the
  refusal offers drafting first, and that arc is the way to serve it here;
- **a pole or an apex that the wall uncovers.** A ball whose pole is on
  the old wall has it inside its face after the draft, where the gate
  asks for a vertex. The draft adds no vertex, since it changes no
  topology. The refusal offers drafting first.

It is P2 since both need an unusual part: a large draft angle on a wide
cone, or a ball placed with its pole on the wall. Done when each drafts.
