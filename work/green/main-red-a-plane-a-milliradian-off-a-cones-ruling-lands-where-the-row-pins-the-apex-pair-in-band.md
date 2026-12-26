---
id: main-red-a-plane-a-milliradian-off-a-cones-ruling-lands-where-the-row-pins-the-apex-pair-in-band
kind: issue
title: Main red: the plane a milliradian off a cone's ruling through its apex lands at the default ε, where a_plane_through_a_cones_apex pins SectionGermsEscalated
status: closed
opened: 2026-12-19
closed: 2026-12-24
priority: P2
cost: E
---


Found by `sectcone/plane-cone-on-the-value` (PR 9603), on a hosted probe
of main `02e8b146d2` (branch `plane-cone-on-the-value-probe24`, run
50459726333, `sweep`, slow set, the default ε). The branch reads the same.

## What

`crates/sweep/tests/a_plane_through_a_cones_apex.rs`
`a_plane_through_a_{30,45,60}_degree_cones_apex_cuts_its_closed_forms`
(slow set) fail at the default ε: `α = 30°, θ = 0, tilt 0.001, normal
1·n: landed, where SectionGermsEscalated was measured`, and likewise at
45° and 60°. `near_tangent` pins the `t = 10⁻³` family at 1e-9 to the
split's `SectionGermsEscalated`, after GERM's
`a-plane-a-milliradian-off-a-cones-ruling-through-its-apex-reads-its-section-off-the-apex`.
Main now lands the split there. The row stops at the first landing, so
whether the landed sides meet their closed forms is not read. At 1e-6,
the 30° and 45° rows fail on main as well (`ConsecutiveOnSectors` where
`CrossingEscalated` is pinned, probe run 50459095203).

The rows are in the slow set and in a file no recent PR edited, so no
gate ran them.

## Done when

The pin follows what main does, judged: where the split lands, the
sides meet their closed forms and tier 3′ (the row reads them once the
pin says `None`), and GERM's row is updated or closed to match.

**2026-12-24 (ONEROUND, `oneround/least-eps-rows`): done.** `near_tangent`
pins what each ε reads. At 1e-9 every pose lands, and its sides meet their
closed forms and tier 3′. At 1e-6 the seam's poses at 30° and 45° refuse
`ConsecutiveOnSectors`. The least ε's refusals stay with
`work/germ/a-plane-a-milliradian-off-a-cones-ruling-through-its-apex-reads-its-section-off-the-apex.md`.
