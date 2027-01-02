---
id: a-seam-in-a-fitted-bands-strip-refuses
kind: issue
title: A fillet refuses RingClearance where a wall's seam lies in the band's strip and does not meet the edge, though the same solid drawn otherwise builds
status: open
opened: 2026-12-28
priority: P1
cost: M
---

A grown band is read against every edge of its supports that is not the
edge's own nor a seam that ends on it (`grown_reach`,
`crates/sweep/src/blend/reach/grown.rs`). A wall's own seam that runs
through the strip and does not meet the edge is read as an obstacle, and
the fillet refuses `RingClearance`. It is no feature of the solid.

- A shaft of radius 10 mm with a hole of radius 3 mm across it, filleted at
  1 mm: with the shaft's seam 2.9 mm off the hole's axis, or 4.5, it
  builds; at 3.1, 3.3 and 4.2 it refuses.
- A ball of radius 10 mm with a 2 mm hole, filleted at 1 mm: with the hole
  4.5 mm off the ball's axis it builds, and at 3.0 and 2.5 it refuses. The
  ball's seam meets the rim there, but its end, the ball's pole, lies in the
  strip. At 3.0 with the pole along the offset it builds.

So the same solid fillets or not by where a wall was drawn from, and the
refusal names no recourse of that kind. The carve has no move for such a
seam either: it meets one trim twice, or ends in the strip.

## Done when

A support's seam in the strip, and a ball's pole, are no obstacles, and both bodies build with
the seam anywhere.
