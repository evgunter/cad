---
id: a-cone-decided-at-its-edge-ends-the-march-with-no-tolerance
kind: issue
title: SsiError::DegenerateCone ends as a sign-certain refusal, though a smaller tolerance may part the cone from its edge
status: closed
opened: 2026-12-24
priority: P3
cost: E
closed: 2026-12-26
pr: 11490
---


`SsiError::end` (`crates/geom-brep/src/ssi.rs`) ends `DegenerateCone` on
`End::Sized(CONE_APERTURE, RefusedArm::SignCertain(None))`, which offers
the user no tolerance. Its one cause is a cone whose levered sine or
cosine is decided `Zero` (`aperture::decided_open`), where a smaller
tolerance may part the cone from a line or a plane. The same refusal as
`SectionError::ConeAtTheBand` offers one.

The arm it wants is `RefusedArm::Zero`, which carries the margin. No
refusal on the way holds it: `ApertureRefusal::AtTheBand`,
`ConeTorusRefusal::Aperture`, `SectionError::ConeAtTheBand` and
`DegenerateCone` each keep only which end, in words. So the fix carries a
`Classified` through the four, three of them public. With it,
`ConeAtTheBand`'s own recourse can be sized too.

A sibling to read with it: `CoincidentTori` in the same match, a decided
`Zero` that also ends `SignCertain(None)`.

Found by the review of PR 10791.

## Closed (PR 11490, 2026-12-26)

The `Classified` rides the four refusals, and both doors size their
tolerance by it. `CoincidentTori` is
`two-tori-decided-one-offer-no-smaller-tolerance`.
