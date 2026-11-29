---
id: a-sweeps-non-finite-profile-refuses-as-loft-section-0
kind: issue
title: sweep_body refuses a profile holding a non-finite value as LoftError::SectionNotFinite { section: 0 }, naming a loft section a sweep does not have
status: open
opened: 2026-11-29
priority: P3
cost: E
---


## Finding

**Raised by STRUT** (`strut/skin-refusals-name-their-locus`,
2026-11-29), whose unit made a path sweep's own refusals name "the
profile" (`SkinError::Profile`) rather than a loft "section 0". One
refusal of the same shape sits one layer up, in `LoftError`, outside
that unit's agreed design.

`sweep_body` (`crates/sweep/src/loft.rs`, `sweep_body_construction`)
hands its one profile to the loft's shared engine (`fn build`) as
`SectionsAtT::Swept`, whose `first_not_finite` answers `Some(0)` for a
profile holding a value that is not finite; `build` turns that into
`LoftError::SectionNotFinite { section: 0 }`, which reads "section 0
holds a value that is not finite, so it has no locus to loft. Recourse:
give the section finite values" — a loft's section index and a loft's
verb, for a sweep whose caller passed one profile and no sections. The
same check on `loft_body` names a real section and is right.

The repair has the shape STRUT's unit took for `SkinError`: the sweep's
refusal names its profile (an arm, or a wrapper, the sweep door owns),
and the loft's keeps its index.

**Confidence**: sure (read from the code; no test pins the sweep's
text).
