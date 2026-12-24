---
id: a-split-of-a-cap-on-a-walls-seam-refuses-once-the-seam-merges-away
kind: issue
title: A slanted split of a cap touching a wall along its seam refuses Unread once the seam merges away
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-24
---

Found by `reachhold/split-keeps-a-merged-seams-touch`. Loud, and pinned
by `sweep/tests/a_touch_beside_its_face_record_is_confirmed_on_the_line.rs`
`a_split_across_a_seams_touch_records_the_new_end_on_each_side`.

## What

The unit disc with a seam on the ruling through `(1, 0)`, and the round
boss (r 0.3) with its flat cap tangent there, its rim's vertices off the
ruling. The union builds. Split by a plane through `(1, 0, 0.5)` with
normal `(0, 1, 1)/√2`, it refuses `Carry { Unread }` on the rim and a
wall, in either order of the union. A right split is refused.

**The reach**, measured by the review over 15 planes (six directions of
tilt, steep, nearly level, level, through and near each end):

- The rim's vertices off the ruling: 10 refuse, which is every plane that
  cuts the ruling and merges the seam. The other five leave each side its
  whole wall, so the seam stays.
- The rim's vertices on the ruling: 7 refuse, the tilts along `±y`, one
  oblique and the steep one.
- A second cut can refuse where the first built: a cut leaning along `x`,
  and then its lower part again.

## Why

The union records the seam's edge in the cap, and the rim against the
seam. The split merges the seam away, so the rim is then read against the
merged wall. That reads off the tangent line only beside a face–face row
of the operand (`boolean/records.rs`, `faces_beside`), and here the row
that says the two touch is the seam's edge–face row, whose edge is a face
by now.

## Way in

Hand over the pair of faces that an edge–face row's images have become,
where the row is a touch along the edge. A row that is a touch at a point
says nothing of a line, so the two kinds have to be told apart there.

## Closed

The carry reads a rim beside the wall that a merged seam became
(`boolean/records.rs`, `rows_of_touching_faces`). The two kinds of row are
not told apart by the row. The carry asks the census whether the wall and
the cap confirm as a face–face record, which is what the seam's row lands
as and what the gate reads the rim beside.
