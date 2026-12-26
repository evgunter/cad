---
id: a-cell-past-a-line-and-its-neighbour-can-both-leave-unread-the-strip-the-touch-drops
kind: issue
title: A cell past a line and its neighbour can both leave unread the strip the touch drops, beside a curved reading
status: open
opened: 2026-12-24
priority: P1
---


`vacuous` (`crates/topo/src/injective.rs`) reads a cell as empty of its face
where the cell lies past one of the face's lines, and lets the line stand
inside the cell by a rounding's strip (`few_ulps`). The strip is then the
neighbour's to read. Its argument is that the neighbour, which has the line on
its face side, runs its rectangle out to the line and so holds the strip.

**That is not so where the neighbour is read by a curve.** `present_chart_in`
runs a cell out to a line past its side only on the way to a reading by lines;
a reading by a curve takes the cell's own columns. So the cell past the line
drops the strip, and the cell across does not have it.

**Measured** (the pole-joints lane, PR 10210, 2026-12-24): in 12 of 12 cells
posed so, the strip is in neither rectangle. It is at most one strip wide:
2.5ε with PR 10210's bound, and with no stated bound before it.

**What it could cost:** two faces that meet inside such a strip only would be
certified apart. **No pair and no body that does is known**; the torus-meridian
lane's 336 poses of two kinds of cell showed the gap in the rectangles and no
crossing through it (PR 10452).

**Fix:** widen the lower cell in `present_chart_in` before any reading takes
it, by a curve too, so that the strip is held by the cell across in every
reading. It must also widen a near cell read by a curve, which the first trial
left out. Branch `embedgate/overrun-strip`, into main, two reviews. PR 10452
rests on the same sentence, pins the gap as known, and lands after the fix.

## Read 2026-12-26 (nothing run)

Does the gap still stand on main? Yes, as the code reads. In `present_chart_in` (`crates/topo/src/injective.rs`) the answers of `curved_walls`, `read_visits` and `beside_line` are returned before the block that builds the rectangle `(x, y)` and widens it to a line within a touch of the cell (the comment "widened to it, a superset still"). `curved_walls` is handed the unwidened `piece`.
So the widening has to move above the `curved_walls` call, and hand that call a wider piece: a change to `x` and `y` where they are built today cannot reach a reading by a curve.
