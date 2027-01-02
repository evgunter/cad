---
id: a-point-held-by-two-flush-pieces-of-one-operand-refuses-held-pierce-unbuilt
kind: issue
title: A point where two flush pieces of one operand each pierce a face of the other refuses HeldPierceUnbuilt
status: open
opened: 2026-12-29
priority: P2
---

Found by BYPIECE, over drawn bricks with whole corners (PR 11130). Each scene
is one run of `topo::boolean_op_with`, shrunk to the fewest bricks that refuse so.

Two bricks of one operand that share a face hold one point of an edge twice,
and where each pierces a face of the other operand there the Boolean refuses
`HeldPierceUnbuilt`: the assembly of `[1, 4] × [1, 3] × [0, 4]` and
`[1, 4] × [3, 4] × [0, 4]`, met with the assembly of
`[3, 4] × [2, 4] × [1, 2]` and `[2, 4] × [2, 4] × [2, 4]`.

A reviewer of PR 11130 met it with the two operands in general position to each
other and only the pieces of one sharing faces: 6 of 1,800 drawn operations. So
it is met by an ordinary assembly of resting pieces, and not by a lattice alone.
That scene is not kept here.

## Done when

Each scene builds, or refuses for a reason that the scene has.
