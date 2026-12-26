---
id: the-projection-onto-an-interval-plane-is-as-wide-as-its-normals-width-times-the-lever
kind: issue
title: The projection onto an Interval plane is as wide as its normal's width times the lever from its frame's origin, so a rest with a margin of that size is not placed
status: open
opened: 2026-12-20
priority: P3
cost: M
---

**2026-12-23, `embed/rest-feet-run`:** `by_projection` is gone, and the
projection stays: `part_distance::by_feet` reads a straight part over a
plane by `plane_feet`, through the same frame and at the same width. What it
holds back is as below.

Found by `embed/rest-trim-bound` (the placement, @ 48f75dc8b6) at the
ε sweep's 1e-12. Nothing here is unsound: a wider projection only
leaves the placement undecided, and the pair is then read by the
cells. The EMBED orchestrator ruled (2026-12-20) that the placement
goes as it is and the lever is not shortened there. Which point of the
plane the projection is taken about is a means question.

**What is wrong.** `part_distance::by_projection`
(`crates/topo/src/clearance/part_distance.rs`, `by_projection`)
projects a straight part onto a plane face's carrier through the
carrier's frame: `p − n·((p − o)·n)` (its `project` closure). At the
`Interval` scalar the normal `n` carries a width, so each projected
point is about as wide as that width times the lever `|p − o|` from
the frame's origin. Where the lever is long and a rest's margin past
the trim's certified error is small, the projection is as wide as the
margin, and `cell_region::near_is_free` cannot clear the stop.
The rest then reads `Undecided Floor`.

**Measured: the limit goes as `s·ε`.** On the slotted pyramid
(half-width `s`), the slot wall's normal is about `2.6e-16 / s` wide at
`Interval`, whatever ε is; the rests' margin past the stop's error goes
as ε. So the projection's width meets the margin at a fixed `s·ε`.
- R1's trace (PR 9713's first review, `P_TRACE`, ε = 1e-12): the
  failing face's normal is 2.6e-12 wide in `y` at `s = 1e-4`, and
  2.6e-13 at `s = 1e-3`; every other face's about 1e-15.
- R2's trace (the second review, `PLACEMENT_TRACE`, ε = 1e-12,
  `s = 1e-4`): `off` = `within` = 4.78e-12, the projected ends 5.9e-12
  to 9.3e-12 wide, the run's low end to the failing stops 4.49e-12
  and its high end 1.10e-11, the error `Certified(1.0017e-12)`.
- The fix pass's sweep (`embed/rest-trim-bound`, the row's stand-down
  lifted, opt level 1), rests not clear of 144 at `Interval`:

| ε \ s | 1e-3 | 1e-4 | 1e-5 | 1e-6 |
|---|---|---|---|---|
| 1e-9 | 0 | 0 | 0 | 0 |
| 1e-10 | 0 | 0 | 0 | 2 |
| 1e-11 | 0 | 0 | 2 | 4 |
| 1e-12 | 0 | 2 | 4 | 4 |
| 3e-13 | 0 | 4 | 4 | 4 |

  Red at `s·ε ≤ 1e-16`, green from `3e-16` (the 1e-9, 1e-6 cell is
  the first review's, from its delta check). At `f64` every cell of the
  same table is 0. Each red is `Undecided`, never a wrong `Clear`.
- The first trace (the lane, 2026-12-20, ε = 1e-12, `s = 1e-4`, edge
  `9v1` from `(-1, -1, 0)` to the apex read against face `6v1`): the
  part's own ends at most 3e-15 wide, their projections onto `6v1`'s
  plane 4.4e-12 to 6.4e-12 wide; the set's reach 3.8e-12 to 6.3e-12
  against a margin of 3e-12 to 4e-12 past the error. Refining the near
  run that reads the station's distance, and reading that distance
  against the projection's own middle, each left the reach where it
  was: the reading is not loose, the projection is wide.

**What it holds back.**
`rest_rows::at_interval::rows::every_rest_of_the_slotted_pyramid_clears_at_every_slot_width`
(`crates/topo/src/rest_rows/rows.rs`) stands down each half-width whose
`s·ε` is under `PROJECTION_WIDTH_LIMIT` (1e-15), at `Interval` only.
Lifting that stand-down is this row's test.

**A direction, not settled.** Take the projection about a point of the
plane near the part, which shortens the lever. That point must itself
be decided on the plane, for example a station of the face near the
part's foot whose own enclosure is tight. Read the projection relative
to it.
