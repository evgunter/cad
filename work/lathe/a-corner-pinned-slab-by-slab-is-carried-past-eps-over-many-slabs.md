---
id: a-corner-pinned-slab-by-slab-is-carried-past-eps-over-many-slabs
kind: issue
title: A corner that each slab pins within ε is written as its first section's point throughout, so a long run can carry it past ε from a later section's own
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Read off the code, not run. The stacking door decides a corner pinned on its
placements in two adjacent sections (`corner_pinned`,
`crates/sweep/src/loft/stacking.rs`), slab by slab. The skin writes a run of
pinned slabs on its first section's point (`pin_strips`,
`crates/sweep/src/skin.rs`). So a corner that steps on by 0.9ε a slab is
pinned in each, and the last of `n` sections ends on a point up to `0.9·n·ε`
from its own. Closeness is not transitive (DESIGN `[verdicts.closeness]`).

The far cap's rims are certified against its wall, so this should refuse there
and not pass wrong. What is lost is the loft, and the refusal names a rim.

`held_beside`, in the same file, decides the control points beside a pinned
corner against the run's first section, which is one way out
(`a_tangent_let_go_of_by_steps_within_the_band_is_not_carried_along`).
A corner in band there escalates, where a control point is only let go.
