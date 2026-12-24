---
id: a-section-components-ssi-certificate-is-held-bare-at-a-dual
kind: issue
title: A carried section component's SSI certificate is held bare in a scalar-generic value, empty at a dual only by which lanes reach it
status: closed
opened: 2026-12-13
closed: 2026-12-23
priority: P2
cost: E
---


## The finding

DUAL-DESIGN DL3: a dual holds no certificate made at a dual. A body's
certificate-kind fields now hold that by type (`EdgeCurve::certificate`
and `::locus`, `PcurveCache`'s `RowCertificate`, as `Real::Carries`;
branch `boxfinish/bare-fields`). The carried section's values do not:

- `geom_brep::FittedCarrier::certificate: SsiCertificate` and
  `geom_brep::CarriedComponent::certificate: Option<SsiCertificate>`
  (`crates/geom-brep/src/pair_section.rs`) are bare, at `T: Real`.
- `SsiCertificate` (`crates/geom-brep/src/ssi/certify.rs`; every field a
  bound, a rung or a count, so it has no scalar parameter) is `Copy`
  with public fields, so any code at any scalar can write one
  (`work/encl/certificate-types-have-public-fields-and-are-forgeable`
  is the forging half; this row is the dual half).
- Today a dual's component holds `None`, but only by which paths reach
  the field. `FittedCarrier` is made by `SsiLane<T: Certifies>`
  (`CarriedFitted::component`), and the spline × implicit whole reading
  (`ClassCarrier::Fitted`) is `PairSection<f64>`. Every other arm of
  `augment` writes `None`.

These are values of a section, not records a body stores, so the
copy-out never meets them. Whether a dual-reachable reader opens the
certificate (`topo` `ring_path.rs`, `boolean/join.rs`,
`boolean/section_table.rs`, `chord_join.rs`) was not read.

Found by the class sweep of `boxfinish/bare-fields` (pattern: fields of
`geom`, `geom-brep`, `topo` whose type names `Certificate`,
`Certified…`, `Support`, `Carries`, `Admits`, `Replayable` or
`Witness<`).

## Asks

Hold the component's certificate as the scalar holds a record
(`T::Carries<SsiCertificate>`, `Real::Carries` takes `Clone`
records since `boxfinish/bare-fields`), or say why a section value is
outside DL3's reach and pin that a dual's section holds `None`.

## Closed

Closed by the first ask. `CarriedComponent::certificate` and
`FittedCarrier`'s are `T::Carries<LocusCertificate<T>>` behind private
fields, so a dual's holds `Uncertified` by type, and a component is made
only by the carry. `SsiCertificate`'s own public fields are
`work/encl/certificate-types-have-public-fields-and-are-forgeable`'s: a
forged one can no longer stand beside a curve.
