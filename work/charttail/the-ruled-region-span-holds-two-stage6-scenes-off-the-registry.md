---
id: the-ruled-region-span-holds-two-stage6-scenes-off-the-registry
kind: issue
title: shaft_and_bearing and boss_tangent_by_value join the corpus registry once the ruled-region span certifies at Interval
status: open
opened: 2026-10-29
priority: P2
cost: E
refs: [6023, main-red-the-meeting-axes-pose-refuses-on-a-ruled-region-span-since-5664]
---

Two of INTENT stage 6's corpus scenes stand beside the registry
(`corpus::stage6_beside_the_registry`), which requires every lane green,
because their unions are green at `f64` and escalate at `Interval` on
`bool_ruled_region_span`, with an enclosure about a whole turn wide
(`[−0.785…, 2.356…]`):

- `crates/editor-core/tests/corpus/shaft_and_bearing.rs`: a shaft pressed
  through a revolved ring's bore and a revolved collar, the shaft's wall
  one cylinder with both bores.
- `crates/editor-core/tests/corpus/boss_tangent_by_value.rs`: a box whose
  wall is tangent to an extruded cylinder.

`coincidence_door::escalates_at_interval` pins the predicate, from
`two_copies_on_one_axis_glue_their_walls_unproven` and
`a_boss_typed_tangent_to_a_cylinder_glues_one_unproven_tangency`. The
likely shared cause is the open CHARTTAIL row
`main-red-the-meeting-axes-pose-refuses-on-a-ruled-region-span-since-5664`
(the same predicate, a whole-turn enclosure at `Interval`, since PR 5664
added `ruled_region.rs`); not measured here.

**Done when** both unions evaluate at `Interval`, the two pins flip, and
the two scenes move into `corpus::documents()`.


## Evidence (ONECOPY `onecopy/angle-reads`, 2026-11-03)

Measured, not argued: on that branch `shaft_and_bearing`,
`shaft_and_bearing::one_radius` and `boss_tangent_by_value` (and
`shaft_and_bearing::with_a_ball`) evaluate at `Interval` at the default ε.
The cause was the arc parameter `ruled_region` reads
(`Conic::param_in`), placed on the span's branch by
`floor((mid − t)/τ + ½)`, a whole turn wide where `t`'s enclosure sits at
the middle's antipode; it now reads through `Period::near`, which decides
the half-period mark and stays as narrow as `t`. The pins in
`coincidence_door` were flipped to `certifies_at_interval` there. What is
left of this row is moving the scenes into `corpus::documents()`, which
needs every lane green.

## Vetted (2026-12-09)

Still open, on `origin/main` at f1ad5e4675. The pins flipped:
`crates/editor-core/tests/coincidence_door.rs` calls
`certifies_at_interval` on `shaft_and_bearing`, its `one_radius` and
`boss_tangent_by_value`. But `certifies_at_interval` admits an
escalation off the default ε ("at `1e-12` a crossing's chart residual"),
so the scenes are not green at every lane and every ε, and the
registry's bar (`corpus::documents`) is not met. Moving them waits on
that escalation.

Two notes for whoever picks this up:
- `crates/editor-core/tests/corpus/mod.rs`'s doc on
  `stage6_beside_the_registry` still says these unions "escalate at
  `Interval`", which is stale at the default ε.
- That doc keeps `with_a_ball` and `rounded_mouth` beside the registry
  "by choice" although they meet the bar: `coincidence_door.rs` pins
  them at every ε, and membership would spend the whole registry battery
  on every PR that selects editor-core. The same reasoning may apply to
  these three once they meet the bar, in which case this row closes
  rather than moves them.
