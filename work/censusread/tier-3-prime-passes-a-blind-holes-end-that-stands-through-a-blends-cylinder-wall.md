---
id: tier-3-prime-passes-a-blind-holes-end-that-stands-through-a-blends-cylinder-wall
kind: issue
title: validate_pseudomanifold passes a body whose blind hole's end stands outside it, its edges through a cylinder wall
status: open
opened: 2026-12-26
priority: P0
cost: M
---

Found by the last review of PR 11308 (BAND). A body with four straight edges
through one of its own cylinder walls, and material where there is none,
passes `validate_geometric` and `validate_pseudomanifold`.

## The scene

A plate one high on the outline (x, y; bulge)
`(0,0;0) (1.8,0;0) (2,0.2;0) (2,2;0.5) (0,2;0)`, a blind hole 0.002 across
from below at (1.97, 0.45), and the whole top rim blended at 0.08. On main
before PR 11308 the blend's reach did not see the hole, and built over it:

| Blend | The hole's end | `validate_pseudomanifold` |
|---|---|---|
| chamfer (a plane band) | 0.01 under the top | refuses: "an edge passing through a face … is an unrecorded contact" |
| fillet (a cylinder band) | 0.002 under the top | **`Ok`**, though the end stands 0.033 outside the body |

Over the review's scenes about half of such bodies pass. The two scenes that
the review had kept back pass as well.

PR 11308 makes the blend refuse all of these, so to have the body again,
build at `534930f8b2b`, or make it by hand: a plate with a rounded edge and a
square hole's end through the round. The probes are in
`analysis/review/round-corner-reach/` at `b43eec3f4e0`
(PR 11308's review branch; `run.py`, `genb.py`).

## What is not known

The cause is not traced. By the table, a pierce of a plane is found and one of
a cylinder is not, in one solid and one shell. Whether it is the hole's size
(0.002, at ε 1e-9), the wall's trim, or that a straight edge is never asked of
a curved face of its own solid, is the first thing to measure.

## Why P0

It is the check that every other program calls to say that a body is right.
Nobody is known to build this body on main once PR 11308 is in, and any verb
that does is told that it is sound.
