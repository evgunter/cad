---
id: a-lines-box-answers-while-its-members-are-refused
kind: issue
title: A line held as a box is answered with nothing on record while its members are refused
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the second review of PR 10761, and main does the same. The line walk
(`crates/geom-brep/src/curve_face/line_patch.rs`) can answer a line held as a
box with nothing left on its record while the lines in the box are refused.
The texts at `CUT` and `HELD`, and the row
`a_boxs_crossings_are_every_members`, say that no such member has been drawn.

**The pose**: `RV_CASE=6` of the probe `rv_boxes`
(`crates/geom-brep/tests/rv/boxes.rs` at 8406396d85e, on
`newverbs/review-screw-line-probes`). A revolved chart, ε = 1e-6, an origin
known to ± 6.6e-11: the box is answered, and 6 of 6 members are refused.

**Why.** The box does not read the crossing's cell at once, so it grows it, and
the grown region claims its neighbours. Each member reads the cell at once,
claims less, and stops on a neighbour. No member was read otherwise than the
box: over 360 boxes and 2,160 members none differed in its crossings. So it is
the record that is short, and not the answer that is wrong.

**Done when** a box that is answered so leaves what a member may be refused on,
or a member reads what its box does, and the three texts say what is true.
