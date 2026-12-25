---
id: a-ball-on-a-cone-unites-and-refuses-every-other-operation
kind: issue
title: A ball standing on a cone's rim unites, and refuses ∖ and ∩ as FallbackExtentUnsupported
status: open
opened: 2026-12-25
priority: P2
cost: E
---

**Measured** at ε 1e-9: a cone and a zone of a ball that leaves its rim along it, the ball's
centre on the cone's axis (`a_ball_on_a_cone_meets_it_at_the_rim_alone`,
`crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs`). The union builds in both
orders. Both differences and both intersections refuse `FallbackExtentUnsupported`: *a curved
face and a face of the other solid have tangent or near-tangent carriers and no crossing layer
saw an event*. All 28 poses of the probe `one_circle cone 0 140` that unite do so
(`probes/review-one-circle/one_circle.rs` on `review/one-circle`, a82762f9f8). A rod with a ball
on its cap builds all six.

The junction already holds that the two surfaces meet at the rim alone
(`meet_at_the_rim_alone`, `crates/topo/src/boolean/mod.rs`), which is what the refusal says is
not certified. Not read: why the fallback (`crates/topo/src/boolean/ops.rs`) takes a rod's pair
and not a cone's.

**Closes when** the row above holds the other four operations as well.
