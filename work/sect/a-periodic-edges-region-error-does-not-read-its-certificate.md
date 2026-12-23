---
id: a-periodic-edges-region-error-does-not-read-its-certificate
kind: issue
title: A cell region measures a periodic edge's distance from its surface again, though the edge's certificate covers it
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found by the sibling sweep of
`a-chords-locus-certificate-is-not-its-section-components-cut-to-its-span`.

`EdgeErrors::of` (`crates/topo/src/cell_region.rs`) asks the edge's locus
certificate whether it covers `curve.carrier()`, which for a periodic edge
is the clamped view over the edge's interval and not the loop it stores
(`EdgeCurve::stored_carrier`). A certificate holds the loop, so it covers
no view, and the edge's distance from its surface is measured again. It
costs time only.

**What to settle first**: the error is stated of the view, which past the
loop's base turn stands on knots rounded apart from the loop's
(`crates/geom/src/curves/periodic_nurbs.rs`). Reading the certificate there
charges that rounding or limits the read to the base turn.
