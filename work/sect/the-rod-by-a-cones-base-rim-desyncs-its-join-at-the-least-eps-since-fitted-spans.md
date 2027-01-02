---
id: the-rod-by-a-cones-base-rim-desyncs-its-join-at-the-least-eps-since-fitted-spans
kind: issue
title: The rod by a cone's base rim desyncs its join at the least ε, since PR 11224 rewrote its row
status: open
opened: 2026-12-30
priority: P2
cost: M
---


`crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`,
`a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band`, is red at the
least ε from **SECT PR 11224** (merge `2db5e2c2fe7`), which renamed the row and
rewrote what it asks. The merge before it passes the row's old form at that ε.
On the 12-29 nightly (main `ea04d42367`) and on main `6355d31ecc2` (2026-12-29),
in a release build, it reads:

```
the rod inside the base rim, K first, ∪: a defect: JoinDesync { what: "a marched arc's end names another ray than its tube's last box's sector" }
```

The row's doc expects a refusal at the least ε, at the ruling sweep's tangency.
The join stops on a defect instead, and a defect is not a refusal. LATHE PR 10976
turned `a_rod_near_the_generator_builds_in_every_order` in the same file to the same
defect (`work/lathe/the-rod-near-a-cones-generator-desyncs-its-join-at-the-least-eps-since-the-leaned-wall.md`),
so the two may share a cause. That is not read.

GREEN (lane C, round 16) pinned the row at the least ε on the defect.

## Done when

The rod refuses, or builds, by band at the least ε as the row's doc says, with no
defect in the join, and the pin comes off.
