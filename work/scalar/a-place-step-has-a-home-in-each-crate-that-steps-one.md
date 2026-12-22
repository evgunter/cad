---
id: a-place-step-has-a-home-in-each-crate-that-steps-one
kind: issue
title: A place step has a home in each crate that steps one: five functions call from_computed where one should
status: open
opened: 2026-12-03
priority: P2
design: true
parent: a-value-view-door-may-return-a-number-and-spline-walls-feet-do
---


## What

`geom::places::at_place` (`crates/geom/src/places.rs`) is the step from a
place, an `f64` the code chose to evaluate at, to a scalar that carries
no tangent (`T: Real<Value = T>`). It carries what the step means at
each scalar the bound admits, and its own pin
(`the_step_to_a_place_is_this_files_own`) and an `E0603` doctest hold it
private to its file. Four more functions do the same thing, each listed
`place-step` in `scripts/gates/from-computed-sites.tsv` and named in
`FROM_COMPUTED_PLACE_STEPS`:

- `crates/topo/src/ring_path/spline_wall.rs`, `at_place`: the same body
  and bound, written a second time (PR 8148). Pinned file-private by
  `spline_wall_rows::the_walls_step_to_a_place_is_this_files_own`.
- `crates/topo/src/spline_trim.rs`, `split` and `refined`: a cut point
  entered inline.
- `crates/geom-brep/src/edge_nurbs.rs`, `Schedule::station`.
- `crates/geom-brep/src/pcurve_cache/spline_incidence.rs`,
  `Cell::split_at`.
- `crates/geom-brep/src/dihedral_side.rs`, `at_place`: a sixth, the
  same body and bound, written with the pierce normal's move to its
  lane (`chart_point_normal_at` steps the chart point a placement
  chose). Pinned file-private by
  `dihedral_side::tests::the_step_to_a_chart_place_is_this_files_own`.
  `foot_normal` in the same file still enters its foot inline (`owed`).

Each is sound where it stands (a tangent-free scalar by bound). The
defect is the count: the meaning table, the pin and the bound are kept
in step by hand in every crate that steps a place.

## What stops one function today

Nothing in the bound: `geom`'s step and `spline_wall`'s are both
`Real<Value = _>`. What stops it is that the step is private on purpose,
in three places that each say so:

- `geom::places`' pin and its `compile_fail,E0603` doctest
  (`geom::places::at_place` named from outside the crate must not
  compile).
- `from-computed-sites.sh`'s `place-step` class: "only where that
  function is crate-private (no bare `pub`)", with the self-test plant
  `plant_public_place_step` that reds on a `pub fn at_place`.
- `crates/geom-core/README.md` DL5.2: "the evaluators' private step for
  a place".

And the callers that need a scalar, not an `f64`: the wall hands a place
to `geom_brep::interior_iso_u` (the held parameter), to
`geom_brep::curve_pair::Span::new`, `geom_brep::edge_extent_inf`,
`geom_brep::within_carrier_bend` and `crate::cover::piece_reach_bounds`
(a piece's span ends), and to `NurbsSurface::ders`; `spline_trim` hands
its cut to `Tracked::placed` and the knot refinement.

## The choice

1. **One public step.** `geom::places::at_place` becomes `pub` under its
   bound and every crate calls it. The gate's rule, its self-test plant,
   the pin, the doctest and DL5.2's "private" all change, and any crate
   can then hold a place as a scalar at a tangent-free `T`, which the
   module doc of `geom::places` says no caller does.
2. **Place-taking evaluators.** The evaluators above grow `f64`-taking
   forms beside `geom::places`' (`ders_at`, an iso cut at a place, a span
   between two places), each stepping inside its own crate's one home,
   and the callers hold `f64`s: `IsoPiece.span` becomes `(f64, f64)`. No
   rule changes; `geom-brep` and `topo` still each need a home, so the
   count falls to one per crate, not to one.
3. **The step moves down to `geom-core`**, `pub(crate)`-free but sealed
   (a method only place-taking evaluator types can call), so one home
   serves every crate without being a public mint.

## Done when

Ev has chosen, and `FROM_COMPUTED_PLACE_STEPS` lists one home (or one
per crate under answer 2) with one meaning table and one pin, the
`spline_wall.rs` and `spline_trim.rs` entries gone from the list.

**2026-12-20 (`boxfinish/place-node`).** The place steps now call
`Real::from_place`, not `from_computed`: at `Sym` a place is a node of
its own (`SymOp::Place`) that reads as its point over the box that chose
it. `from-computed-sites.sh` retired its `place-step` class and holds
`from_place` to the eight steps it names (`FROM_PLACE_STEPS`), so the
duplication this row is about is now of `from_place` steps.

**2026-12-20, after PR 9653's review (`boxfinish/place-node`).** Four
steps remain place steps (`from_place`): `dihedral_side::at_place`,
`extent::anchor_step`, `spline_incidence` `Cell::split_at`, `spline_trim`
`Patch::split`. Four went back to `from_computed` under a `found` class,
since they enter values found by iteration (feet, iterates):
`geom::places::at_place`, `edge_nurbs` `Schedule::station`,
`spline_trim::refined`, `spline_wall::at_place`
(`FROM_COMPUTED_FOUND_STEPS`). The step's per-scalar meaning is now
written five times: `Real::from_place`'s doc (`real.rs`), `places.rs`,
`dihedral_side.rs`, `spline_wall.rs` and `extent.rs`.
