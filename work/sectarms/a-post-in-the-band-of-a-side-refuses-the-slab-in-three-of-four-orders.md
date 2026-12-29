---
id: a-post-in-the-band-of-a-side-refuses-the-slab-in-three-of-four-orders
kind: issue
title: A post whose edge stands 0.9 ε off a plate's side refuses the slab across it in three of four fold orders
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [a-finished-body-is-gated-at-tier-3-alone-so-a-body-the-census-refuses-finishes]
---

Found by the lane on
`main-red-a-slab-union-builds-a-face-whose-ring-touches-its-outer-loop`, at
ε 1e-9.

## What

The plate `(−2..2)² × 0..1`, a square post of half-diagonal 0.5 turned so that
one upright edge faces the plate's side `y = 2`, on `z −0.5..1.5`, and the slab
`x −1..1, y 1..3.5, z 0.3..0.6`. The post's edge stands 0.9 ε off the side, or
0.9 ε into it. Both answer alike:

- (plate + post) + slab, and slab + (plate + post): `JoinedTouchUnsettled`, on
  a margin of 1.27 ε;
- (plate + slab) + post: `CrossingInsertion`, `DescriptionUncertified`, on the
  same margin;
- (post + slab) + plate: builds, 17.75, a body that passes tier 3 and not
  tier 3′ (`CensusEscalated`).

The margin is the gap over the sine of the 45° between the post's faces and the
plate's, so a gap inside the band is read past it. At 0.3 ε every order builds
and is sound.

## Done when

Every order answers alike: one sound body, or a refusal that says the post
stands in the band of the side.
