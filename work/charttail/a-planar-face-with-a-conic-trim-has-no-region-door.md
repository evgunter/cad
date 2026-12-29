---
id: a-planar-face-with-a-conic-trim-has-no-region-door
kind: issue
title: chart_region refuses a conic trim in a plane chart (NonPlanarTrim), so no recorded seat on an arc-bounded planar face verifies, and no region-confined census rung can back an event on one
status: dispatched
opened: 2026-10-10
priority: P1
cost: H
branch: atrest/region-door-reads-arcs
---

**A plate with one rounded corner cannot take a part quietly**, which is
why this is P1. A box 2 × 1.5 × 0.5 stands on a plate 4 × 3 × 1, flush in
front. With square corners the check records a rest and a flush front and
finds nothing else. With one upright corner of the plate filleted by 0.25,
nowhere near the box, it records no rest, and reports eight contacts that
no record holds and six it cannot decide. The plate's top has an arc in
its boundary, so the region door refuses the pair.

Found by CONTACTHOLD (`contacthold/census-edge-pass`), measuring
`census-edge-pass-reads-no-line-conic-crossing`.

`chart_region.rs`'s loop extraction (`loop_uv_polygon`'s plane-chart arm,
the `geom_brep::chart_pcurve(..)` → `pcurve_entry` path) refuses a circle
or ellipse edge of a planar face `NonPlanarTrim`: the arc's chart image
is a sinusoid `Harmonic`, outside the module's stated trim inventory
(module docs: "conic trims in a plane chart — refuses NonPlanarTrim").
That is the stated envelope, not a wrong answer, but its reach is wider
than the envelope sentence suggests:

- **No recorded seat on a cylinder cap verifies.** Measured on a
  half-disc post (`tier3_tests::half_disc(0.25, 0.5, (0.3, 0.2, 0.0))`,
  cap at `z = 0.5`) under the shelf `[0, 0.9] × [0, 0.30] × [0.5, 0.54]`
  with a `PatchContact` (cap, shelf underside): the confirm pass's Door 2
  refuses `CensusUnsupported { FacePair(cap, underside),
  ChartRegion(NonPlanarTrim { face: cap, half_edge: <the arc> }) }`.
  Since INTENT's E (booleans glue on Zero), an undeclared flush seat
  makes the same records a declared one did, so every at-rest seat on a
  round cap or a planar face with a round hole lands here.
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
polygonal trim. A witness row: the half-disc seat above with its patch
record verifies (`PositiveArea`), and the census's `EdgeFaceOverlap` on
the shelf edge between its two rim crossings is then the only finding
left for a line × conic crossing rung to take.

**Reached from a document blend (PR 6277).** A = [0,2]²×[0,1] with
B = [0.5,1.5]²×[1,2] standing on it, joined by `⊔`: the census keeps one
face/face record (A's top, B's bottom). A fillet (R 0.1) of A's vertical
edge (0,0,0)–(0,0,1), far from B, puts a quarter-circle arc in A's top
face's trim. Carrying the record onto the fillet then has to confirm the
face pair again: `boolean::records::landings` → `census::RecordConfirm::meets`.
That confirm refuses `CensusUnsupported { FacePair(A.top, B.bottom),
ChartRegion(NonPlanarTrim { .. "Harmonic trig channels are not
exact-structural zeros" }) }` (`chart_region.rs`, the `Pcurve::Harmonic`
arm of the plane-chart straight-segment read). The node therefore
refuses `ContactCarry { Unread { record: 0, cells: [A.top, B.bottom] } }`
where it used to build with no records. A chamfer of the same edge (a
chord) and a fillet of a horizontal top edge (straight trimlines) carry
the record. Its witness is a carry on this branch: the vertical edge's row
of `crates/editor-core/tests/blend_carries_contacts.rs`
`a_blend_clear_of_a_census_face_record_carries_it`.

**What the door reads on this branch.** `crates/topo/README.md` ("An arc in a
flat face's outline is read as a segment is") says it. Left:

- a curved wall that stands on the rim of such a seat is still undecided
  against the other flat face
  (`work/atrest/a-flat-seat-on-a-rim-leaves-the-rims-wall-undecided.md`), so
  a post on a plate, a block over a hole and a block over a rounded corner
  have their rest found and no row recorded;
- a flat face trimmed by a spline still refuses `NonPlanarTrim`;
- a flat face that stands wholly inside another's hole is refused, as it is
  for polygons
  (`work/charttail/a-flat-face-standing-in-anothers-hole-is-refused-by-the-region-door.md`).
