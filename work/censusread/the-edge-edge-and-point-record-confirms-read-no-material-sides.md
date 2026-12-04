---
id: the-edge-edge-and-point-record-confirms-read-no-material-sides
kind: issue
title: The edge–edge and point record confirms read only that the cells meet, never which sides their materials lie on
status: dispatched
opened: 2026-10-19
priority: P1
cost: M
branch: embedcorner/confirm-reads-sides
---


Found by both designers of the pinch-crescent fork (`[ev]` branch
`contacthold/ev-pinch-crescent`), off its question.

## What

D1 tier 3's principle is one check at every contact: the touching
cells' materials lie on opposite sides of each other (PR 4795). The
face–face confirm reads the sides (the `Tangent` table through
`tangent_locus_relation`, "material sides included",
`crates/topo/src/census.rs:7853`–`7869`). Two other record confirms
read only that the cells meet:

- `confirm_edge_edge` (`census.rs:8158`) decides that two edges'
  interiors cross or overlap (`interiors_meet`, `ee_meeting`, or
  `curved::curved_interiors_meet`) and nothing about the wedges'
  material sectors at the meeting.
- the point lane (`census/point.rs:313`, `point::face_face`, reached
  from `census.rs:7923`) confirms a sphere–plane or sphere–sphere touch
  as a point coincidence, with no reading of which side either
  material lies on.

So a recorded edge–edge or point meeting whose materials overlap
confirms as a contact where it is interference.

## Owed

Each record confirm reads the sides at its meeting: coincident edges'
material sectors disjoint, a point touch's two materials on opposite
sides of the common tangent plane, a shared region interference (C6).
A probe per lane: a recorded meeting of overlapping materials refuses.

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
