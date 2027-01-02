---
id: a-pocket-cornered-20-eps-off-a-walls-seam-does-not-mesh-at-the-least-eps
kind: issue
title: A pocket cornered 20 ε off a closed wall's seam refuses its mesh at the least ε, though the body is right
status: open
opened: 2026-12-29
priority: P2
---


## What

At ε 1.37e-12, `mesh::tessellate` at δ 2e-2 refuses
`TessellateError::PinchWedge` for the intersection, the difference and the
union of the closed wall `barrel_solid(&straight_barrel(), (0.2, 0.7), tol)`
(`topo::test_support`) with the brick
`[0.5, 1.5] × [-20 ε, 0.17] × [0.3, 0.6]`.

The bodies are right:

| | volume | half-width | faces, edges, vertices |
|---|---|---|---|
| intersection | 0.025257740 | 3.9e-14 | 6 14 10 |
| difference | 3.116963332 | 1.4e-11 | 9 20 14 |
| union | 3.167963332 | 1.4e-11 | 9 20 14 |

Each has two edges 20 ε long, 2.7e-11, where the section runs from the brick's
corner to the vertex on the wall's seam.

The same three bodies mesh closed at ε 1e-9 and 1e-6, 20 of that ε off, and so
do the three at `+20 ε` at each ε, whose section does not cross the seam. Which
points the mesher takes for one was not read; the refusal is raised in
`crates/mesh/src/planar.rs` (`Pinches::id_in`, or `note_side`).

## Done when

The three bodies mesh closed at ε 1.37e-12.
