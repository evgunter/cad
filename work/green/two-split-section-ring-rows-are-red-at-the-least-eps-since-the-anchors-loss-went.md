---
id: two-split-section-ring-rows-are-red-at-the-least-eps-since-the-anchors-loss-went
kind: issue
title: Main red (slow set) at the least ε: two split_section_rings rows, one whose pinned Interval refusal no longer happens and one that refuses at the departure arm
status: closed
opened: 2026-12-25
priority: P2
cost: E
closed: 2026-12-25
pr: @@PR@@
---

## Finding

`CAD_TOLERANCE_EPS=1.37e-12`, with the default filter ignored (both rows are
in the slow set), `crates/sweep/tests/split_section_rings.rs`, at
`Interval`:

- `a_block_through_a_seam_corners_section_face_beside_its_arc_reads_its_crossing`
  (`:1721`): "the anchor's Interval loss is pinned at the least ε and the
  split built". The pin (`the_anchors_interval_loss`) waits for a refusal
  that no longer comes.
- `a_seam_corners_section_faces_are_embedded_beside_their_arcs_in_every_pose`
  (`:1650`): seams at 1, below, mirrored, refuses `Uncertified { shared:
  Edge, arm: Departure }`, which `refused_across_a_straight_chord` does not
  excuse.

Main's: red alike on main 743ae7862b's `chord_join.rs` and
`splitting/join.rs` under PR 10929's tests, and on that PR's own. Both pass at
1e-9 and at 1e-6. The cause is not traced. A candidate is PR 10682, which ends
a chord's arc at the conic's own reading of its end
(`geom_core::period::Period::run_end`), at every scalar.

The first row's loss is
`work/conic/an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval.md`:
if it is gone here, the pin goes, and that row says so.

## Closed

The cause is PR 10682, and it is a cure that left its pins behind: with
`Period::run_end` put back to the start plus the run, the split refuses at
`Interval`, and with it the split builds. The pins are gone. The second row
then reaches a pose that the split's refusal hid, and that one is pinned, on
the conic row above.
