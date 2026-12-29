---
id: a-face-wrapped-once-round-a-closed-spline-wall-is-refused-at-its-own-cut
kind: issue
title: A face wrapped once round a closed spline wall is refused at its own cut
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

`topo::clearance::embedded` refuses a valid solid whose one wall face goes once
round a closed spline wall and is cut off the seam, `Uncertified { arm:
Departure }`, at the cut: one generator, which the face uses twice. The solid
is `topo::test_support::barrel_solid_wrapped_once` on `barrel(1.0, 0.0)`, cut at
`u = 0.3`, asked of its wall face alone, at `f64` and ε 1e-9, in `u` and in `v`.
Tier 3 passes it. Two reviews of PR 10576 found it.

**Cut on the seam itself it depends on how the rims are stated.** With rims
that are the wall's own iso rows, as a loft's are, the face is the whole patch
and is `Embedded`. With rims stated as general lines of the chart it is refused
as above.

The row that pins it is `a_face_wrapped_once_is_refused_at_its_cut`
(`crates/topo/tests/a_face_across_its_walls_seam_is_embedded.rs`).

## Reading

The face's two ends meet smoothly along the cut. Two faces that meet so are
read apart
(`two-faces-of-one-spline-wall-are-parted-by-no-separator-at-the-line-that-cuts-them`,
closed); one face on both sides of its cut is not, still on main `405b44efc9`.
Why was not traced.

**What would make one, by reading; none was built.** A loft's or a sweep's wall
is the whole patch of its net, so its cut is the net's seam and it is read. A
join of two faces does not cut it elsewhere: `merge_faces` leaves a run on a
net that is not decided open where it would lose its period's cut
(`Doubled::PeriodCut`, `MergeCoplanarError::PeriodClosure`). That leaves an
import whose file cuts the face off its surface's seam, which was not tried.

## Fix

The wall's own chart parts nothing here, but nothing needs parting. Lay the
second cell in the first one's lap. Where the wall is one to one over the hull
of the two, read on the net repeated past the seam, a point they share is one
point of the wall, and so one place of the one face: no crossing.

PR 10690, closed without merging, has such a reader for two faces
(`injective::one_wall`, branch `embedgate/one-spline-wall-in-one-chart`). It
asks besides that each face keep to its side of the cut, which one face does
not need, so this is about a quarter of it.

## Done when

The solid is `Embedded` with every face asked, cut at 0.3 and on the seam,
whichever way its rims are stated; and a wall that crosses itself across the
cut is not.
