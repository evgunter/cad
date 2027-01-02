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
`crates/geom-brep/src/props/quad/rotational/region_cover.rs`). `n` faces that claim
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

## The way to mend it

**The material at the rim tells the bits.** Where two edges of the rim run along
each other, the solid's material about the one and about the other is disjoint
while the bits are right, and overlaps once they are turned. By hand, with the
tool's angle `w` at its edge, the two wedges sum to 180° − `w` right and to
180° + `w` turned.

`curved_overlap_sides` (`crates/topo/src/census.rs`) reads the two wedges
already, at the meeting's point and at both ends of the run, on circles and other
curves alike. Only the tier 3′ census calls it, and there only for a run that a
record or a confirmed pair of faces answers for, so tier 3 reads no pair of the
rim's edges so.

**The rule**: a region of two faces whose rim closes is claimed once where every
pair of the rim's edges that share a run reads disjoint. An overlap, or a pair
undecided or unread, leaves the count unresolved. It belongs beside `rim_closes`
(`crates/topo/src/props.rs`), which has the pairs, and asks each once. From three
faces on the count tells, and says how often.

**Tried**, by PR 11325's second review, behind a switch and on no branch:

- As a reading, at ε 1e-6: keels at four places round the tube, one of them also
  with its faces joined to two; coins of half-width 0.1, 0.3 and 0.6 (radius 0.5);
  the coin with its circles moved, all of them circles; and the one with a section.
  Right, every pair is disjoint. Turned, every pair overlaps. None is undecided.
- As a rule: the body with the section passes right, at 7.349843, and is
  `SeamRegionCoverUnresolved` turned, at ε 1e-9, 1e-6 and 1.37e-12. Two-faced keels
  read likewise at 1e-9 and 1.37e-12. It took under 2 ms on a keel.

**Not tried**: walls tangent to the torus at the rim, where a wedge is a spike;
coins thinner than a half-width of 0.1 (0.01 and 0.001 do not build); the scalars
`Interval` and `Sym`; the fast sets. The reading itself does not cover analytic
faces that turn about the curve between the points where it is read
(`work/censusread/no-gate-row-tells-a-curved-runs-meeting-from-its-ends.md`).

**The same reading, wider.** A ball with a slot in the band across its faces' seam
is refused by the same count, and the same material tells its bits, but its rim's
edges share no run
(`a-slot-in-the-band-across-a-seam-is-refused-since-the-count-cannot-tell-its-bits`).

**What done is.** The coin's cut builds, its body with its torus faces turned is
refused, and so is the same body with those circles moved.
