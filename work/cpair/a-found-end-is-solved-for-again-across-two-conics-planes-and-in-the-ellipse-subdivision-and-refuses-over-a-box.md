---
id: a-found-end-is-solved-for-again-across-two-conics-planes-and-in-the-ellipse-subdivision-and-refuses-over-a-box
kind: issue
title: Two conics' shared end is solved for again, across their planes and in the ellipse subdivision, and over a box the solve refuses a sound joint
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-fillets-tangent-joint-is-solved-again-over-a-box-after-the-census-found-it, two-circles-boxed-from-a-tangent-to-a-crossing-read-one-meeting-with-the-ring-undecided]
---

Found by PR 9951's first review, in its class sweep. That PR gives a line
and a conic a reading that their found meeting is all there is; two conics
have none.

## What is wrong

`geom-brep` `curve_pair/pose.rs` solves for the meetings two conics' ends
leave owed where the ends have already found the only one, and over a box
the solve is as wide as the box:

| pair | arm | reads | refuses |
|---|---|---|---|
| two arcs in square planes meeting at a shared end | `transverse` | ± 1e-6 | ± 1e-4 |
| a circle inside an ellipse | `coplanar_ellipses` (the subdivision) | | ± 1e-6 |

The table is the reviewer's; which quantity it boxes is not recorded here.
**Boxing the pair's common position does not show it** (measured on the
PR's lane): arcs of radius 0.5 and 0.3 in square planes, and a circle of
radius 0.2 inside an ellipse of 1 by 0.5, each pair moved along `x` by up to
± 1e-4, read their one shared end in both orders. So the refusal needs the
two to move against each other or a size to be boxed.

A refusal, so nothing is answered wrongly; a sound joint loses its leaf's
certificate.

## Owed

The reading PR 9951 gives a line and a conic, posed for two conics: that
the carriers come within the band of each other in one stretch about the
found end. It may rest only on a list of ends that is whole
(`pose::Known::every`).

**Closes when** both pairs read their shared end over ± 1e-4.
