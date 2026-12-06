---
id: the-value-view-audit-left-four-reader-chains-untraced
kind: issue
title: The value-view audit left four reader chains untraced
status: closed
opened: 2026-12-03
closed: 2026-12-04
priority: P1
parent: a-value-view-door-may-return-a-number-and-spline-walls-feet-do
---

`crates/geom-core/README.md` DL5.3: code a dual reaches through its
value view returns a selection, and no `T` comes back. The audit that
landed with `a-value-view-door-may-return-a-number-and-spline-walls-feet-do`
read every production caller of `value_view()`, `without_tangent()` and
`value_channel()` to what it returns. Four chains it did not follow to
their end, so whether a value found there is entered again as a `T` is
not known:

- **A `T` built on a frozen foot is stored** (the defect
  `SplineWall` had, in another file; this is why the row is P1).
  `face_normal::spline_outward_normal_at` enters the placed `(u, v)`, a
  cell centre found on the value channel, by `from_computed` into
  `chart_point_normal` on the `T` chart (listed `owed` in
  `scripts/gates/from-computed-sites.tsv`). At a dual its normal is a
  `T` whose tangent is `∂N/∂p` at a fixed `(u, v)`: it lacks the foot's
  own motion. Booleans run at a dual (`impl AtRestPolicy for Dual<T>`,
  `crates/topo/src/props.rs`), so it is reachable. In
  `crates/topo/src/boolean/vtxfac.rs` it is stored in
  `PierceRead { normal }` and in `PierceDatum`, and enters `T`
  arithmetic: `implicit_section_acceleration(.., n_pierced.vec().cross(d))`
  gives a `GermBend::bend: T`. The consumers followed (by PR 8148's
  reviewer) return a sign or topology: `pierce_side`,
  `FaceDatum::of_face`, `ring_struts → tied_germ_turn`, `wall_sense`.
  Not every reader of `PierceRead` or `VtxFacOut` was followed, and the
  `crates/topo/src/boolean/slit.rs` reader (`:2533`) was not read. The
  `join.rs` reader ends in a side code.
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

Not measured by a run: whether a dual document reaches a spline wall's
island reading (`Carrier::paths`' wall arm) in `editor-core`'s
`m10_di_dual_corpus` or `r2_m10_di_probes`. The measurement is a print
in that arm naming the scalar, over
`cargo nextest run --ignore-default-filter -p editor-core --test all -E 'test(m10_di_dual_corpus) | test(r2_m10_di_probes)'`.
PR 8148 did not take it: `editor-core::all` builds for over 85 minutes
on the shared machine, and the build slot ended one build at its
budget, was lost once to a stale instrumentation patch, and was then
held by another lane past the PR's wait.

## Done when

Each chain above is followed to its last reader and is either shown to
end in a selection with nothing stored on the way, or is moved to the
value channel as `SplineWall` was (`PierceRead`'s normal first: read at
`T::Value`, its readers handed signs), with the `owed` entry of
`spline_outward_normal_at` off the gate's list.


## Closed by PR 8165 (2026-12-04)

The pierce normal: `spline_outward_normal_at` returns the normal at `T::Value`; `slit` and `join` read theirs there; `vtxfac`'s spline arm reads it through the scalar's NURBS lane, taken by the door itself, as an interim (a dual's spline pierce refuses where main's did). What is left for a dual to pierce a spline face is `a-dual-pierces-a-spline-face-on-the-value-channel` (P1). The three other chains were traced: no shipped site feeds a `value_channel()` number through `Embed`; `turn_breaks` has one test reader; `crease_columns`' cut values rest on a comment (a dated section on `a-place-entered-through-from-f64-reads-as-a-constant-at-sym`); the clamped view's one open end is `a-periodic-views-cover-reads-the-views-frozen-end-knot-for-the-windows-end`.
