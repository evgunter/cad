---
id: on-canonical-sheet-reads-a-pole-slivers-boxes-past-the-pole-through-chart-slack
kind: issue
title: on_canonical_sheet reads a pole sliver's boxes past the pole through chart_slack, the last decision-level charge on the pole-sliver path
status: open
opened: 2026-12-15
priority: P2
cost: M
---


Filed by ONEROUND's orchestrator on 2026-12-15, from the delta read of
PR 9030 (`oneround/review-chart-turns-delta-35343166`,
`review/PR-9030/delta-1.md`, its D1).

`on_canonical_sheet` (`crates/topo/src/injective.rs:4377` on PR 9030's
head `87d24e63fe`) decides whether a surface's evaluated boundary boxes
lie on the spindle's canonical sheet within `chart_slack`
(`injective.rs:4231`), a charge on the boxes' own values. Main's
`sphere_pole_slivers` reads it over boundary boxes that run past a pole
by their own width. The delta read measured:

- It is the only decision-level charge left on the pole-sliver path.
  `POLE_REACH_SLACKS · chart_slack` (`injective.rs:3973`, the constant
  at `:4041`) only prunes, and the boxes themselves are read with no
  slack.
- With `on_canonical_sheet` made exact (the slack removed), 7 of main's
  `pole_part_rows` fail: 63 pass, 7 fail. They refuse to name a pole
  sliver.
- The same reader is reached at `injective.rs:4317`, where PR 9030's head
  equals main.

PR 9030 left the charge as main has it, not re-padded, and states it in
its body, the module doc and `chart_slack`'s doc. Under the track's
principle (`crates/geom-core/README.md`, "Float rounding") it is owed a
re-posing. Not measured: what quantity the decision needs posed, and
whether the seven rows' slivers are decided by any reading without a
charge.

## 2026-12-24: every reader of `chart_slack` at a pole, an apex or a meridian

The geom-core README ("What an enclosure lets a reader claim") lists this
row as *Not yet*. In `crates/topo/src/injective.rs` the same count of
roundings is read:

- by `on_canonical_sheet`, on a sphere at a pole's latitude and on a
  spindle's sheet at an apex's: a box past it is read as short of it;
- by `pole_band`: a box that stops short of a pole within it is read as at
  the pole, and the band between the poles ends at that box. Its readers
  are `sphere_pole_slivers`, the sphere chain's `places_off` and
  `one_sphere_meets_on_shared`;
- by `meridian_of`: a row whose boxes lie within it of one another is read
  as one meridian;
- by the clusters of `one_sphere_meets_on_shared`: copies of a shared
  meridian within it of each other merge.

What `one_sphere_meets_on_shared` concedes is also decided within the band
in metres (PRs 10055 and 10135). `sphere_pole_slivers` and `places_off` are
not: by their docs each answers for what lies past the band itself, the
first by naming it a sliver, the second by placing nothing in it. No false
claim is known to follow from any of these, so the row stays P2.
