---
id: main-red-the-sheath-guards-tangent-name-and-a-metric-bounds-refusal
kind: issue
title: Main red at d27a14b18: the sheath guard's refusal carries another predicate's name, and the metric bound meets no refusal at the default eps
status: open
opened: 2026-12-24
---


Two slow-set rows of `sweep` (run with `--ignore-default-filter`), red on
main `d27a14b18` at the default eps. Neither was bisected.

- `a_sheath_grafted_on_its_blade::the_guard_reads_the_walls_with_their_shared_rims_handed_in`
  (`crates/sweep/tests/a_sheath_grafted_on_its_blade.rs:268`) finds the
  one refusal it wants, with the name
  `Tangent("geom_brep::PairTangency::Row")` where it pins
  `Tangent("ssi_pair_row")`. The pinned text looks stale.
- `self_intersection_proves_injectivity::a_metric_bound_reads_a_violation_past_a_refusal`
  (`crates/sweep/tests/self_intersection_proves_injectivity.rs:9402`)
  meets no refusal (`refused: 0`), so it no longer tests what it is for.
  At 1e-12 this is
  `work/embedwalk/a-metric-bound-meets-no-refusal-on-its-body-at-1e-12.md`.

Found by SECTARMS (lane `a-lofts-wall-is-its-kind`), whose branch reads
the same.
