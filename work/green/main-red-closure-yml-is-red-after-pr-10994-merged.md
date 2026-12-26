---
id: main-red-closure-yml-is-red-after-pr-10994-merged
kind: issue
title: main red: closure.yml is red after PR 10994 merged (sweep::all a_seam_in_the_band_takes_its_general_image_at_interval)
status: open
opened: 2026-12-25
priority: P1
---


`closure.yml` went red on PR 10994 after it merged (https://github.com/evgunter/cad/actions/runs/51727171785). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `sweep::all a_wall_row_read_in_band_takes_the_lane_a_miss_takes::a_seam_in_the_band_takes_its_general_image_at_interval`
- `sweep::all a_wall_row_read_in_band_takes_the_lane_a_miss_takes::a_seam_in_the_band_takes_its_general_image_at_f64`
- `sweep::all a_wall_seam_takes_the_column_it_lies_on::a_seam_inside_a_chart_a_hair_wider_takes_its_interior_column`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 10994 or to a merge beside it.
