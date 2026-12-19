---
id: the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band
kind: issue
title: The rest of an edge that meets what two faces share is asked past where it first leaves the band of the other face (DESIGN [topology.tiers]'s second distance, not built by near-run)
status: open
opened: 2026-12-14
priority: P1
---


`docs/DESIGN.md` `[topology.tiers]` (its bullet "The rest of an edge
that meets what they share", under "Faces that meet, and a face read
against itself") asks three distances
beside what two faces share. `embed/near-run` (PR 8408) builds the first
and the third (`topo::clearance::part_distance::ask`: a part off what
they share, and neither face wholly inside the other's band). The second
is not built:

> **The rest of an edge that meets what they share.** An unshared
> edge that does meet what they share is followed from each of its
> ends on what they share to where it first leaves the band of the
> other face. The rest of the edge, past where it first leaves, is
> more than the band from that face. An edge that never leaves the
> band refuses.

**Waiters.**
- `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`
  may not merge before this: main's certificate gate (tier 3's kept far
  run) is what reads these edges today, so near-run with the gate in is
  no regression, and the gate's removal without this is one.
- EMBEDCORNER's
  `work/embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main.md`
  (P1) is parked on it. Its witnesses: `sweep`'s
  `a_box_along_a_fillets_line_arc_junction` tests
  `a_box_along_the_junction_at_rest`, `a_box_along_the_junction_turned`
  and `a_box_along_an_inflection_ruling` (EMBED log, 2026-12-12 22:50Z).

**The shapes it must read.**
- An edge with one end on what the two share that swings away and comes
  back within the band of the other face beside it (the shallow pinch,
  which superseded row
  `an-edge-that-meets-the-shared-edge-and-returns-into-the-band-beside-it-is-read-by-nothing`
  described).
- An unshared edge with both ends on shared vertices that bows into the
  band of the other face between them (both reviewers of PR 8408).

**What near-run gives it.** `part_distance::distance_to_face` reads any
piece of an edge (`PartAt::Edge` over a span) against the other face as
trimmed, by placement and then by cells, from below and from above; the
rest of an edge is such a piece once the place it first leaves the band
is found. Finding that place from each end on what is shared is this
unit's own reading.
