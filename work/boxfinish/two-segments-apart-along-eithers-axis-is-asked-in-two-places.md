---
id: two-segments-apart-along-eithers-axis-is-asked-in-two-places
kind: issue
title: Whether two segments lie apart along either one's axis is asked in two places, by two rules
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Two segments whose projections on any one unit lie apart are apart, so the gap
along either's axis answers alone, and the order of the two chooses nothing.
Two readers ask it:

- `gaps_apart` in `crates/topo/src/validate.rs`, for a ring's straight edges, on
  `AtRestRead::RingMeetGap`: `a`'s axis, then `b`'s. It charges nothing for the
  ends' rounding, and its log keeps the axis that did not answer.
- `screened` in `crates/geom-brep/src/curve_pair/pose.rs`, the router of two
  lines, on `EdgePairPose::Gap`: the same two axes, each with the parallel margin
  beside it, less a charge for the rounding. Where the charge leaves a reading
  open over a box, the bare one may answer no (`past_less`). Its log holds the
  answer alone.

Read, not run: whether a boxed ring loses a leaf to the axis that `gaps_apart`
leaves on its log.

**Done** when the two take one reading of a pair of segments' gaps, or the row
says why they cannot.
