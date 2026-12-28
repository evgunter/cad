---
id: a-ball-with-a-small-round-hole-less-a-wedge-beside-the-axis-refuses-its-volume
kind: issue
title: A ball with a round hole, less a wedge beside the axis, refuses: a face's share of the volume is undecided
status: open
opened: 2026-12-26
priority: P1
cost: M
---


## What a user meets

A ball of radius 1, one full revolve, with one small round hole in its side,
less a wedge that does not reach the axis:

> the Boolean's result is not a finished body, so no body is returned: a solid's
> volume could not be computed to check that it is not inside-out: a face's
> contribution is undecided

## Measured

`f64`, the default ε, on PR 11306's head `1fa32bf4b8d`. The hole is a radial
peg from radius 0.2 out; the wedge a prism with its edge 0.3 from the axis at
azimuth 250, from azimuth 240 to 260, over heights -2 to 2. Azimuths are from
the seam.

| Hole | Ball less wedge | Union, in both orders |
|---|---|---|
| radius 0.07 at azimuth 140, height -0.04 | refuses | refuses |
| radius 0.04 at azimuth 0, height -0.37 | refuses | refuses |

It refuses so with a second hole, and with a second wedge over both poles, too:
36 results of 1,152 scenes cut down from the review of PR 11306. The same
wedge past a sector-shaped hole builds.

## Measured further, by the review of PR 11365

It is on main without PRs 11306 and 11365, and the hole need not be small. Over
radii from 0.04 to 0.2 and several places of the hole, the off-axis wedge alone
refuses the same three operations each time: the ball less the wedge, and both
unions. With a wedge over the axis alone all six build. With both wedges in one
tool the off-axis one decides (42 results). Where the ball's seam stands counts
as well: one scene (`cross23_ballh_40` of `gen8.py`) builds with it at 23° and
refuses at 0° and -40°.

## Not known

Which reading of the face's share is left open, and what the seam's place and
the off-axis section do to it.

## Done when

The table builds in every op.

## Read 2026-12-26 (nothing run)

What the message narrows it to: "a face's contribution is undecided" is
written in one place, `validate::classify_mass_props`, for
`PropsError::Escalated` with `PropsCheck::Inventory`. So a sign read in
`crates/geom-brep/src/props/curved.rs` landed inside the tolerance band. It is
not a face kind without a measurement (`NotIsoRectangle` and the like read "the
kernel cannot yet measure"). That file has some twenty
`Inventory` reads, and the message drops the read's name. The escalation's
`cause` goes to `check.end`; a run that prints the raw `MassPropsError::Face`
is the next step to tell which face and which read.
