---
id: two-torus-faces-that-close-across-a-touching-rim-are-refused
kind: issue
title: A torus cut into two faces by a rim that only touches it is refused, since the count cannot tell its bits
status: open
opened: 2026-12-27
priority: P2
cost: M
---

A donut less a coin whose sharp rim touches the tube from within, along a
meridian, is a sound body: its two torus faces cover all of the torus. The cut is
refused as `SeamRegionCoverUnresolved`
(`crates/sweep/tests/a_torus_is_claimed_once.rs`,
`two_torus_faces_that_close_across_a_rim_are_undecided`). It has been since PR
11092 counts the claims. So is a keeled donut whose three torus faces were joined
into two.

**Why.** Such a rim runs back along itself, so the region is the whole torus and
the faces' claims over it are the count (`told`,
`crates/geom-brep/src/props/quad/rotational/torus_cover.rs`). `n` faces that claim
the torus `k` times claim it `n − k` times with every bit turned. Three that close
it read once, or twice when turned. Two read once either way. The count takes
areas alone, so it cannot say which.

**Why the other checks do not stand in.** Two of them refuse the turned coin as
the Boolean cuts it: `PinchCornerCrossed`, where a face's loop passes a vertex
twice, and `TorusFaceOutsideItsLoops`, which
`a-torus-face-outside-its-loops-is-refused-until-the-at-rest-gate` is to take out.
PR 11325's second review moved the circles that the two faces share, so that no
vertex is passed twice and one of the edges is a section: the turned body passed
tier 3 at ε 1e-9, 1e-6 and 1.37e-12 and measured 7.454563 for 7.349843, while that
PR gave the count for two faces (`review_turned_coin.rs`, commit `04d6df89f41`).

**A way to look at, not tried.** At the rim, each torus face's edge lies along the
other's, and between the two are the coin's faces. Which side of the torus the
material is on there may tell the bits, where the areas do not.

**What done is.** The coin's cut builds, its body with its torus faces turned is
refused, and so is the same body with those circles moved.
