---
id: an-undecided-pair-off-the-overlap-keeps-a-fit-loud
kind: issue
title: a rod whose half wall is bounded by a ruling lying in the other part's face keeps a fit from being quieted
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the fix pass of PR 10818.

Where the census cannot decide a pair of faces of two parts, it reports
`CensusUndecidable` ("a curved face of one is within reach of the
other"). `localize` (`crates/editor-core/src/checks/at_rest.rs`,
`SpokenFor::Over`) takes such a pair as spoken for only where both its
faces bound the overlap. So an undecided pair with a face that bounds no
overlap leaves the finding with no pair to assert over, however well a
`Gap` states the fit.

A pair that does not meet is mostly read apart now, a chamfer's cone
against a wall, a ring or a flare about its axis among them
(`census::depth_gap`). What is left is a pair that meets, and only where
the overlap is.

## The case

`intent_s5_c_quietable::a_seam_lying_in_a_face_leaves_the_fit_quietable`,
its `halved` poses. A block (half-width 1, `z` from 0 to 1) and a rod of
radius 0.2 lying along `y` with its axis at `z = 1.1`, a foot under it
sunk into the block. Extruded from a circle, and turned so that one joint
of the halves lies in the block's top, the lower half enters the block and
the upper one only touches the top along the joint. The joint's touches
are placed on the overlap, but the upper half and the top are undecided,
and the upper half bounds none. Turned by 1 radian the same rod is
quietable, and so is one revolved, whose wall is one face, at both turns.
So where a wall is cut still decides whether this fit can be quieted.

It is pinned as loud today.

## What is needed

No reading of a gap decides it, since the two faces do meet. What decides
it is that a cylinder that meets a plane along the ruling that bounds it
stands on one side of the plane past that, so the meeting is the touch
already recorded and nothing more. The census then has to say so in a form
that `localize` reads: that the pair's whole meeting is touches it has
placed on the overlap. Letting `localize` pass an undecided pair that
bounds nothing would quiet what nobody has read.

P2: loud and unquietable, never wrong, and it takes a joint lying in a face
of the other part.
