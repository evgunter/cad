---
id: a-spline-faces-lever-has-two-spellings
kind: issue
title: A spline face's charge lever (its chart's arm, else PierceLeverUnread) is spelled twice, in vtxfac's pierce and in bound_side::ChartLever, and PierceLever::of still takes a spline
status: open
opened: 2026-12-07
priority: P2
cost: M
---


Found by the review of PR 8693 (`main-red-klein-wall-3-escalates-an-invalid-pierce-margin`).

The rule "a spline face's lever is its chart's certified arm
(`geom_brep::NurbsLaneOf::chart_arm`) as `PierceLever::Within`, else
`BooleanError::PierceLeverUnread`" is written out twice:

- `crates/topo/src/boolean/vtxfac.rs`, `read_vertex_on_face`'s
  `pierced_lever` (a pierced face);
- `crates/topo/src/bound_side.rs` `ChartLever`, read by
  `crates/topo/src/boolean/sectors.rs` `charge_lever` (a vertex pair's
  carried face).

`PierceLever::of` (`sectors.rs`) still accepts a spline and returns
`Everywhere(poison)`, because `geom_brep::min_radius_of_curvature` is
poison there. That is how PR 8579's reader came to charge a spline at a
NaN lever. `vtxfac`'s held-face lever (`held_lever`) is computed that
way too, NaN for a spline, and goes unused only because the spline held
face refuses `HeldPierceUnbuilt` after it.

## Done when

- `PierceLever` itself owns the spline case: no constructor yields a
  poison lever for a spline, and both sites read the rule from it.
