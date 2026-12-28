---
id: a-walls-corner-of-two-arcs-at-a-tied-vertex-is-read-from-neither
kind: issue
title: A wall's corner of two arcs at a tied vertex is read from neither, so two rods whose slanted rims cross on their common ruling are refused
status: closed
opened: 2026-12-28
priority: P2
cost: E
branch: embedgate/rim-corner-of-two-arcs
closed: 2026-12-28
---

## Finding

`A ∪ B` of the crossing rims
(`crates/sweep/tests/sheets_part_on_slanted_rims.rs`,
`no_body_at_the_crossing_rims_is_told_it_crosses`): two rods tangent inside
along a ruling, each cut by a slanted plane through one point of it. The
body is valid at every tilt, by where the walls stand
(`walls_either_side_of_bs_cut`). Where both cuts are slanted the question
refused the two walls at that vertex, `Uncertified { Vertex, Departure }`.

`A`'s wall has a corner there of two ellipse arcs: its section by `B`'s cut, tied
to `B`'s rim by tier 3, and its own rim. The corner is presented as a quadrant
whose axes lean off both arcs, so neither side is on the plane the tied-vertex
arm reads, and the arm finds no tied side in a cell of any size. The arc could
be read on past the vertex (`injective::tied_rim`), but a curved second edge at a
vertex shared alone was read on only as one run with it.

Found with the reflex-corner lane, which measured the walls refused at all seven
of its tilts, on main and on the gate.

## Fix

For the tied-vertex arm alone the tied arc is read on past the vertex where the
other arc is decided strictly onto the wall's side of it at order one
(`injective::Through::strict`). The readings at order two and of a horn are left
out: each concedes a depth of its own.

It frees `A ∪ B` at four tilts of the nine, (0.2, 0.5), (−0.3, 0.6), (0.3, −0.4)
and (0.5, 0.2), at ε 1e-9 and 1.37e-12. At 1e-6 it frees three of them.

## What it does not reach

(−0.3, 0.6) at ε 1e-6. The walls are refused there in two cells about 6e-3 from
the vertex, neither of which holds it (`Uncertified`, `Departure`, one of them at
its 40 cuts). Beside the vertex the walls are within the band of each other out to
about `√(4·K·ε)`, and the tied-vertex arm reads cells that hold the vertex alone.
It is the class of
`work/embedchart/two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget.md`.

(0.45, 0.5) and (0.5, 0.45) are refused at a flat cap against a wall, where a
quadrant leans 1/16 past its edges and the two faces are 0.05 rad apart. The
reflex-corner lane has that on `embedgate/leaner-corner`.
