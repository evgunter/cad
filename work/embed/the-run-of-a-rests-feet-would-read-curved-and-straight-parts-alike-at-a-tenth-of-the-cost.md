---
id: the-run-of-a-rests-feet-would-read-curved-and-straight-parts-alike-at-a-tenth-of-the-cost
kind: issue
title: A rest beside a curved carrier is placed in pieces shorter than its trim distance, so it costs seconds; the run of its feet, placed as one connected set, reads it in tens of pieces
status: open
opened: 2026-12-23
priority: P2
cost: M
---


Tried in scratch by the trace of the curved rests (2026-12-23). The
prototype is on `embed/rest-feet-run-prototype` (`by_feet` in
`crates/topo/src/clearance/part_distance.rs`; not for merge). To be its own
unit, after the rest ask is wired (EMBED orchestrator, 2026-12-23).

**The cost today.** `by_placement` cuts a rest into pieces shorter than its
distance to the trim, which beside the head is one band and ε. An edge that
runs along the other face's carrier is cut so all along. On
`a_curved_pair_parting_beside_a_shared_arc`'s body, a hundred units out:

| rests | today | the run of the feet |
|---|---|---|
| 8, a circle against a cylinder | 17.0 s | 1.6 s |
| 16, an ellipse against a cylinder | 9.2 s | 3.6 s |

**The reading.** Cut the rest in order. A piece's feet are the carrier
points within its own distance of it (`cell_region::Near`), or the box of
the feet where that set is too thick. Clear them from every stop of the trim
past its error, by step 1 of `near_region_lifted` alone. Consecutive pieces
share an end and so a foot, so a run of cleared pieces is one connected set
of the carrier off the trim, and one station places it all. Placed off the
face, every nearest point of the face is on its trim, and the rest stands
its trim distance off. A piece's length is then about its feet's distance
from the trim, so a rest takes tens of pieces.

**What it would replace:** `by_projection` and `by_placement` both.

**What it needs.**
- A reach local to the piece on a cone, where
  `cell_region::one_disc_radius` answers `None`, so `by_placement` declines
  at once. `embed/near-region-singular-charts` states one.
- The danger is a rest cleared that comes back to the face. None was seen,
  and no body made to show one was asked: the pinch, and the returning edge.
