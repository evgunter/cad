---
id: a-vertex-fused-before-its-point-was-split-settles-on-one-copy-only
kind: issue
title: Where two grooves meet at a point, a piece of the wall between them can miss the slant beside it, in one tool order and not the other, silently
status: closed
opened: 2026-12-25
priority: P1
cost: E
closed: 2026-12-25
---


Found by the review of PR 10872 and traced by the rim probe (branch
`borders/rim-probe`). Main has the same fault.

## What a user meets

One `Subtract` with a list of two tools, each a groove cut from below, whose tips
reach the top and meet at one point (the shape of
`a-face-divided-along-a-line-by-several-parts-cites-the-last-ones-walls-only`).
The second groove leaves two slivers of the first one's end wall, mirror images of
each other. Each is named by the slant beside it and the bottom. With the tools
`[a, b]` both are. With `[b, a]` one sliver is named by the bottom alone, so a
selection on it misses after the tools are reordered, and nothing refuses.

## Why

`Settler::settle_cones` (`crates/topo/src/boolean/ops.rs`) says which live vertices
a recorded end lies at, where the point is held as one vertex per cone. It
followed the splits of the vertex it was asked about and then settled each copy
through the fusions. Here the vertex was first fused into the other operand's, and
that one was split afterwards. The second copy is a split of the survivor, which
the walk never asked about, so the stretch found no edge between its ends and the
border was dropped.

## Closed

The walk follows fusions and splits together. Pinned in both tool orders by
`emit_union_borders::slivers_of_a_wall_between_two_grooves_cite_the_slant_they_meet`.
