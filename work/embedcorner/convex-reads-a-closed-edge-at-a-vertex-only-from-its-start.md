---
id: convex-reads-a-closed-edge-at-a-vertex-only-from-its-start
kind: issue
title: convex reads a closed edge at a corner's vertex from its start alone, though it leaves the vertex both ways
status: open
opened: 2026-12-03
priority: P2
cost: E
refs: [which-end-of-an-edge-is-the-vertex-and-its-away-sign-is-spelled-at-six-sites]
---

## Finding

From the style review of PR 8056 (`embedcorner/which-end`), its
MINOR-1 (`review/which-end.md` on `embedcorner/review-which-end`,
`3646eb8edd`).

`convex` (`crates/topo/src/injective.rs:4315`, at `3731f265f2`) reads
each edge of a clip at a corner `v` through `End::of(e, v)?.away()`,
and filters the clip's edges only by `e.ends.contains(&v)` (:4326). It
refuses no closed edge, unlike the other producers of a corner's ends
(`corner_of` :6497, `vertex_corner`'s `ends` :7629, `through_of`,
`continues`, `graph_run`'s defence). So a closed iso edge on a clip (a
cylinder's one-vertex rim circle) reaches `End::of` closed, which by its
documented convention answers the start. A closed edge leaves `v` both
ways, so the corner is read from one of its two directions only.

The behaviour is pre-existing; PR 8056 kept it exactly (its mutant M4,
which differs only on a closed edge, survives as unexercised, not as
unreachable). The review's probe over 468 `topo` rows saw no closed edge
reach `convex`.

## What is wanted

Decide what `convex` should read at a closed edge: refuse it as the
other corner producers do, or read both directions. Then make
`End::of`'s closed-edge convention either something a reader depends
on and states, or a refusal (the review's S7). A row that drives a
cylinder's rim circle into `convex` shows which.

