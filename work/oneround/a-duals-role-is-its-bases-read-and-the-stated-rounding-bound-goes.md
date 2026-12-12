---
id: a-duals-role-is-its-bases-read-and-the-stated-rounding-bound-goes
kind: issue
title: A dual's shell role is its base's read on the value channel, and the stated rounding bound goes with the lane-free arm
status: parked
opened: 2026-12-11
priority: P1
cost: M
blocked_on: [a-bodys-stored-numbers-map-to-the-base-scalar-by-one-total-map]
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

## Why it is parked

A dual's role is a selection, owed its base's read on the value channel
(geom-core README DL5.3, DUAL-DESIGN DL3). `rederive` takes the body and
the walk's runs at the lane's scalar (`&Body<T>`, `&[FaceRun<T>]`).
Today only `Surface` and `Curve3` map to the base (`map_scalar`,
`value_view`). `Body`, `CurveGeom`, `SurfaceSlot`, `EdgeCurve` and the
vertex records have no map on main. The map is the blocker's
(`copy_out::copied_out` on `boxfinish/body-scalar-map`), and
`boxfinish/piece-sort`'s `AtRestPolicy::shell_roles_at_base` already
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
