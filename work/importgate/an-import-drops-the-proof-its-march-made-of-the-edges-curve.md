---
id: an-import-drops-the-proof-its-march-made-of-the-edges-curve
kind: issue
title: An import marches an edge's section, keeps the curve and drops its proof, so the edge is proved again over its own span
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Found by the designers of PR 10000 (SECT, 2026-12-23), by reading.

`step-import`'s `served_pair` (`crates/step-import/src/build.rs`) carries
the pair's section with `SsiLane::marched()` and takes the component's
carrier. It drops the component's certificate, and turns a loop into its
base opening's net. The edge door then proves the edge again over the
edge's own span.

O5 (`crates/geom-brep/README.md`) lets an edge rest on the proof of the
curve it was cut from. So a native edge can stand where its imported copy
is refused, at a limit of the kernel and not for its geometry. Today's
one measured case is
`a-clamped-view-ending-within-three-ulps-of-a-knot-holds-a-span-no-hull-reads`.
The import derives its own proof in this process, so keeping it is within
O5: nothing is read from the file.

**The fix proposed**: keep the component's own carrier and certificate,
as the join does. It waits in practice for the certificate to name its
support, which SECT's
`a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span`
builds. See also `a-marched-section-edge-across-its-loops-start-refuses-at-import`,
which the loop's own carrier may close.

## 2026-12-23: the certificate names its support

`geom_brep::CarriedComponent::certificate` is a `LocusCertificate`, which
holds the curve, the span, the pair and the band, and answers what it
covers. A door hands it to `EdgeCurve::attach` as `Kept::Component`, as
the join does (`chord_join::carried_chord_spec`). What is left is this
row's own: keep the component's carrier, and hand its certificate on.
