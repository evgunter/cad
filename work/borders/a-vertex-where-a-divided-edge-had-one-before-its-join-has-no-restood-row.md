---
id: a-vertex-where-a-divided-edge-had-one-before-its-join-has-no-restood-row
kind: issue
title: A vertex that dividing a face at a point puts on a joined edge does not say which joined-away vertex it is
status: open
opened: 2026-12-29
priority: P3
cost: M
---

A parting that divides an edge where the output stage had joined a vertex away writes
which dead vertices the new one stands for (`BooleanNaming::restood`,
`crates/topo/src/boolean/ops.rs`), so that the names see it as each of them. The step that
divides a face at a point (`boolean/cut_apart.rs`, `divide_cut_apart`) also splits edges,
some of them joined, and writes no such row.

By reading, not shown: the join leaves every vertex that a record names, and this step
splits only where a record puts a point, so the case needs a record of two edges whose
meeting a joined-away vertex had held (`CrossingOf::vertices`, the ledger's). By PR 12180
the reviewer's scenes of posts, plates and walls in parts show no order that names a vertex
otherwise for this cause.

## Done

When a scene shows it and the row is written, or a line in `cut_apart.rs` says why no
record can be of such a vertex.
