---
id: an-edge-in-two-ties-refuses-where-its-pieces-could-be-read
kind: issue
title: The gate refuses an edge's piece in a slit and a span at once, and three ties by the whole edge, where the pieces could be read apart
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Two refusals of `census::self_ties` (`crates/topo/src/census/ties.rs`) are
wider than what the question cannot read. Both refuse a body that may be
embedded, so neither is unsound.

- **A piece of an edge in a slit and a span at once, with every record
  held** (`EdgeFaceOnTiedEdge`): the two edges lie in one face there, each
  with its own record on it. Reading it needs the slit's rim cut and named
  as one with the span's, over the piece both cover. The row that pins the
  refusal is `record_ties::a_piece_in_a_slit_and_a_span_both_refuses`.
- **Three ties that ask whether the whole edge is tied, not the piece**:
  `VertexTiedEdge` (a vertex resting on an edge tied end to end),
  `EdgeMeetingOnTiedEdge` (a crossing on an edge that is tied end to end,
  along a span or as a slit, wherever on it the crossing lies) and
  `EdgeSpanOnTiedEdge` (a span on an edge tied end to end). The slit's
  order along its edge (`lie_beside`) is the reading that a crossing beside
  a span or a slit would take; an edge tied end to end has no free piece,
  so there it is the class that would have to be cut on each member.
