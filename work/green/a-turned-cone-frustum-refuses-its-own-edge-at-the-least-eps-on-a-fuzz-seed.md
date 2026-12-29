---
id: a-turned-cone-frustum-refuses-its-own-edge-at-the-least-eps-on-a-fuzz-seed
kind: issue
title: A least-draft fuzz row's seed turns a straight-sided outline into a body that refuses its own edge at the least eps
status: open
opened: 2026-12-27
---

`crates/sweep/tests/faces_have_a_least_draft.rs`'s
`a_cones_steepest_lines_fall_behind_as_far_as_is_said` draws a new seed on every
run and turns straight-sided outlines with `sweep::revolve`. At ε = 1.37e-12 the
seed `0x9290492a0ba70473` draws one whose revolve is refused, at the `unwrap` of
`turned` (`faces_have_a_least_draft.rs:73`):

`Op { source: DescriptionUncertified { edge: Keyed(EdgeKey(2v1)), error: Escalated { check: ChartResidual, sample: 2, … margin: 1.5736e-12, band: { zero: 1.37e-12, escalate: 1.37e-11 }, predicate: "geom_brep::EnvelopeRead::MapResidual" } } }`

So an edge that the revolve makes reads 1.15ε off its own chart, inside the
band. Main refuses it too, at `63687fde493`. To see it:

`CAD_TOLERANCE_EPS=1.37e-12 CAD_FUZZ_SEED=0x9290492a0ba70473 cargo nextest run -p sweep --tests --profile ci --ignore-default-filter -E 'test(a_cones_steepest_lines_fall_behind)'`

**What is open** is whether the revolve should have made the edge closer to its
chart, or the row should draw only outlines that build at the run's ε. Which
residual it is, and whether the drawn size alone explains it, is not looked
into.
