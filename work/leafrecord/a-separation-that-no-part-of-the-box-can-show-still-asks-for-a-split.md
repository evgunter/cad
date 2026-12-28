---
id: a-separation-that-no-part-of-the-box-can-show-still-asks-for-a-split
kind: issue
title: The separation reading asks for a split of a box of which no part can be past the band, so a few splits are spent for nothing
status: open
opened: 2026-12-25
priority: P3
cost: M
---

From the re-check of PR 11047 (branch `review/stand-clear`, 2a5621dbbbf, rows
`probe_splits_spent_for_nothing` and `probe_slides_by_the_band` in editor-core's
`a_block_clear_of_a_cube_certifies_whole.rs`).

`door_one` (`crates/topo/src/census.rs`) puts what `stand_clear` went without
ahead of Door 1's own reading where `k_stats::Wanting::may_settle` says that a
smaller box may settle it, and the drive then splits the box. Its two halves do
not ask the same:

- `corners_clear` notes a corner only where its enclosure reaches the side that
  the others are on (`edge_reach`);
- the separation reading (`faces_stand_apart`) notes any gap whose enclosure is not
  final. One that straddles the band's edge on the far side, minus 10 eps, or
  plus or minus 1 eps, is noted, though neither side of that edge is clear.

So a box of which no part can be shown clear is split. Measured at eps 1e-9,
the block's underside in the gap at every member:

| pose | certified | splits |
|---|---|---|
| a block 12 to 20 eps off the cube's rim, its underside at 5.3 or 3.7 eps | 0 | 12 (2.3 s, against 0.2 s refused at once) |
| the same, 13.5 to 14.5 eps off | 0 | 13 |
| a block 10 to 30 eps off the half cube's cut, at 5 eps | 0 | 7 |

**The table was measured when a gap was read less 24 eps.** It is now read less
the faces' own error, 4 eps (PR 11805), so a gap square to a side is shown clear
from 14 eps, and each of the three boxes may have a part that is. The poses that
no part can clear are now those whose gaps all lie under 14 eps, 8 to 13 eps for
one. Their splits are not measured.

The price is bounded: one chain of leaves for each edge of the band that the
gap crosses, down to the drive's depth.

**A second cost of the same arm:** a box whose nominal is not clear, though a
part of it is, pays 8 to 15 splits for nothing. Its clear leaves end as
`FlipCrossing`.

**What may cure the first:** the separation's arm asks for a split only where
some part of the box can be past the band, that is where a gap's enclosure
reaches the clear side, as `corners_clear` does.

**`stand_clear` cannot tell that by itself.** `faces_stand_apart` leaves one
escalation for each question, and it carries the margin of the first direction
that ended undecided. A filter on that margin would drop the split where the
first direction straddles minus 10 eps and a later one reaches the clear side,
and so refuse a box that divides today.

**The shape that would do it:** `separating::parted_by` keeps beside its answer
whether any undecided gap reached the clear side (`edge_reach().above`), and
`face_pair::faces_parted` hands that out with the same of the depth gap and the
in-plane reading. Only `stand_clear` reads it, and no record and no other
caller's answer moves. That threads one bit through four files
(`separating.rs`, `face_pair.rs`, `depth_gap.rs`, `in_plane.rs`), which was
judged not worth 7 to 13 splits. Nothing that is certified depends on it.

**Done** when a pose whose gaps all lie under 14 eps, and past 10, is refused with
no split, and the slide of
`a_box_is_divided_where_a_part_shows_the_faces_clear` still certifies whole.
The second cost is measured again then, and gets a row of its own if it stays.
