---
id: a-spindle-sheets-stations-are-placed-at-the-band-so-a-steep-head-from-its-corner-stops-inside-it
kind: issue
title: A spindle sheet's stations are placed at the band though its trim carries an error, so a steep head from its corner stops inside the band
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found by the review of PR 9999, its cause isolated in that PR's fix pass.

**What happens.** An edge that leaves a spindle sheet's face from a corner of it, at 45 degrees to the sides, on an apple (`R = 0.4`, `r = 1`) and a lemon (`-0.1`, `0.9`), turned:

| Sine | Head ends |
|---|---|
| 1e-4 to 0.1 | at its leave, 11 `ε` off |
| 0.5 | at its leave from four corners of the six read; 6.96 `ε` off from the other two |
| 0.8 | 9.72 `ε` off, where the leave is at 11 |

Over random directions 3 of 40 heads on the lemon and 2 of 40 on the apple stop inside the band, from sine 0.14 up; another run of 30 each had 2 and 1, from sine 0.045 up. Once the rest ask is wired such a head refuses a valid body.

**The cause.** Every stop of these faces carries a certified error, about `ε`. But `placed_at_the_band` (`crates/topo/src/cell_region.rs`) names the spindle, so a path's station is placed at the band, and near the corner no point of the path is a band from the sides. With the spindle taken off that list in a scratch build, every head in the table reaches 11 `ε`. So a trim error for more kinds of edge (PR 9992) does not mend it.

**What would mend it.** An argument that a sheet's point door may be read at the trim's error, near its axis too, and the spindle off the list. The collapsed spline is the same question, on `a-spline-chart-with-a-collapsed-side-is-placed-at-the-band-for-no-known-reason`.

**The row.** `surface_stratum_rows::a_head_reaches_its_leave_on_a_spindles_sheet` holds the first line of the table, and at 0.5 only that the head passes the corner's reach.

## Merged from `placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe` (2026-12-24)

A face on a spindle sheet is placed at the band whatever its trims carry
(`placed_at_the_band`, `crates/topo/src/cell_region.rs`), where a sphere, a
ring torus and a cone are placed at their trims' error. That placement of
the others is pinned by
`a_face_is_placed_at_its_trims_error_whatever_its_charts_singular_points`.
