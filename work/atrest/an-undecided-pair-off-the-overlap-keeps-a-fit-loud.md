---
id: an-undecided-pair-off-the-overlap-keeps-a-fit-loud
kind: issue
title: a curved face within reach of the other part that bounds no overlap keeps a fit from being quieted, a chamfered press fit among them
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by the fix pass of PR 10818, and found to be this wide by its
re-read.

Where the census cannot decide a pair of faces of two parts, it reports
`CensusUndecidable` ("a curved face of one is within reach of the
other"). `localize` (`crates/editor-core/src/checks/at_rest.rs`,
`SpokenFor::Over`) takes such a pair as spoken for only where both its
faces bound the overlap. So an undecided pair with a face that bounds no
overlap leaves the finding with no pair to assert over, however well a
`Gap` states the fit. Nothing has to coincide.

P1: the first case is the ordinary press fit with a lead-in chamfer.

## Cases

1. **A disc sunk 0.1 into the top of a chamfered tube**
   (`intent_s5_c_quietable::a_disc_sunk_in_a_chamfered_top_is_loud_today`,
   "rims apart"). No seam lies in a face and the evidence holds no touch,
   and it is loud at every turn. In three of its five undecided pairs a
   face bounds no overlap, the tube's outer wall among them. With
   undecided pairs passed, the fit is quietable (both read by the
   re-read).
2. **A rod whose wall is two half faces**
   (`intent_s5_c_quietable::a_seam_lying_in_a_face_leaves_the_fit_quietable`,
   its `halved` poses). A block (half-width 1, `z` from 0 to 1) and a
   rod of radius 0.2 lying along `y` with its axis at `z = 1.1`, a foot
   under it sunk into the block. Extruded from a circle, and turned so
   that one joint of the halves lies in the block's top, the lower half
   enters the block and the upper one only touches the top along the
   joint. The joint's touches are placed on the overlap, but the upper
   half and the top are undecided, and the upper half bounds none. Turned
   by 1 radian the same rod is quietable, and so is one revolved, whose
   wall is one face, at both turns. So where a wall is cut still decides
   whether this fit can be quieted.

Both are pinned as loud today.

## What is needed

A reading that decides such a pair: that the two faces do not meet, or
meet only where the overlap is. In the second case, a cylinder that meets
a plane along the ruling that bounds it stands on one side of the plane
past that. Letting `localize` pass an undecided pair that bounds nothing
would quiet what nobody has read.
