---
id: a-line-beside-a-walls-axis-is-refused-by-a-second-reading-of-its-turn
kind: issue
title: A box of lines shown to turn from a wall's axis is refused where a second reading of the turn reaches zero
status: closed
opened: 2027-01-02
closed: 2027-01-02
priority: P2
cost: E
branch: oneround/wall-lead-met
---

**Evidence**: a line against a wall, round or elliptic, forms its turn from the
axis twice (`crates/geom-brep/src/curve_face/`). The axis-parallel rung decides
on `|d × â|` (`WallOffset`, `pose.rs`), and the quadratic divides by
`|d − â(d·â)|²` (`wall_moved`, `line_quadric.rs`), which reads the axis twice.
Over a box the second is the wider, and may reach zero where the first does not.
The discriminant's rung then refuses a line that is shown to cross.

**Shown**: 40,000 boxes of lines 1e-5 to 0.3 rad off a round wall's axis. The
turn is shown in 39,482, and in 1,197 of those the second reading reaches zero.
None answers with a root that has no place: the rung divides by the same number.

**Cured**: the speed that the rung decided on goes to the quadratic, and its
square is met with the lead there. On an elliptic wall it is met with the
section's support too. Held by
`a_box_of_lines_that_turn_from_a_walls_axis_is_answered`.
