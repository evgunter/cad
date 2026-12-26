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
and a cylinder into a cone, with three exceptions that a user can meet (`DraftError::NeighbourUnserved`,
`crates/topo/src/draft.rs`):

- **an open section of a cone.** A countersink's wall turned past the
  angle of the cone's own side meets the cone in a parabola or a
  hyperbola, and no edge is made of either
  (`SectionVerdict::OpenConic`, `crates/topo/src/offset_derive.rs`). The
  boolean refuses the same section, so drafting first is no way through,
  and the refusal offers a smaller angle;
- **a drafted cylinder and an upright wall that it crosses**, such as the
  flat of a D-shaped boss, or a second round wall. The cylinder becomes a
  cone, and the flat meets it in a hyperbola, or a parabola where it is
  drafted too. Two cones of one angle meet in an open conic as well. The
  refusal offers leaving the round wall out, since a cylinder that holds
  meets the turned flat in an ellipse;
- **a pole or an apex that the wall uncovers.** A ball whose pole is on
  the old wall has it inside its face after the draft, where the gate
  asks for a vertex. The draft adds no vertex, since it changes no
  topology. The refusal offers drafting first.

It is P2: a D-shaped boss is an ordinary part, and leaving its round wall
upright is a way through. The other two need an unusual part, a large
draft angle on a wide cone or a ball placed with its pole on the wall. Done when each drafts.
