---
id: authored-and-derived-directions-decide-a-unitless-norm-against-the-length-band
kind: issue
title: Authored and derived directions decide a unit-less norm against the length band through the metre door
status: open
opened: 2026-10-02
priority: P3
cost: M
refs: [direction-doors-refuse-finite-directions-normalize-now-answers]
---


## What

`Margin::norm3`'s dimensional argument is "the norm of a metre-component
vector". `UnitVec3::new` (`crates/geom-core/src/linalg/unit_vec.rs`)
decides every caller's direction length through it. For a carrier's
unit-at-rest normal or axis that norm is a pure number, 1 at every model
scale. Read against the length band, it decides differently at a
millimetre and at a metre. `topo`'s `rim_dim_boolean_twins` caught
one such site (`bool_germ_plane_normal`). The REACH branch
`reach/dev-probe-red` adds `UnitVec3::levered(v, site, band, arm)` and
moves the three carrier-field reads onto it: `bool_germ_plane_normal`
(`topo/src/boolean/join.rs`), `bool_box_cylinder_axis`
(`topo/src/boolean/boxes.rs`, `face_box_rule`) and `props_torus_axis`
(`geom-brep/src/props/curved.rs`, `torus_meridian_orient`).

The rest of the sweep is a different case: a vector whose magnitude
is the AUTHOR's or a derived witness's, not a carrier field. Nobody
has argued what its norm is measured in. `topo/src/query.rs`'s
`DATUM_UNIT_NORM` docs claim "a genuine length", but a datum normal
authored as `(0, 0, 1e6)` is accepted, and nothing says that is a
megametre.

## The hit list (pattern `UnitVec3::new(` / `decide_unit_direction(`, then `Margin::norm3(` / `Margin::norm2(` on a direction)

- `topo/src/query.rs` `DATUM_UNIT_NORM`, decided at
  `editor-core/src/eval/wire.rs` (the datum boundary) and
  `editor-core/src/verbs/split.rs`: an authored datum normal or axis.
- `editor-core/src/eval/wire.rs` `EVAL_DIRECTION_NORM`: an authored
  transform axis or pattern direction.
- `editor-core/src/mate/solve.rs` `derived_direction`: a rotated unit
  witness, re-minted under its own name. The doc says its length is 1
  within rounding, so this is the carrier case: a pure number.
- `geom-core/src/linalg/frame.rs` `frame_point_at_aim`,
  `frame_path_start_tangent`, `frame_mirror_normal`, and
  `rigid_motion.rs`'s mints: these inherit whatever dimension the
  caller's vector carries.
- `sweep/src/revolve/axis.rs` `revolve_axis_direction`
  (`Margin::norm2(axis.dir)`): an authored revolve axis.
- `demos/tour/src/scalar.rs` `TOUR_FRAME_AXIS` and
  `topo/src/test_support_fixtures.rs` `FIXTURE_SPLIT_NORMAL`: literal
  unit normals in a demo and in fixtures.
- Not in the class: `editor-core/src/mate/coset.rs`
  `mate_axes_parallel`, which already levers `u × v` by an `Arm`; and
  `topo/src/boolean/boxes.rs`'s two test mints of fixture axes.

**Blind spot.** A direction decided by a bare `decide(.., Margin::of(..))`
of its norm matches neither pattern. Only the `norm3`/`norm2` shape was
swept.

## Owed

Decide, per site, whether the vector's norm has a unit. Where it has
none, lever it by the reach it is consumed over (`UnitVec3::levered`),
as the carrier reads now do. Where it is a length, state the argument
in place of the claim. A linearity twin that drives each site at two
scales is the row that can fail.

## Re-homed from FLUX to FLUXHOLD (2026-10-10)

(FLUX orchestrator) FLUX measured 125.5 budget points against 30 and was cut on its priority seam: FLUX kept the curved closed-form arms. FLUXHOLD holds FLUX's rows on the D10 hold (`work/intent/d10-one-way-to-say-intent-is-unbuilt.md`). Each waits on the INTENT unit that rebuilds its ground, named in `blocked_on`. The id and the body above are unchanged; the move may have set `priority`, `cost` or `status` in the header.

## Hit list re-read and moved to FRAME (2026-10-26, tracker sweep)

Moved from FLUXHOLD by `mv`, id kept: the row is no longer on the D10
hold (INTENT set it `open` when stage 3 D merged, `work/fluxhold/log.md`
2026-10-21), and its sibling
`direction-doors-refuse-finite-directions-normalize-now-answers` (the
same doors, asked what a direction's length is measured in at the
format's ends) is FRAME's. The hit list against main `bb25fa4f`:

- `DATUM_UNIT_NORM` is gone with `Datum`. Its successor is
  `topo::query::POSE_UNIT_NORM` (`crates/topo/src/query.rs:264-274`),
  whose doc still claims "Its comparand is a genuine length". It is
  decided at `editor-core`'s `pose.rs`, `verbs/split.rs`,
  `names/geompred.rs`, `mate/value.rs`, `mate/unobservable.rs`,
  `eval/wire.rs` and `eval/wire/pose.rs`.
- `mate/solve.rs`'s `derived_direction` is gone.
- Still standing as listed: `eval/wire.rs`'s `EVAL_DIRECTION_NORM`
  (`:1199`); `frame.rs`'s `frame_point_at_aim`,
  `frame_path_start_tangent` and `frame_mirror_normal` (`:443`, `:487`,
  `:607`); `sweep/src/revolve/axis.rs`'s `REVOLVE_AXIS_DIRECTION`
  (`UnitVec3::new` at `:120`); `demos/tour/src/scalar.rs`'s
  `TOUR_FRAME_AXIS`; `topo/src/test_support_fixtures.rs`'s
  `FIXTURE_SPLIT_NORMAL`.

Moved from FRAME to SCALAR on 2026-11-20, by `git mv`, when FRAME merged into SCALAR: FRAME held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one SCALAR carries.

## A new site: `bool_departure_sense` (GREEN, 2026-12-10)

`topo`'s `rim_dim_boolean_twins` went red on main with PR 8579
(`splice/germ-plane-since-7920`, merged 2026-12-06; green on nightly
`bc14d9ff0d`, red from `059359cd12`). That PR's `departure_code`
(`crates/topo/src/boolean/sectors.rs`) decides `bool_departure_sense`
on `Margin::of(along.dot(normal.vec()))`: the cosine of a carrier's
unit normal at a vertex and the face's unit outward normal, a pure
number, read against the length band unlevered. The twins read it as
1.0 at both the millimetre and the metre scale (28 decisive pairs, worst
relative deviation 0.999). It is the carrier-field case of this row's
class: a unit direction's reading that wants a lever by the reach it is
consumed over (as `bool_germ_plane_normal` takes through
`UnitVec3::levered`), or a sign-only read.

GREEN listed it in the suite's audited FLAG list (`KNOWN_NONLINEAR`)
so the nightly reads past it; taking it off that list is part of the
fix. Reproduce: `cargo test -p topo --features probe --test all --
rim_dim_boolean_twins::`.
