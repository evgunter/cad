---
id: two-parts-a-clear-gap-apart-are-undecided-once-turned
kind: issue
title: Two parts a clear gap apart are undecided once turned, where a flat side of one and a round wall of the other meet in the view along the gap
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the survey of `atrest/seats-that-share-a-rim`, run. Main at
`1e0807cbd` answers the same.

**The scene.** A plate with upright walls, its top at `0`, and a round post of
radius `0.5` whose foot is `0.1` above it, the post's axis on the plate's side
`x = 3.5`. As drawn it is quiet: the boxes of the two stand apart along `z` (by reading, not run).
Turned by a skew angle there are three findings: each half of the post's wall
against that side is `CurvedWithinReach`, and so is the pair of solids.

**Why.** Only the gap along the post's axis parts the two walls, and
`faces_parted` (`crates/topo/src/census/face_pair.rs`) does not try that
direction for them: the side's normal, the line between the anchors and what
the depths aim (`depth_gap::proposed`) are all level or askew. As drawn the
world's `z` axis does it, which arm 1 reads first. So the answer depends on how
the pair is turned.

A direction to try is the axis of a cylinder, a cone or a conic edge of either
face, where neither reaches past the other along it.
