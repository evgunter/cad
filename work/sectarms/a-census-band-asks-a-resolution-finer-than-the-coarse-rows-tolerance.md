---
id: a-census-band-asks-a-resolution-finer-than-the-coarse-rows-tolerance
kind: issue
title: A census volume band asks a resolution finer than the 1e-6 row's tolerance on a body with much trimmed wall
status: open
opened: 2026-12-10
---


The every-op census harness measures each built result at a resolution
of 1e-6 m and asserts the bracket is within `1e-6·max(|V|, 1)` of the
volume (`crates/sweep/tests/common/op_census.rs`, `measure`, `band`,
`RESOLUTION`). A resolution is a mean displacement of the boundary, so
the bracket it leaves is about half the resolution times the area the
quadrature lanes measure. A body with more than about `2·V` of such
area is not bracketed to its band at 1e-6 m.

No census body was such a body until the plane's carried arc was imaged
on a lofted wall (PR 7537). The lofted cylinder joined to a slab through
its wall then builds: 6.7884435760 m³ against the closed form
`2π + 1 − 0.5·0.9894834285 = 6.7884435930` (1.7e-8 apart), its bracket
± 1.09e-5 at 1e-6 m against a band of 6.79e-6.

`measure` now measures such a body again at the resolution its band
asks, `0.9·RESOLUTION·band/pad`. That resolution is about 5e-7 m, which
the kernel refuses at the 1e-6 row (`ResolutionFinerThanEps`: a
resolution is no finer than the run's ε). So at that row the sixteen
results listed in `UNBRACKETED_AT_THE_COARSE_ROW` are pinned to stop at
the measure (`test_utils::pinned_red::row`), and are not held to their
volume oracle there. They are held to it at the default ε and at 1e-12,
and their point membership is read at every row in
`spline_subtract_intersect_census`.

What is open: at the 1e-6 row those results' volumes are unread. The
band is tighter there than the row's own tolerance leaves a volume
(`ε·area`), so either the census's band follows the row's ε and the
measured area, or the 1e-6 row holds such a body by another oracle.
Widening the band is a change to what the census holds every other
cell to, and was not made in the PR that met this.

Measured at 1e-6 (pad against band, PR 7537's head, opt-2):

| result | pad | band |
|---|---|---|
| lofted cylinder / slab through the wall / O∪B | 1.104e-5 | 6.788e-6 |
| … / O∩B | 1.600e-6 | 1e-6 |
| … / O∖B | 1.104e-5 | 5.788e-6 |
| … / B∖O | 1.638e-6 | 1e-6 |
| lofted cylinder × a brick across the wall / B∪O | 7.652e-6 | 6.348e-6 |
| lofted cylinder × a cylinder rod across the wall / O∪B | 7.355e-6 | 6.322e-6 |
| lofted cylinder × a slab through every wall / O∪B | 1.104e-5 | 7.288e-6 |
