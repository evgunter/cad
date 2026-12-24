---
id: a-census-callers-second-reading-is-lost-where-the-region-door-escalates-before-its-walk-touches
kind: issue
title: same_side_overlap's second reading waits for the region door's TouchingBoundary, which an escalated match of the trims now hides
status: open
opened: 2026-12-22
priority: P3
cost: M
---

Found by PR 9751's review, measured at `f64` on two planar tops.

The region door (`chart_region::shared_area`) reads a pair by its matched
trims, then the region walk, then the interior witness, and refuses with
the first report it holds. An undecided match reports `Escalated`, so it
comes ahead of the walk's `TouchingBoundary`. `same_side_overlap`
(`crates/topo/src/census.rs`) goes on to the faces' own reading
(`face_interiors_meet`) only on `TouchingBoundary`, so there it never
tries it.

**The case.** Two aligned tops on carriers Door 1 read in band (so the door
holds no witness), the second three zeros longer than the first. Before PR
9751 `same_side_overlap` answered `Ok(true)` from three of the four corners
the loops can start at. It now refuses `Escalated` from all four, and
`undecided_carriers` files the pair by `aligned_unread` where it named an
overlap. Both are findings: the user is told less, never something wrong.
It takes a carrier in band and a gap in band together.

Two ways out were turned down in PR 9751:

- Going on past `Escalated` in `same_side_overlap` adds to the class held by
  ATTEMPTS'
  `the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`:
  a caller that answers past a refusal leaves its escalation on the node.
- An undecided match with no report puts an escalation in the log under a
  refusal typed `TouchingBoundary`, which the census reads as unsupported.

**What done is.** The faces' own reading is an attempt of the pair's one
question, behind the reader door, so it is tried whatever the readings
before it ended in; and a row reads the case above as an overlap from every
corner.

**2026-12-23 (PR 10004).** The same loss, for the same pair, by one more
way. The region door now reads the two outlines whole, and a pair of edges
that no reading places leaves it undecided, though the two share a run
walked the same way. So the case above, whose three starts had answered
`Ok(true)` again on main, is `Escalated` from all four
(`a_match_decided_apart_hides_no_reading_after_it`). A run walked alike is
no proof that answers past the undecided pair: a needle has one, and hides
an overlap elsewhere (`lane_rows::a_needle_hides_no_lap_of_some_member`).
