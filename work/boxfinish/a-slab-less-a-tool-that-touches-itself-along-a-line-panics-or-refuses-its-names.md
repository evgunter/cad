---
id: a-slab-less-a-tool-that-touches-itself-along-a-line-panics-or-refuses-its-names
kind: issue
title: A slab less a tool whose parts touch along a line in its top panics where two of the tool's walls share an edge on that line, and refuses its names where they share none
status: closed
opened: 2026-12-27
priority: P0
cost: M
closed: 2026-12-27
pr: 11965
---

## What a user meets

On main `ee16296662a`. The slab is a prism over x in [-1, 5], y in [-0.5, 1], 6 m
long. Two wedges touch along x = 2, y = 1 in its top: C on (2, 1), (1.5, 1.5),
(1.5, 0.5), and F on (2, 1), (2.5, 0.5), (2.5, 1). They are united and the lump is
cut from the slab, which leaves a ridge between two grooves.

- **The names refuse** where both run along one stretch of the line: "faces ... share
  no edge where a seam chord's rim, derived from adjacency alone, needs exactly one"
  (`NamingError::SharedRim`). The same where they run out of the slab's end.
- **The evaluation panics** where a third piece, solid about the line but for the right
  angle under it, goes before the two: "internal error: entered unreachable code: chord
  ... lies off the one rim each pair of them shares" (`one_operand_chord`,
  `crates/editor-core/src/names/emit_topo.rs`).

Either order of the wedges. The same wedges given as separate tools of the subtract
build.

## Why

The two walls left on either side of the line are faces of one tool that share no edge,
or share one that ends before the line does. A cut took any chord between two faces of
one operand for a piece of an edge that they share. Only a union read it as their seam.

## Cure

An edge of a result between two distinct faces of one operand, along no edge that they
share, is named from its two faces, as a seam is, whatever the operation
(`crates/editor-core/src/names/README.md`, Edges). Two faults of the vertices at its
ends went with it: a seam of one operand is the line of the operand's edges that it runs
along, and two corners of one operand that the result holds as one vertex are named as
the set of the two, where the name followed the order of the lump's members. Rows:
`crates/editor-core/tests/two_walls_of_one_tool_that_meet_are_named_as_a_seam.rs`.
