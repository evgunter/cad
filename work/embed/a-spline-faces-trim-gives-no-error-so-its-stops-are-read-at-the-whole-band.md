---
id: a-spline-faces-trim-gives-no-error-so-its-stops-are-read-at-the-whole-band
kind: issue
title: A spline face's trim gives no error, so its stops are read at the whole band, though the face's pcurve rows bound the edge's distance from it
status: open
opened: 2026-12-23
priority: P2
cost: M
---


`EdgeErrors::of` (`crates/topo/src/cell_region.rs`) derives an edge's
error by the edge certificate's reading of one operand
(`geom_brep::edge_operand`), which takes analytic surfaces alone. On a
spline face it gives nothing, so every stop there is read at K·ε.

**What it costs.** Today `near_region_lifted` leaves a spline face
undecided before it reads a stop (no reach), so only `cell_region` pays.
`embed/head-on-any-carrier` replaces the head's surface reading by a path
in the chart that needs no reach, and will read these stops. That lane
counts 18 of 144 synthetic steep heads on the pinned corner's walls that
stop short for want of a trim error, and 0 with an error of 1e-13
supposed.

**The lead: the face's own pcurve row of the edge.** Its certificate's
`envelope` bounds `sup |S(P(t)) − C(t)|` in metres, and `S(P(t))` is on
the face's carrier.
- Rows on a spline chart state `MapResidualIsoHull` (the iso rungs, by
  the traversed row's control-difference hull) or `MapResidualComposite`
  (a fitted image, by the tensor composite); both are that same quantity
  (`EnvelopeStatement`, `crates/geom-brep/src/pcurve_cache.rs`). Every
  row met in the measurement of
  `a-trim-whose-edge-has-no-locus-certificate-is-read-at-the-whole-band`
  was `MapResidualIsoHull`, at most 3.2e-7 ε.
- **At `f64` the envelope is a rounded value and can sit under the sup**
  (`PcurveCertificate::envelope`'s doc). A stop's error is used on the
  unsafe side, so it has to be derived again at `Interval`.
- **The support.** A row records its carrier, surface and band
  (`RowSupport`) and could be matched by value; a harmonic row records
  none, but spline charts hold no harmonic row.

Raised if a body needs it (EMBED orchestrator, 2026-12-23).
