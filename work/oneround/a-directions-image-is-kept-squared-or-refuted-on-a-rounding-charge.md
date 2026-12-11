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
