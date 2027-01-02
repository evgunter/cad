---
id: a-loft-whose-sections-part-only-in-their-tangents-loses-the-hinges-wall
kind: issue
title: At a dual, what a loft's sections hold in common has no slope where they part, nor on a skew hinge whose sections move as one
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by SPLINEWALL while making a collapsed side readable at a dual
(`splinewall/a-spline-walls-collapsed-side-is-not-read-at-a-dual`), which
is what lets such a loft finish there.

## The finding

A corner that two sections of a loft both hold is one vertex, and a side
that both hold is one edge with no wall (`crates/sweep/src/loft.rs`,
`assemble`). That is decided on the values, as every verdict is. Where the
two sections carry it at different tangents it is one cell at this
parameter and two beside it, and a body has one place for two motions.

The cell is laid resting on the gaps between the copies
(`Decide::slope_resting_on`), so its slope is unknown along a parameter that
parts them, and a measurement that reads it answers `TangentDegraded`. With
the first section's motion in the cell instead, a `Gap` to a rim at such a
corner or on such a side answered 0.0 where the slope is 0.359 and 0.479
(`a_lofts_shared_corner_has_no_slope_where_its_sections_part`). The walls
are skinned from every section's own copy and keep their slopes.

Two parts stay open.

**A good slope is lost where the sections move as one on a skew line.** The
mark asks that the gap's slope be exactly zero. Each section's placement
rounds the one motion its own way, so the copies' slopes agree only to
rounding. Measured on a 2 × 1.5 rectangle and itself turned 0.5 about its
first side, which lies at 0.3 rad, both widening by one parameter: the
hinge's far end moves by (1.911, 0.591, 0) in both, the copies part by
(2.2e-16, 0, −5.6e-17), and the vertex has no slope
(`a_skew_hinge_has_the_right_slope_or_none`). So it is at π/4 and 1.1 rad,
for the side sliding along itself and the whole outline scaling. On an axis
of the frame every gap is zero to the bit and the slopes stay. Through three
sections at v-degree 2 the middle section's v-parameter is lost the same
way (`skin::chord_length_parameters`), and every wall's slope with it.

**A hinge that the sections do part has a volume whose slope is not given.**
The side is two curves beside this parameter, with a wall between them whose
area opens at first order, and the body has no face to hold that motion.
Measured at ε 1e-9: `sweep::test_support::PINNED_SQUARE` under itself turned
0.5 about its side `x = −1`, one section sliding along its own `x`. The
family's volume has slope 0.9589 whichever section slides, and the walls and
caps that the body has carry 0.7990 of it.

`a-revolved-cylinders-sensitivity-reads-one-end-of-its-leg` is the same
class: one description kept for two that agree only in value.

## What would settle it

For the first, a gap whose slope is zero to rounding read as still, with a
bound that the placements' own rounding gives: a wider test is a choice to
make once, where `slope_resting_on` is defined, since a slope that is small
and real has to stay unknown. For the second, a reader of a volume's slope
that adds the missing wall's part.
