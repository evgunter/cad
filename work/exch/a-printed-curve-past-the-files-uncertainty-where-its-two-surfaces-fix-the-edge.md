---
id: a-printed-curve-past-the-files-uncertainty-where-its-two-surfaces-fix-the-edge
kind: issue
title: A printed curve past the file's uncertainty, where its two surfaces fix the edge, refuses a file whose solid is not in doubt
status: open
opened: 2026-12-24
priority: P2
cost: M
design: true
---

**The question**: an edge between two surfaces that cross is fixed by them,
and the import builds it there. The printed curve is then only evidence of
which component of the section is meant. Where it stands off that component
by more than the file's uncertainty, should the import refuse, as it does, or
build the edge and say on the ledger how far the printed curve stood off?

`[import]` (D7) says refuse: an edge is adopted having verified that the
file's curve lies within ε_in of it, and data that no description satisfies
within ε_in refuses. Changing that is a ratification.

## Who stands there

- **`odri/motor_antigravity_4004_custom_shaft.step`** (SolidWorks 2017), the
  one file of the committed corpus. It declares 1e-8 m. Its eight hole edges,
  a 0.1 mm hole through a 2 mm wall printed as cubics of three spans, stand
  1.07e-7 to 1.58e-7 m off the small cylinder a quarter of the way along, and
  1e-14 m or less at both ends and the middle. Measured on the file's digits apart
  from our reader. It imported while an edge with no closed form was read at
  those three points, and has been refused since PR 10536. Its refusal names
  the ε_in that reads it, 2e-7 m, and from 2.3e-7 m on another reading
  refuses it (`an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands`).
- The foot structure of the same project, not committed: 8.2e-8 m off where
  the file declares 1e-8 m
  (`step-import-refuses-a-ring-the-kernel-measures`), refused before that PR too.
- The `frame.step` that the unit
  `the-printed-on-built-certificate-has-no-arm-for-a-built-spline` was opened
  on, only where ε_in is forced to 1e-6 m: 2.1e-5 m off.

So a CAD system in wide use writes section curves fitted more loosely than the
uncertainty that it declares.

## What an answer has to say

- What tells such an edge from one whose surfaces are not the ones meant: the
  section has several components, and the distance is what chooses. Clear of
  every other component by much more than it is off this one is a candidate.
- What bounds the move, if not ε_in, and that the ledger carries it.
- What becomes of a vertex, which is printed within the uncertainty here.
