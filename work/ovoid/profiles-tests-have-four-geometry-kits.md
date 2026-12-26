---
id: profiles-tests-have-four-geometry-kits
kind: issue
title: profile's tests measure segments with four geometry kits
status: open
opened: 2026-12-26
priority: P4
cost: M
---

Four places measure where two drawn segments stand to each other, each with its own
shape and its own feet:

- `Shape` in `crates/profile/src/seg_reach_fuzz.rs`, with its ends and distances;
- a second `Shape` in `crates/profile/tests/common/plane_differential.rs`, with
  `foot`, `off`, `stations` and `apart_by`;
- in the same file `one_root` and `crosses_by_rounding`, the second of which computes
  the extreme that `nearest_extreme` below does;
- `passes_through`, `apart_at` and `nearest_extreme` in
  `crates/profile/src/plane_differential.rs`, on the first `Shape`;
- `off_the_host` and `level_off` in
  `crates/geom-brep/src/curve_pair/in_one_plane_rows.rs`, on its `Flat`.

The judges have to be independent of the readers, and not of each other. **Owed:** one
kit for `profile`'s three.

Found by both reviews of PR 10651.
