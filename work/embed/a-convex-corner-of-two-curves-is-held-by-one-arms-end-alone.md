---
id: a-convex-corner-of-two-curves-is-held-by-one-arms-end-alone
kind: issue
title: A convex corner of two curves is presented about one curve's end, and the other's may stand off it
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

By reading, in PR 10100's fix pass; no pose is known that it certifies wrongly.

`present_curves_corner` (`crates/topo/src/injective.rs`) presents a convex corner of two curves as one quadrant whose corner is the first curve's end at the vertex. The second curve's end is asked only to be at that point to the band (`leaves_line`'s `on_vertex`), and `present_vertex_corner` asks the same of a curve beside a straight edge. Each end is the vertex only within ε, so the second rim may start that far outside the quadrant, and the face's points beside its end are then in no piece until the leaned axis takes them in, about sixteen times that far along at the narrowest lean (`LEANS`).

The module docs name such a sliver for a corner of two lines ("The sliver past a corner's unspelled rim") and not for this one. `present_cut_corner` met the same between its two pieces and moves one corner back along its own edge until the pieces hold the strip.

**To do.** Move the quadrant's corner back the same way, or name the sliver in the module docs with its size.
