---
id: contact-verify-levers-a-tangency-at-the-locus-not-the-faces
kind: issue
title: contact_verify's tangency table levers a declared contact's second order at the locus's own extent, not its faces'
status: closed
opened: 2026-10-15
closed: 2026-12-24
priority: P3
cost: M
refs: [contact-verify-spells-the-orientation-and-second-order-margins-beside-their-homes]
---


Filed by TANG U-lever (`tang/u-lever-the-wedge-is-levered-at-the-faces-extent`).

`topo::boolean::contact_verify`'s `tangent_table` caps every lever arm
of a declared contact's jet schedule at the locus's own extent
(`geom_brep::edge_extent(carrier, t0, t1, chord)`): the orientation read
`contact_tangent_opposed` and the second-order
`contact_tangent_second_order`. The edge certifier and the must-carry
rule now lever the same pair at the farther face's extent
(`topo::wedge_reach`), so a short declared contact between large faces
reads its sagitta at its own length here and at the faces' extent once
it is an edge. `tangent_table`'s public callers
(`contact_pair_verdict`, `tangent_pair_relation`,
`tangent_locus_relation`) take surfaces, not faces, which is why it was
left: the faces would have to be threaded in. This is issue 1439's
sibling (the hand-rolled second-order spelling `tangent_second_order`'s
docs name).

## The edge extent's new home (OFFSET, 2026-10-27)

`geom_brep::edge_extent` no longer exists (OFFSET, PR 5875). Its home is `geom_brep::extent`, beside the reach family, as three functions: `edge_extent_inf` (≤ the edge's diameter `D`: the chord, the minor-axis folds and the sampled pairs; the lever of a reading whose Zero only refuses), `edge_extent_sup` (≥ `D`; a reading whose Zero is acted on and whose definite signs only refuse) and `edge_reach_from` (the edge's farthest distance from a point of it; a reading that acts on every sign, read from that point). `contact_verify::tangent_table` now levers at `edge_extent_sup(carrier, t0, t1, chord)`: its parallel reading's Zero verifies the contact and a definite sign contradicts. The faces'-reach question this row asks is unchanged.

Moved from `work/contacthold/` to `work/honeone/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live. Travels with `contact-verify-spells-the-orientation-and-second-order-margins-beside-their-homes`: both thread the faces into `tangent_table`.

## 2026-12-16: the face-level door takes faces (HELDRECORDS PR 9314)

`contact_verify::tangent_pair_relation` takes faces. Through PR 9314 it
levers the table's orientation and first-order arms at the two faces'
meet, and its second order at the faces' shared run off the locus
(`geom_brep::shared_run()`; `crates/topo/README.md`, tier 3′), as the glue
door and the census at rest do. What this row still holds is the
surface-level `tangent_locus_relation`, which knows no faces and levers
at the locus's own extent.

## Closed (2026-12-24, tracker clean-up): fixed

Every non-test caller now passes the faces' reach. `tangent_pair_relation`, `tangent_table_at_rest` and the edge-face form (`crates/topo/src/boolean/mod.rs`) all call `tangent_locus_relation_within` with a `TouchReach` over the two faces' meet. The surface-level `tangent_locus_relation`, which this row still held open, is called only by tests.
