---
id: a-duals-role-is-its-bases-read-and-the-stated-rounding-bound-goes
kind: issue
title: A dual's shell role is its base's read on the value channel, and the stated rounding bound goes with the lane-free arm
status: closed
opened: 2026-12-11
priority: P1
cost: M
closed: 2026-12-22
branch: oneround/duals-role
---


Filed by `oneround/certified-role`
(`a-volumes-sign-is-read-off-its-interval-re-derivation-at-every-door`),
which made a role's certifying read the scalar's own: `Round::certify`
and `Round::interval_volume` (`topo::props`) re-derive through
`T::quad_lane()`, and no door passes a lane for it. At every
certifying scalar that is `Some(QuadLane::certified())`
(`wiring_rows::every_certifying_scalar_holds_its_quadrature_lane`).
At a dual, `QuadLane = NoLane` has no values, so `certify_role`'s
lane-free arm is reachable there and only there. It reads the walk's
sums as `[V − b, V + b]`, `b` from `rounding_bound`, and refuses
`SignLimit::Scalar` where that holds zero.

## What it waited on

A dual's role is a selection, owed its base's read on the value channel
(geom-core README DL5.3, DUAL-DESIGN DL3). `rederive` takes the body and
the walk's runs at the lane's scalar (`&Body<T>`, `&[FaceRun<T>]`).
Today only `Surface` and `Curve3` map to the base (`map_scalar`,
`value_view`). `Body`, `CurveGeom`, `SurfaceSlot`, `EdgeCurve` and the
vertex records have no map on main. The map was BOXFINISH's
`a-bodys-stored-numbers-map-to-the-base-scalar-by-one-total-map`, closed
2026-12-13: `copy_out::copied_out` is on main, and
`boxfinish/piece-sort`'s `AtRestPolicy::shell_roles_at_base`, on its branch,
reads one caller's undecided shells through it.

## What is built once the map lands

- The dual's arm of the role read runs the walk again at the base on
  the copied-out body. That means at `role_walk` / `role_walk_set`,
  not per `Round`, since the dual's runs are not the base's. Every
  caller inherits it: the piece sort, `solid_contain::at_infinity_side`,
  `shell.rs`'s cavity read, `splitting`, the census gate and the
  `_structural` doors.
- Delete `rounding_bound`, `ROUNDING_TERMS`, `certify_role`'s
  `lane_free` arm and `rounding` argument, `SignLimit::Scalar` (its
  words, its Python sentence and the façade paragraph on `SignLimit`),
  and `[geom-brep.face-anchored.bound]` in `crates/geom-brep/README.md`.
- `MassProperties::enclosure`'s doc ("these ends decide only at a
  dual") and `outward_volume`'s fallback lose their dual clause.

## Evidence (measured at `oneround/certified-role`'s head)

`role_battery_tests::a_duals_volume_roles_against_its_base`, `Dual64`
against `f64` on the battery's shells, both orientations:

- ε 1e-9: 50 same, 18 differ;
- ε 1e-12: 40 same, 12 differ (8 more are bodies the fixture cannot
  build there).

Every difference is the dual refusing `SignUnresolved(Scalar)` where
`f64` reads `Outer` or `Void`: needles 10.5ε and 100ε across, along
and off the axes, at the origin and at x 1e3, and needle drums. The
far-anchored slab and void read alike at both scalars. No dual read
contradicts its base.

The same arm refuses a Boolean at a dual where its base builds:
`brick ∖ needle`, the needle `1 × 10.5ε × 10.5ε` turned off the axes,
at ε 1e-9. It builds at `f64`, and at `Dual64` it refuses
`BooleanError::Containment(PointInSolidError::VolumeUncertified)`,
because point containment's side at infinity
(`solid_contain::at_infinity_side`) reads the needle's volume
lane-free. `editor-core/tests/refusal_concision_chains.rs`,
`every_escalated_check_finding_ends_in_its_decisions_recourse`, pins it.
The same row files the needle as a cavity under one solid at the dual
(`Construct::fold_solid_into`), and the structural classification
refuses it `SignUnresolved { Scalar }`, the refusal the window renders.

## `certify_role` is two functions

`certify_role` (`topo::props`) shares only `read_sign` between its arms.
The interval arm is every certifying scalar's. The `None` arm, with its
`rounding` argument and `lane_free`, is the dual's alone. When the
dual's arm becomes the base's read, `certify_role` is the interval arm
and nothing else. Until then it could be split so each is typed for
its scalar (PR 9016's review, S8).

## 2026-12-13: the dual's role is its base's read (BOXFINISH, `boxfinish/piece-sort`)

`the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` puts the base read in the reader, as this row asks: `AtRestPolicy::roles_at_base` (`topo::props`, sealed by a crate token), whose dual arm `base_roles` copies the body out (`copy_out::copied_out`), reads each selection's faces at round 0 at the base through the base's lane under `Budget::KERNEL`, and walks them as one set. Where the base refuses the copy, every selection refuses `MassPropsError::BaseUncopied`, carrying the copy's reason: at a dual no copy is no role, and nothing falls back to the dual's own walk.

Who asks it:

- before any round at the dual: `shell_volume_role` (so `shell_role`: the sort, check 10, the census gate, the shell door) and `solid_contain::at_infinity_side`;
- with certificates already read: `role_walk_set`, for check 7, a shell classification and a structural certificate's continuation (`settle_on(Sign)`).

`mass_properties` excludes a dual by type, so the mass-props door asks nothing at a dual.

What that leaves of this row's evidence, at ε 1e-9 unless noted:

- `brick ∖ needle` with the needle turned builds at `Dual64`, and its structural classification reads `[Outer, Void]` at the dual, as at `f64`. The pin is `refusal_concision_chains::every_escalated_check_finding_ends_in_its_decisions_recourse`, rewritten; its `SignUnresolved { Scalar }` literal is gone, because no door produces that refusal at a dual any more.
- `far brick ∪ needle` builds two solids at `Dual64` (`a_duals_boolean_and_split_read_a_needle_at_its_base::a_union_with_a_needle_builds_at_a_dual_as_at_its_base`); no guard line in `at_infinity_side` was needed.
- `role_battery_tests::a_duals_structural_door_names_the_scalar_limit` became `a_duals_structural_door_reads_a_needle_as_its_base`. `a_duals_poisoned_sign_refuses_as_poisoned` became `a_duals_poisoned_sign_refuses_on_its_copy`. The `#[ignore]`d print `a_duals_volume_roles_against_its_base` this row cites is deleted; `a_duals_volume_roles_are_its_bases_on_the_battery` asserts what it printed.
- The stated rounding bound (`certify_role`'s `None` arm, `rounding`, `lane_free`, `SignLimit::Scalar`) is reached by no role read at a dual, since the dual's own walk (`own_role_walk_set`) runs there only for the rows that ask whether it would decide. It is not deleted; that is this row's.
