---
id: a-face-the-other-operand-never-touches-is-moved-onto-its-plane-where-their-boxes-meet
kind: issue
title: A boolean moves a face onto the other operand's plane, though the two never touch, as soon as their bounding boxes meet
status: open
opened: 2026-12-24
priority: P1
refs: [two-bodies-on-one-plane-that-never-touch-refuse-a-leaf-as-a-turn-where-only-its-boxes-meet]
---

Found by the ATTEMPTS pair-walk lane (PR 10503), measured at `f64` on
`6cf1e6e438` (BOXFINISH's PR 10267), before any change of that lane's.

**What happens.** The glue door (`boolean::glue::decided_glue`) reads the
carriers of every face pair whose bounding boxes meet, and glues each pair
that is on one carrier. It does not ask whether the two faces meet. A pair
whose faces do not is glued all the same, and it changes what is built.

**Pose.** A block, `[0,3] x [0,3] x [0,1]`, with a slot cut through its top
at `x` in `[1,2]`, so that its top is two faces on one plane record. An arm,
the triangle `(0.5,2.5), (2+d,5), (0.5,5)` over `z` in `[0.2,1]`, its top
`4e-10` above the block's (ε 1e-9). The arm meets the first top face. It is
about one unit from the second, and only the two bounding boxes meet, where
`d > 0`. `union(arm, block)`:

| `d` | the block's second top face in the result |
|---|---|
| -1e-3 | on its own plane record, at `z = 1` |
| +1e-3 | on the arm's plane record, at `z = 1 + 4e-10` |

The same at -1e-2 and +1e-2, and with the arm's top `4e-10` below. With the
arm's top at the block's, the second face still changes record. With the
block written first nothing moves, since its own record is kept.

So a face that the other operand never touches is described by that
operand's plane, and whether it is depends on the bounding boxes, which turn
with the frame. The move is under ε, so no reading is wrong at once. The
glued pair also enters `decided`, from which `GlueCensus` picks the side whose
record is kept, so by reading it can change what a pair that does meet
keeps. That is not measured.

**A likely cure**, not weighed and not built: a pair on one carrier whose
faces are read certainly apart (`census::faces_apart`) is not glued. The
door already drops such a pair's row (`glue::touched`), so the glue and the
row would say the same thing. It changes bodies built at `f64`, as above.

**Done** when the two results above have the same faces on the same records.
