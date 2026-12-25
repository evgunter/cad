---
id: a-descent-along-one-bound-answers-for-a-whole-sheet
kind: issue
title: A Leaves verdict read along one bound answers for a whole half-plane sheet only where the two faces' parting is one-signed off the line
status: closed
opened: 2026-11-02
closed: 2026-12-24
priority: P3
cost: M
---


Filed by the designers weighing `the-line-cone-reads-a-flanks-side-beside-the-one-bound-side-reading` (2026-11-02). A descent along one bound decides that bound's side of a sheet; the line cone reads it as the whole sheet's side. That holds where the faces' mixed second-order term along the line vanishes: true for plane, cylinder and cone, the only analytic surfaces here that hold a line (the line is a principal direction), and a NURBS face reads `Unresolved` → `On`. Owed: a check that trips (refuses) rather than misreads when a future ruled kind breaks the premise.

Moved from ONEREAD to HONEONE on 2026-11-20, by `git mv`, when ONEREAD merged into HONEONE: ONEREAD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEONE carries.

## Closed (2026-12-24, tracker clean-up): not wanted

The row says that the reading is right on every surface kind the kernel has: the premise holds on a plane, a cylinder and a cone, and a NURBS face is not read this way. It asks for a check against a future ruled kind that nobody plans. Whoever adds such a kind has to give it an arm in this reader anyway.
