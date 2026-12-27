---
id: a-drafted-wall-cannot-cut-a-cone-in-an-open-curve
kind: issue
title: A drafted wall that would cut a cone in a parabola or a hyperbola, or uncover a ball's pole, refuses
status: open
opened: 2026-12-26
priority: P1
cost: H
---


`topo::draft_faces` drafts a plane wall across a curved face that holds,
and a cylinder into a cone, with three exceptions that a user can meet (`DraftError::NeighbourUnserved`,
`crates/topo/src/draft.rs`):

- **an open section of a cone.** A countersink's wall turned past the
  angle of the cone's own side meets the cone in a parabola or a
  hyperbola, and the reading an offset and a draft share makes an edge of
  neither (`SectionVerdict::OpenConic`,
  `crates/topo/src/offset_derive.rs`). The boolean does, as an exact arc
  over the parts' region (`geom_brep::ConicBranch::arc_over`), so the
  refusal offers drafting first, and that arc is the way to serve it here;
- **a drafted cylinder and an upright wall that it crosses**, such as the
  flat of a D-shaped boss, or a second round wall. The cylinder becomes a
  cone, and the flat meets it in a hyperbola, or a parabola where it is
  drafted too. Two cones of one angle meet in an open conic as well. Where
  other walls are selected the refusal offers leaving the round one out, with
  those that have to go with it (`LeaveOut`), since a cylinder that holds
  meets the turned flat in an ellipse. Where nothing would be left to draft it
  says that this is not built;
- **a pole or an apex that the wall uncovers.** A ball whose pole is on
  the old wall has it inside its face after the draft, where the gate
  asks for a vertex. The draft adds no vertex, since it changes no
  topology. The refusal offers drafting first.

**The carrier that is missing.** Each of these edges lies on a parabola or
a hyperbola, and an arc of one is exactly a rational quadratic NURBS curve,
which `geom_brep` can state. `topo`'s section door does not mint that
carrier for a moved face (`plane_cone_carriers`), so there is nothing to
store. Two cones of one angle about parallel axes meet in a plane, so
their edge is a section of one of them by that plane.

It is P1: a D-shaped boss is an ordinary moulded shape, and the way
through, leaving its round wall upright, gives up the draft there. The
other two need an unusual part, a large draft angle on a wide cone or a
ball placed with its pole on the wall. Done when each drafts.
