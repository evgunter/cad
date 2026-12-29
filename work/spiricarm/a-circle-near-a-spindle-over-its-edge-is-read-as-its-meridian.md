---
id: a-circle-near-a-spindle-over-its-edge-is-read-as-its-meridian
kind: issue
title: A circle within the band of a spindle sheet over its edge alone may take the closed form of the sheet's own meridian
status: open
opened: 2026-12-29
priority: P2
cost: M
---


On every other chart a conic is read over its whole turn before a closed form is taken
of it, so one that is on the chart over its edge alone takes the general lane or refuses
(`crates/geom-brep/src/pcurve_cache.rs`, `incidence::own_curve`). A spindle sheet's
meridian circle leaves the sheet past its apexes, so there the turn cannot be asked, and
`incidence::incident_read` samples the edge's span and calls the circle the sheet's own.

Over a short edge a circle of another radius that touches the sheet is within `ε` of it
too. What stops it is the class gates after the read, which measure the circle's centre
and radius, and the row's certificate. By reading; no pose was tried.

## Owed

The turn asked of the whole torus that the sheet is part of, which holds the meridian
circle all round; or a row showing that the gates refuse each such circle.
