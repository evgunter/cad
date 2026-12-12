---
id: a-two-line-corner-is-decided-acute-by-its-far-ends-leans-in-metres-at-the-band
kind: issue
title: present_plane's in_quadrant decides a two-line corner acute by its far ends' leans in metres against the band, a rate times an edge's length
status: open
opened: 2026-12-12
priority: P2
cost: E
refs: [the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate]
---


## Finding

From `embed/widths-as-signs` (2026-12-12), after its merge of main.
`crates/topo/src/injective.rs`, `present_plane`'s `pieces`, the closure
`in_quadrant` (about line 7428 at `0abec2fdf5`): a two-line corner is
decided convex and acute where each edge's far end stands off the other
edge's line on its face side (`lean(n, w)`) and forward along it
(`lean(e, w)`), each read with `positive(…, SELF_INTERSECTION_CORNER)`,
that is `interval_sign_as` against the run's band. Each lean is a
sine or a cosine of the corner's angle times the far edge's length:
a rate multiplied by a length and held against the band, the shape
`[topology.tiers]` (Ev, PR 8533) rules out of the certificate.

What it decides is which of two presentations the corner takes (the
quadrant on its one shared edge, or the sector cut by the ray); a
corner not decided acute goes to the sector, so the band here moves
cells between two sound readings rather than refusing. Its ray
(`ray_inside`) already reads its lean by sign
(`the-widths-of-a-cell-or-a-piece-are-read-as-signs-in-the-certificate`).

## What would replace it

The same two facts of position by their signs alone, as the unit above
reads the strip end's far ends: `enclosure_sign_as(lean(n, w),
SELF_INTERSECTION_CORNER)` and `enclosure_sign_as(lean(e, w), …)`, so a
corner is acute exactly where both enclosures are strictly positive.
Owed before it changes: a measurement on the populations that unit
used (topo, sweep's embedding modules, the tour, both scalars, default
ε and 1e-12) of which cells move between the quadrant and the sector,
since an acute corner a rounding off a right angle or a spike would
now take the quadrant.
