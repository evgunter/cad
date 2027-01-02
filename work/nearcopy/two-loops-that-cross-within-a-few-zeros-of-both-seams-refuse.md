---
id: two-loops-that-cross-within-a-few-zeros-of-both-seams-refuse
kind: issue
title: Two smooth loops that cross within 25 zeros of both their seams refuse at a coarse band
status: open
opened: 2026-12-27
priority: P2
cost: E
refs: [two-crossings-of-a-near-tangent-beside-a-smooth-seam-refuse, an-endless-splines-seam-that-is-a-corner-is-no-legs-end]
---

Left by PR 11931, whose review counted such losses (its M2).

## What is so

Two smooth closed cubics, each opened to a clamped spline at one point, or within 25 zeros of it, and read with no ends. They
cross there and once more. At ε 1e-6, **7 of 3,000 drawn pairs** (both orders) refuse in `meet`, with both crossings found; main
answered them, for 4 of the 7 with a place off the loop. All 7 lean by less than 0.25 rad. None is lost at 1e-9 (3,000 pairs),
nor of a loop against a line, a circle's arc or an ellipse's at either ε (3,000 pairs each). Before PR 11931 1,930 more of the
same 6,000 readings refused.

**Why**, read off three of them. The refusal is the pieces' beside the two seams, on `MeetRead::PairGap` or `MeetRead::Window`.
The polish held to the pieces' own legs ends at both seams, in the band's gap. The one across the seams is the crossing, and is
not taken:

- In two of the three it is polished to nowhere near. It starts at the first polish's place, a turn on, and that place was
  found on the last knot span's polynomial, at the speed there. Where the speeds on the two sides of the seam differ much,
  the same length of parameter is another length of the loop.
- In the third it is at the crossing, and the way to the pieces is not shown to be one stretch: `walk::parts` reads 10.06
  zeros where it needs less than 9, over pieces of the last size.

A loop whose speeds are a hundred to one refuses against a line in the same way, 10 to 25 zeros to one side of its seam.

## The cure to try

Start the polish across at the knot that the first one ran over, from its far side, and not at the place where it ended. That
is the first cause alone. The draws replay on `review/endless-seam` (087c11a178): `RV_MODE=2 RV_SMOOTH=1 RV_Z=1e-6`, ids
240000044, 240000460, 240000624, 240001106, 240001114, 240001813, 240002645.

**Closes when** the seven answer, with one as a row.
