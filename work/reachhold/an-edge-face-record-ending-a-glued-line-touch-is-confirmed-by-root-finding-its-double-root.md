---
id: an-edge-face-record-ending-a-glued-line-touch-is-confirmed-by-root-finding-its-double-root
kind: issue
title: An edge–face record where a rim ends a glued line touch is confirmed by root-finding the rim's double root, which escalates at tier 3′
status: closed
opened: 2026-11-30
priority: P1
cost: M
closed: 2026-12-24
branch: reachhold/line-touch-end-confirm
---


Found by `tang/glued-locus-touch` (TANG), outside its fence.

## The pose

A round boss `r = 0.3` along `x` over `[1, 2]`, its flat cap the plane
`x = 1` about `(1, 0, 0.5)`, against the unit disc about the `z` axis
over `z ∈ [0, 1]`: the cap is tangent to the disc's wall along the
ruling through `(1, 0)` from `z = 0.2` to `0.8`, the cap's rim crossing
the ruling at each end with no vertex there (two arcs with vertices at
`y = ±0.3`, or one closed arc). The pin is
`sweep/tests/a_touch_on_a_glued_tangent_line_reads_the_glues_decision.rs`
`a_flat_cap_tangent_to_a_wall_touches_at_every_op`.

## What it reads

The union builds at its closed form, tier 3 valid, carrying C7's touch
record: the face–face record of the cap and the wall, bounded by the
edge–face records of the rim against the wall. Tier 3′ adds, beside the
census's curved cross-solid backstop (`work/restread/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`),
two `CensusEscalated` findings on `conic_quadric_sub_side` (margin
`2.19e-9` at the default ε), one per edge–face record. The point-touch
confirm lane (`census/point.rs`, its edge-against-face reading through
`geom_brep::curve_face::cross`) reads each record's touch as the rim
circle's double root on the cylinder, which lands in the band.

C7 confirms such a record from the glue's tangency decision it cites
(the touch "recorded as any pair whose interiors meet, citing the
glue's tangency decision"), not by root-finding the double root again.
The kiss of two discs, whose end records are edge–edge (rim against
rim), passes 3′ to the backstop; the edge–face form does not.

## Owed

Confirm an edge–face record whose cites name a glued `Tangent`
decision along a line from that decision (the edge meets the line at
the record's point), as the boolean's crossing layer now places it
(`boolean/reduce.rs` `touch_on_glued_locus`), and drop the pin's
admission of the escalation.

- 2026-12-24 — claimed from CENSUSREAD by REACHHOLD, P1 from P2, and
  dispatched. The boolean's own door asks this confirm of the records it
  writes, so a right union refuses on it (`Census(Touch)`): a rod on part of
  a puck does today, and PR 10293 records the inner touch of more such
  poses. Tier single, FULL, since a confirm that accepts a wrong record is
  silent.
- 2026-12-24 — reproduced on `e10a354bb7`, and one premise above is wrong.
  **No edge–face record here cites the glue's tangency decision.** On the
  union of the two-arc boss and the disc, the face–face record cites row 0
  (`SurfaceTangent`, `TangentWitness`), and each edge–face record cites its
  own row (`Meet` of the wall and the rim edge, `VertexFusion`). The census
  is handed the records and no rows, a row's cells are keyed in the
  operation's inputs, and after the next operation both records cite
  `Carried` only. So the citation cannot confirm the record, and how a
  record names the glue's decision is the open design question of
  `work/heldrecords/a-touch-along-a-glued-tangency-cites-no-tangency-decision.md`.
  `crates/topo/README.md` C3 settles it without that question: the curve
  of a curve touch comes from the two surfaces, and a record at each end
  bounds it. So the end's record is read beside the face–face record.

## Closed (`reachhold/line-touch-end-confirm`, 2026-12-24)

Where a face–face record beside an edge–face one says that a face the
edge bounds touches the other face, the census derives the line the two
are tangent along on this body, and reads the record where the edge meets
that line (`census/point.rs` `edge_on_tangent_line`). The meetings are
the crossing layer's reading (`tangent_line.rs` `span_on_locus`), and the
edge's own `κ_rel` against the face there must be clear of zero (C3). With
no such face–face record, no such line, or no meeting inside the edge,
the record is read as before, by the edge against the surface.

- The carry reads a divided edge or face the same way, beside the
  face–face records it carries (`boolean/records.rs` `faces_beside`).
  Before, a split or a subtract that divided such a touch refused
  `Unread`.
- The rows are
  `sweep/tests/a_touch_beside_its_face_record_is_confirmed_on_the_line.rs`,
  and the two pins that admitted the escalation no longer do.

What stays:

- A subtract or an intersection that cuts across the touch writes no
  record at the end it makes. The boss's cuts refused before this item
  and now finish without that record, so the next unit,
  `work/reachhold/a-subtract-through-a-line-touch-records-no-touch-at-the-end-it-cuts.md`,
  merges right after it.
- A rim tangent to the line itself is still in band
  (`work/reachhold/a-rim-tangent-to-a-tangent-line-refuses-in-band.md`).
- How a record names the glue's decision, on the HELDRECORDS row above.
  This confirm reads no citation, so a record that cites the wrong
  decision is not refused for it. That holds of every kind of record.
- An edge that passes the line within the band's strip, and does not meet
  it, is still left in band.
- A face–face record with an end that no record bounds is confirmed
  (`work/censusread/a-two-carrier-curve-touch-has-no-bounded-locus.md`).
