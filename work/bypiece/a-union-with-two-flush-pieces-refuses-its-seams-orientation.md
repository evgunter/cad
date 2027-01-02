---
id: a-union-with-two-flush-pieces-refuses-its-seams-orientation
kind: issue
title: A union with two flush pieces of one operand refuses SeamOrientation or desyncs at its join
status: open
opened: 2026-12-29
priority: P2
---

Found by BYPIECE, over drawn bricks with whole corners (PR 11130). Each scene
is one run of `topo::boolean_op_with`, shrunk to the fewest bricks that refuse so.

- `SeamOrientation`: the assembly of `[1, 3] × [3, 4] × [0, 2]` and
  `[1, 2] × [2, 4] × [2, 3]`, united with `[1, 2] × [3, 4] × [2, 3]`, which is
  a part of the second.
- `JoinDesync { what: "every chord arc separates a loose scaffolding pair" }`:
  the assembly of `[0, 3] × [3, 4] × [1, 3]` and `[2, 3] × [1, 3] × [2, 4]`,
  united with `[2, 4] × [1, 4] × [0, 3]`.
- `Join(SectionLoopUndecided)`: `[1, 2] × [1, 4] × [3, 4]` united with the
  assembly of `[0, 1] × [2, 4] × [1, 4]` and `[1, 3] × [1, 4] × [3, 4]`.

Each reads as a kernel defect, and every number in the scenes is whole. Not
traced.

## Done when

Each scene builds, or refuses for a reason that the scene has.
