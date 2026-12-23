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

**What is boxed is one arc's radius, the shared end held**, its centre
moving with the radius (measured at ε 1e-9, `Sym<Interval>`, by PR 9951's
second review):

| pair | boxed | reads | refuses |
|---|---|---|---|
| arcs of 0.5 and 0.3 in square planes | either radius | ± 1e-6 | from ± 1e-5, in the order that gives the boxed arc first (`curve_pair_pose_basin`); the other order reads to ± 1e-3 |
| a circle of 0.2 inside an ellipse of 1 by 0.5 | the circle's radius | ± 1e-6 | from ± 1e-5, in both orders (`curve_pair_coplanar_sub_side`) |

The ellipse pair reads to ± 1e-3 with either of the ellipse's semi-axes
boxed, or with the two moved together.

A refusal, so nothing is answered wrongly; a sound joint loses its leaf's
certificate.

## Owed

The reading PR 9951 gives a line and a conic, posed for two conics: that
the carriers come within the band of each other in one stretch about the
found end. It may rest only on a list of ends that is whole
(`pose::Known::every`).

**Closes when** both pairs read their shared end over ± 1e-4.
