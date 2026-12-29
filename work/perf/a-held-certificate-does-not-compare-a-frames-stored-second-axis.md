---
id: a-held-certificate-does-not-compare-a-frames-stored-second-axis
kind: issue
title: a locus or pcurve certificate is read for a surface whose frame stores another second axis
status: open
opened: 2026-12-29
priority: P3
cost: E
refs: [a-frames-second-axis-is-read-off-two-sources]
---


A frame stores three axes. `geom::Surface::shares_content_by` and
`Curve3::same_content_by` compare the first and the third, and leave the
second out as `axis × u_ref` to the frame's rounding. Two holders decide by
them that a certificate is read instead of derived:

- the edge's locus (`crates/geom-brep/src/locus_certificate.rs`,
  `Proof`'s surfaces, its carrier);
- a pcurve row's certificate (`crates/geom-brep/src/pcurve_cache.rs`,
  `RowSupport`'s compare).

Two frames can agree in the first and third and differ in the second by a
rounding, and a reader of `RigidMotion::v` then reads another number. So
where a derivation reads it, what is held is not to the last bit what would
be derived. Test builds derive again and would panic; a release build would
keep the other's numbers. No body that does this has been found: the fixture
is made with `geom_core::test_support::stated`
(`contact_certificate::support_rows::a_second_axis_alone_tells_two_supports_apart`).

## What to do

Compare it, as `contact_certificate`'s `same_surface` and
`Curve3::same_numbers_by` do,
or take the second axis from one source, which is
`a-frames-second-axis-is-read-off-two-sources`, and then nothing is left out.
