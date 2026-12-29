---
id: a-loft-wall-turned-off-the-axes-spends-its-search-against-a-near-lofts-plane
kind: issue
title: A union of two near lofts turned together spends its section search on a wall against the other loft's plane, where as drawn it builds
status: open
opened: 2026-12-29
priority: P1
cost: M
refs: [a-spline-pair-turned-off-the-axes-runs-out-of-search-cells, a-union-of-two-lofts-refuses-where-their-corners-are-near-and-apart]
---

The poses are *slid* and *past* of
`work/sectarms/a-union-of-two-lofts-refuses-where-their-corners-are-near-and-apart.md`,
both bodies turned together about the line through the origin along
`(0.3, −0.5, 0.81)`. The refusal is typed, in both orders, and nothing wrong
is built.

## Seen

*Slid* at `d` 1e-3, ε 1e-9: the section search
(`crates/geom-brep/src/ssi/exhaust.rs`, `sweep`; the count is
`section_search_cells`, of 200,000) of one wall against the other's plane.

| turned by | answer | the most cells one search takes |
|---|---|---|
| nothing | unites, both orders | 691 |
| 0.7 rad | unites, both orders | 515 |
| 2 rad | `GermSectionUnbuilt`, `Nurbs` × `Plane`, both orders, after 10 s | 200,000, spent |

Turned by 2 rad, *slid* and *past* both refuse `GermSectionUnbuilt` at every
`d` tried past the band: 1e-7 to 1e-3 at ε 1e-9, 1e-4 and 1e-3 at 1e-6, and
5e-11 to 1e-3 at 1.37e-12 (*slid* at 5e-11 in the one order that finished in a
minute). *Short* does not refuse there. The refusal is older
than the edge walk's reading along a direction: the walk before it let *slid*
through at 1e-3 at ε 1e-9, and it refused the same.

The refusal comes and goes with the frame, as the row on two spline walls
turned off the axes says of that pair, whose cure reads a wall in a frame of
its own. That cure does not reach a wall against a plane: with it in, *slid*
and *past* turned by 2 rad refuse as above at `d` 1e-5 and 1e-3, ε 1e-9, in
both orders, after 6 s at 1e-3. Which boxes stay open was not traced.

## Done when

Each pose has one answer however the two bodies are turned together.
