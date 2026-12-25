---
id: two-ellipses-half-an-eps-deep-in-each-other-read-past-the-zero
kind: issue
title: An ellipse and a conic that reach half an eps into each other are refused as in the band, since the bound on their stretch is loose by twice and more
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by ATREST's `atrest/corner-in-a-touchs-arc` lane (PR 10814), in a survey
of corners at and beside touches.

Two coplanar conics, one of them an ellipse, reach `0.5ε` to `0.85ε` into each
other. That is in the zero, so they touch. `curve_pair::meet` refuses instead,
on `EdgePairPose::CoplanarSubTouch`: a pair `0.85ε` deep reads `1.7ε`. Two
circles in the same pose read as a touch.

**Where.** `certified_subdivision_touching`
(`crates/geom-brep/src/half_angle.rs`) bounds the residual on the stretch by
`fall / f_per_metre`, and `coplanar_ellipses`
(`crates/geom-brep/src/curve_pair/pose.rs`) passes `f_per_metre = 1/L`, `L` the
second's larger semi-axis, since a point's distance from it is at most `L·|F|`.
Near the curve that is twice what it need be. A point at the level `F` lies on
the conic scaled by `√(1 + F)`, so it is at most `L·|F|/(1 + √(1 + F))` from it,
which goes to `L·|F|/2`. Away from the end of the larger axis it is looser yet,
by up to the ratio of `L` to `1/|∇F|`.

**What it costs.** A refusal, never a wrong answer. Of 202 poses whose corner
that survey left unread at ε 1e-9, this was the only reading that refused in
53, and one among several in 20. Corners between an ellipse and a conic were
unread in one pose of eight, and between two circles or a circle and a line in
one of thirty.

**A fix** is the bound above, read at the stretch's own fall, or the gradient at
the touch in place of `1/L`, with what it moves over the stretch charged.

**Closes when** an ellipse reads a touch with a circle and with an ellipse
`0.5ε` and `0.85ε` deep, at either's end and between, as two circles do.
