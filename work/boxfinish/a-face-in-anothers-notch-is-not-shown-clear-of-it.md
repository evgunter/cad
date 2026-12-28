---
id: a-face-in-anothers-notch-is-not-shown-clear-of-it
kind: issue
title: Two faces near one plane, one in the other's notch or hole, are not shown to stand clear
status: open
opened: 2026-12-25
priority: P2
cost: M
---


From the review of PR 11047. `stand_clear` (`crates/topo/src/census.rs`) shows
two flat faces clear of each other by a height over a plane or by one direction
that parts them. A face in another's notch or hole is parted from it by no one
direction, however far off it stands, so where their planes are in the gap the
pair is left undecided and the leaf is refused.

**The pose**, eps 1e-9: a cube with a square notch cut out of a corner of its
top (the notch from 0.4 to 1 in `x` and `y`), and a block in it, `x` and `y`
from 0.45 to 0.8, whose level underside slides by `h` about the plane of the
top. The two are at least 0.05 apart. They are assembled, and a union takes
the assembly. The drive goes to depth 8:

| `h`, in eps | certified |
|---|---|
| -60 to 60 | 0.844 |
| 4 to 6 | 0 |

With the block from 0.7 to 0.9, 0.3 off the notch, it is the same.

**What may cure it:** another reading of the two outlines, taken in one plane:
no side of one is within the band of a side of the other, and neither holds a
corner of the other. `in_plane::apart_in_plane` reads so where the two are on
one plane.

**Done** when the union certifies over both ranges. The row
`a_block_in_a_notch_certifies_outside_the_gap_alone` (editor-core) pins what it
gives today.
