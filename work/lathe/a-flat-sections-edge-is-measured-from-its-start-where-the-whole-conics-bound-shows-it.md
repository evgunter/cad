---
id: a-flat-sections-edge-is-measured-from-its-start-where-the-whole-conics-bound-shows-it
kind: issue
title: A flat elliptic section's edge is measured from its own start where the bound that shows it is the whole conic's
status: open
opened: 2026-12-28
priority: P3
cost: M
---


Found by the delta review of PR 11968. `section_arc`
(`crates/geom-brep/src/pcurve_cache.rs`) shows that a conic edge follows the
wall's section by the lesser of two bounds. The one from the edge's start is of
the section that `props::elliptic` measures, turned from that start. The one over
the whole conic (`conic_miss`) is of the section turned as the conic is.

Where only the second holds, the measured section can stand off the edge along
the wall by more than the band: on a flat section, the wall's point on the ray
from the axis through the start is several times farther off than the wall is.
Worst seen: 26 ε, on semi-axes 2 and 0.056 with a level step off, over a whole
turn, the edge itself within 1 ε of the wall. On the same draws the areas miss by
147 ε at worst, and by 197 ε as the edge was read before that function; on steep
sections by 2,130 ε, and 5,650 ε before.

Turning the start to the conic's own phase where that bound is the lesser was not
built. At an enclosure the two bounds are not told apart, so the start would be
the hull of both, and the conic's phase is as wide as the rounding of a section
kilometres long, which the start's own point is not.

## Done when

The section measured is within the band of the edge wherever `section_arc`
answers, or the row says what stops it, with a row on a flat section.
