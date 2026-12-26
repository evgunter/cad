---
id: a-directions-image-is-kept-squared-or-refuted-on-a-rounding-charge
kind: issue
title: a direction's image is kept, squared or refuted on a rounding charge, and a line's parameter is rescaled by the length the squaring divided by
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
refs: [8299, 9965, a-square-at-f64-is-an-uninlined-call-to-the-general-power-loop]
branch: oneround/stored-direction
closed: 2026-12-26
---


Raised off the question by all three designers of the rigid-motion fork
(`analysis/design-fork/what-makes-twelve-numbers-a-rigid-motion`,
`round-1/B.md`, `round-1/C.md`, `round-2/A.md`); read from the tree by
them, nothing run, and not in the re-posing census's site list as a
question.

- `UnitVec3::measured` and its doors (`kept_or_squared`, `checked`,
  `held`, `stated`, `through_isometry`, `half_turned`) make the same
  keep / square / poison decision as `measured_frame`, for one
  direction, on `rounding_charge` and `SQUARING_REACH`. One designer
  counted 16 call sites each in `topo/src/transform.rs` and
  `injective.rs` and 8 in step-import.
- `through_isometry` returns the length it divided by, and
  `topo::transform::map_carrier_stretched` reads it to rescale a line's
  parameter, its span, its chart image and its pcurve rows: a
  rounding-size number held and combined by a site, which PR 8299's
  sentence rules out.

## Decided (Ev, PR 9965, 2026-12-23)

One type for every direction that is stored or moved, holding its
vector as made, whose one way out is a read of the unit vector; a
line's parameter is arc length, and no motion changes it; nothing can
claim that three numbers are unit. The rule is in
`crates/geom-core/README.md`, "A stored direction". The reports, probes
and six rounds are on
`analysis/design-fork/what-a-moved-direction-holds`.

What the build owes:

- **It lands with or after**
  `a-rigid-motion-is-made-by-a-construction-and-a-product-steps-to-its-nearest-rotation`,
  the rotation mints stepping. On its own it leaves a 1 km line's end up
  to 5.7e-11 m from its vertex after one turn repeated 100 times, which
  near the least ε could move a verdict.
- The factor goes with its readers: `map_carrier_stretched`'s second
  value, `carrier_at` (which has no caller), `Pcurve::stretched`,
  `PcurveCache::stretched`, `RowStretch`, `Unstretched`, `knots_scaled`,
  `Mapped::dropped`, `EdgeCurve::carried`'s argument and
  `TransformError::Unrestated` with its Python tag.
- `half_turned` on a direction goes (no production caller). A
  reflection's image is the reflection's own act, so `Reflection` moves
  beside `RigidMotion`.
- At `Interval` the read is each component's range over the box, found at
  two corners, and not the plain quotient, which loses a verdict
  (`round-4/A.md`). Only lines were converted for that measurement: run
  the `Interval` and `Sym` rows over the other forty stored directions
  (the editor's poses, axes and mate values, the revolve's and the
  sweep's axes, `Seat::turn`), mates first. If a verdict is lost there
  for good, the type divides when a direction is made; the rule stands,
  and Ev is told.
- It needs `a-square-at-f64-is-an-uninlined-call-to-the-general-power-loop`
  (PERF, closed: the square is inlined) with it, or a union costs 8% and
  not 4%.
- `Frame::radial` and `slope_along` pass unit vectors as bare `Vec3`; they
  return and take a direction.
- `UnitVec2::turned_by` and `reflected_across` form products and never
  normalize: the same rule in the plane, weighed in this unit.

## Built (2026-12-26)

The type divides when a direction is made and, at `f64`, when it is
moved; a move at `Interval` and in symbols stores its image as it stands.
With a read that divides, two kinds of verdict were lost at `Sym`: a
placed line's end no longer met its placed vertex as a form, and an
extrude on a derived frame refused at `Interval`
(`m10_the_derived_frames_refusal_is_not_a_freeze`). A frame's axes are
atoms to the symbolic tier, which does not know them orthonormal, so the
root of a turned direction's length never folds to one. The rule stands.

**What it costs.** With the factor gone, one motion repeated many times
carries a long line's end off its vertex, and near the least ε the body
is then refused. PR 9965 gave the distance (7.7e-12 m after 100 moves of
a 1 km line; 6.3e-12 m measured on the build) and not the refusals. By
the review, on bricks 3 m × 2 m by the length given, 30 rotations each
repeated:

| ε (m) | Brick | Moves | Worst end off its vertex, before / with the rule (m) | Valid of 30, before / with |
|---|---|---|---|---|
| 1.37e-12 | 200 m | 300 | 7.6e-13 / 3.2e-12 | 30 / 16 |
| 1.37e-12 | 600 m | 100 | 1.2e-12 / 6.3e-12 | 29 / 7 |
| 1.37e-12 | 1000 m | 30 | 1.0e-12 / 1.9e-12 | 30 / 20 |
| 1.37e-12 | 1000 m | 100 | 1.9e-12 / 6.3e-12 | 19 / 2 |
| 1.37e-12 | cube, 1132 m | 30 | 1.4e-12 / 2.7e-12 | 28 / 19 |
| 1e-11 | 600 m | 300 | 2.0e-12 / 1.8e-11 | 30 / 25 |
| 1e-11 | 1000 m | 300 | 2.9e-12 / 1.9e-11 | 30 / 18 |
| 1e-11 | cube, 1132 m | 300 | 5.0e-12 / 3.2e-11 | 30 / 21 |

At 1e-9 and 1e-6 no verdict moves up to 300 moves. The tracker row for it
is `a-long-chain-of-baked-moves-decides-true-parallels-apart`.

The factor and all its readers are gone, `half_turned` with them, and
`Frame::radial`, `Frame::tangential` and `slope_along` take or return a
direction. `Reflection` acts on a direction itself
(`Reflection::turn`), beside `RigidMotion` in `linalg/`. The plane's type
is a unit of its own:
`a-direction-in-the-plane-is-multiplied-on-and-never-read-back-to-unit`.
