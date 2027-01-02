---
id: a-cylinder-wall-drafts-into-a-cone
kind: issue
title: A cylinder wall cannot be drafted: it becomes a cone, and topo::draft_faces takes plane walls alone
status: dispatched
opened: 2026-12-23
priority: P1
cost: H
---

`docs/DRAFT-DESIGN.md` DR1: a drafted cylinder is a cone about the same
axis, through the circle it meets the neutral plane in. `topo::draft_faces`
(`crates/topo/src/draft.rs`, `selection`) refuses the wall with
`DraftError::NotPlanar`, naming its kind.

What it needs beyond the new surface: the edges of the wall become a
cone's sections (a circle where the neighbour is square to the axis, a
parabola or a hyperbola where it is not), and DR1 names the consumers
that do not certify those arcs yet. Only a cylinder whose axis runs along
the pull keeps one angle all round; the others are
`a-cone-or-spline-wall-cannot-be-drafted`.

**A wall that runs smoothly into a fillet is served here too.** A part
whose upright edges were filleted before the draft refuses with
`DraftError::NeighbourTangent` (`neighbours_crossed`, the same file),
since the fillet would have to turn with its walls. DR1 separates two
cases by the selection:

- a fillet that is selected is a drafted cylinder, so it becomes the cone
  about the pull through its trace in the neutral plane, and the wall,
  the fillet and the next wall are selected together;
- a fillet that is not selected holds its surface. With the wall beside
  it turned there is no body, and it refuses. Who wants one radius all
  the way up drafts first and rounds after, which serves today.

What such a chain needs checked first:

- both walls and the fillet are drafted at one angle. A fillet between a
  drafted wall and a held one has no such cone, and refuses;
- the fillet's axis runs along the pull;
- where the cone's radius reaches zero: the radius changes along the edge
  by the height times the tangent of the angle, and a wall that goes past
  that height refuses;
- a cone tangent to two planes is a pair that the consumers certify.

The refusal then offers the second way through as well: select the
rounding too.
