---
id: a-plane-faces-pieces-have-two-spellings-and-an-edges-traversal-two-sources
kind: issue
title: Presentation::Pair and Presentation::Sectors are two spellings of a plane face in convex pieces, and present_plane reads an edge's traversal from two sources
status: open
opened: 2026-12-07
priority: P3
cost: E
---


## Finding

Raised by both reviews of PR 8651 (the pinched plane vertex), and left out
of that PR by the orchestrator's ruling (no non-test refactor in the fix
pass). All sites are in `crates/topo/src/injective.rs`.

- **Two spellings of one thing.** `Presentation::Pair(Box, Box)` (a
  two-line corner's two pieces) and `Presentation::Sectors(Vec)` (a
  pinched vertex's sectors' pieces) are both "a plane face in N convex
  pieces". Every reader goes through `Presentation::pieces`, and six test
  matches spell `Pair(..) | Sectors(_)`.
  - `Presentation::into_pieces` and `Presentation::pieces` are one match
    written twice, once owned and once borrowed.
  - `present_posed`'s re-homing boxes each `Sectors` piece only to unbox
    it (`*one(Box::new(p))`).
  - Two places normalise a piece list to `Vacuous`, `Of` or a many-piece
    variant, by different rules: `present_plane`'s `pieces` tail and the
    `sectors` tail.
- **An edge's traversal has two sources.** `Boundary::visits` reads an
  edge's walk direction from `Boundary::walk`'s `plus`. `two_edges`'
  `start` reads it from `uses[0].plus`. `clearance::boundary_of` fills
  both from the same half-edges, but nothing here checks that they agree.
  A disagreeing walk finds other visits than the vertex's edges make and
  refuses `Structural`, so it fails closed. The same fact is also read by
  `self_vertices` (a loop starting two half-edges at a vertex).

The fix: one variant holding the pieces, one normalisation, and one
reading of an edge's direction at a vertex.
