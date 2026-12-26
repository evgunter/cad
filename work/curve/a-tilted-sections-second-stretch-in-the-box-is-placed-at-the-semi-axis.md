---
id: a-tilted-sections-second-stretch-in-the-box-is-placed-at-the-semi-axis
kind: issue
title: A plane nearly along a cylinder's axis cuts it in two stretches of one ellipse, and the one without the anchor has its parameter only to the semi-axis's rounding
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Found by `curve/four-mints`, holding two equal cylinders' bisector ellipses on
their arcs.

A plane nearly along a cylinder's axis cuts the wall, inside the box, in two
stretches, one on each side of the axis: two near-rulings that join only at the
ellipse's far vertices. The section is one carrier with one anchor, at the
anomaly `θ₀` level with the reach's pivot (`TiltedSection::level_with`,
`crates/geom-brep/src/intersect/tilted_section.rs`; `sin θ₀ ≥ 0` picks the
side). The other stretch lies about `−2θ₀` away in the parameter. There a
point's offset along the major axis is `−a·cos θ₀·2 sin²(t/2) − a·sin θ₀·sin t`,
two terms as long as the semi-axis that cancel, and the parameter itself has
an ulp of about `u·|θ₀|`. So a point of that stretch stands on both surfaces to
its own rounding, since the error runs along the curve, and its place along the
curve is known only to about `u·a`.

It is the same for a plane's section of a cylinder and for the bisector
ellipses, and it is no worse than a centre-held ellipse, which has it on both
stretches.

**What it costs.** Two equal rods whose axes close at 1e-6 rad and less refuse
their Booleans even with the run's rounding reach handed to the foot readers
(an experiment recorded in
`work/scalar/the-run-s-rounding-reach-reaches-the-band-only-foot-readers.md`):
the gap of a rim's pierce off the ellipse reads `[0, 1.8e-9]` at ε 1e-9, at a
semi-axis of 2e6. That the pierce is on this stretch is by reading, not
isolated.

**Done when** each stretch the box holds is read from a point of its own: a
carrier for each, or a section that hands its reader the carrier anchored at
the stretch it asks about.
