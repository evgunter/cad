---
id: two-parts-a-clear-gap-apart-are-undecided-once-turned
kind: issue
title: Two parts a clear gap apart are undecided where a flat side of one and a round wall of the other meet in the view along the gap
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the survey of `atrest/seats-that-share-a-rim`, on a scene that was not
written down whole. The scene below is from its reviews, run on main and on that
branch: both answer the same.

**The scene.** A step: the outline `(-2, -1) (2, -1) (2, 0) (0, 0) (0, 1)
(-2, 1)` in the `x`–`z` plane, extruded `3` along `-y`, so that its front side is
the L-shaped flat face at `y = 0`, and the lower tread is `x > 0` at `z = 0`. A
round post of radius `0.3` and height `1` stands over the lower tread's front
edge, its axis at `(0.6, 0)`, its foot at `z = 0.1`: a tenth above the tread.
There are four findings, three pairs of faces that are `CurvedWithinReach` and
the pair of solids. The answer is the same as drawn and turned by `0.8` about
`(0.6, -0.3, 0.7)`.

Without the upper tread, a plate `4 × 3 × 1` with the same post over its edge is
quiet, as drawn and turned: 84 such pairs were tried, with other outlines and
turns. The survey's finding was of a plate and a turned post, and was not found
again.

**Why** (read, not traced). The L-shaped side reaches up past the post's foot,
though away from it in `x`, so no box and no direction along the gap parts it
from the post's wall. In the view along the gap the two cross. `faces_parted`
(`crates/topo/src/census/face_pair.rs`) asks one direction to part the whole of
two faces, and where the side comes to the post is not read apart from the rest
of it.

What would do it is to part the wall from the face near the wall alone, or to
read the wall's section by the side's plane against the side's outline.
