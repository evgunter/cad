---
id: a-curve-pair-of-a-thin-ellipse-takes-gigabytes-at-1e-12
kind: issue
title: meet can use gigabytes, or not finish in 50 s, on one pair with a thin ellipse at a band of 1e-12
status: open
opened: 2026-12-24
priority: P2
---

Found in the review of PR 10340, on that PR's head and on its merge base
alike, so the PR did not bring it.

## What

`geom_brep::meet` on one pair of curves, at a band of `10⁻¹²` /
`10⁻¹¹`, died under a memory limit of 2.5 GB or was still running after
50 s. It did so on two of 1,400 drawn pairs. The other 1,398 answered.
The memory was not measured past the limit, and which reader spends it
was not looked for.

- **Two ellipses.** Semi-axes 1 m and 5.2 mm over a whole turn, against
  1298.3 m and 0.347 m over `±0.00628` rad about the end of its long
  axis. Their planes are `3·10⁻⁷` rad apart, up to the axes' sign.
- **A circle and an ellipse.** Radius 117,618 m over
  `(-7.92, -2.65)`, against semi-axes 4.40 m and 4.8 mm over
  `6.6·10⁻⁸` rad beside the end of its long axis, their planes 0.34 rad
  apart.

## Its seeds

`case(5, 505, band)` and `case(5, 950, band)` in
`crates/geom-brep/src/curve_pair/review_k7_probe.rs` on the branch
`ovoid/review-spans-apart-k7` (commit `cc3974a8d0`), which print the two
pairs in full; `review/spans-apart-k7/run.sh` there sets the limits.

## Done when

Both pairs answer or refuse within a stated cost, and a row holds it.
