---
id: a-long-edge-over-a-tied-seam-is-named-by-a-wedge-that-no-solid-holds
kind: issue
title: An edge far longer than two blocks that lie within the band of each other is classed at their seam as if a wedge of material stood between them, and its crossing gets the wrong persistent name
status: closed
opened: 2026-12-25
priority: P0
closed: 2026-12-25
pr: 10991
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

**How far it reaches.** A document meets the two solids in one reading, and can
name the crossing wrongly, in a union that takes them whole, and in any verb over a
split half that keeps both. A cut or a meet of the whole assembly takes each solid
by itself (`wire.rs`, `distribute`), so nothing is wrong there. Of two round bars
end to end, joined whole, 24 of 56 pairs were named otherwise than over flush bars;
split, cut and met, 67 of 222; whole, cut and met, 0 of 484.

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

**Through the kernel**, over the same blocks whole and over a thousand drawn
tools: the classes differ in about a quarter of the pairs that build, none
of them with a tool of length 1. No volume and no count of cells differs.

## Not this row

- **An edge that runs out between the two sheets**, within ε of both at their
  reach and past it at its own length. Its own side of each is still read at
  its own length. Driven through a document (a ridge along the seam, 30 long,
  its faces on one side of it): wherever it builds, it is named as the same
  edge is over flush blocks, and in one way whichever order the blocks are
  assembled in. A tool that straddles the seam along such an edge refuses
  `SharedVertexCrossings`, over flush blocks too. What the drive did find is
  `a-union-over-two-blocks-within-the-band-builds-in-one-member-order-and-refuses-naming-in-the-other`.
- **The leaning blocks refuse in about one pose in forty where the flush ones
  build**, with an escalation, at every length of tool. The cure does not take
  these. One pose: the blocks `1..1.5` and `1.5..2` in x, `1..1.5` in y and
  `0.5..1` in z, the second's side 0.9 ε into the first at y = 1.5, less the
  pyramid with its apex at (1.5, 1, 1) and its base at the apex plus
  (0.3439, 0.8679, −0.3585), (0.7426, 0.1255, −0.6579) and
  (−0.2495, 0.1463, −0.9572). Not looked into.
- **Solids that share more than the band allows** are `bypiece`'s.

## Closed (PR 10991, 2026-12-25)

A reference's side of another sheet is read no farther out than both sheets run
along it (`link::Cone::end_on_sheets`). What is left has rows of its own:
`a-tie-is-read-past-the-sheets-where-neither-faces-run-is-known` and
`a-thin-corner-within-ten-bands-is-unread-by-a-long-edge`.
