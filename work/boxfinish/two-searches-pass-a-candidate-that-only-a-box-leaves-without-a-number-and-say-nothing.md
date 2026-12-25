---
id: two-searches-pass-a-candidate-that-only-a-box-leaves-without-a-number-and-say-nothing
kind: issue
title: Two searches in topo pass a candidate that only a box leaves without a number, and say nothing of it
status: open
opened: 2026-12-25
priority: P1
cost: M
---


**By reading, 2026-12-25; no pose reaches either yet.** Found by the sweep of
PR 11155, whose own search had the shape: a value that is not finite or is
poison is passed as "no candidate". At a point that is a fact (two lines are
parallel). Over a box it may be width alone, where a denominator encloses zero,
and a member has the candidate. Nothing on the record says that it was passed.

- **`Link::lowest_on`** (`crates/topo/src/link.rs`): the least offset along a
  segment is the least over candidate roots, and a root that is poison or
  unbounded is skipped (`continue`). Each root is given in two forms, so both
  have to lose their number for one to be lost. If one is, and it is the least
  at a member, the answer over the box is above the member's.
  `Round::lowest_on` beside it does what is owed: where its least has no bounded
  place it reads every point of the segment.
- **`line_runs`** (`crates/topo/src/line_runs.rs`): a cut that is poison is left
  out of the list that divides a run, so the piece that it would divide is
  settled by the station at one place. Whether `boundary_cuts` can hand on such
  a cut with no undecided window over it was not traced.

**Read and passed**, each because what it falls back on claims less:
`splitting::classify::reach_not_across`, `census::depth_gap`'s `greatest`,
`nearest_offset` and `toward`, `lean`'s `least` and `claimed`, `cover`'s two,
`boolean::carrier_touch::parting`, `boolean::sectors`' crease lever,
`offset_derive`'s root (its sine is decided first), `spline_trim::refined`.
`side_reader::loop_aim`, `shell_witness` and `solid_contain` have no such test.
**Not read one by one**: `injective`, `clearance` and `chart_region`, whose tests
are on `f64` ends of an enclosure.

**Done when** each has a row that draws boxes about the lost number and reads
every member, and what a box alone leaves open is said.
