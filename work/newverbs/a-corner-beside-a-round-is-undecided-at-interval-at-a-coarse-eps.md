---
id: a-corner-beside-a-round-is-undecided-at-interval-at-a-coarse-eps
kind: issue
title: At Interval, a drafted wall beside a round is undecided at 1e-6 though it drafts at 1e-9
status: open
opened: 2026-12-27
priority: P3
cost: E
---


A block with one upright edge rounded by a little less or more than a
quarter, its two walls beside the round drafted by 2°, drafts at `Interval`
at ε = 1e-9. At 1e-6 it refuses as `DraftError::Undecided`, on whether the
wall crosses the round: the corner's places by two edges are read apart by
up to 2e-5
(`draft_curved_neighbours::a_round_met_at_a_shallow_angle_keeps_its_turn_at_interval`,
`crates/sweep/tests/`). Rounds of 0.8 to 1.05 of a quarter all do.

The cause is in `analytic_root` (`crates/topo/src/offset_derive.rs`). Its
Newton widens an enclosure at every step, and the closed form of the same
root is asked only where the wide one does not read as on the surface. At a
coarse ε the wide one does, and is kept. Meeting the two readings
(`Real::meet_readings`) would keep the narrower one at every ε and change
nothing at `f64`. An offset takes the same step.

At the least ε, 1.37e-12, it is undecided as well, by a tenth of the band,
with the closed form asked: that is the scalar's own rounding.

It is P3 since a document drafts at `f64`. Done when 1e-6 decides these.
