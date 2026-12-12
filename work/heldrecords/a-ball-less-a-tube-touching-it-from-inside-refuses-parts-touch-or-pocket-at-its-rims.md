---
id: a-ball-less-a-tube-touching-it-from-inside-refuses-parts-touch-or-pocket-at-its-rims
kind: issue
title: Ball less a tube touching it from inside along its rims refuses at the parting: PartsTouch on five poses, Pocket on the thinner tube tilted, where it is two or three solids touching along the rims
status: open
opened: 2026-12-10
priority: P1
cost: M
refs: [the-census-cannot-record-a-curved-seat-between-two-solids, the-boolean-parting-refuses-its-rarer-configurations, a-tube-touching-a-ball-from-inside-along-its-rim-refuses-the-extent-scan]
---


Found by INSIDE's lane `inside/region-arc-unsettled`, which let a
curved face's region reading read through a slit's two edges
(`region::mark_slits`, `crates/topo/src/region.rs`). The split-off
unblocking part of
`work/inside/a-tube-touching-a-ball-from-inside-along-its-rim-refuses-the-extent-scan.md`
(P1, parked on this row), at its band.

## What

The six inside poses of `ball ∖ tube` in
`crates/sweep/tests/a_tube_ending_on_a_ball.rs`
(`a_tube_touching_the_ball_from_inside_builds_every_op_but_the_ball_less_the_tube`):
a `z`-axis tube of radius `a ∈ {1, 0.7}` inside the ball of radius `√2`
(`ball_poled_z`), one or both rims on the sphere, upright or tilted. The
true answer is ratified (`[topology.conventions]`, Ev's PR 5967 ruling):
three solids (both rims) or two (one rim), touching along the rims, one
edge–edge record per rim arc, at the ball's volume less the tube's.

Until this lane, every pose refused at the parting's `holding` reading
of a later rim arc in the sphere face the first arc had slit
(`Unread(Curved(RegionRayExhausted))`). The region walk now reads
through the slit, and the parting goes on to refuse typed, measured on
the lane's branch (merge base `fb1154b5`):

- `EdgeInFace { gap: PartsTouch }` — both rims at `a = 1` and `a = 0.7`,
  one rim upright at `a = 1` and `a = 0.7`, one rim tilted at `a = 1`:
  the rims divide the sphere face between pieces of the result that
  touch only along them, and the census does not read whether curved
  faces of two pieces touch
  (`work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md`,
  P3, which `slit.rs`'s `EdgeInFaceGap::PartsTouch` cites);
- `EdgeInFace { gap: Pocket }` — one rim tilted at `a = 0.7`: both ends
  of an edge lie on one hole of the face
  (`work/parting/the-boolean-parting-refuses-its-rarer-configurations.md`,
  P2).

The pin asserts these two gaps pose by pose.

## The repair

Build the division where the pieces touch only along the rims, with the
touch recorded as the two arcs' edge–edge records, and the `Pocket`
nesting on the tilted thinner tube. Whether `PartsTouch` here needs the
census's curved-seat reading (a surface contact) or only the rim's
edge–edge records (a curve contact, which the parting already writes)
is the first question: the pieces meet along a curve, not a face.

Once a pose builds, pin its solids (two or three), its edge–edge
records, tiers 1, 3 and 3′, and its volume against the closed form the
test already computes (`ball_volume`, `cap_volume`), and move the pin
from the refusal to that answer.
