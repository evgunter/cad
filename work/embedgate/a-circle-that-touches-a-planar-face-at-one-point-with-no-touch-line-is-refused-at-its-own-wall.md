---
id: a-circle-that-touches-a-planar-face-at-one-point-with-no-touch-line-is-refused-at-its-own-wall
kind: issue
title: A rod leaned on a plate so that its rim touches at one point, with no touch line there, is tied and then refused: the plate's side against the rod's own wall is Uncertified (Departure)
status: open
opened: 2026-12-28
priority: P2
---

## Finding

A rod leaned on a plate touches it at one point of its rim. The edge–face
record of that point is a tie (`census::ties::edge_touch_of`), and the sides
read as a rest. The question then refuses the body: the plate's side against the
rod's own wall is `EmbeddingUncertified`, `Uncertified`, arm `Departure`, at the
vertex the two share there. The body is valid.

Both reviews of PR 12067 found it, at ε = 1e-9:

- **Through the unions**, the rod joined to the plate by a block well away from
  the touch: leans of 0.05, 0.3 and 0.8, and 0.3 at radius 1, refuse. 0.05, 0.3
  and 0.8 refuse at 1e-12 too. At 1e-6 the one lean asked ran out its pairs
  after 160 s.
- **As joined shells** (`topo::test_support::asked_on_records`): leans of 0.001
  to 1.4 rad.

By reading, not run: the tie holds the *edge* off the plate, second order each
way along it. The wall runs from that edge and leaves the plate at the lean, so
at the point it is tangent to nothing. Where a touch line ends at the point the
pair is held by the line's own tie. A circle that bounds a cylinder's face
should meet this pair at every touch with no touch line, which is probably every
such touch.

## Next

Find which step of the departure's reading is left at the shared point, and
whether it asks for more than the wall's first-order lean off the plate, which
is decided wherever the lean is. The least body is the leaned rod as joined
shells.

## Done when

The leaned rod, joined through the unions, finishes at leans of 0.05, 0.3 and
0.8, and one sunk past ε refuses.
