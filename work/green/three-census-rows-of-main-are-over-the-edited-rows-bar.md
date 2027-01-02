---
id: three-census-rows-of-main-are-over-the-edited-rows-bar
kind: issue
title: Three census rows that main gained on 12-26 cost 0.34 to 0.44 s, over the 0.25 s bar that every PR editing the census is held to
status: closed
opened: 2026-12-26
priority: P2
cost: E
closed: 2027-01-02
---

PR 11305 gave main three rows in `crates/topo/src/census.rs` (4d4868f258b):

| `topo` row under `census::tests` | alone, at the median runner |
|---|---|
| `a_face_that_passes_a_corner_three_times_is_read_by_what_it_holds_there` | 0.51 to 0.62 s |
| `a_hole_that_reaches_a_corner_is_left_out_of_what_the_face_holds_there` | 0.42 to 0.52 s |
| `a_strut_at_a_corner_leaves_the_corners_whole_quarter_read` | 0.38 to 0.50 s |

They are under the 1.0 s bar of any fast row and over the 0.25 s bar of a row that
a diff edits. `is_edited` (`scripts/slow_set.py:145`) takes every row of an edited
file as edited, so **`test (kernel)` is red on every PR that touches `census.rs`**,
and "gate ok" with it: PRs 11268 and 11234 on 2026-12-26.

`geom-brep`'s `curve_face::clear_run_rows::a_conics_run_read_clear_of_any_plane_is_farther_off_than_the_zero`
(0.63 to 0.71 s, from PR 11260) does the same to a PR that edits `curve_face`.

**Done** when the four are faster than the bar or in the slow set of
`.config/nextest.toml`.

2026-12-26: PR 11617 moved the `clear_run_rows` one to the slow set, having edited its file. The three census rows are left.

## Closed (GREEN, lane C, round 19)

Settled on main: the three census rows are in the slow set of
`.config/nextest.toml` (commits `5300b849bae` and `254185e670e`, 2026-12-26,
"five rows over the bar go to the slow set"), where they still are on main.
