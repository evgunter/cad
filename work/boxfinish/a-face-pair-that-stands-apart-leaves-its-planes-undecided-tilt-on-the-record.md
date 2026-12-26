---
id: a-face-pair-that-stands-apart-leaves-its-planes-undecided-tilt-on-the-record
kind: issue
title: A pair of planar faces that stands apart leaves its planes' undecided tilt or offset on the record, so a clean leaf is refused as final
status: closed
opened: 2026-12-24
priority: P1
cost: M
refs: [the-census-leaves-an-undecided-height-on-the-record-of-a-pair-that-holds-nothing, faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open]
closed: 2026-12-25
pr: 11047
branch: boxfinish/a-face-pair-that-stands-clear-leaves-nothing
---

Found by the document of
`the-census-leaves-an-undecided-height-on-the-record-of-a-pair-that-holds-nothing`,
once its heights left the record. Its fault is the same, at another reader.

`planar_face_pairs` (`crates/topo/src/census.rs`) first asks whether two
faces are on one plane (`door_one`). Where that is undecided, the pair is
`Unread` whatever the faces do (`undecided_carriers` has no answer for a pair
that is clear), and the undecided reading stays on the record.

**The pose**, eps 1e-9: a block over a cube, its underside 5 eps over the
plane of the cube's top at `x = -1` and `h` over it at `x = 2`, the cube from
`x = 0` to 1. The two are assembled, and a union takes the assembly.

| `h`, in eps | the union at `f64` | the drive over `h` ± 0.1 |
|---|---|---|
| 22 | builds; two escalations, `PlaneEqRead::Parallel` first | refused, a sliver at `Parallel` |
| 24 | the same | the same |
| 26 | builds; none | certified |

At 22 and 24 the block is more than 10 eps over the cube at every point they
share, and the census finds nothing. The second of the two escalations was
not read. So of `h` from 2 to 60 eps the drive certifies the part above 25.1, and
the part from 20 to 25.1 is refused though it is clear.

**The same at the offset**, `PlaneEqRead::Offset`, where the planes are
parallel. The cube has a corner cut off across its top, from (1, 0) to
(0, 1), and the block stands beside the cut (`x` from 0.7 to 0.95, `y` from
0.75 to 0.95), about 0.3 from the cube at every member. Its whole underside
slides by `h` past the plane of the cube's top. The drive goes to depth 8,
with either solid first:

| `h`, in eps | certified | refused |
|---|---|---|
| -60 to 60 | 0.844 | 14 leaves, slivers at `Offset` where `h` is in the gap on either side |
| -3 to 3 | 0.328 | 10 leaves, the same |

The leaves read were refused as final. Their first six of each are listed as
slivers at `Offset`, and the rest were not listed.

**What may cure it:** two faces that stand clear of each other over what they
share hold no contact and no overlap, whatever the angle between their
planes. How far the planes part over the faces is already read
(`geom_brep::plane_gap`). The boolean's side of the same question is
`faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open`.

**Done** when the union certifies over `h` from 21 to 24 eps over the cube, and
over -60 to 60 eps beside it.

**Done so:** `door_one` asks whether two faces stand clear of each other
(`stand_clear`) where their carriers are undecided or unread, and a pair that
does leaves nothing. The angle between the planes is not read. Two disc poses
beside the cut cube still stop at other readers, filed as
`a-curved-face-pair-proved-apart-leaves-its-world-gap-undecided-on-the-record`
and
`whether-the-backstop-names-two-solids-turns-on-whether-one-box-holds-a-corner-in-band`.
