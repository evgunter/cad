---
id: main-red-four-closed-wall-rows-cost-3-to-47-s-in-the-fast-set
kind: issue
title: main-red: four rows on a closed spline wall's seam cost 3 to 47 s in the fast set, whose bar is 1 s
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
---

Four rows of `crates/geom-brep/src/curve_face/spline_face/closed_wall_rows.rs`
came to main with PR 10909 and ran in the fast set, so `check-fast-set-times`
failed `test (kernel)` on every PR whose diff runs geom-brep's tests. PR
10909's own kernel job was cancelled before it timed them. Hosted, alone,
scaled to the median runner (PR 9980 at `f87975d5b9`):

| row | cost |
|---|---|
| `a_crossing_beside_a_seam_between_uneven_knot_spans_is_one_meeting` | 47.3 s |
| `a_crossing_on_a_closed_walls_seam_is_one_meeting` | 16.3 s |
| `a_wall_is_read_across_its_seam_where_its_rows_agree_to_the_band` | 3.5 s |
| `a_spline_edge_through_a_closed_walls_seam_is_one_meeting` | 3.0 s |

They cost 172, 59, 16 and 12 s in a local debug build of main `dff6e10e16` on
a shared box, where all four pass.

## Closed (2026-12-26)

The four are in the slow set of `.config/nextest.toml`. Why a crossing on the
seam costs this much is not looked into.
