---
id: main-slow-sweep-rows-take-many-times-as-long-as-at-1b4a15c672
kind: issue
title: Main: several of sweep's slow rows take many times as long at 0c655141f8 as at 1b4a15c672, a saddle's cut 23 s then and past 25 minutes now
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-25
refs: [the-check-behind-a-held-reading-makes-slow-boolean-rows-many-times-slower, 10503, 11182]
cost: M
---


Found by ATREST's `atrest/corner-in-a-touchs-arc` lane, comparing sweep's slow
rows (PR 10814). It is main's: the times below are of main before that PR merged,
and its branch takes as long. No row answers otherwise than it did.

One box, no optimisation, ε 1e-9, two or three rows at a time, so a time is good
to a factor of two or so:

| Row of `sweep::all` | then | main `0c655141f8` |
|---|---|---|
| `a_saddle_cut_by_its_tangent_plane::a_saddle_cut_by_its_tangent_plane_refuses_at_its_node_under_every_op` | 23 s | stopped at 1500 s |
| `a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band` | 79 s | stopped at 1500 s |
| `germ_interior_oval::the_corner_bar_builds_its_lenses` | 132 s | stopped at 1500 s |
| `germ_tilted_rod::the_lens_beside_the_rods_seam_refuses_every_op` | 204 s | stopped at 1500 s |
| `ellipse_torus::a_torus_crossing_the_rim_builds_every_op` | 229 s | stopped at 1500 s |
| `germ_coplanar_conic::every_op_refuses_or_answers_its_closed_form` | 28 s | 421 s |
| `a_rod_through_a_lofted_wall::a_rod_grazing_the_bulge_builds` | 61 s | 460 s |

"Then" is main `1b4a15c672` for the first and the sixth, run again beside the
new times, and PR 10814's `029e32609d`, on that base, for the rest. All seven
were past 300 s at `d5264d2f62`, which has main at `02b9ed2b4a`, so what slowed
them is likely between `1b4a15c672` and that.

**Where the time goes**, for the saddle alone: of six stacks taken 12 s apart,
those read were in the section of a spline wall and a plane
(`geom_brep::pair_section::spline_implicit::section_read`), some in
`ssi::certify`'s `chart_ladder` and `one_arc`, some in the search's Newton steps.
The others were not looked at, and need not be the same.

Not bisected. Nine merges between the two touch `crates/geom-brep/src/ssi` or
`pair_section`: PRs 10884, 10890, 10892, 10933, 10959, 10977, 11019, 11072 and
11077.

**Done when** the merge is found, and each row takes about what it did or the
work that it now does is shown to be owed.

## Closed (2026-12-25): a test build's own check, mended by PR 11182

This was no cost of the kernel's, and a duplicate of
`work/attempts/the-check-behind-a-held-reading-makes-slow-boolean-rows-many-times-slower.md`.
PR 10503 brought a check that a test build alone makes, which derived each held
reading again at every use. Three of the rows (the saddle, `germ_coplanar_conic`
and the rod grazing the bulge) took 17, 25 and 47 s at that merge's parent. At the
merge the first two ran past 150 s, and the third failed after 93 s. With the
check off, main `0c655141f8` took 16, 19 and 44 s.

PR 11182 checks each held reading once. The seven rows since, the check on, with
main at `419a623821`, one at a time but with other builds beside some of them:

| Row | Then | Now |
|---|---|---|
| the saddle | 23 s | 39 s |
| the rod near the cone's base rim | 79 s | 57 s, and red |
| the corner bar | 132 s | 169 s |
| the lens beside the rod's seam | 204 s | 266 s |
| the torus crossing the rim | 229 s | 273 s |
| `germ_coplanar_conic` | 28 s | 40 s |
| the rod grazing the bulge | 61 s | 59 s |

Six pass. The red one is PR 10890's, and the slowdown hid it:
`main-red-the-rod-by-a-cones-base-rim-refuses-at-a-minted-edges-start`. So "No row
answers otherwise than it did", above, was wrong of that row, which had not
finished when it was written.
