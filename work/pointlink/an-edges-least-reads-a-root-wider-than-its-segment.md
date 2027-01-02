---
id: an-edges-least-reads-a-root-wider-than-its-segment
kind: issue
title: An edge's least over a box reads a root whose place is wider than the segment, and stands far under its members
status: open
opened: 2027-01-02
priority: P3
cost: E
---


`EdgeLink::lowest_on` (`crates/topo/src/link/edge.rs`) reads each candidate whose root has a bounded place, however wide,
and bounds a root without one through `past_lost_roots`. A root whose place is many times the segment is read over
all of it: the whole segment's box against the edge's line, whose distance then does not lose the part along the line. The
bound that the same root would get with no place is far nearer.

**Measured 2027-01-02**, the old `Link::lowest_on` against `EdgeLink::lowest_on` over drawn segments at drawn edges, in a
probe that is not kept. Of 6,000 boxes with the edge boxed too (two seeds), 14 stand farther under the least than before,
at the most by 1.17, and in every one traced (10) it is the line's nearest point: the edge's direction is now read off
both its ends, a tighter box, which gives a bounded place to a root that had none. Read off
one end, none of the 14 stands farther, and 568 of the 6,000 do. At the edge of a block, turn
1.5707963281108122, the root's place is `[-28095, 38394]`, and the answer `[-0.988, 0.0117]` where the lost root gave
`[-0.034, 0.0108]`. Every member is inside either.

Two of the 6,000 refuse where they answered, and 98 answer where they refused. In the one traced, the line's nearest point
has a place of 0.007 of the segment, whose reading against a wall's plane is in band.

It costs reach and no truth: a gap of two edges nearly parallel stays open on a leaf that a settled bound would close.

**What done is.** A root whose place covers the segment is bounded as one without a place is (`placeless` in `Run::roots`,
and the candidate not read), shown by a draw to stand no farther anywhere, or the reason it cannot be.
