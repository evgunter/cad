---
id: a-plane-tangent-to-a-hole-refuses-at-its-tied-vertex-since-both-shared
kind: issue
title: A plane tangent to a hole's wall (8142's tangent-hole witness) refuses Vertex Departure at its tied vertex since both-shared (PR 8129): a slow-set row red on main
status: closed
opened: 2026-12-06
priority: P1
cost: E
closed: 2026-12-06
pr: 8469
---


## Finding

Found by EMBEDCORNER's lens lane (PR 8188) merging main.

`a_tied_vertex_is_kept_as_a_fact::a_solid_holding_a_tied_vertex_is_read_at_second_order`
is a slow-set row, so PR gates that do not edit its file do not run it. It is
red on main `6d5f6f239d` at its first body:

```
plate ∪ cutter, as built, SolidKey(1v1): Refused(Uncertified { a: FaceKey(1v1), b: FaceKey(2v3), shared: Vertex(VertexKey(11v1)), arm: Departure })
CellReceipt { candidates: 44, discharged: 13, refused: 1, splits: 0, abandoned: 30, .. }
```

The body is the plate ∪ cutter: a plane tangent to a hole's wall, its four horns
at the two ends of the ruling they touch along. Since the second-order arm
(PR 8142) it was `Embedded` in all four poses. Its pair at the tied vertex
`11v1` now refuses at once, with no split.

## Evidence

`git bisect --first-parent` between `7c2043ea48` (good: the row passed on PR
8188's CI at `f5b658517`, which held it) and `6d5f6f239d` (bad), testing that
row. The first bad commit is `a193471f77`, the merge of PR 8129
(`embedchart/both-shared`): `OnShared::Both`, a corner of two shared walls.

The same merge moves the bore-rim half 0 (two faces sharing both arcs of the
section ellipse) from `Uncertified { Edge, Departure }` to
`{ Vertex(7v3), Departure }`. PR 8188 re-pins that half to either.

Replay: `cargo nextest run -p sweep --test all -E 'test(=a_tied_vertex_is_kept_as_a_fact::a_solid_holding_a_tied_vertex_is_read_at_second_order)'`
on main.

## What a fix needs

A trace of the `1v1`×`2v3` pair at `11v1` on main against `216d3c2db3` (8129's
first parent):
- which corner reading or separator read it before;
- whether `corner_of`'s new `(true, true)` arm, or `reading_in`'s Both reading,
  now types the cell `Structural` where it split and was read in smaller cells.

## Closed by PR 8469 (2026-12-06)

On main with 8469 (`65cbbeea8f`, merged into PR 8188), the plate ∪ cutter is
`Embedded` in all four poses again (234, 303, 234 and 293 discharges), and the
row passes.
