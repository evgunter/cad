---
id: the-projection-onto-an-interval-plane-is-as-wide-as-its-normals-width-times-the-lever
kind: issue
title: The projection onto an Interval plane is as wide as its normal's width times the lever from its frame's origin, so a rest with a margin of that size is not placed
status: open
opened: 2026-12-20
priority: P3
---

Found by `embed/rest-trim-bound` (the placement, @ 48f75dc8b6) at the
ε sweep's 1e-12. Nothing here is unsound: a wider projection only
leaves the placement undecided, and the pair is then read by the
cells. The EMBED orchestrator ruled (2026-12-20) that the placement
goes as it is and the lever is not shortened there. Which point of the
plane the projection is taken about is a means question.

**What is wrong.** `part_distance::by_projection`
(`crates/topo/src/clearance/part_distance.rs:538`) projects a straight
part onto a plane face's carrier through the carrier's frame:
`p − n·((p − o)·n)` (`:549`). At the `Interval` scalar the normal `n`
carries a width, so each projected point is about as wide as that
width times the lever `|p − o|` from the frame's origin. Where the lever
is long and a rest's margin past the trim's certified error is small,
the projection is as wide as the margin, and
`cell_region::near_region_lifted` cannot clear the stop. The rest then
reads `Undecided Floor`.

**Measured.** The slotted pyramid at `s = 1e-4`, `Interval`,
`CAD_TOLERANCE_EPS=1e-12`: edge `9v1` from `(-1, -1, 0)` to the apex,
read against face `6v1`, from faces `1v1` and `3v1`.
- Face `6v1`'s stops carry `StopError::Certified(1.0017e-12)`.
- The heads finished, stopped at the floor 1.14e-11 from the apex. The
  rests' trim distance, 1.09998e-11, passes the band.
- The part's own ends are tight: at most 3e-15 wide.
- Their projections onto `6v1`'s plane are 4.4e-12 to 6.4e-12 wide,
  and the chart `uv` of the middle as wide.
- The set's reach (the station's distance from the projection) is
  3.8e-12 to 6.3e-12. The projection's distance to the failing stops is
  4.49e-12, a margin of 3e-12 to 4e-12 past the error, which the reach
  swallows.
- From a head at two bands both rests clear, and at `f64`, and at 1e-9
  and 1e-6, every rest clears.

**Tried, neither moved it** (saved, not committed):
- Refining the near run that reads the station's distance from the
  projection before its high end is read:
  `~/.local/share/cad-work/rest-of-an-edge/station-offset-fix.patch`
  (the implementer's scratch on that session's box). The reach is
  unchanged: the reading was not loose, the projection is wide.
- Reading the station's distance against the projection's own middle,
  a point of the piece (`Near::at`):
  `~/.local/share/cad-work/rest-of-an-edge/near-at-offset-variant.patch`.
  The reach is unchanged for the same reason: the middle's projection
  is itself about 5e-12 wide.

**What it holds back.**
`rest_rows::{at_f64,at_interval}::rows::every_rest_of_the_slotted_pyramid_clears_at_every_slot_width`
(`crates/topo/src/rest_rows/rows.rs:251`) stands down under ε = 1e-10
and names this. Lifting the stand-down is this row's test.

**A direction, not settled.** Take the projection about a point of the
plane near the part, which shortens the lever. That point must itself
be decided on the plane, for example a station of the face near the
part's foot whose own enclosure is tight. Read the projection relative
to it.
