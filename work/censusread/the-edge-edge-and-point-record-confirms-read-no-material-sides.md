---
id: the-edge-edge-and-point-record-confirms-read-no-material-sides
kind: issue
title: The point and vertex record confirms, and an edge–edge crossing's, read only that the cells meet, never which sides their materials lie on
status: closed
opened: 2026-10-19
closed: 2026-12-25
priority: P1
cost: M
---


Found by both designers of the pinch-crescent fork (`[ev]` branch
`contacthold/ev-pinch-crescent`), off its question.

## What

D1 tier 3's principle is one check at every contact: the touching
cells' materials lie on opposite sides of each other (PR 4795). The
face–face confirm reads the sides (the `Tangent` table through
`tangent_locus_relation`, "material sides included"), and the
edge–edge confirm reads an overlap's two wedges (2026-12-04, below).
These record confirms still read only that the cells meet:

- the point lane (`census/point.rs`, `point::face_face`, reached from
  `confirm_face_pair`) confirms a sphere–plane or sphere–sphere touch
  as a point coincidence, with no reading of which side either
  material lies on.
- `census::confirm_edge_edge` on two edges **crossing at a point**: it
  confirms the crossing (`ee_meeting`'s `Cross`, or a curved meeting
  that is not one curve) and reads no side. What the sides of a
  crossing are (the two edges' material wedges about the point, each
  about its own line) is a question of its own, with no wedge test yet.
  The census's own readers of a recorded crossing read no side either
  (PR 8222's review, Claim 9): `Declared::at_conventional` (a recorded
  pair backs a vertex touch at a conventional vertex), the edge–face
  cuts a recorded crossing backs (`census.rs`, the edge-through-face
  lane), and `ee_crossing_lane`, which returns on a recorded crossing.
- the vertex records' confirms (`confirm_vertex_vertex`,
  `confirm_vertex_on_edge`, `confirm_vertex_on_face`) confirm that the
  vertex lies there and read neither cell's material.

So a recorded meeting of these kinds whose materials overlap confirms
at the gate as a contact where it is interference.

## Owed

Each record confirm reads the sides at its meeting: a point touch's
two materials on opposite sides of the common tangent plane, an edge
on a face with the edge's wedge on the face's far side, a crossing's
and a vertex's cones apart, a shared region interference (C6). A
probe per lane: a recorded meeting of overlapping materials refuses.

## Measured (2026-10-19)

By both designers of the pinch fork's round 3 (`[ev]` PR 5395), on main
`f6ee5c7db8`: the plate `[-2, 2]² × [0, 1]` minus a rod r = 0.5 about
`(0, 1.5)`, z ∈ [0.25, 0.75], with the rod's seam placed on the
tangent ruling x = 0, y = 2. ∖ builds one solid whose seam edge lies in
the plate's y = 2 face, with an edge–face record (seam, plate face) and
two vertex–face records; tier 3 and 3′ pass. Beside the ruling both
faces' material sides hold the crescent, and the edge–face confirm
never asks. With the seam off the ruling the same body carries a
face–face record and 3′ refuses `ContactContradicted`
(`work/contacthold/a-bore-tangent-to-a-plates-face-mints-a-face-face-record-the-census-contradicts.md`).
The edge–face lane belongs in this row's list beside the edge–edge
and point lanes. Disc ∖ nested disc with its seams on the line (one
solid, v = 3π, two coincident seam edges, one edge–edge record) also
passes 3′ with no sides read.

## 2026-10-21: coincident line edges are read (RESTREAD, `restread/coincident-wedges`)

Pass 5's collinear lane now reads the two edges' material wedges
wherever it certifies a collinear overlap, a recorded pair included
(`census.rs` `ee_collinear_lane`, `ee_overlap_sides`, through
`census::line_wedges`), and refuses an overlap
`CoincidentWedgesOverlap`. So the edge–edge bullet above stands for
two curved edges (pass 5′,
`tier-3-prime-reads-no-side-between-coincident-curved-edges`) and for
a recorded crossing at a point, and no longer for two line edges
overlapping on one line; the disc ∖ nested disc's two coincident seam
rulings are read now. The record confirm itself
(`confirm_edge_edge`) still reads no side, which this row keeps.

Moved from RESTREAD to CONTACTHOLD on 2026-11-20, by `git mv`, when RESTREAD merged into CONTACTHOLD: RESTREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CONTACTHOLD carries.

