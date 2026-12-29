---
id: formulas-measure-a-unit-directions-length-again
kind: issue
title: formulas divide or multiply by the length of a stored direction, which is one
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Found by the review of `oneround/stored-direction` (PR 11713), by search
and reading. A stored direction holds a unit vector and taking its numbers
never divides (`crates/geom-core/README.md`, "A stored direction"), but
the formulas below still measure its length, or a frame's axis', and
divide or multiply by it.

What it costs: at `f64`, a factor that is one to rounding. At `Interval`,
width: `Line::param` of a moved line's moved end is about 1.5 times as
wide as the plain dot (5.6e-2 against 3.7e-2 on a composed frame over a
box of 1e-3). No verdict was seen to turn on one. All stood before PR
11713.

## The length measured again

- `crates/geom/src/curves.rs`: `Line::closest_params`,
  `Line::coefficient` (so `param`, `foot` and `offset`),
  `Line::height_and_distance`, and `Line::square_foot` by
  `Vec3::project_onto`.
- `crates/geom/src/cover.rs`: `Rings::about`, `Rulings::of`,
  `Core::through`, `heights_on`, `Tube::reach_to`, `Arc::circle_about`.
- `crates/geom/src/chart_point.rs:546`, by `Vec3::project_onto`.
- `crates/geom/src/carrier_speed.rs`: `Kind::inf`.
- `crates/geom-brep/src/`: `RunLocus::circle` (`shared_run.rs`),
  `speed_sup` and `Reach::foot_on` (`extent.rs`), `tangent_step_bounds`
  (`tangent.rs`, twice), `require_one_chart_branch` (`props/curved.rs`).
- `crates/topo/src/`: `record_germ_dir` (`boolean/insert.rs`),
  `mint_carrier` (`offset_axial.rs`), `length_bound` and
  `carrier_metric_length` (`props/quad_lane.rs`), `Psi::rate` and
  `square_to` (`injective.rs`).
- By `Vec3::reject_from`, which divides by the square: `geom-brep`'s
  `offset.rs:222` and `topo`'s `replace_face.rs:1715`.
- `crates/sweep/src/blend/battery.rs`: `contact_caps_square`,
  `mixed_corner_square`.

**One gives a reason.** `Line::coefficient` says that its division is
"kept for bits", since `curve_pair`'s far-carrier charge reads that
rounding. That reason is to be answered, by reading the charge again
without the division, and not carried over.

**`Psi::rate` had a row of its own**
(`rate-reads-an-axis-length-the-unit-axis-type-retired`, folded in here).
Its cone arm divides by the axis' length, and `square_to` by the square
of it, so that both hold for any length. No non-unit axis can reach them,
and the four rows that pinned the division went with PR 7349, so nothing
exercises it. Plant its removal first, to show that nothing reads it.

## A direction made again

These build a direction from a frame's column by `UnitVec3::along`, where
the frame hands its axis out as one (`geom_core::linalg::unit_vec`'s
module doc says to take it so). In about 1% of frames the two differ by an
ulp. None of the seven was seen to compare bits.

- `crates/geom/src/cover.rs`: `Rulings::of`, `Cover::wall`.
- `crates/topo/src/`: `torus_pair` (`boolean/section_cert.rs`),
  `great_circle` and `LoopSplit::plane_torus` (`ring_path.rs`).
- `crates/geom-brep/src/`: `SurfaceCurve::u_line`
  (`curve_pair/on_surface.rs`), `CylinderCylinderPose::ruled`
  (`pair_section/cylinders.rs`).

And two normalize a vector by hand and hold it as a bare `Vec3`, a few
units in the last place off unit: `topo::lean::direction` and
`Leaned::of_line` (`crates/topo/src/star/cut.rs`).

## Owed

Each formula reads the direction as it is: the plain dot, and one for the
length. Each remade axis is taken from the frame. Then the *Not yet* on
the README's section goes.
