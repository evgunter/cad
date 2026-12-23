---
id: the-near-runs-cutter-lifts-its-f64-parameters-to-the-runs-scalar
kind: issue
title: the near run's cutter (held_span, cut_middle) lifts f64 parameters to the run's scalar by T::from_f64, which the from-f64 gate owes a door for
status: open
priority: P3
opened: 2026-12-06
---

**Still true on `embed/near-run` after its fix pass** (2026-12-14): `held_span` and `cut_middle` now live in `crates/geom-brep/src/extent/near_run.rs`, unchanged, still registered as `owed`.


Found by `embed/near-run` (2026-12-06), PR 8408, at the from-f64 gate
(`scripts/gates/from-f64-allowlist.sh`).

`crates/geom-brep/src/extent.rs`'s near-run cutter reads a periodic
span's ends as `f64` held points and lifts them back to the run's scalar:
`held_span` moves a span into its base turn (`T::from_f64(a - shift)`,
`T::from_f64(b - shift)`) and `cut_middle` cuts between two held points
(`T::from_f64(geom::mid_param(a, b))`). Each is a parameter, not a number
the source wrote, so it is no literal, and at `T` it is no concrete
`Interval` point. Registered as `owed` in
`scripts/gates/from-f64-sites.tsv`. The move: a place-taking door for a
held parameter at `T` (the span's own scalar), or the cutter reading the
span at `T` throughout. Pinned by
`extent::tests::a_near_runs_cuts_stay_held_points_at_a_box_scalar`.
