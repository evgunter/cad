---
id: the-value-view-audit-left-four-reader-chains-untraced
kind: issue
title: The value-view audit left four reader chains untraced
status: open
opened: 2026-12-03
---

`crates/geom-core/README.md` DL5.3: code a dual reaches through its
value view returns a selection, and no `T` comes back. The audit that
landed with `a-value-view-door-may-return-a-number-and-spline-walls-feet-do`
read every production caller of `value_view()`, `without_tangent()` and
`value_channel()` to what it returns. Four chains it did not follow to
their end, so whether a value found there is entered again as a `T` is
not known:

- `crates/topo/src/boolean/vtxfac.rs:811` and
  `crates/topo/src/boolean/slit.rs:2533` read
  `face_normal::spline_outward_normal_at`, which enters a cell centre
  found on the value channel by `from_computed` (listed `owed` in
  `scripts/gates/from-computed-sites.tsv`). The `join.rs:5779` reader
  ends in a side code; these two were not read.
- `geom_core::lift::Embed` through `map_scalar`: whether any of its
  callers is fed an `f64` taken with `value_channel()`.
- `crates/geom/src/curves/periodic_nurbs.rs:534` (`turn_breaks`) and
  `crates/sweep/src/skin.rs:677` (`crease_columns`) return `f64` breaks;
  their consumers were not read.
- A stored clamped view's `domain()` is `f64` and its end knots carry no
  tangent (pinned by
  `periodic_nurbs::tests::at_a_dual_a_clamped_view_reads_the_loops_derivative_wherever_it_is_cut`).
  `EdgeCurveSpec` and `SplineArc` take the span from the edge's own
  parameters; a reader that takes it from the view's knots instead would
  freeze it, and not every reader of a stored view was read.

`crates/profile/src/validate.rs:1383` (`ValidatedProfile::value_channel`)
is public and has no caller in the repository.
