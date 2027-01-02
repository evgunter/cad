---
id: a-corner-on-a-closed-walls-rim-or-a-half-balls-flat-face-in-the-band-of-its-seam-refuses
kind: issue
title: A corner on a closed spline wall's rim, or a half ball's flat face, 1 to 10 ε off its seam refuses
status: open
opened: 2026-12-30
priority: P2
---


## What

Two more poses a few ε off a closed spline wall's seam refuse, though the
section leaves away from it. Measured on the straight closed wall at ε 1e-6,
`d` from the seam, in PR 12285's review:

| tool | builds at `d`/ε | refuses at `d`/ε, and by what |
|---|---|---|
| a brick that notches the wall's top, on either side of the seam | 0, 11 | 3, 9: `NormalAtSplineCrease` (`SideRead::CreaseSide`) |
| a brick from `z = 0.9` to the top rim's own height, `z = 1` | 0, 11 | 3, 9: `NormalAtSplineCrease` |
| a half ball whose flat face stands `d` off the seam, on either side | 11, 30 | 0, 3, 9: `CurvedPairUnsupported` (`InteriorLoopGuard`) |

The first two also refuse at 30 ε, by `BoundSideRead::SectorSideCurved`.

Main refused the notch before the seam's joint was listed (b43df9b5f53). With
the joint listed the slab and the half ball at 3 and 9 ε refused
`SectionSiteRead::SiteAtJoint`, which stood ahead of these.

## Where they stop

- **The rim.** The wall's top rim crosses the brick's side beside the seam, and
  the wall's normal is asked for at that crossing. Which side of the
  seam's crease the crossing is on is in the band. The seam is smooth, and a
  normal read on either side of it is the same one to the band.
- **The half ball.** The flat face's section runs up the seam and the ball's
  crosses it, and the guard against a loop inside a face reads no verdict. It
  refuses with the flat face on the seam itself too, so this is a pose of the
  seam and not of the band round it.

Neither cause has been traced past its refusal, nor why the notch refuses at
30 ε and builds at 11.

## What would close it

Each pose builds to its closed form, or refuses by a name that says what is
undecided there.
