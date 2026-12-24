---
id: an-ends-run-leaves-how-many-pieces-it-read-on-the-record
kind: issue
title: An end's run leaves how many pieces it read on the record, so a box that reads another number parts from its members
status: open
opened: 2026-12-24
priority: P1
cost: E
---

Found by the draw that proves
`a-pose-that-asks-whether-the-found-meetings-are-all-leaves-which-road-answered-on-the-record`
(2026-12-24, found-roads lane), on main at 048ac657fa and on that branch
alike.

`geom-brep` `curve_face/carrier_distance.rs` certifies a run of a carrier
between a root and an edge's end by pieces, halving where one does not
answer. Each piece leaves its verdicts (`EndRunRead::Run`,
`EndRunRead::At`). A box's enclosures are wider than its member's, so the
box can halve once more where the member's piece answered. Both answer the
same, nothing is left undecided, and the two records differ in how many
pieces they hold, so the leaf is `Parted` and never bisected.

One pose, from the review's draw of PR 10287: a circle's arc run past its
gap and a line, `[r, turn, start, stop, from, to, q]` =
`[0.29817650358133124, 0.0034855177676298703, 1.7940585105001875e-9,
-8.995847564065162e-6, -0.04, 0.05, 1.0]`, the box `turn` ± 4.7238e-6.
It is about one box in 60,000 drawn.

The answer is a question of the whole run (is it on the carrier), and the
pieces are how it is read, so they belong in one attempt of the reader door
(`geom_core::k_stats`), whose one verdict is what is recorded.

`curve_pair/found_meeting_rows.rs`
`a_box_that_answers_leaves_its_middles_record` passes these verdicts over
and cites this row. Acceptance: it reads them again and holds, and the pose
above stands beside it as a fixture.
