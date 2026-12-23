---
id: a-spline-faces-trim-gives-no-error-so-its-stops-are-read-at-the-whole-band
kind: issue
title: A spline face's trim gives no error, so its stops are read at the whole band, though the face's pcurve rows bound the edge's distance from it
status: dispatched
branch: embed/spline-trim-error
opened: 2026-12-23
priority: P1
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

**P1** (EMBED orchestrator, 2026-12-23). It was P0 for some hours, as what
the rest ask waited on for the tour's `teapotvessel`, whose edge `18v5`
starts 11ε from the trim of the spline face `20v1` with its foot 8.6ε off
the carrier. Main itself refuses that body, for a pair of its own (`10v5`
with `23v1`, `Departure`), so it does not gate the ask. A head that stops
short on a spline face still refuses a valid body once the ask is wired.

Brief: `briefs/unit-spline-trim-error.md` on `embed/w3-briefs`.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before
any draw): an error read too small places a cell or a run on the wrong
side, a silent wrong verdict, on an argument that can be written down in a
page.
