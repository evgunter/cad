---
id: a-face-in-anothers-notch-is-not-shown-clear-of-it
kind: issue
title: Two faces near one plane, one in the other's notch or hole, are not shown to stand clear
status: open
opened: 2026-12-25
priority: P1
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

**So are two leaves beside flush where the pair of solids is shown apart** (PR 11705, eps 1e-9). An
angle 1 cm high and a square block of side 8 mm in its notch, the block's top sliding from 1 mm under
the angle's to 1 mm over it: driven to depth 6, 14 leaves certify and the 2 beside flush are refused.
Read again as boxes of 1e-5 m ending at flush, each is undecided at `CensusRead::CornerOffPlane`,
`PlaneEqRead::Offset` and `CensusRead::SharesInterior`, the readings of the two tops alone, and none
of them is final. The two solids' own pair leaves nothing there.

**It refuses a plain part**: a frame `[-2,2]²` with the hole `[-1,1]²`, z 1 to 2, and a rod of radius ½ about (0.1, 0.5),
z 1 to 2, which touches one side of the hole along a line. United, they are two solids in one lump. Stood on a plate
`[-3,3]²`, z 0 to 1, either operand first, the union refuses `JoinedTouchUnsettled`: 73 of 73 drawn so. The floor comes
out right. The frame's top and the half of the rod's wall away from the touch are parted by no reading: that wall's upper
rim lies in the plane of the top, inside its hole. With a lid over both, so that the lump is one solid, it builds.

**What may cure it:** another reading of the two outlines, taken in one plane:
no side of one is within the band of a side of the other, and neither holds a
corner of the other. `in_plane::apart_in_plane` reads so where the two are on
one plane.

**Done** when the union certifies over both ranges. The row
`a_block_in_a_notch_certifies_outside_the_gap_alone` (editor-core) pins what it
gives today.
