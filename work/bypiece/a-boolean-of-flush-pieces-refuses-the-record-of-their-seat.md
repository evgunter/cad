---
id: a-boolean-of-flush-pieces-refuses-the-record-of-their-seat
kind: issue
title: A cut or a union of two pieces that rest on each other refuses to carry their seat where the other operand is flush with it
status: open
opened: 2026-12-29
priority: P2
---

Found by BYPIECE, over drawn bricks with whole corners (PR 11130). Each scene
is one run of `topo::boolean_op_with`, shrunk to the fewest bricks that refuse so.

One run over two bricks that rest on each other, `CarryRefused` on the record of
their seat, `Unread`:

- the assembly of `[0, 3] × [3, 4] × [1, 3]` and `[2, 3] × [1, 3] × [2, 4]`,
  cut by `[2, 4] × [1, 4] × [0, 3]`;
- `[1, 2] × [3, 4] × [0, 2]` united with the assembly of
  `[1, 4] × [3, 4] × [0, 1]` and `[1, 2] × [0, 4] × [1, 4]`;

and `Stale`:

- the assembly of `[1, 3] × [0, 4] × [0, 1]` and `[3, 4] × [0, 1] × [1, 3]`,
  united with `[3, 4] × [0, 3] × [0, 2]`.

Not traced. A cut that ran each piece by itself would not read the seat in the
run at all.

## Done when

Each scene builds, or refuses for a reason that the scene has.
