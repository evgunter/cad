---
id: a-line-pairs-gap-reading-is-a-range-boundary-where-no-contact-changes
kind: issue
title: profile::seg reads segment_gap before any side, so every line pair whose projections start or stop overlapping is a decision flip that bounds a certified range, though the pair's contacts are none on both sides
status: closed
opened: 2026-10-28
priority: P2
cost: M
closed: 2026-12-25
pr: 11024
---


Found by the GREEN lane `green/slow-set-reds` (2026-10-28) while
re-greening `editor-core`'s `docm9_range` rows.

`profile::seg`'s `line_line` (`crates/profile/src/seg.rs`, `line_line`
and `gaps_apart`) decides **`segment_gap`** on every line pair before
any `chord_side`, which is how it avoids escalating on a near-collinear
pair whose sides are in band. The cost: the gap's sign is a decision
of its own. Over a parameter range, a non-adjacent pair whose
projections go from overlapping to apart along one axis flips it, and
the range walk (`editor_core::range`) stops there as a
`DecisionFlip`, although the pair has no contact on either side and
the built product does not change.

Witness: `docm9_range`'s notch, (0,0),(0.5,h),(1,0),(1,1),(0,1). Its
only real boundary is the crossing at h = 0, but `segment_gap` flips at
h = (1 − √2)/2 (edge (0.5,h)–(1,0) against the left wall) and at h = −1/2
(edge (0,0)–(0.5,h) against the top edge). From the old nominal −0.25,
the walk up stops at offset 0.0429 instead of 0.25. The row
`docm9_range::a_gap_between_two_lines_is_a_decision_flip_below_the_crossing`
pins this. The other notch rows moved their nominal to −0.125 and their seed
to [−0.0625, 0.15], so the crossing is the one boundary inside it.

So every certified range over a profile parameter is now narrower
wherever two lines' projections meet, by a decision that changes no
contact. That is a design question for CPAIR: read the sides first and
the gap only where they do not separate (that brings back the
escalation the gap reading was added to avoid), or give the range walk
a way to tell a flip that changes nothing downstream. Not fixed here.

The ill-conditioned half is fixed (PR on `green/slow-set-reds`):
`geom_core::one_line`'s `apart()` read an overlap by its LENGTH, so a
perpendicular span, which projects to a point, sat at the gap's zero
at any depth inside the other span. It now reads the overlap's depth.
A pair that shares a vertex is no longer read (its gap is zero by
construction).

**What the depth reading does at Interval** (2026-10-28, PR 5952's
review, MINOR 1). At f64 no outcome moves: every reader acts only on a
`Positive` gap, and a `Positive` reading is bit-identical. Over an
Interval box it is not so. A lower `apart()` can turn a definite `Zero`
into an in-band escalation, as when a point's projection sits within the
band of the other span's end and the length read a flat 0.

`gaps_apart` reads past that escalation, but it stays on the node's log.
`editor_core::drive`'s leaf classifier (`classify`'s step (2),
`log_read(escalations)`) reads `v.escalations` even on a
`NodeResult::Ok` node, so a screen's escalation that changed nothing in
the build still prices the leaf as a sliver or bisects it. Two instances
on PR 5952:
- the `m10_6` planted flip's accounting move;
- `kstats_bracket_rows::a_pre_pass_that_escalates_before_failing_carries_the_escalation`'s
  second `segment_gap`.

The question for `drive.rs`'s owner (SCALAR, by `work.py territory`) is
whether an escalation a screen read past, on a node that built, should
refuse a leaf at all.

**Met by BOXFINISH's expression-question unit (2026-11-22):** an L-shaped
step, `(0,0) (1,0) (1,h) (2,h) (2,1) (0,1)` with `h` a parameter, extruded,
certifies over no box of `h` at any width (`h = 0.25 ± 1e-9`, `± 1e-7`,
and `h = 40ε ± 2ε` alike), on that unit's merge base and on its head: the
profile node builds and logs two or three `segment_gap` escalations whose
enclosure is a few times the box (`[-6.0e-9, 6.0e-9]` at `± 1e-9`), the
riser `[0, h]` against the far side `[0, 1]` among them, which share an
end. The unit's driver row uses a quadrilateral with no parallel sides
instead (`editor-core/tests/m10_3_driver_interval.rs`, `riser`).

## Closed

A pair of segments is one question of validation (`profile::Gate::SegmentsMeet`), and the record holds its answer and not the readings that settled it. The gap is still asked first. It is a screen that leaves nothing behind, so its sign bounds no range and an undecided one splits no leaf.

The notch's proof now runs past both zeros of the gap, to its crossing (`docm9_range::a_proof_runs_past_where_two_lines_draw_level`), and the planted flip's refused mass is the 1/12 of its box that lies past the crossing, where it was 0.51. So the question left to `drive.rs`'s owner does not arise from this reader: no escalation is left for the leaf to read. (BOXFINISH)
