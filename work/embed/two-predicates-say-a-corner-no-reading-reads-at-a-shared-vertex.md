---
id: two-predicates-say-a-corner-no-reading-reads-at-a-shared-vertex
kind: issue
title: Two predicates say a corner no reading reads at a shared vertex: the posed path's unread_corner and beside_curve's
status: dispatched
opened: 2026-12-01
priority: P1
cost: M
branch: embed/one-unread-corner
---


## Finding

From `embed/stuck-typing` (PR 7974, 2026-12-01), disclosed in its sweep
as not searched and filed at the reviewer's finding.

Two functions in `crates/topo/src/injective.rs` decide the same
question, "a corner no reading reads, at a vertex the pair shares", by
different tests:

- `beside_curve` (the stored chart and the plane): per vertex of the
  cell on the shared cell, the walls ending at it, at least one curved,
  with no reading from `corner_of` + `reading` and none from
  `vertex_corner`, each asked with the near cells AT that vertex (since
  PR 7974);
- `unread_corner` (a sphere face's poses, `poses_of`): only where
  exactly ONE shared vertex is in the cell's reach, two or more edges
  of the face meet at it, and in the stored chart and in every pose one
  of them is no coordinate line.

They can disagree on one cell: the posed predicate declines to type a
corner where two shared vertices are in reach (its own doc: "a split
parts two such vertices"), which was the right caution before a stuck
part named its vertex and is now a second rule for the same fact;
`beside_curve` reads corner readings (`Reading::Conic`, `Curve`,
`Wall`, `Line`, `PlaneLine`), the posed one reads coordinate lines
only. `present` combines the two answers (`Stuck::meet`).

## What it costs

Not measured. A corner the posed predicate calls unread that a corner
reading reads would be a face typed stuck where it is not (a refusal a
split would decide); the reverse costs a walk. No wrong `Embedded`.

## What is needed

One predicate, or the posed one stated as `beside_curve`'s asked in
the pose's chart; and the "one shared vertex in reach" guard re-read
now that the locus is per vertex.

**Banded P1** (the review of PR 7974, 2026-12-01): two implementations
of one underlying logic, which is `work/README.md`'s own example of the
band.
