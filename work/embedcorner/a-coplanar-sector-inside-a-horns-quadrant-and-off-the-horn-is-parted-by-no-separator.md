---
id: a-coplanar-sector-inside-a-horns-quadrant-and-off-the-horn-is-parted-by-no-separator
kind: issue
title: A coplanar sector inside a plane horn's quadrant at a vertex shared alone, and off the horn, is parted by no separator
status: closed
opened: 2026-12-19
closed: 2026-12-24
priority: P3
cost: M
---


Found by the review of `embedcorner/sectors-at-a-vertex` (PR 9515):
its grid of 432 sectors against a horn (`horn_against_sector` in
`injective.rs`'s `lens_reading_rows`, probe branch
`embedcorner/review-sectors-at-a-vertex-probe-r2-fuzz`).

## What

At a vertex `V` shared alone, a plane horn (a line `E` and a curve `O`
leaving `V` along `E`'s own ray) is presented as its quadrant at `V`
(`present_plane_corner`'s cut), its sides along `E` and across it. A
coplanar two-line sector at `V` is parted from it by the wedges' plane
(`wedges_apart`) wherever the sector lies off the closed quadrant.

A sector inside the quadrant but off the horn, say from 10° to 60°
with `E` along 0° and the horn within 3° of it, is never parted. The
faces are apart: the horn's face near `V` lies between `E` and `O`,
of zero angular width at `V`. The quadrant stands in for it, and the
sector lies in the quadrant, so no plane through `V` parts the two
presentations. Liveness only: refusing is sound.

The tip-to-tip pair of PR 9516's row
`two-plane-horns-meeting-tip-to-tip-at-a-vertex-shared-alone-are-not-parted`
is the same limit seen from the other side: two quadrants sharing the
ray along their common line.

## Where to look

A horn's presentation at `V` narrower than the quadrant: a wedge from
`E`'s ray to `O`'s, read over the cell with the room `O` rises by
(`lens_leaves` reads that rise at second order), could part a
sector off the horn's own wedge.

No measured body asks it yet.

## Closed (2026-12-24, tracker clean-up): fixed

A horn at a vertex shared alone is now presented as the wedge under its curve and not as its
quadrant (PR 9617). `a_horn_and_a_coplanar_sector_at_a_vertex_alone_are_parted` asserts that
the 10° to 80° sector, inside the quadrant and off the horn, is parted, and that a sector
over the horn is not.
