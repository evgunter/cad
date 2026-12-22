---
id: a-curved-faces-corner-cell-has-no-part-reading-with-nothing-held-out
kind: issue
title: A curved face's cell at a corner of two walls has no part reading with nothing held out; its lone vertex held out, the corner reads
status: closed
opened: 2026-12-10
closed: 2026-12-16
pr: 9474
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

## Resolution (2026-12-16, EMBEDWALK lane `curved-remeasure`)

EMBED is out of usage, and EMBEDWALK has taken over its work; this
row was re-measured and closed by EMBEDWALK.

**The witness embeds at every ε.**
`band_turn_overrun_fillet::the_sweep_builds_every_convex_overrun_at_the_probes_closed_forms`
asks the gate (depth 40, 65,536 pairs) 1,134 times, and all 1,134 read
`Embedded`. That holds on main `3ca3f2c139` at the default ε (1e-9),
at 1e-6, at 1e-9 and at 1e-12. The gate's ask was logged and passed
(`embedwalk/budget-remeasure-instrument`'s hook). Hosted probe runs:
49874311384, 49874379425, 49874426253 and 49874476301.

**What moved it: PR 8930** (`embedcone/cell-floor`, "the walk's depth
floor is read off each cell's own area, not one count per pair"). This
was bisected at the default ε on first-parent merges, running the
overrun row alone:
- These refuse 2 asks `Budget(Depth)` at Cylinder `5v3` / Plane `8v1`:
  `d43464bdf1` (PR 8945's merge, run 49903030918), `1ca93cd852`
  (49902985771), and `571c1221c3` (49906318061). Only a STATUS render
  lies between `571c1221c3` and PR 8930's merge.
- These embed all 1,134: PR 8930's merge `c0cad4b55b` (49906614907),
  then `e191cbd4b1`, `e8d6a1a8bd`, `b1a1945e26` and `8fca561f30`
  (49903058661, 49903084256, 49898464722 and 49898520779).

So the cell is parted below the old per-pair floor by the walk's
depth. No part reading of the corner parts it. Whether
`present_chart` with nothing held out reads that corner cell was not
re-measured. No witness needs it now, so the question above has no
body. The posture question it was paired with (PR 8923) stays where it
was filed.

