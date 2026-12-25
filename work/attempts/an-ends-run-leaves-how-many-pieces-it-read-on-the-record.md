---
id: an-ends-run-leaves-how-many-pieces-it-read-on-the-record
kind: issue
title: "A run between a root and an edge's end leaves how many pieces it read on the record, so a box that halves once more parts from its members"
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by a draw of a line past an arc's gap (2026-12-24, PR 10859's lane),
on main at 048ac657fa.

`geom-brep` `curve_face/carrier_distance.rs` certifies a run of a carrier
between a root and an edge's end by pieces, halving where one does not
answer, up to a budget. Each piece leaves its verdicts (`EndRunRead::Run`,
`EndRunRead::At`). A box's enclosures are wider than its member's, so the box
can halve another number of times. Both answer the same, nothing is left
undecided, and the two records differ in how many pieces they hold, so the
leaf is `Parted` and never bisected.

**Seen through `curve_pair::meet`, and cured there.** One pose in about 60,000
drawn: a circle's arc run past its gap and a line, `[r, turn, start, stop,
from, to]` = `[0.29817650358133124, 0.0034855177676298703,
1.7940585105001875e-9, -8.995847564065162e-6, -0.04, 0.05]`, the box `turn`
± 4.7238e-6. Neither certifies the run there and both spend the budget
(`JOIN_BUDGET`), on other pieces. `meet` keeps its readings off the record
since `attempts/meet-records-its-answer`, and the pose is a fixture of
`found_meeting_rows::a_box_that_takes_another_road_leaves_its_middles_record`.

**Left**: the same run against a *surface*, which other readers leave on the
log: `run_reading`, read by `curve_face/pose.rs`, `curve_face/cross.rs` and
topo's `boolean/face_reading.rs`. Read from the code, and no box there was
seen to part.

The answer is a question of the whole run (is it on the carrier), and the
pieces are how it is read, so they belong in one attempt of the reader door
(`geom_core::k_stats`), whose one verdict is what is recorded.

Done when a run's record is that one verdict, with a box against a surface
that halves otherwise than its middle as the row that holds it.
