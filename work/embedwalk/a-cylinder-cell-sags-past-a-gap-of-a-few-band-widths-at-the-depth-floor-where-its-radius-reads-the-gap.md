---
id: a-cylinder-cell-sags-past-a-gap-of-a-few-band-widths-at-the-depth-floor-where-its-radius-reads-the-gap
kind: issue
title: A cylinder cell sags past a gap of a few band widths at the depth floor, where its radius about the axis reads the gap at any depth
status: open
opened: 2026-12-10
priority: P1
cost: M
---


## Finding

`reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim`
(`sweep`) refuses `Budget(Depth)` at the gate's budgets at the drum's
wall, Cylinder `3v1` (`R = 1`), against the face Plane `6v1` of a cube
whose corner stands `δ = 20ε` inside the wall: true gap `2.000e-8`,
refined from the faces' points. Measured on
`curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`'s
`## Traced (2026-12-10, …)` (probe runs 48694107385 and 48695805320,
`embedwalk/curved-witness-trace-probe`, MEASUREMENT ONLY).

At the floor the wall's cell spans `du = 1.53e-3`, and along its normal
it sags `2.94e-7` (`R·du²/8`), fifteen times the gap. Its hull is its
carrier to `1e-15`, and the cube face's part is exact. No direction
parts the two hulls: the faces' nearest points read `−5.1e-7` and the
five read `−2.40e-7` at best. Recentred on the nearest points:

| rescale of the floor pair | `2^2` | `2^0` | `2^-2` | `2^-4` | `2^-6` … `2^-10` |
|---|---|---|---|---|---|
| best support gap | `−4.7e-6` | `−2.7e-7` | `+1.6e-9` | `+1.9e-8` | `+2.0e-8` |

So the walk would see the gap once the cell's `u` comes under
`√(8δ/R) = 4e-4`, two to four levels past depth 40. The face-level depth
gap read at the root (`parted_in_depth`,
`crates/topo/src/clearance.rs:5377`) refuses the same `20ε`: its two
pads, `2 × boxes::sweep_pad_width` (escalation `10ε` and `2ε`, twice),
come to `24ε`.

## The smallest fix (EMBEDWALK)

Read the depth about a cylinder cell's axis per cell pair on the
distance path. The cell lies at its radius exactly, and a partner's
plane part lies within the radius of its farthest corner, since
distance from a line is convex. So `R − max_corner_radius` (or
`min_radius − R` for a partner outside) bounds the pair's separation
from below with no sag in it. The probe reads `+2.000e-8` at the floor
and at every rescale from `2^4` down. A partner outside the radius
needs its least radius, which is not at a corner (on
`review_curved`'s floor pair, `+7.8e-8` from the face's points). The
same holds for a cone's or a sphere's cell about its axis or centre.
Whether the cell-level reading owes the face-level pads is the design
question: it reads carriers the walk already holds as enclosures, not
a placement.
