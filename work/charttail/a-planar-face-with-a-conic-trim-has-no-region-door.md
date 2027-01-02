---
id: a-planar-face-with-a-conic-trim-has-no-region-door
kind: issue
title: chart_region refuses a conic trim in a plane chart (NonPlanarTrim), so no region-confined census rung can back an event on an arc-bounded planar face
status: closed
opened: 2026-10-10
closed: 2026-12-29
priority: P2
cost: H
---

Found by CONTACTHOLD (`contacthold/census-edge-pass`), measuring
`census-edge-pass-reads-no-line-conic-crossing`.

`chart_region.rs`'s loop extraction (`loop_uv_polygon`'s plane-chart arm,
the `geom_brep::chart_pcurve(..)` → `pcurve_entry` path) refuses a circle
or ellipse edge of a planar face `NonPlanarTrim`: the arc's chart image
is a sinusoid `Harmonic`, outside the module's stated trim inventory
(module docs: "conic trims in a plane chart — refuses NonPlanarTrim").
That is the stated envelope, not a wrong answer, but its reach is wider
than the envelope sentence suggests:

- **A recorded seat on a cylinder cap verifies by a point, not by its
  area.** The census asks for a point certified inside both faces where
  this door refuses (`census::rests_over_area`), so such a seat confirms
  unless the area is too thin to hold one. Before that reading, measured on a
  half-disc post (`tier3_tests::half_disc(0.25, 0.5, (0.3, 0.2, 0.0))`,
  cap at `z = 0.5`) under the shelf `[0, 0.9] × [0, 0.30] × [0.5, 0.54]`
  with a `PatchContact` (cap, shelf underside): the confirm pass's Door 2
  refused `CensusUnsupported { FacePair(cap, underside),
  ChartRegion(NonPlanarTrim { face: cap, half_edge: <the arc> }) }`.
- **No region-confined census rung can back an event on such a face.**
  `census::pair_region_verified` reads the same Door 2, so the crossing
  rung (`ee_cross_backed`) and `ef_bound_backed`'s face-pair arms answer
  `false` for any pair one of whose faces carries an arc. In particular a
  line edge crossing a cap's rim (`CutAt::CurvedCrossing`, once `ConicCrossing`) can have no
  face-pair backing rung until this door reads the arc (its edge-edge
  record backs it, as tier 3′'s pass 5′ owes it one): the crossing point lies on
  the arc-bounded face, which is always one face of the pair.

Wanted: a plane chart reads a conic trim exactly — a circle or ellipse
arc's region contribution (signed area by the closed-form sector, the
point-in-region walk by `splitting::containment::carrier_loop`'s
`ConicArc` rows, which the census's crossing cuts already read) — so
`classify_chart_region`'s overlap on two planar faces does not need a
polygonal trim.

**Reached from a document blend (PR 6277).** A = [0,2]²×[0,1] with
B = [0.5,1.5]²×[1,2] standing on it, joined by `⊔`: the census keeps one
face/face record (A's top, B's bottom). A fillet (R 0.1) of A's vertical
edge (0,0,0)–(0,0,1), far from B, puts a quarter-circle arc in A's top
face's trim. Carrying the record onto the fillet then has to confirm the
face pair again: `boolean::records::landings` → `census::RecordConfirm::meets`.
That confirm refused `CensusUnsupported { FacePair(A.top, B.bottom),
ChartRegion(NonPlanarTrim { .. "Harmonic trig channels are not
exact-structural zeros" }) }` (`chart_region.rs`, the `Pcurve::Harmonic`
arm of the plane-chart straight-segment read), and the node with it. It
now confirms by the certified point, and the fillet carries the record. A
chamfer of the same edge (a
chord) and a fillet of a horizontal top edge (straight trimlines) carry
the record. Witness:
`crates/editor-core/tests/blend_carries_contacts.rs::a_fillet_trimming_a_census_face_record_with_an_arc_carries_it`.

## Closed 2026-12-29

The region door reads circle and ellipse arcs in the outline of a planar face
(`crates/topo/src/chart_region.rs`, over `crates/geom-brep/src/outline.rs`):
their part of the area and the perimeter in closed form, the crossings of two
edges by `curve_pair`, and a point's place by the arc's own meetings with the
ray. `NonPlanarTrim` stays for a spline trim in a plane chart, and for a trim
of a curved chart that is not straight in it. Rows:
`crates/topo/src/chart_region_arc_rows.rs`, random faces against a scan-line
reference among them.

One gap that polygons share is filed:
`a-flat-face-standing-in-anothers-hole-is-refused-by-the-region-door`.
