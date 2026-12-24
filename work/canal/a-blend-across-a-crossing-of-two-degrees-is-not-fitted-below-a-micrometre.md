---
id: a-blend-across-a-crossing-of-two-degrees-is-not-fitted-below-a-micrometre
kind: issue
title: A blend across cylinders that cross at 2 degrees is not fitted at a fine tolerance
status: open
priority: P3
cost: E
opened: 2026-12-24
---


Two cylinders of radius 10 mm and 4 mm, with a 0.5 mm fillet or chamfer,
fit at every crossing angle from 60 down to 5 degrees, at 1e-6 m and
1e-9 m. At 2 degrees and below some refuse: a fillet at 1e-9, and a
chamfer at both, after a second or more and with an error that states
the limit reached and the best bound.

What happens there: the spine's tip bends in a circle no larger than the
band is wide. The certificate finds a spine point from the point halfway
between the two rows (`Band::spine_of_feet` in
`crates/geom-brep/src/blend_fit/spine.rs`), and that point then stands at
the centre of the bend, where the plane square to the spine through it is
not one plane. The solve finds nothing at one station
(`Unread::NoSpine`), and halving beside that station moves the failure
along with it until the work limit.

To answer: another third equation for the solve where the two feet stand
so, for example a contact's own normal line instead of the plane through
the middle.
