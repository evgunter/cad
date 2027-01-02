---
id: two-pockets-that-touch-a-blocks-walls-refuse-as-the-tools-of-one-subtract
kind: issue
title: One Subtract by two pockets whose corners touch the block's walls refuses naming, though the same two cuts one after the other build
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: M
---

## Scene

A block x from 0 to 4, y from 0 to 3, z from 0 to 4. Two pockets go into it along
y, both with the diamond outline (2, 0), (4, 2), (2, 4), (0, 2) in z and x, so that
each corner of the outline lies in a wall of the block. One runs from y = 1 up by 2,
the other from y = 0.5 up by 0.5. `f64`, ε 1e-9, through Python, on main at
`979e1c84c`:

| Cut | |
|---|---|
| one `Subtract` with both pockets as its tools | refuses |
| the same, with the pockets overlapping | refuses |
| the same, each pocket round a pin [1.5, 2.5]² | refuses |
| one `Subtract` after the other | builds, valid |
| the two tools united first, then one `Subtract` | builds |
| one pocket and a notch far from it, as two tools in either order | builds |

> name emission found a kernel bug: a copy of a corner held as several meets no
> recorded discard between them. There is no way through

A user has a way round, the two cuts one after the other, but nothing says so.
PR 11316 (`01f0b14835`), which hands the naming the record of a cut's fused tool,
does not change it.

## Why

Traced. The naming is asked for a vertex that should not be there. Where the two
pockets meet, at y = 1, each corner of the outline touches a wall along a line, and
the finished body holds two edges on that line, one for each side of the pocket.
Both have a vertex at y = 1, with the same two faces above it and below it, and
nothing else ends there. The body has eight vertices and eight edges more than the
same solid cut by one pocket from y = 0.5 up, though edges are to be maximal
(`docs/DESIGN.md`, `[topology.conventions]`).

**The edge join leaves them.** `joinable` in `crates/topo/src/boolean/edge_join.rs`
takes no vertex that shares its point with another vertex of its shell, since the
joined edge "would run through the other vertex on that point, a vertex-on-edge
contact no record names". Here both vertices of the point could go, and then no
vertex is left for an edge to run through.

**Then the naming refuses.** The two vertices are one member corner held twice, and
the union's end pass (`member_corner_walls` in
`crates/editor-core/src/names/emit_union.rs`) looks for what was discarded between
them. Nothing was: the pocket goes straight on.

The two cuts in sequence have the same eight vertices, and get names by another
path. So that body is wrong too, and says nothing.

`a-groove-along-a-slots-wall-leaves-two-more-vertices-when-the-slot-is-cut-first` is
the same sentence of `joinable` at a point where only one of the two vertices could
go, the other being the slot's corner.

## Done

When one `Subtract` by both pockets builds and is named, in both orders of the
tools, with one table, and has the vertices and edges of the one long pocket. So
do the two cuts in sequence.

## Closed

The vertices of one shell on one point are joined together where each is joinable by
its own two edges, all of them are lines, and the boolean's records tie them (`tied`
and `joins_at` in `crates/topo/src/edge_join.rs`); none is where one has to stay. And that join runs
once the records are in the result's keys, after every parting of a wall and not only
after one that let faces merge (`merge_after_parting` in
`crates/topo/src/boolean/ops.rs`). The pockets, in one
`Subtract` or in sequence, are the body of the one long pocket, with its records.
Held by `crates/sweep/tests/a_cut_that_goes_on_past_another_leaves_whole_edges.rs`.
