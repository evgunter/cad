---
id: a-stretch-of-an-edge-in-a-face-stands-though-a-face-record-answers-for-its-end
kind: issue
title: An edge resting in a face stays a finding beside its own record where the edge ends at the face's corner and only a face pair's record answers for that corner
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

An edge lying in a face stays a finding until each end of the stretch is
backed (`ef_bound_backed`, `crates/topo/src/census.rs`). Where the end is a
vertex on a corner of the face, the reading takes a vertex-vertex record or a
shared point. It does not take the face pair whose recorded area holds both
corners, though pass 1 takes that pair for the same two corners and says
nothing of them. So the edge is recorded and still a finding, the body does
not certify, and nothing says which end is unbacked.

Seen in 1 of 115 random pairs of slanted pieces that only touch. `a`
unites three triangular prisms: ring `(0.5, 0), (3, 3), (1.5, 3)` in `(x, y)`,
z 2.5 to 3; ring `(2, 2), (1.5, 1), (3, 3)` in `(y, z)`, x 2 to 2.5; ring
`(2.5, 1), (0, 3), (2, 0.5)` in `(z, x)`, y 0 to 1.5. `b` is the prism on ring
`(1, 2), (0.5, 2.5), (0.5, 1)` in `(z, x)`, y 2 to 3, less the box
`[1, 2] × [1, 1.5] × [2, 3]`, united with the prism on ring
`(2, 2.5), (0.5, 2), (0, 1.5)` in `(x, y)`, z 1.5 to 2.5. The edge
`(2, 2.5, 1.5)`–`(2, 2.5, 2.5)` lies in the face on `x = 2`, and ends at that
face's corner `(2, 2.5, 2.5)`, which the pair on `z = 2.5` holds.

## Owed

The end takes the backing pass 1 takes for its two corners: a confirmed pair
that holds them.
