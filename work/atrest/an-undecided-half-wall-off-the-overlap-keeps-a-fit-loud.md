---
id: an-undecided-half-wall-off-the-overlap-keeps-a-fit-loud
kind: issue
title: a rod whose wall is two faces is not quietable where only one of them enters the other part: the census leaves the other half undecided against it
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the fix pass of PR 10818.

A block (half-width 1, `z` from 0 to 1) and a rod of radius 0.2 lying
along `y` with its axis at `z = 1.1`, a foot under it sunk into the
block. Extruded from a circle, the rod's wall is two half faces. Turned so
that one joint of the halves lies in the block's top, the lower half
enters the block and the upper one only touches the top along the joint.
The joint and its two ends are the overlap's touches, and are placed so.
But the census also reports `CensusUndecidable` on the upper half and the
top ("a curved face of one is within reach of the other"), and `localize`
(`crates/editor-core/src/checks/at_rest.rs`, `SpokenFor::Over`) takes an
undecided pair as spoken for only where both its faces bound the overlap.
The upper half bounds none, so the finding carries no pair. The same rod
turned by 1 radian is quietable, and so is one revolved, whose wall is one
face, at both turns.

So where a wall is cut still decides whether this fit can be quieted.
Pinned as loud today by
`intent_s5_c_quietable::a_seam_lying_in_a_face_leaves_the_fit_quietable`.

P2 and not P1: it needs the joint exactly in the other part's face.

The census would have to decide the pair (a cylinder that meets a plane
along the ruling it is bounded by stands on one side of it past that).
Letting `localize` pass an undecided pair that bounds nothing would quiet
what nobody has read.
