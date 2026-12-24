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

The face's two ends meet smoothly along the cut, where no plane parts them. It
is the case of
`two-faces-of-one-spline-wall-are-parted-by-no-separator-at-the-line-that-cuts-them`
with one face on both sides.

## Fix

The wall's own chart parts nothing here, but nothing needs parting. Lay the
second cell in the first one's lap. Where the wall is one to one over the hull
of the two, a point they share is one point of the wall, and so one place of
the one face: no crossing. `injective::one_wall` (PR 10690) reads two faces so,
and asks of them besides that each keep to its side of the cut.

## Done when

The solid is `Embedded` with every face asked, cut at 0.3 and on the seam,
whichever way its rims are stated; and a wall that crosses itself across the
cut is not.
