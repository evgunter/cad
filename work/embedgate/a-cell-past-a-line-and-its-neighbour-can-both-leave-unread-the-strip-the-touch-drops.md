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

**Nor where a neighbour read by lines starts a few ulps short of a reflex
corner.** The line's edge ends at the corner and reaches such a cell by no more
than the reach concedes, so the cell is not run out to the line either; and the
cell along the line stops where the other starts. A patch of the strip a few
ulps of the chart each way is in no rectangle. Open on main until PR 10210,
which is to run the cell along the line on to the end of the line's edge.

**Measured** (the pole-joints lane, PR 10210, 2026-12-24): in 12 of 12 cells
posed so, the strip is in neither rectangle. It is at most one strip wide:
2.5ε with PR 10210's bound, and with no stated bound before it.

**What it could cost:** two faces that meet inside such a strip only would be
certified apart. **No pair and no body that does is known.**

Two separate results of the torus-meridian lane (PR 10452), both on the reflex
corner:

- the gap, at the reader: one face made up on a cylinder, the lower cell 2 and
  4 ulps short of the corner, with a farther line of the face and without.
  `injective::presentation_rows::a_patch_at_a_reflex_corner_is_held_by_no_cell_beside_it`
  pins it, and turns red when either cell below the line takes the patch in;
- a search for a body, one family: 336 built poses of a block whose wall
  crosses the patch from the corner. The crossing pair is refused in each, by a
  distance reading, so none of them shows the gap deciding anything. The
  neighbour read by a curve was not searched.

**Fix:** widen the lower cell in `present_chart_in` before any reading takes
it, by a curve too, so that the strip is held by the cell across in every
reading. It must also widen a near cell read by a curve, which the first trial
left out. Branch `embedgate/overrun-strip`, into main, two reviews. PR 10452
rests on the same sentence, pins the gap as known, and lands after the fix.
