---
id: a-cut-by-three-flush-overlapping-pieces-refuses-lineage-row
kind: issue
title: "A cut by three pieces that overlap and are flush refuses LineageRow, which reads as a kernel defect"
status: open
opened: 2026-12-26
priority: P2
---

Found by a reviewer of PR 11074, over drawn bricks. The target is
`[0, 3] × [1, 6] × [2, 3]`; the tool assembles

- `[1, 4] × [1, 3] × [0, 4]`,
- `[2, 4] × [1, 2] × [3, 5]`,
- `[2, 5] × [1, 2] × [1, 4]`.

`topo::boolean_op_with` refuses the cut with `BooleanError::LineageRow`, whose
text sends its reader to report a kernel defect. Every piece is a brick and no
gap is near the tolerance, so nothing in the scene says so. Not traced: which
step wrote the row, and whether it is a step of the tool's own union or of the
cut by it.

## Done when

The cut builds, or refuses for a reason that the scene has.
