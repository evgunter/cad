---
id: main-red-closure-yml-is-red-after-pr-10994-merged
kind: issue
title: main red: closure.yml is red after PR 10994 merged (sweep::all a_seam_in_the_band_takes_its_general_image_at_interval)
status: closed
opened: 2026-12-25
closed: 2026-12-25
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

## Closed (2026-12-25)

The cause is PR 10892, and not 10994. It made a line placed by measured
feet enter with its row's certificate, where the probe alone had taken
it. In all three rows the seam's column is a distance in the band inside
the chart's side, and there the certificate did not decide whether the
column is the side itself or one inside it (`IsoImageRead::Boundary`), so
the seam passed on to its general image. That question only picks how the
column is bounded, so a column in band of a side is now read by the
collapse at its own value, as one clear of the side is
(`traversed_column`, `crates/geom-brep/src/pcurve_cache.rs`), and the
three rows hold as they stand.
