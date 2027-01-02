---
id: main-red-three-m10-bulge-rows-miss-the-cylinder-axial-gates-decisions
kind: issue
title: Main red: the three m10_bulge split-at-the-nominal rows do not list PR 9136's pcurve_cylinder_chart_axial decisions, and the d-tab's second harmonic moved
status: open
opened: 2026-12-15
priority: P2
cost: E
---


**Found by** ONEROUND's `oneround/box-certify-ask` (PR 7272) in the slow
set of its run on `81c52f1994` (2026-12-15), and reproduced on clean
`origin/main` `e31ee4e302` (local run, CI's opt-levels) with the same
messages:

- `editor-core`'s `m10_bulge_interval::m10_bulge_the_bosss_split_at_the_nominal`
  (`crates/editor-core/tests/m10_8_harness.rs:261`): "these decided but
  the pinned table does not list them: [`pcurve_cylinder_chart_axial [12, 0]`]".
- `m10_bulge_the_d_tabs_literal_split_at_the_nominal` and
  `m10_bulge_the_d_tabs_parameter_split_at_the_nominal`: the same unlisted
  decision, and "these moved at the nominal: [`within_band_second_harmonic
  [6, 0] -> [4, 2]`]".

`pcurve_cylinder_chart_axial` is PR 9136's axial class gate (the
`revalue_corpus` and washer pins name it); the tables in
`crates/editor-core/tests/m10_bulge_interval.rs` were not re-pinned with
it. The rows are in the slow set, so only the nightly and a PR that
edits their file run them. The second harmonic's move was not bisected.

**Two more unlisted decisions since** (ONEROUND's orchestrator,
2026-12-23), at the default ε, in main's nightly of 2026-12-22 (run
50980679397, `3787c9bca9`; the boss and the parameter tab): the pinned
tables do not list `contact_crossing` (`[0, 175]` on the boss, `[0, 203]`
on the tab) or `contact_touch` (`[0, 104]`, `[0, 116]`) either. The
literal tab reads the same as the parameter tab on PR 7948's branch
(probe run 51292327687). Not bisected.

**PR 10346 moves two entries of these tables and re-pins them:** a line
against a plane is asked at its two ends. Boss: `HullSup` `[8, 0]` to
`[2, 0]`, and a new `geom_brep::WithinBandRead::LineEnd` `[12, 0]`. Both
tabs: `[18, 2]` to `[0, 2]`, and `[36, 0]`. The rows stay red for the
causes above.

2026-12-25 (LATHE): the boss's table also misses `profile::Gate::PathArcChord [0, 1]`, at c1fc8c4d34, 5d48996db2 and b0cdf9520a. Not bisected.

**PR 11879 (ONEROUND) moves three entries of these tables and re-pins them:** an
arc's radius is asked its reach, and its pairs charge nothing for their rounding.
Tabs: `profile::Gate::ChordSide` `[2, 19]` to `[5, 14]`, `CircleExtremePastArc`
`[0, 2]` to `[0, 4]`, `StoredReach` `[0, 46]` to `[0, 52]`. Boss: a new `ChordSide`
`[1, 0]`, `[0, 1]` to `[0, 2]`, and `[0, 34]` to `[0, 40]`. The rows stay red for the
causes above, `PathArcChord [0, 1]` on the tabs among them.