Moved from `work/contacthold/` to `work/censusread/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live.

## 2026-12-04: raised to P1 and dispatched by EMBEDCORNER (the edge–edge confirm, lines and curves)

- **Ruling.** PR 8208 (Ev, adopted 2026-12-04, DESIGN `[topology.tiers]` item 3) made the at-rest gate the reader of a coincidence's sides, backed by a record and nothing else. This row's edge–edge confirm is that reader, so it is the ruling's first step.
- **A new witness: the bar overstates what it read.** Probes are on `embedcorner/design-tied-arc-sides-tier-a` @ cccfd7b008, in `crates/topo/tests/a_doubled_line_does_not_revert.rs`.
  - `probe_finish_gate_on_the_recorded_unequal_pinch`: the census refuses `CoincidentWedgesOverlap`, while `finish` returns `Ok`, its bar reading **`Tier3Prime`**. This holds at all 5 poses.
  - `probe_finish_gate_reads_no_sides_of_a_recorded_pair`: the line slit grafted reversed. `finish` returns `Ok(Tier3)`.
- **Scope of this dispatch.** Only the edge–edge confirm (`confirm_edge_edge`), for line and curved pairs, through the one wedge test (`wedges_overlap_at`, from PR 8189). The point lane and the edge–face lane stay on this row.
- **Branch.** `embedcorner/confirm-reads-sides`, stacked on PR 8189.

## 2026-12-04: the edge–edge confirm reads an overlap's sides (EMBEDCORNER, `embedcorner/confirm-reads-sides`)

- **Done there.** `census::confirm_edge_edge`, run by the gate's
  confirmation (`census::confirm_only`, `Sides::Read`), reads the two
  material wedges of every overlap it confirms with the census's one
  wedge test: `ee_overlap_sides` on a line, `curved_overlap_sides` at
  the run's meeting and both its ends on a curve. Overlapping refuses
  `CoincidentWedgesOverlap`, unread its undecided twin. A's two probes
  are rows at every pose
  (`a_doubled_line_does_not_revert::the_recorded_unequal_pinch_refuses_its_wedges_at_the_gate`,
  `…::the_slit_body_reverted_and_recorded_refuses_its_wedges_at_the_gate`),
  with the curved pinch
  (`a_cylinder_and_an_annulus_pinched_along_one_circle`) and an
  in-band pair
  (`…::two_wedges_in_band_of_each_other_on_one_line_refuse_undecided`).
- **The title and body above are narrowed** to the lanes left: the
  point and edge–face lanes, a recorded crossing at a point, and the
  vertex records' confirms (found by that PR's sweep).
- **Not this row's:** a coincident pair the gate is handed no record
  of (the slit's keel, whose shared bounds owe none) still finishes
  unread at tier 3; that is
  `work/embedcorner/tier-3-hands-a-coincident-tie-to-the-gate.md` and
  the shared-bounds exemption's retirement.

## 2026-12-23: the edge–face lane reads its sides (REACHHOLD)

`reachhold/line-in-a-curved-wall`: `census::confirm_edge_face` reads a
line edge's wedge against the material of the face it lies in, a plane, a
cylinder or a cone, at the gate, and refuses `FaceThroughEdgeWedge` in one
solid and `TouchInterference` between two, or
`FaceThroughEdgeWedgeUndecided`. A curved edge in a face has no lane yet
(`work/heldrecords/a-curved-edge-lying-in-a-face-is-recorded-by-its-ends-alone.md`).
The title and list above are narrowed to the point lane, a recorded
crossing and the vertex confirms.

## Read 2026-12-26 (nothing run)

The lanes this row still lists, read again on main; all are as it says.

- `census/point.rs`, `face_face` takes no `Reading`, so the gate's
  `Reading::Sides` does not reach it. `sphere_sphere` confirms an internal
  touch (the smaller sphere inside the larger, `coincident` at
  `big - small`) as well as an external one. Which of the two is contact
  depends on the faces' material sides, and `sphere_sphere` is handed only
  centres, radii and arms.
- `census.rs`, `confirm_vertex_vertex`, `confirm_vertex_on_edge` and
  `confirm_vertex_on_face` take no `Reading` either. The first reads one
  distance and is not handed the body, so a cone test there needs
  `&Body` added to its arguments.
- `confirm_edge_edge` has the `Reading`, and drops it at
  `EdgesMeeting::Point`.
- `point::skew_cylinders`, a third point touch, is not in the list above. It
  is reached from `confirm_face_pair` too, takes no `Reading`, and is built
  from the two carriers' frames and radii, with no face sense among them.

Next step: the point lane is the smallest, since `sphere_sphere` already
tells the external touch from the internal one and only the two faces'
senses are missing.

## 2026-12-25: read (CENSUSREAD, `censusread/record-sides`)

Measured on main first: each lane's overlap passed the gate, and six
recorded edge crossings (two tetrahedra through one another) passed the
census too.

- **Two faces touching at a point** are read for their sides by the
  record's own confirm, at the gate and the census, between two solids and
  inside one (`point::Sides`, `confirm_face_pair`).
- **One solid's recorded points** at a vertex, where two of its edges cross
  and where an edge touches a face are read at the gate, from every face
  there (`read_self_touches`).
- **Two solids' vertices and edge crossings** are read by the census. At
  the gate they are confirmed as points, as `crates/topo/README.md` ("Two
  solids are each outside the other", PR 9881) decides; where the solids lie
  is REACHHOLD's to ask of whole pieces.
- **A recorded line edge in another solid's face** is read by the census as
  the gate reads it. An overlap there passed the census (found in the review
  of PR 11035).

What is left: a curved point that no reading reaches is held on its record
(`work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`),
and `a-point-read-from-some-of-its-faces-can-be-called-a-crossing`.
Rows: `topo a_recorded_point_is_read_for_sides`,
`sweep a_recorded_point_touch_is_read_for_sides`,
`sweep a_recorded_edge_in_a_face_is_read_for_sides`.
