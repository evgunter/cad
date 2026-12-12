---
id: a-sphere-meeting-a-cylinder-at-a-shallow-angle-splits-to-the-depth-floor-at-the-circles-seam-vertex
kind: issue
title: A sphere meeting a cylinder along a full-turn circle at a shallow angle (sine about 3e-4 or less) is split to the depth floor at the circle's seam vertex and refuses Uncertified Departure: the nearly domed vessel's cavity at f64
status: closed
closed: 2026-12-06
pr: 8558
opened: 2026-12-06
priority: P0
---


## Finding

Measured 2026-12-06 for EMBEDGATE (lane f64-cavity, on main
`136648b158`) with the shell's cavity gate asked at f64
(`the-f64-cavity-gate-refuses-thirty-two-valid-shells`, local and
uncommitted; dev profile, topo at opt 0).

`shell_curved_mouth::a_dome_short_of_tangent_shells_at_its_upper_root`
(`crates/sweep/tests/shell_curved_mouth.rs`) shells
`common::shell_operands::nearly_domed_vessel(0.5, 0.6, gap)` at
`t = 0.05`. The operand is three full-turn faces (sphere `2v1`,
cylinder `3v1`, plane `4v1`); tier 3 passes it, and on main it shells
to its closed form. Its cavity's sphere (radius `0.45 + gap`) meets its
cylinder (radius `0.45`) along the circle `Edge(4v1)` at an angle of
about `√(2·gap/0.45)`.

| gap | angle (rad) | verdict | discharged / splits | time |
|---|---|---|---|---|
| 1e-12, 5e-10, 2e-8 (the row's three) | 2e-6 to 3e-4 | `Uncertified { 2v1, 3v1, Edge(4v1), Departure }` | 18,429 / 26,615 (at 1e-12) | about 19 s each |
| 1e-6 | 2e-3 | `Embedded` | 9,212 / 9,207 | |
| 1e-4 | 2e-2 | `Embedded` | 1,076 / 1,071 | |
| 1e-3 | 7e-2 | `Embedded` | 284 / 279 | |
| 1e-2 | 0.2 | `Embedded` | 178 / 172 | |

The exactly tangent dome (`a_tangent_dome_shells_at_its_tangent_circle`)
is `Embedded` at 52 discharged.

**Where it stops** (gap 1e-12): the refusal is the depth floor
(`CellBudget::Depth { 40 }` on a `Departure` split in
`clearance.rs`'s walk), not a `departure` return. The last pair:
sphere cell `u ∈ (-5e-324, 0.00307)`, `v ∈ (-0.00153, 0)`; cylinder
cell `u ∈ (6.27705, 2π)`, `v ∈ (-0.00215, -5.1e-8)`. The two cells
stand on opposite sides of the seam (`u = 0` against `u = 2π`), at the
vertex where `Edge(4v1)` meets the seam. Splits scale about as one over
the angle, so below about 3e-4 the departure split no longer parts the
pair before depth 40. Whether the seam vertex is necessary (whether a
cell pair on one side of the seam also fails at these angles) is not
measured; a lower-bound denormal `-5e-324` on the sphere cell's `u` was
seen and not followed.

Neighbours: `work/embed/a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth.md`
is the plane-faced shape of a shallow angle reaching the depth floor.

Blocks the f64 cavity gate: this is the one test row whose valid body
the switch refuses.

## 2026-12-06: traced and fixed (EMBEDCHART, `embedchart/shallow-seam-vertex`)

**Not the seam, and not a missing separator.** At every deep pair the
cylinder cell is presented (its zero the circle, on `YHi`), and the
sphere cell is `Unpresented::Local` at `present_chart_in`'s exit where no
near line has the cell on its face side and none touches it. The sphere
cell `v ∈ (−0.0015, 0)` lies wholly below the circle's chart line
`v = +2.108e-6`: the dome is above it, so the cell holds none of the
face. The ball (`cell_region`) is not clear of the circle, about `ρθ`
away in metres, until the cell is about `ρθ` wide, hence the 1/angle.
`sheets` would read the cell missed from the face's `v` extent, but the
face's outer loop spans a turn of `u` (the seam's two uses), so
`face_extent` reads `Extent::Wraps`, and on a chart with a singular set
it bounded nothing on `v`. The loop closes in the chart all the same (the
circle, the seam's two uses and the run along the pole), so its hull
`v ∈ [2.108e-6, π/2]` holds the face, as it does for a loop that spans
no turn. Pairs at `u ≈ π` were in the same state at depth 39; the walk
is depth-first and met the floor first at `u ≈ 0`. The cell's `−5e-324`
is `full_turn()`'s one-ulp outward guard.

**Fix:** `Boundary::closes` (the outer lift's `closes_in_chart`, set in
`clearance::boundary_of`), read by `face_extent`'s `Wraps` arm on a
chart with a singular set: the outer hull, its singular latitudes put
in. The cylinder's carrier then signs the sphere piece across the circle
at any cell size. Embedded at 52 discharged / 47 splits in about 30 ms
(opt 1) at every gap from 1e-12 to 1e-4, against 18,429 / 26,615 refused
in about 5 s.

## Closed (2026-12-06, PR 8558)

A seamed face's closed outer loop bounds its latitude on a chart with poles, so the shallow dome holds. Dual review; mutants M1–M5 red. The Unknown-arm instance of a wrapping face is recorded on its own row.
