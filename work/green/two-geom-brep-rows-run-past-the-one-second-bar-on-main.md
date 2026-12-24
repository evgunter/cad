---
id: two-geom-brep-rows-run-past-the-one-second-bar-on-main
kind: issue
title: Main red: two geom-brep rows run at 1.4 and 2.6 s in the fast set, unlisted, and red every PR that runs the crate
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P1
cost: E
---

Read off PR 10021's hosted kernel job (run 51415016804, 2026-12-23), which
touches neither row. All its tests pass; the 1.0 s bar is what is red:

- `binary_id(geom-brep) & test(=contact::tests::a_class_read_along_a_row_holds_at_its_points)`:
  1.39 s, scaled to the median runner. In the tree since `63ba802efb`.
- `binary_id(geom-brep) & test(=pcurve_cache::limb_bound_rows::limb_twos_bound_is_over_the_true_distance)`:
  2.64 s. In the tree since `c97ec5da9e`.

Both landed on 2026-12-23, and neither is in `.config/nextest.toml`.

## Owed

Each is made faster, or gets its slow-set line with its time.

## Closed, 2026-12-24

Both are on the slow list of `.config/nextest.toml` on main, with their times
(1.56 s and 2.92 s).
