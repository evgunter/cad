---
id: a-directions-image-is-kept-squared-or-refuted-on-a-rounding-charge
kind: issue
title: a direction's image is kept, squared or refuted on a rounding charge, and a line's parameter is rescaled by the length the squaring divided by
status: open
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
design: true
refs: [8299]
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

The designers' lean, unweighed: normalise an image unconditionally at
`f64`, re-normalising what an image's arithmetic rounded and not every
image (the rigid-motion fork's rule: a mint steps where its arithmetic
can add stretch), and take isometry types, not a bare `Mat3`. Whether a
line's parameter may be rescaled at all is the open question
(`design: true`): it wants its own designers once the rigid-motion
answer is in, since it applies the same rule one type over.

## With Ev (PR 9965, 2026-12-23)

Two designers agree on one final state: one type for every direction
that is stored or moved, holding its vector as made, whose one way out
is a read of the unit vector; a line's parameter is arc length, and no
motion changes it. Ev has said yes to its second part, that nothing can
claim that three numbers are unit. The reports, probes and six rounds
are on `analysis/design-fork/what-a-moved-direction-holds`.

What the build owes, if Ev agrees:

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
  (PERF) with it, or a union costs 8% and not 4%.
- `Frame::radial` and `slope_along` pass unit vectors as bare `Vec3`; they
  return and take a direction.
- `UnitVec2::turned_by` and `reflected_across` form products and never
  normalize: the same rule in the plane, weighed in this unit.
