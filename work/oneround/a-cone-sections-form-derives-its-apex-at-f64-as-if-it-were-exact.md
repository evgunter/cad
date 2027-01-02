---
id: a-cone-sections-form-derives-its-apex-at-f64-as-if-it-were-exact
kind: issue
title: a cone section's form takes the apex of a cone held at a circle as derived at f64, and misses its bound there
status: closed
opened: 2026-12-30
closed: 2027-01-02
priority: P1
---


**The form of a circle or an ellipse against a cone (`implicit::conic_cone_form`) stands about the apex, and takes it as an exact point.** On a cone held at a circle the apex is derived, `held − â·r/k`, and at `f64` that carries a rounding of `r/k` that the form's bound does not hold. Two callers hand it that apex: `implicit::conic_form_sup` and `curve_face::conic_quadric::cone_form`'s. At `Interval` the derived apex is an enclosure, and the bound stands.

**Measured** in the review of PR 12332, against the exact form of the held numbers: held at a circle, about 110 of 180 drawn sections leave the bound, on needles, on wide cones and between. Held at the apex, none of the same draws does. No mint holds a cone at a circle yet, so no shipped body meets it.

**It comes before the step that mints circles.** The pattern is the projected image's: the form written about the held point, a stored number, with the held radius in the axial part (`canonical_form::cone_axial`). It is of family C in `work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md`.

## Done when

A row draws sections of cones held at circles and at their apexes, and at `f64` the form is within its bound of the exact one for each.

## Closed 2027-01-02 (`oneround/cone-sections-about-the-held-point`)

`conic_cone_form` is written about the held point and asks for no apex: `Q = cos²α·ρ² − a²`, `a` the axial part. `conic_cone_residual`, `conic_form_sup` and the conic door read the cone as it is held. The length that the form is divided by is a bound on `ρ cos α + |a|` and no longer the reach from the apex, so the floor of a level circle is `1/√2` on every cone, where on a slender one it was the slope.

Rows: `pcurve_cache::circle_lane_rows::a_cone_sections_form_stays_within_its_bound` and `ellipse_lane_rows::an_ellipses_form_stays_within_its_bound_on_every_chart` draw each cone at its apex and at a circle. `a_conics_form_stands_between_its_floor_and_the_residual` holds the two bounds on the residual.
