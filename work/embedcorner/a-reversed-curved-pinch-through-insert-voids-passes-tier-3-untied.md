---
id: a-reversed-curved-pinch-through-insert-voids-passes-tier-3-untied
kind: issue
title: insert_voids builds a reversed curved pinch whose two arcs tie at no vertex: tier 3 passes it, only tier 3′ and ∖ refuse its overlapping wedges
status: open
opened: 2026-12-04
priority: P2
cost: M
---


Found by PR 8189's delta check (`review/arc-overlap-tie.md` on
`embedcorner/review-arc-overlap-tie`, Appendix 2 item 2, "Residue").
Filed open by `embedcorner/arc-overlap-tie`; it was first written under
"Left" in the closed
`work/topo/revert-refuses-coincident-lines-but-reverts-coincident-arcs.md`.

**What:** `insert_voids` grafts a cavity reverted by structure alone
(`Body::revert`), which reads coincident lines but not two edges along
one curve.
- **The witness (the reviewer's):** a cylinder of radius 1 under an
  annulus of radius 1 to 2, touching only along the circle `r = 1`,
  their seams at 0° and 50°, inserted reversed as a void. The two
  circle edges overlap along the curve with no shared vertex, so they
  do not tie.
- **Through `insert_voids`:** it builds, and tier 3 passes it, since
  `tied_vertex::settle` reads only tied pairs.
- **Tier 3′:** refuses `CoincidentWedgesOverlap`.
- **`∖`:** refuses `RevertError::CoincidentArcs` (`no_unjoined_coincidence`).
- **Main** read these sides nowhere, so this is not a regression of PR
  8189. A public door ships it to a tier-3-only gate.

**Owed:** a band-holding reading of two curved edges along one curve
before the void door reverts, as ∖ has (`census::curved_overlaps`). Or the
re-pairing
`work/topo/revert-re-pairs-the-sheets-on-a-line-where-coincident-edges-meet.md`,
which retires the line and curve cases together.
