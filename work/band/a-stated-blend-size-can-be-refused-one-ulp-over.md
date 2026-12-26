---
id: a-stated-blend-size-can-be-refused-one-ulp-over
kind: issue
title: A blend size that builds is refused one double higher, by a face bound that reads a gap of 17 micrometres
status: open
opened: 2026-12-23
---


## Finding

A trapezoid (0,0), (80,0), (60,40), (20,50) mm extruded 30 mm, with the
vertical edges at (80,0) and (60,40) filleted in one request:

- radius `0.0215` m builds, and the blend door states it as the size
  that builds;
- radius `21.5 * 1e-3` = `0.021500000000000002` m, the next double, is
  refused `BlendError::FaceClearance { bounded: true }` with a margin of
  `-1.698e-5` m.

A margin cannot move 17 µm for a change of one ulp in the size, so the
refusal is of the reading and not of the blend: `bounded: true` is the
floor that `metered` reached over its cells (the reach screen in
`crates/sweep/src/blend/reach.rs`, the arm that raises
`unclear.bound(.., bounded: true)`), and at one of the two sizes the
subdivision stops one level short. Sizes on either side of these two
were not tried.

A person who types the stated size is not refused: `21.5 mm` in the
document is read to `0.0215`. A size that a formula or a variable
computes can land on the double beside it.

## The sizes that build are not an interval at this scale

Found by the review of PR 10309 (2026-12-24), so "one ulp over"
understates it. A cone, a fillet over two of its edges, asked at
16.44 mm, states 7.08 mm. That number builds as typed, in mm and in
inches. Of the 13 doubles within 6 ulps of it, 6 are refused, some below
it and some above. So a computed size can be refused for being a hair
smaller than one that builds.

## What would settle it

Why the floor differs across one ulp at this pair, and whether the
subdivision's end can be placed so that a pair which clears at one size
clears at the sizes beside it.
