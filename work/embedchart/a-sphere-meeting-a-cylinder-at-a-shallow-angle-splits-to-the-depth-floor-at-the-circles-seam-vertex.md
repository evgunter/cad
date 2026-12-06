---
id: a-sphere-meeting-a-cylinder-at-a-shallow-angle-splits-to-the-depth-floor-at-the-circles-seam-vertex
kind: issue
title: A sphere meeting a cylinder along a full-turn circle at a shallow angle (sine about 3e-4 or less) is split to the depth floor at the circle's seam vertex and refuses Uncertified Departure: the nearly domed vessel's cavity at f64
status: dispatched
branch: embedchart/shallow-seam-vertex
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
