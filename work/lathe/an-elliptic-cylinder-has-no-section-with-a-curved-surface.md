---
id: an-elliptic-cylinder-has-no-section-with-a-curved-surface
kind: issue
title: An elliptic cylinder has no section with a curved surface
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`geom_brep::intersect::route` (`crates/geom-brep/src/intersect.rs`) and
`pair_section`'s `arm` (`crates/geom-brep/src/pair_section.rs`) serve an
elliptic cylinder with a plane, and refuse it as not built with every
curved kind. Pulling the pair back through the stretch along the section's
axis makes the wall round, but takes a sphere to a spheroid and a round
cylinder to an elliptic one, so it gains nothing for them. Two walls on
parallel axes meet in rulings, at the roots of a quartic in the section
plane. The others take the certified sweep.

## Done when

A pair of two elliptic cylinders, and one of each with a cylinder, a cone,
a sphere, a torus and a spline, classifies and carries, or a row of its own
says why it does not.
