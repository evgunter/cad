---
id: two-grooves-that-meet-end-to-end-refuse-their-corner
kind: issue
title: Two grooves of equal slope whose tips lie on one line in a top, end to end or overlapping, refuse their names in either order
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
refs: [a-face-divided-along-a-line-by-several-parts-cites-the-last-ones-walls-only]
branch: partorder/corner-copies
---


A person would draw it: one groove cut in two halves. Main refuses it alike.

## The shapes

One `Subtract` from `p = [0,8] × [0,6] × [0,2]`, each groove a prism from below on a
triangle in x and z, tip up, over a stretch of y.

1. **End to end:** the triangle `(3,2) (2,-1) (4,-1)`, over `y` in `[-1,3]` and over
   `[3,7]`. Both orders refuse.
2. **Overlapping:** the same triangle over `[-1,4]` and `[2,7]`. Both orders refuse.
3. **Three grooves whose slants differ**, on one line: `(3,2) (1,-1) (3.5,-1)` over
   `[-1,4]`, `(3,2) (2.5,-1) (3.75,-1)` over `[1,7]`, `(3,2) (2.25,-1) (4.75,-1)` over
   `[1,5]`. The two orders of six that cut the first one between the other two
   refuse. Any two of the three name in
   both orders.
4. **In a slot's floor:** `p` 3 high, the slot `[1,9] × [-1,7] × [1,4]`, and the grooves
   `(3,1) (2,-1) (4,-1)` over `[-1,3]` and `(3,1) (2.3,-1) (3.6,-1)` over `[3,7]`. The
   two orders that cut the slot last refuse, and the other four name
   (`a_slots_floor_divided_along_a_line_cites_every_tool_on_it`).

All refuse alike: "a copy of a corner held as several meets no recorded discard between
them" (`Obstacles::split_corner`, `crates/editor-core/src/names/borders.rs`). With a gap
between the two grooves, shape 1 names.

## What is known

Shapes 1 and 2 are not the fault that recorded a line only where it completed a
division: with a row for every line they still refuse. Which corner it is, and which
cell the lost regions beside it do not share, is not traced. The corner's obstacles are
linked by the edges and vertices that the steps left in common
(`off-a-plane-lost-regions-are-linked-by-the-cells-they-share`), which is where to look
first.

## Read 2026-12-26 (nothing run)

What the refusal says exactly. `Obstacles::split_corner` hands the copies to
`Obstacles::walls` (`crates/editor-core/src/names/borders.rs`), which refuses when
any one copy gets no wall. The set of a copy is filled only from half-edges
of its star on faces that hold a part of the corner's parent faces, whose edge
reaches a recorded discard through `made_of`. `dividing` then decides which of
those walls count.

There are two callers: `corner_walls` in `emit_topo.rs`, for an operand's corner,
and `member_corner_walls` in `emit_union.rs`, for a member's. The message is the
same from both and names neither. The scenes here are a `Subtract` with several
tools, so which caller refuses is the first thing to print, with the copies'
points.

`two-pockets-that-touch-a-blocks-walls-refuse-as-the-tools-of-one-subtract` is
traced to the second caller, with the same words and two tools that meet end to
end. Whether shape 1 has its cause (vertices that `joinable` left) was not settled
by reading.
