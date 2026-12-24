---
id: main-red-an-arc-verbs-slab-over-a-box-stops-at-its-loops-self-meeting
kind: issue
title: Main red (slow set): each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage reads its ±1e-6 circle at LoopSelfMeetingUndecided
status: closed
opened: 2026-12-24
priority: P3
cost: E
closed: 2026-12-24
---

`sweep` `tests/a_sweep_keeps_the_frame_it_is_handed.rs`
`each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage` (a slow-set row)
is red at the default ε, at one cell of its table:

- `circle ±1.0000000000000002e-6`: pinned finish "VolumeUncomputable", got
  finish `NotFinished { findings: [LoopSelfMeetingUndecided { .., why:
  Escalated(..) }] }`.

Found by PR 10537's `probe.yml` (run 51581191874, 534 of 535 rows pass). It
reads the same with main's `quad_lane.rs` in place of that PR's, so it is
main's and not that PR's.

**Likely cause, not bisected:** PR 9830 (merged 2026-12-24), which made tier 3
ask whether a planar face's boundary crosses itself. The circle's two arcs
share both their ends, and over a box as wide as 1000 ε that question is
undecided before the volume is asked. Both endings refuse.

Not the same as the two rows on this test that closed on 2026-12-24
(`main-red-each-arc-verbs-slab-over-a-box-reads-three-rows-off-their-pinned-stages`,
`main-red-an-arc-verbs-slab-over-a-box-reaches-three-other-stages`): those
moved three other cells.

Owed: confirm the cause, then either re-pin the cell with its history sentence,
or, if a loop of two arcs that meet only at their shared ends should not ask,
fix the question.

## Closed (2026-12-24): re-pinned by PR 10404

The cause is confirmed by a run on each side: the row passes at PR 9830's
first parent (80c34be132) and fails on this cell alone at its merge
(bae3de2f19). Both endings refuse, and at a box of 1000 ε the earlier
question is undecided in earnest, so the cell is pinned at the question that
is now asked first.

**Later that day, PR 10556 pins the cell at `VolumeUncomputable` again.** The
question is decided there after all: a line through each end the two arcs
share parts them, which reads the disc's half turn and not the box
(`geom_brep::curve_pair::apart_past_ends`). So the finish goes on to ask the
volume.
