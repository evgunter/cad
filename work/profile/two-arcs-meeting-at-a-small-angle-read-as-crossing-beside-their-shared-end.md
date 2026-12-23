---
id: two-arcs-meeting-at-a-small-angle-read-as-crossing-beside-their-shared-end
kind: issue
title: Two arcs that meet at a small angle at a shared corner read as crossing beside it, by their centres' rounding
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

A loop of two arcs that meet only at their two corners is refused as `profile is not simple: crossing`, where the arcs leave a corner at a small angle. Two arcs over a chord of 1, the second bowing 12ε further than the first, at ε = 1e-12, `f64`.

`arc_arc` (`crates/profile/src/seg.rs`, the arm that reads `circles.crossings()` with `Settle::ApartFromEnds` or `Settle::InStretch`) places the crossing from the two centres and radii. Those are rounded, so the crossing stands off the shared corner by about the coordinates' rounding over the angle between the arcs. Past ε it reads definitely apart from the corner, and so as a crossing of its own. This cause is read from the sizes and not traced through the code.

200 lenses for each cell, first bulge 0.5, second bowing 10.5ε to 20.5ε further, valid of 200 (2026-12-23):

| chord | ε 1e-6 | ε 1e-9 | ε 1e-12 |
|---|---|---|---|
| 1 | 200 | 183 | 103 |
| 0.1 | 200 | 200 | 169 |
| 0.01 | 200 | 200 | 17 |
| 0.001 | 200 | 200 | 192 |
| 0.0001 | 200 | 200 | 200 |

At 1e-12 with a chord of 0.01 or more every refusal is `crossing`, a wrong verdict on a sound loop. The rest are the contact's place undecided against the corner, a refusal with no real cause.

**What done is.** A crossing whose place the angle leaves uncertain by more than ε is read as the shared corner's or not decided. The table's lenses validate at every ε.

`sweep`'s `a_loop_a_few_eps_thin_is_extruded_and_cut` takes a shorter chord at small ε because of this.
