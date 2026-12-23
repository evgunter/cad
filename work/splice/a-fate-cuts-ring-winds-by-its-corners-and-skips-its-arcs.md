---
id: a-fate-cuts-ring-winds-by-its-corners-and-skips-its-arcs
kind: issue
title: A fate cut reads a planar ring's winding from its corners, whatever arcs join them
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P0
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

**Bodies reach it, two ways, and both are P0:** a valid boolean refused on
ordinary geometry, and a wrong naming record written with no refusal. In
both, the plate is [-1, 2]² × [-0.5, 0] with a unit through hole whose
side from (0, 0) to (1, 0) is an arc bowing into the hole (bulge -0.6),
and the other operand has an edge between that side's ends, running below
it in the plate. No body came out wrong in any op in either order (volume
at the closed form, tiers 2 and 3′, the certificate, a legal operand),
since the cut divides a face the selection drops.

- **The refusal.** A slab flush in the plate beside the hole, slab ∩
  plate, the kept edge an arc of less dip (bulge -0.2): "a fate cut's two
  ends lie in different pieces of the dropped face"
  (`ClassificationInvariant`, `fate::chord`). Where the kept edge is the
  chord, there and in boss ∖ plate, "a fate cut closes a ring of no area",
  from the reading itself.
- **The wrong record.** A boss standing over the hole, boss ∖ plate, the
  kept edge the same arc: the discard row of the plate's top
  (`DiscardRow::boundary_chains`) held the hole's three straight edges and
  not the plate's four.

**What a user sees of the wrong record** is a subtract that refuses. The
reader is editor-core's naming of a split face's pieces
(`names/borders.rs`, `Obstacles::record`), at every pair boolean and
union. With two posts beside that boss, run into the plate, less the
plate, the plate's top is left as a piece at each post and the lens under
the boss, told apart by the walls between each and the discarded rest. No
recorded discard bordered them, and the node refused: "a piece of a face
held as several borders no recorded discard between them". No wrong name
was seen, so no selection or fillet was seen on a wrong edge; neither was
driven.

**It is a class, not one pose.** PR 10130's review subtracted the plate
from the boss with the shapes varied, turned, mirrored, tilted and scaled:
the wrong record came for every arc bowing into the hole, for arcs past a
half turn, for crescents and for holes with no straight side.

**One cause.** With the ring wound by its own edges, every pose above
builds. With `crates/topo/src/boolean/fate.rs` alone put back as it was,
each refuses or records as it did.

**The fix.** `fate::chord` winds the ring by
`Body::planar_run_winding_decided` (`crate::loop_winding`), closed by the
kept edge's own curve, and `fate::circular`, which wound a closed kept
edge by eight samples, by the same sum. A ring with an edge that sum does
not read is a limit of the cut (`fate::Limit::RingUnread`), which refuses
in the voice every such limit has
(`cleavetail/a-fate-cut-placement-limit-refuses-in-the-voice-of-a-kernel-bug`).

**One pose refuses that built.** Where the piece cut off is thinner than
the band can part (the review's: a chord of 1e-3, the kept edge 8 ε of
mean width past the arc, at 1e-9), the winding escalates as
`CutRingWinding`. The corner reading had measured another region there.

Rows:

- in `crates/sweep/tests/curved_coincident_fates.rs`,
  `a_boss_over_a_holes_arc_discards_the_plates_top_to_its_rim`,
  `a_slab_beside_a_holes_arc_meets_its_plate_alike_in_either_order`,
  `a_boss_over_a_holes_arc_discards_alike_in_every_pose` and
  `a_slab_beside_a_holes_arc_meets_its_plate_in_every_pose`;
- in `crates/editor-core/tests/emit_union_borders.rs`, the row
  `a_plates_top_parted_by_posts_beside_an_arced_hole_is_named_by_their_walls`;
- in `crates/topo/src/boolean/fate.rs`,
  `a_closed_kept_edge_is_wound_by_its_whole_curve`.

`fate.rs` has one reading left of a side by a sample, a direction at a
corner and not a loop's side:
`splice/a-fate-cuts-secant-orders-two-tangent-edges-by-how-far-each-runs`.
