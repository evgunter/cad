---
id: a-cone-sections-form-derives-its-apex-at-f64-as-if-it-were-exact
kind: issue
title: a cone section's form takes the apex of a cone held at a circle as derived at f64, and misses its bound there
status: dispatched
opened: 2026-12-30
priority: P1
branch: oneround/cone-sections-about-the-held-point
---


**The form of a circle or an ellipse against a cone (`implicit::conic_cone_form`) stands about the apex, and takes it as an exact point.** On a cone held at a circle the apex is derived, `held − â·r/k`, and at `f64` that carries a rounding of `r/k` that the form's bound does not hold. Two callers hand it that apex: `implicit::conic_form_sup` and `curve_face::conic_quadric::cone_form`'s. At `Interval` the derived apex is an enclosure, and the bound stands.

**Measured** in the review of PR 12332, against the exact form of the held numbers: held at a circle, about 110 of 180 drawn sections leave the bound, on needles, on wide cones and between. Held at the apex, none of the same draws does. No mint holds a cone at a circle yet, so no shipped body meets it.

**It comes before the step that mints circles.** The pattern is the projected image's: the form written about the held point, a stored number, with the held radius in the axial part (`canonical_form::cone_axial`). It is of family C in `work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md`.

## Done when

A row draws sections of cones held at circles and at their apexes, and at `f64` the form is within its bound of the exact one for each.
