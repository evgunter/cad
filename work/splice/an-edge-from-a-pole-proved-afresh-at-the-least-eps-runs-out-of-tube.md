---
id: an-edge-from-a-pole-proved-afresh-at-the-least-eps-runs-out-of-tube
kind: issue
title: An edge from a spline wall's pole that holds no proof is proved by a tube beside the pole, which can run out at the least eps
status: open
opened: 2026-12-29
priority: P3
cost: M
---

Met in the fix pass of PR 12176, in one of 360 cuts tried, 120 at each of ε
1e-6, 1e-9 and 1.37e-12, with the body and the plane moved together.

An egg turned 270° on one wall, moved by 40° about `(1, 2, 3)` and then by
`(0.1, 0.2, 0.3)`, cut by the plane of its flat face at 270°, refuses at ε
1.37e-12: `Finish(Merge(KeptBoundaryUndescribed { failure: Intersection }))`,
`TransversalityTube` escalated on an unbounded enclosure. At 3e-12, 1e-11, 1e-9
and 1e-6 it cuts, with the right volumes.

The three edges that the cut made or ran along carry a line's proof, which is
made again on the merged face's plane (`LocusCertificate::restated`). The fourth
is the wall's own edge there, stated by its chart line alone, so it holds no
proof of the pair, and `LocusCertificate::of_spline_edge` proves it with the
general tube. At the pole the wall's speed across the edge is zero, so the tube's
box there bounds no angle, and only a finer cover does, until rounding ends it.

`pole_lines` proves such an edge with no tube. The door may ask it for a side
that runs from a pole on the plane, as `carrier_image::side_from_a_pole` already
answers the image.
