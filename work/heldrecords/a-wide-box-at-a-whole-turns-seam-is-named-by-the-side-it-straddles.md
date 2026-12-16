---
id: a-wide-box-at-a-whole-turns-seam-is-named-by-the-side-it-straddles
kind: issue
title: On a whole-turn span, an Interval root box straddling the seam is named near the start or near the stop by which side of the window it sits, and the end rule answers the two ends' runs differently
status: open
opened: 2026-12-16
priority: P3
cost: E
---


Filed by `heldrecords/mirrored-cross` (PR 9336, fix pass 1).

## What

The review probe `probe_interval_copies_agree_at_wide_boxes` (branch
`heldrecords/review-mirrored-cross-build-a3f91c`) reads 36 of 44,280
`Interval` cases differently by copy, both at PR 9336's reviewed head
`e0e77e767` and after fix pass 1.

Each case is the same. A circle's whole-turn span `(0, 2π)` holds a root
box `±3e-9` in parameter, which is `±6ζ` in arc at radius 2 (`12ζ` wide,
wider than ε), straddling the seam. The
object holds the arc just past the seam.

`Span::place_root` names the box on the turn from the start
(`Span::on_turn`, `Period::at_or_above`). A box astride the window's
closed end is named near the start. One astride its open end keeps its
lifted copy near the stop. So copies of one box a turn apart are named at
different ends:
- near the start, the run to the start is the tiny arc and is on: the
  answer is `Joined(Start)`;
- near the stop, it is the whole turn: the chord in the band's gap
  escalates.

A whole turn's two ends are one point, and the review ruled that a seam
root on a whole turn reads one region. So the readings are not merged. The
copy-dependence is in the box's naming at the seam.

`f64` and point enclosures are unaffected: the probe's narrow boxes, and
its 33,280 copy and lane cases, agree. `origin/main` reads the same 36 of
44,280 by copy (PR 9336's delta review), so this predates PR 9336.

## Owed

Either a seam root on a whole turn names its box the same way on every
copy (for example, read the run to the nearer end as the arc that does not
pass the seam, whichever copy names it), or an argument at the site that
no reader hands a box that wide astride a whole turn's seam.
