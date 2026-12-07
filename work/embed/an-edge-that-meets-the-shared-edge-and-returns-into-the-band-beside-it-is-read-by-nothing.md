---
id: an-edge-that-meets-the-shared-edge-and-returns-into-the-band-beside-it-is-read-by-nothing
kind: issue
title: The shallow pinch: an edge that meets the shared edge at its end, swings away and returns into the band beside it is read by nothing; it needs a body
status: open
opened: 2026-11-30
priority: P2
---

Filed by `embed/near-run` from PR 7673's body ("What the text does not
settle": a shallow pinch).

The near run (`geom_brep::Strangers`, picked by key in
`topo::wedge_reach::Keyed`) reads the parts of a face's boundary that do
not meet what two faces share: an edge with no vertex on the shared
cells, a vertex off them. An edge that DOES meet the shared edge at its
end, swings away and comes back within the band of the other face
beside the shared edge, without touching it, meets by key, so nothing
asks its distance. `[topology.tiers]` asks nothing of it either.

- Under a steep wedge the pair across that edge reads the dip by
  distance wherever its cell is clear of the shared vertex (both
  designers, PR 7673).
- Under a shallow wedge three faces pinch at once and no pair reads it
  under either designer's lever.

**Unmeasured: no one has built one.** It needs a finished body (a
curved neighbouring edge, an arc or a spline, since a straight one
never turns back) before a reading is chosen: a measure that reads a
D-shaped face at its bulge and a dip at its dip. Both designers rejected
"an edge that left it and has turned back" as a clause, for want of
that measure.
