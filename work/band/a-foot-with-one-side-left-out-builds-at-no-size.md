---
id: a-foot-with-one-side-left-out-builds-at-no-size
kind: issue
title: "blend: the foot of a boss, or the mouth of a pocket, with one side left out builds at no size"
status: open
opened: 2026-12-29
priority: P2
cost: M
refs: [12207]
---


A boss 0.8 wide with one end round and one flat, its outline (x, y; bulge)
(0, 0; 0) (1.5, 0; 1) (1.5, 0.8; 0) (0, 0.8; 0), on a wide block. A user picks
the tangent run round it, its two sides and the round end, and asks for a
fillet or a chamfer of the foot. It refuses at every size, `FootInsideAFace`:
the band would end in the flat end's plane, over the open block, and no end
closes a band there. The recourse it states works: with the flat end requested
too it builds.

Past half the width the clearance screen used to answer first, since the two
sides stand nearer than both setbacks, and "a smaller size" is what that asks
for. It now gives way to the end where one side of the chain that it refuses
ends so (`strips::foot_off_the_face`).

**How it was found.** Note 4 of the review of PR 12207 counts 498 requests that
fit and refuse past half the width. Asked again at 3% and at 12% of the size
that fits (2,800 scenes of `analysis/review/slot-draws`, branch
`borders/lost-regions-by-extent-review`), of the 180 such requests that the
clearance screen refuses, all 180 refuse `FootInsideAFace` at 3%. So sharpening
the screen for them (a strip cut off by a side that is left out read by where
its trimline ends, and not by all of that side) opens nothing by itself; it was
written, run on these scenes and left out.

**What would close it**: an end face for a band that stops over the open face,
in the plane of the side left out.
