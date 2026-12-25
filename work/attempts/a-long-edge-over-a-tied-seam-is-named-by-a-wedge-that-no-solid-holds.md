---
id: a-long-edge-over-a-tied-seam-is-named-by-a-wedge-that-no-solid-holds
kind: issue
title: An edge far longer than two blocks that lie within the band of each other is classed at their seam as if a wedge of material stood between them, and its crossing gets the wrong persistent name
status: open
opened: 2026-12-25
priority: P0
cost: M
---



Found by the review of PR 10855 (its M1) at the cone, and driven to a name on
`main` at `45ca89f55d`.

## What goes wrong

`link::Cone::reads_tied` tells whether an edge at a shared vertex is inside
the other solid, by crossing parity along an arc from a reference: a direction
drawn on one of that solid's own faces. The reference was carried out to the
edge's own length, and its side of every other face was read there. Two faces
that lie within ε of each other as far as they run are one sheet. At thirty
times that distance they are read apart, and the parity counts a wedge of
material, or a gap, that no solid holds.

The cone names each edge's class (`BooleanNaming::edge_classes`) and decides
no part of the body here. `emit_topo`'s `senses_at` reads those classes at a
vertex that no operand names, and writes them in its name.

## Measured, at ε 1e-9

**Through a document**: two extruded blocks side by side, the second's side
leaning 0.3 or 0.9 ε into the first at its far end, assembled, split across,
and the half that keeps the seam cut by, met with or united with a prism whose
edge crosses the seam.

| The edge, either way from the seam | Pairs that build | Named otherwise than over flush blocks |
|---|---|---|
| 1 | 95 | 0 |
| 30 or 300 | 137 | 100 |

The edge's sense is `Inside` where it is `Leaves`.

**Through the kernel**, over the same blocks whole and some thousands of drawn
tools: the classes differ in about a quarter of the pairs that build, none
of them with a tool of length 1. No volume and no count of cells differs.

## Not this row

- The leaning blocks refuse in some poses where the flush ones build, with an
  escalation, at every length of tool. It was not looked into.
- An edge that runs out between the two sheets, off both by less than ε at
  their reach and by more at its own, is inside a wedge that no solid holds
  too. Its own side of each is still read at its own length.
