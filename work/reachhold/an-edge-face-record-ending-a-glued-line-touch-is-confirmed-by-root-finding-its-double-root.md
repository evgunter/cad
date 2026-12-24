---
id: an-edge-face-record-ending-a-glued-line-touch-is-confirmed-by-root-finding-its-double-root
kind: issue
title: An edge–face record where a rim ends a glued line touch is confirmed by root-finding the rim's double root, which escalates at tier 3′
status: dispatched
opened: 2026-11-30
priority: P1
cost: M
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
