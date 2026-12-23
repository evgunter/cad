---
id: a-fate-cuts-ring-winds-by-its-corners-and-skips-its-arcs
kind: issue
title: A fate cut reads a planar ring's winding from its corners, whatever arcs join them
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: M
branch: sectarms/fate-ring-winding
---


Found while answering, for PR 10039, which other readers take a loop's way
round from a chord polygon
(`sectarms/a-faces-area-sign-is-read-off-its-chord-polygon`).

`crates/topo/src/boolean/fate.rs:1476` closes a ring with a kept edge and
asks which of the two loops winds counterclockwise, to choose the new
face's outer loop. The ring's side of the polygon is its vertices alone.
The kept edge's side has seven points along the curve.

**By reading, not run.** Say the ring's one edge between the cut's ends is
an arc that dips below its chord, and the kept edge dips less. The loop is
the lens between the two. The polygon is the region between the chord and
the kept edge, which lies on the other side, so its sign is the opposite
one and the outer loop and the ring change places. A gate after the cut may
refuse that; which one was not checked.

**What is owed:** a body that reaches it, or the reason none can. Then the
ring's own edges in the sum, with what sampling leaves out paid for: the
kept edge's seven points do not bound its area either.

## Closed, 2026-12-23

**Bodies reach it.** The plate [-1, 2]² × [-0.5, 0] with a unit through
hole whose side from (0, 0) to (1, 0) is an arc bowing into the hole, and
an operand with an edge between that side's ends, running below it in the
plate. No body came out wrong in any op in either order (volume at the
closed form, tiers 2 and 3′, the certificate, a legal operand), since the
cut divides a face the selection drops. What came out wrong:

- **Refusals of valid booleans.** A slab flush in the plate beside the
  hole, slab ∩ plate: "a fate cut's two ends lie in different pieces of
  the dropped face" (`ClassificationInvariant`, `fate::chord`) where the
  kept edge is an arc of less dip. Where the kept edge is the chord, there and in boss ∖ plate, "a
  fate cut closes a ring of no area", from the reading itself.
- **A wrong record, unrefused.** A boss standing over the hole, boss ∖
  plate, the kept edge an arc of less dip: the discard row of the plate's
  top (`DiscardRow::boundary_chains`) held the hole's three straight edges
  and not the plate's four.

**The fix.** `fate::chord` winds the ring by
`Body::planar_run_winding_decided` (`crate::loop_winding`), closed by the
kept edge's own curve, and `fate::circular`, which wound a closed kept
edge by eight samples, by the same sum. A ring with an edge that sum does
not read is a limit of the cut (`fate::Limit::RingUnread`).

Rows: `curved_coincident_fates::a_boss_over_a_holes_arc_discards_the_plates_top_to_its_rim`,
`…::a_slab_beside_a_holes_arc_meets_its_plate_alike_in_either_order`, and
`boolean::fate::tests::a_closed_kept_edge_is_wound_by_its_whole_curve`.
