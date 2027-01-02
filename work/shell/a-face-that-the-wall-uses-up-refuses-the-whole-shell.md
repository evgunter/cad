---
id: a-face-that-the-wall-uses-up-refuses-the-whole-shell
kind: issue
title: A block with a chamfer or round that the wall thickness uses up does not shell, though its hollow exists
status: open
opened: 2026-12-30
priority: P1
cost: H
refs: [a-closed-shell-whose-round-vanishes-beside-a-crease-does-not-say-what-to-change, a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses, 10982]
---

## Finding

O4 defines the shell as the body less its offset inward. Where a face is so
narrow that its neighbours pass each other as they move in, that offset
exists and has no such face. The doors move the faces that the body has and
keep every edge, so they refuse, and say to use a thinner wall (PR 10982 gave
them those words). A bar 1.2 deep with a chamfer of 1 refuses at a wall of
0.15, as does a bar whose round runs 0.174 along its bottom at 0.2.

By the same reading a block with a 45° chamfer of leg under 0.586 `t`, or a
round of radius under `t`, does not shell closed. Run at `t` = 0.2: legs of
0.03, 0.08 and 0.11 refuse and 0.12 shells; rounds of 0.03 to 0.19 refuse and
0.21 shells. That is most small edge breaks. Opened flat beside such a
chamfer, the block shells.

The end square to the opening asks for it too: a block with a round narrower than the wall
opens to a flat rim and a straight inside, and this stands in its way. A
chamfer at the mouth need not wait, since the hollow that flat makes holds all
that this end needs.

`a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses` is the same fault for
the pieces of one round wall. Found while weighing how a wall ends behind a
small chamfer (the design-fork log, PR 12367).

## Done when

The hollow of such a body is built without the face that was used up, to the
volume of its closed form, for a chamfer, a round and a narrow flat, along a
whole edge and up to a corner.
