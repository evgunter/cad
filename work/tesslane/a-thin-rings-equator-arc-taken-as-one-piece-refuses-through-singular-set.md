---
id: a-thin-rings-equator-arc-taken-as-one-piece-refuses-through-singular-set
kind: issue
title: a thin ring's equator arc read as one unminted piece refuses ThroughSingularSet, though it stands the tube's width off the core
status: open
opened: 2026-12-05
priority: P4
cost: M
---

Filed by the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(PR 8033), from its addendum review. P4 because only an unminted net
refuses: no door of the kernel builds one.

## What

A one-span rational arc of a ring torus's inner or outer equator (major
radius 2), read as a projected image on that torus's chart and asked over
its whole span (`Pcurve::speed_bound`):

| minor radius | minted through `chart_pcurve` (10° to 179°) | the same net as one hand-built piece |
|---|---|---|
| 1e-2 | answers at every angle (16 to 302 pieces) | inner: answers to 60°, refuses from 90°; outer: refuses at 179° only |
| 1e-3 | answers (174 to 2,871 pieces) | inner: refuses at every angle; outer: answers at 10°, refuses from 30° |
| 1e-4 | answers (1,967 to 28,430 pieces) | refuses at every angle |
| 1e-5 | answers (16,384 to 301,829 pieces) | refuses at every angle |
| 1e-6 | answers at 10° and 30° (172,854 and 601,651 pieces); the mint itself refuses from 60° | refuses |
| 1e-7 | the mint refuses at every angle | |

Where the minted image answers, its azimuth bound is 1.00 of the sampled
speed.

The refusal is `NoSpeedBound::ThroughSingularSet` (`UnsupportedCurve` at
the mesh on a torus). It is false of the curve, which stands the tube's
width off the core circle and nowhere near the axis: the arc lies in the
core circle's plane, so a part's meridian box holds the core point until
the part is short against the tube's width, and
`speed::part_stretches` runs out of its budget of restrictions
(`PART_RESTRICTIONS`) first. The mint's pieces are short enough, which is
what `net_stretches` cuts at them for
(`speed_net_rows::a_thin_rings_equator_arc_reads_on_the_images_own_pieces`).

Two costs seen and not chased: the mint cuts such an arc into hundreds of
thousands of pieces at a minor radius of 1e-5 and under, and a bound over
that many pieces took most of a minute.

## What a fix owes

A lever for the core circle that does not need the part short against
the tube (the distance of the part's hull from the core circle's plane
and cylinder is not it: both are zero here), or a refusal that names what
happened (the budget, not the singular set).

