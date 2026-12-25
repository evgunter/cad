---
id: three-cone-pair-rows-sit-on-the-quarter-second-bar-for-prs-that-edit-above-them
kind: issue
title: Three section_cert_cone_pair_rows sit on the 0.25 s bar, so a PR that edits a file above them can be red on time alone
status: open
opened: 2026-12-23
priority: P3
cost: E
---

`scripts/check-fast-set-times.py` holds a test to 0.25 s when the PR edits
its file or a module above it. On PR 10081's gate (run 51448088853), which
changes nothing these call, three rows of
`boolean::section_cert::section_cert_cone_pair_rows` were over it, on a
runner at the median's speed:

| row | cost |
|---|---|
| `a_fat_steep_wall_about_the_apex_cuts_two_curves_essential_on_both` | 0.250 s |
| `a_twin_cone_with_its_apex_inside_meets_in_one_ellipse` | 0.252 s |
| `a_wall_across_the_axis_about_the_apex_is_null_on_the_wall` | 0.250 s |

`test (kernel)` was red on them with every test passing. The same run named
`clearance::part_distance::feet_rows::feet_a_band_off_a_corner_are_read_by_their_box`
(0.458 s), which main's `.config/nextest.toml` has since taken.

Done when the three are clearly under the bar or on the slow list.
