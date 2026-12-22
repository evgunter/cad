---
id: a-wall-crossing-its-partner-on-one-side-is-silent-about-another-side-in-band
kind: issue
title: a NURBS wall that meets its partner elsewhere says nothing of a side or corner that comes within the escalation band of it: the section reaches or lists its other components
status: open
priority: P2
cost: M
opened: 2026-12-22
---

Found while closing
`a-walls-side-or-corner-approach-in-band-that-the-sweep-reads-regular-answers-the-certified-empty`,
whose fix reads the wall's sides only where the section would be the
certified empty.

## What happens

The flat wall `z = 0` over the unit square against the sphere centred at
`(0.4, 0.4, 0.3)`, its radius the distance to the wall's corner `(0, 0)`
plus a gap. The corner lies inside the sphere by about the gap, and the
sphere crosses the wall's `x = 0` and `y = 0` sides further along. At
ε 1e-9, with the gap at 0.05, 0.5, 0.95 and 1.5 of the band's escalation,
the pose answers alike: `Reaching`, the wall's `U`-low and `V`-low sides.
Nothing says that the corner is within the band of the sphere at the
first three (a probe, not committed).

The same holds of any answer that is not the empty: an interior loop or a
touch listed beside a side in band.

## Why

`never_empty_in_band` (`crates/geom-brep/src/pair_section/spline_implicit.rs`)
lets any answer but the empty stand, and the sides are not asked
(`side_in_band`) where the boundary pass found an end. The pass itself
reads such a corner as `CornerClass::Empty` and reports nothing
(`crates/geom-brep/src/ssi/boundary.rs`). A critical point in band inside
the rectangle escalates whatever else the section holds
(`Declined::InBand`), so a side's approach is read more loosely than an
interior one.

It is not known whether a boolean ever reads this wrongly: the corner is a
vertex of an untrimmed face, whose own reading against the partner may
escalate first.

## Next

Measure a boolean on the pose above. If it answers wrongly, tell a side's
approach (`φ` growing inward from a stretch in band that holds no root)
from the points in band beside a crossing, and escalate on the first. A
trimmed face may not use the side at all, so weigh the refusals it adds.
