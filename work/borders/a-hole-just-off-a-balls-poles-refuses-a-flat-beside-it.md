---
id: a-hole-just-off-a-balls-poles-refuses-a-flat-beside-it
kind: issue
title: A ball drilled beside its poles' axis, less a flat, refuses unless the ball's seam runs through the flat
status: open
opened: 2026-12-29
priority: P1
cost: M
---

**Measured** on the branch that closes `a-flat-across-the-mouth-of-a-balls-hole-refuses`, ε 1e-9, through Python, with
`br.py` of `analysis/review/ball-wedges` at `aeccdba6236` on `borders/lost-regions-by-extent-review`.

A ball of radius 1 with its poles on y, drilled along y with the hole's axis 0.02 to 0.12 beside the ball's, radius 0.15
to 0.28, right through or from one side. Then a flat on its side, 0.38 to 0.78 from the middle, well clear of the hole.

- Eight such parts, each with the ball's seam at three places: 24 scenes. 9 build in all eight results.
- The other 15 refuse in seven of eight: less the flat, the flat less it, met and joined, in both orders, and as one cut
  with the hole listed first. With the flat listed first the same cut builds.
- With the seam through the flat all eight parts build. With the hole's axis on the ball's it builds wherever the seam is
  (`a_flat_on_a_ball_leaves_its_round_holes_alone`).

**What the user reads**: "the solids' boundaries do not cross, and the Boolean cannot be sure whether one lies inside
the other (a boundary edge of the sphere face, no circle, may meet the cut's meridian). move them so their boundaries
cross, or so their curved faces stand further apart". Nothing in it says that the hole is in the way, and to list the
flat first, which cures it, is not said.

## Why

The flat's circle crosses no edge, so the Boolean cuts the ball's face along a meridian (`cut_in_along`,
`crates/topo/src/boolean/ops.rs`). Every meridian through the flat runs on to a pole, and the hole lies over both or
over one. There the cut has to end on the hole's rim. Where it meets a rim is read for a circle alone, and the rim of a
hole beside the axis is no circle. Another meridian does not help: every one meets the rim. The flat first builds, since
then no cut is needed at the hole. That last sentence is by reading.

## Done when

The 15 build in all eight results, with their volumes.
