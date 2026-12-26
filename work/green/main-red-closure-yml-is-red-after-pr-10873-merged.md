---
id: main-red-closure-yml-is-red-after-pr-10873-merged
kind: issue
title: main red: closure.yml is red after PR 10873 merged (sweep::all a_seam_in_the_band_takes_its_general_image_at_interval)
status: closed
closed: 2026-12-26
pr: 11320
opened: 2026-12-25
priority: P1
---


`closure.yml` went red on PR 10873 after it merged (https://github.com/evgunter/cad/actions/runs/51754475419). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `sweep::all a_wall_row_read_in_band_takes_the_lane_a_miss_takes::a_seam_in_the_band_takes_its_general_image_at_interval`
- `sweep::all a_wall_row_read_in_band_takes_the_lane_a_miss_takes::a_seam_in_the_band_takes_its_general_image_at_f64`
- `sweep::all a_wall_seam_takes_the_column_it_lies_on::a_seam_inside_a_chart_a_hair_wider_takes_its_interior_column`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10873 or to a merge beside it.

## Closed (GREEN, lane C, PR 11320)

**Settled on main by SCALAR PR 11028** (merge `aff0a06fae8`, a column in band of a chart's side is
read by the collapse). Its body names the cause: SCALAR PR 10892 turned the three rows red, not
PR 10873, which only ran closure after them. A first-parent bisect from nightly `977a256b551`
(all three red) to main `a3c1da3fa4f` (all three green) puts the cure at that merge: red at its
first parent `3cfef45efd6`. On main `a3c1da3fa4f` the three pass at the default ε, 1e-6 and the
least, run locally.
