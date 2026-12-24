---
id: the-tube-bounds-read-a-planes-stand-off-from-its-stated-origin
kind: issue
title: The section's tube bounds enclose a plane's stand-off from its stated origin, widened by a far statement
status: closed
opened: 2026-12-11
closed: 2026-12-24
priority: P3
cost: E
---



Filed by `oneround/apex-gap`, from its sweep for a plane's stand-off
spelled `(x − q)·n` by hand under `crates/geom-brep/src/intersect/`.

`geom_brep::intersect::section_bounds` (`Quadric::value`'s plane arm,
`(y − origin)·normal`; `crossing_sine`'s plane×cylinder, plane×sphere
and plane×cone `delta = (centre − origin)·normal`; the cone clearance's
`normal_part.dot(y − origin)`) encloses each stand-off at `Interval`
from the plane's stated origin. That is sound, so no verdict is wrong,
but a plane stated far along itself widens each enclosure by about
`u·|y − origin|` per term, about `10⁻¹³ m` from 1 km, which the tube's
sine and clearance bounds then carry. Near a pose where those bounds
are small, a far statement could leave limb 3 owed where the plane
stated near retires it. `Real::difference_dot` at `Interval` encloses
the exact stand-off of stated points (`geom::plane_offset`), with no
widening from the statement.

Not measured: whether any certified tube is lost to it today. Settles
with a row stating a plane far along itself against a near-stated one
at a pose whose bound is close to its floor, and the stand-offs read
through `geom::plane_offset`.

## Closed (2026-12-24, tracker clean-up): merged into `the-ruled-pivot-lever-reads-a-planes-stand-off-from-its-stated-origin`

It is the same fix in the same crate: read the stand-off through `geom::plane_offset`. The enclosure's sites are carried there.
