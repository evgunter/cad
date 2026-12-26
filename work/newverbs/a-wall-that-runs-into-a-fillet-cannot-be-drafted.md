---
id: a-wall-that-runs-into-a-fillet-cannot-be-drafted
kind: issue
title: A plane wall that runs smoothly into a curved face cannot be drafted, so a part whose upright edges are filleted refuses
status: open
opened: 2026-12-26
priority: P1
cost: H
design: true
---


`topo::draft_faces` refuses with `DraftError::NeighbourTangent` where a
wall to draft is tangent to a curved face along an edge
(`crates/topo/src/draft.rs`, `neighbours_crossed`). The common case is a
part whose upright edges were filleted before the draft. Holding the
fillet and turning the wall would leave them crossing or apart, so the
fillet has to turn with its walls. What serves meanwhile is to draft
first and fillet afterwards.

There are two surfaces that it could turn into, and they are different
parts:

1. **A cone about the pull**, through the arc that the fillet has in the
   neutral plane. This is what DR1 says of a drafted cylinder, and the
   section in the neutral plane does not change. The radius then grows or
   shrinks along the edge, by the height times the tangent of the angle.
   It needs the fillet's axis along the pull, a neutral plane square to
   it, and both walls at one angle, and it shares its construction with
   `a-cylinder-wall-drafts-into-a-cone`.
2. **A cylinder of the same radius** along the edge that the two turned
   walls meet in. This is what drafting first and filleting afterwards
   makes. It serves any two planes, one drafted and one held among them,
   and the section in the neutral plane changes by a little.
