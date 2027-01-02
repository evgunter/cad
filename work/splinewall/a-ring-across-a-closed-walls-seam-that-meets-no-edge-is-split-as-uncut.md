---
id: a-ring-across-a-closed-walls-seam-that-meets-no-edge-is-split-as-uncut
kind: issue
title: A plane's ring on a closed spline wall that crosses the chart's seam and no edge is read as no cut, so a split answers the whole body on one side
status: closed
opened: 2026-12-26
priority: P0
cost: E
closed: 2027-01-02
pr: 11652
refs: [a-section-ring-that-crosses-a-closed-walls-seam-is-read-as-open, a-closed-collapsed-side-has-no-turn-or-side-reading]
---

**Live on main, on an ordinary wall with no pole.** Run on main at
90cf92455ef, `f64`, the default ε: the solid is `barrel_solid(&barrel(1.0,
0.0), (0.3, 0.7))`, a closed wall in two faces, one of which holds the chart's
seam. Its rims are at radius 1 and its belly reaches x = 1.15 at the seam.
`topo::split` by the upright plane x = c, for c = 1.02, 1.05, 1.08 and 1.12,
slices the belly each time, and answers `Ok` each time with nothing above and
the whole solid below (volume 3.80837 of 3.80837). The Boolean is not wrong
there: at c = 1.08 subtract and intersect with a block both refuse
(`CurvedPairUnsupported`, `InteriorLoopGuard`).

PR 11652 closes it: the split refuses `InnerLoop`, held by
`a_ring_across_the_seam_that_meets_no_edge_refuses` at c = 1.08.

**An egg shows the same.** Take an egg in one closed wall whose one
edge, a meridian, is off the chart's seam, and a plane that slices its flank.
The section is a ring that crosses the chart's seam and not the meridian.
`split` answers that the body is uncut: all of it below, and nothing above.

Measured at `f64`, ε 1e-9, on `splinewall/pole-turn` with
`splinewall/dual-pole` merged, and again with `splinewall/seam-ring` merged
too. The egg is `topo::test_support::PoledWall::every_chart(false)[0]`,
`whole(0.3125)`: 0.8 m in radius at its middle, V = 1.072544792. The planes are
upright, at the turn θ about the axis:

| θ (turns) | distance from the axis | the ring crosses the seam | answer |
|---|---|---|---|
| 0.1 | 0.38 | yes | above 0, below 1.072544792 |
| 0 | 0.7 | yes | above 0, below 1.072544792 |
| 0.8, 0.6, 0.55 | 0.38 | no | refuses `WallSectionFault::InnerLoop` |
| 0.65 | 0.7 | no | refuses `WallSectionFault::InnerLoop` |

An egg cannot rest before `a-closed-collapsed-side-has-no-turn-or-side-reading`
lands. The same barrel turned to θ 0 or 0.05 and sliced 1.08 m out was seen on
that branch to refuse late (`KeptBoundaryUndecided`); the run on main above
does not.

## Cause

`read_wall` in `crates/topo/src/splitting/wall_runs.rs`, where no crossing
stands on the wall. It asks after the components listed as `Loop`, and takes
every other one to run out through the face's boundary: `Components::Reaching`
returns at once. (A print there shows that the first plane above takes this
arm.) That is false of a ring across the seam of a face that has no edge there.
The chart's side ends the component, and the body has no edge at it.

`splinewall/seam-ring` gives the reason as "a face being one disc of its
chart". A disc of the cover that lies across the seam holds such a ring whole.

## Fix

At least the refusal that the same ring gets clear of the seam
(`InnerLoop`), and no answer. Best is where the section is listed: a ring
that crosses the seam and closes is a `Loop`, whatever it goes round, and
`read_wall` then needs no arm.

P0: a live wrong answer.

## Closed (2027-01-02, PR 11652)

The section lists the ring as a loop, and `read_wall` returns early only where
each side of the chart that the section reaches bounds a face; otherwise it
reads the section whole and places each part. The poses on main above refuse
`InnerLoop`.
