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


Before this change `EdgeErrors::of` (`crates/topo/src/cell_region.rs`)
derived every edge's error by the edge certificate's reading of one operand
(`geom_brep::edge_operand`), which takes analytic surfaces alone. On a
spline face it gave nothing, so every stop there was read at K·ε.

**What it cost.** `near_region_lifted` leaves a spline face undecided
before it reads a stop (no reach), so only `cell_region` paid.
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

## Built (`embed/spline-trim-error`)

- **The error is of the trim as read.** A spline face's point door reads
  its trim in the chart, so an edge's error bounds `sup |S(P(t)) − C(t)|`
  (`PcurveCache::trim_error`, `crates/geom-brep/src/pcurve_cache/trim_error.rs`):
  the envelope of the row's own check 4, at `Interval`. An edge that lies
  on the carrier while its image runs 2ε beside it reads 2ε.
- **A vertex's** is the farthest the chart reaches from it over its joints'
  boxes (`crates/topo/src/spline_stops.rs`), since a joint is closed by a
  segment, or read at the meet of a row and a column.
- **An edge the face uses twice** (a seam, a strut) is no stop, but the
  door reads it in two rows, and a cell between two images that part would
  read as outside the face. Its error, the worst of its rows', is carried
  (`BoundaryStop::Twice`) and bounds the door's band from below.
- **The door is placed at `(m, 2m)`** (`placement_band`): `m` is the
  greatest error of the trim or the `ADMISSION_FLOOR` (1.8e-12 m), whichever
  is more, plus the station's distance from its own lift. At `(ε, 2ε)` the
  teapot's `18v5` beside `20v1` still refused, in a scratch tree with the
  rest ask wired; it cleared with `m` at ε/4.
- **What moves both ways.** Where a chart lies within the band of its edges,
  cells go only from undecided to decided. Where it lies past the band, as a
  chart moved off its edges can, some go the other way: the error certified
  there is past the band, and the stop was cleared at the band before. The
  review of PR 10153 counted 95 such cells, all on charts 12 to 15 ε off
  their edges, and no cell decided wrongly.
- **The tour** (`demos/tour/examples/embed_walk.rs`, `ci-tour` profile, ε
  1e-9, 2026-12-23, at `a971cab78c`, whose kernel is this change's; the old
  reading, every stop of a spline face at the band, and the new one from one
  binary with a local switch and a print of each stop, not kept): the same
  verdict and counts on each of the 84 bodies, 78 of which hold. Its 80
  spline faces have 320 edges and 320 vertices, none at the band and no edge
  used twice. Nothing in the tree takes this again.

  | stop | count | greatest error |
  |---|---|---|
  | edges on chart lines and arc rims | 304 | 2.8e-6 ε |
  | fitted edges | 16 | 0.059 ε |
  | vertices | 320 | 0.0049 ε |

- **Cost.** Only the teapot asks its spline stops. An earlier
  build of this branch (one local run, two walks at once) took 32 lifts and 1.3 s
  of a 36 s ask, nearly all of it the fitted rows, 35 to 90 ms each. It has
  not been taken apart again; the vessel's whole ask takes the same time on
  both readings (46.0 and 46.2 s, one run each).
- **Left**: `a-spline-faces-door-is-placed-past-a-floor-because-it-reads-at-f64`.
