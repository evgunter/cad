---
id: a-flat-spline-wall-smaller-than-its-face-is-read-as-the-whole-plane
kind: issue
title: A flat spline wall that its face's edges leave is read as the whole plane, and the file is not told so
status: open
opened: 2027-01-02
priority: P3
cost: M
---

Found by the review of PR 12479 (its finding 5), and so on main before it.

A flat spline wall is read as a plane, which has no ends. A face whose edges leave
the spline's own patch is then read as a face of that plane, though the file states
no surface where they run. Nothing in the import says so.

**The input.** A rod of radius 0.4 m cut by a plane that leans on its side at 0.3 rad,
written with the cut's face on a flat bilinear spline patch centred on the cut. Each
half of the patch is a stated share of the cut's extent: at 1.3 it covers the face,
and at 0.5 the face is twice as wide as the patch. `slant7.py` in
`review/PR-12479/` (branch `importgate/review-holes-in-spline-walls`) writes it, as
`far-u6-l0.3-a0-x500000`, with u = 1e-6.

**What comes of it.** At ε 1e-9 both files import, with the same counts and the same
volume, 1.0399656947 m³, which is the rod's. So the body is the one that the edges
state, and I know of no file where it is another. It is P3 for that: the file
contradicts itself, and a reader of it is not told.

## Done when

Such a file refuses, or is read with the finding reported, naming the face and how
far its edges run past the patch.
