---
id: a-curved-faces-corner-cell-has-no-part-reading-with-nothing-held-out
kind: issue
title: A curved face's cell at a corner of two walls has no part reading with nothing held out; its lone vertex held out, the corner reads
status: open
opened: 2026-12-10
priority: P1
cost: M
---


## Finding

`band_turn_overrun_fillet::the_sweep_builds_every_convex_overrun_at_the_probes_closed_forms`
(`sweep`) refuses `Budget(Depth)` on 2 asks at Cylinder `5v3`
(`R = 0.1`) / Plane `8v1`: true gap `2.63e-4`. Measured on
`embedwalk/curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`'s
`## Traced (2026-12-10, …)` (probe runs 48694107385 and 48695805320,
`embedwalk/curved-witness-trace-probe`, MEASUREMENT ONLY).

At the floor, the cylinder's cell `u ∈ [6.2586, 2π]` holds the vertex
`19v5` and its two walls: the section ellipse `e1` (shared with the
plane) and the line `e2` on `u = 2π`. The face's part of it is the
cell's side and a sliver at the vertex, `1.2e-10` thick along the
normal against the cell's `7.5e-6`. Read whole (it has no part on the
distance path), the cell overlaps the plane's cell along every
direction tried. Read as its part, it parts along the walk's own
directions (`axA +1.69e-4`, `ctr +6.3e-5`).

No presentation with nothing held out reads that cell, at any depth
while it holds the vertex. `present_chart(piece, &[], &[], band)`
(`crates/topo/src/injective.rs:5146`) goes through `curved_walls`:
`corner_of` (`:10147`) names a corner only against a near edge or a
lone near vertex, and `vertex_corner` and `curves_corner` decline. It
falls through `beside_curve` (`Local(None)`, `:8276`) and `beside_wall`
(`:8023`) to `beside_line`'s fallback (`:5194`). With the vertex held
out alone (`present_chart(piece, &[], &[v], band)`) it reads
`Of(corner = true)`. Halved toward its side, the cell keeps the vertex
at `2^-1` and leaves it at `2^-2`, where it reads `Vacuous` or
`Outside`.

The strut vertex's cell
(`a_split_through_a_wrap_edges_vertex`, Cylinder `2v1`) is unread too,
with three walls (seam, rim, section) at `4v1` down to `2^-10` and
refused with the vertex held out as well (`present_quadrant`,
`leaves_line`). Its part is its whole cell there, so reading it would
not part that pair:
`embedwalk/the-support-test-reads-five-fixed-directions-and-misses-the-one-that-parts-a-curved-cell-from-its-partner`.

## The question (EMBED)

A part reading of a curved face's corner cell: whether a corner whose
vertex is the cell's only vertex may be presented as `OnShared::Alone`
for a part, where nothing is shared. This is with PR 8923's posture
question
(`embedwalk/the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked`,
`## Tried`): whether a curved face's part, with its ε concessions, is
read on the distance path at all.
