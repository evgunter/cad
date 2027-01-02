---
id: a-crescent-seat-a-thousand-bands-deep-is-not-certified
kind: issue
title: A seat's shared crescent 1e-6 deep is not certified at the default ε, and no message says what to change
status: open
opened: 2026-12-25
priority: P3
cost: M
---

The review of PR 11106 measured a disc of radius 1 on a plate, poking out of a
round hole of radius 1.01 by `p`, so that the two faces share a crescent `p`
deep (`review_rest_probe`, shape `j`, on `scalar/review-a-rest-whose-area`).

| depth | ε = 1e-9 | ε = 1.37e-12 |
|---|---|---|
| 1e-5 | certified | certified |
| 1e-6 | **not certified** | certified |

So a shared area a thousand times deeper than the band goes unread. It is loud:
the pair is refused with a refusal of the region door's that names no depth,
which is what a caller could change. When this was measured the door read no arc
and refused every such pair `NonPlanarTrim`. It reads arcs of circles and
ellipses on a plane now, but not a disc that stands in the other face's hole
(`work/charttail/a-flat-face-standing-in-anothers-hole-is-refused-by-the-region-door.md`),
so what it says of these crescents, and whether the second is certified, has to
be measured again.

**Where.** `census::rest_witness` looks along the middle of each sector the two
outlines share at a point where they meet, by `RegionLaneOf::shares_along`
(`crates/topo/src/chart_region.rs`). At a crescent's tip the sector is thin, so
a point on its middle ray is within the band's reach of one outline or the
other unless the crescent is deep enough. That is by reading, and not measured.

**Wanted.** A step taken from the crescent's middle and not from its tip, or a
refusal that says that the shared area is too thin to certify.
