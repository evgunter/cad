---
id: the-rest-of-an-arc-beside-a-short-edge-stops-at-the-grid-at-the-least-eps
kind: issue
title: At ε 1.37e-12 two flat faces of a valid split body are refused Budget(RunFloor) on the rest of an arc 437.5 m in radius that starts on the short edge they share
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Filed 2026-12-24 from PR 10399, whose body row pins it.

## Finding

`sweep`'s `reach_split_gate_azimuth::flat_faces_on_a_line_that_ends_at_two_arcs_are_embedded` asks each pair of flat faces of a ball cut by three planes at the far scale. At ε = 1e-9 and 1e-6 every pair is `Embedded`. At the least ε, 1.37e-12, the side cap against the ball's flat end is refused:

    1v1 / 7v3: Refused(Budget { stop: RunFloor { of: First, stranger: Rest(EdgeKey(8v1)) }, a: 1v1, b: 7v3 })

The body is valid: tier 3 passes it, and the two faces meet on their shared edge alone.

**The numbers.** The shared edge `9v1` is 2.19 cm long, from `6v1` at `(189.106, −175, −294.515)`. `8v1`, the cap's own edge, is an arc 437.5 m in radius that ends at `6v1`, at 127° to the shared edge on the cap's plane; the flat end's own arc there is 350 m in radius. In the cap's plane chart the arc's end is enclosed only in a box 2.9e-12 by 4.0e-12 m, wider than ε, and both parameters sit near 350 and 175, where the `f64` grid is 5.7e-14 m. So the bracket of the rest's distance from the other face halves down to the grid while it is still neither past the band nor within it.

Which PR the refusal came in with was not looked for. Before the least ε was raised from 1e-12, the revolve refused the ball there and the pair was not asked.

## What it needs

The read of an edge's rest beside its end on what the two faces share, at a scale where the end's own enclosure is as wide as ε: either a tighter enclosure of the arc's end in the plane's chart (the plane's frame has its origin 350 m off), or a reading of the rest from the shared vertex by its direction, as the certificate reads it.
