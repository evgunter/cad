---
id: three-planar-lane-rows-are-over-the-new-row-time-bar-so-every-pr-editing-reduce-is-red
kind: issue
title: Three planar_lane_rows are over the 0.25 s bar, so every PR that edits reduce.rs is red on test (kernel)
status: closed
opened: 2026-12-23
priority: P2
cost: E
closed: 2026-12-23
pr: 10046
---

Three tests in `crates/topo/src/boolean/planar_lane_rows.rs` cost more
than the 0.25 s that `scripts/check-fast-set-times.py` allows a test a PR
adds or edits. The checker counts them as edited by any PR that touches
`crates/topo/src/boolean/reduce.rs`, the module above them, so such a PR
is red on `test (kernel)` with every test passing.

Read on PR 10046's gate (its diff changes four lines of `reduce.rs` and
nothing these tests call), scaled to the median runner:

| test | run 51355176862 | run 51375967081 |
|---|---|---|
| `a_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds` | 0.517 s | 0.476 s |
| `a_cubic_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds` | 0.359 s | 0.345 s |
| `a_cubic_prism_whose_run_is_not_read_says_why_and_blames_no_operand` | not read | 0.530 s |

The first two were timed on that PR's head and its merge base, 21 runs
each: no difference beyond noise, and instruction counts within 0.02%.
The third was not timed against the base.

What would discharge it: each test under the bar (the first builds six
pairs and runs three operations on each), or on the slow list in
`.config/nextest.toml` if SPLICE judges the nightly enough for it.
Filed by BOXES.

**Closed (BOXES, 2026-12-23).** All three are on main's slow list: the
two `..._half_a_band_over_its_trim_edge_builds` rows by PR 9852, and
`a_cubic_prism_whose_run_is_not_read_says_why_and_blames_no_operand` since.
