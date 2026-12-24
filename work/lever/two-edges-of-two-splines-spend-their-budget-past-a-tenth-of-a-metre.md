---
id: two-edges-of-two-splines-spend-their-budget-past-a-tenth-of-a-metre
kind: issue
title: Two edges on splines of one geometry stated on different nets refuse past about a tenth of a metre
status: open
opened: 2026-12-23
---


`edge_side` (`crates/geom-brep/src/claim/edge.rs`) reads two edges in one
plane by a walk of at most `PIECE_BUDGET` = 4096 pieces
(`crates/geom-core/src/bisect.rs`). Where the two stand near the zero a
piece is about `√(zero/κ)` long, so on edges of a metre's radius the walk
reaches about 0.1 m at a zero of 1e-9 m, 4 mm at 1e-12 and 4 m at 1e-6.
A line or a circle then has its wall. Two edges stated by one content, and
two conics, are read by their data. What is left refuses unread
(`Unread::Budget`):

- two splines of one geometry stated on different nets (a parabola and its
  degree-raised cubic), which run together for longer than that;
- any two edges, neither a line nor a circle, that take longer than that to
  part: two ellipses of about a metre's radius tilted by 5e-8 rad, the row
  `claim::edge::rows::a_spent_budget_refuses`.

A refusal costs the whole budget: some 1.3 s unoptimised, 0.3 s optimised.
No body in the suites is known to meet it.

A reading that would answer them: the two carriers as polynomial pieces on
one knot sequence, whose difference is bounded by its own control points
with no walk. It would answer the first kind at any length.
