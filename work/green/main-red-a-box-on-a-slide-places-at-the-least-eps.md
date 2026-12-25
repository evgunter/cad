---
id: main-red-a-box-on-a-slide-places-at-the-least-eps
kind: issue
title: Main red at the least ε: editor-core a_box_on_a_slide_places_only_where_its_shortest_member_does places over a box that it says does not place
status: open
opened: 2026-12-25
priority: P2
cost: E
---


`editor-core::all`
`a_placements_pole_is_read_at_its_shortest_arm_interval::a_box_on_a_slide_places_only_where_its_shortest_member_does`
fails at ε 1.37e-12 on `assertion failed: !places(tilt, 0.0) && !places(tilt, 1e-5)`
(`crates/editor-core/tests/a_placements_pole_is_read_at_its_shortest_arm_interval.rs:128`).

Seen on `main` alone, 2026-12-25: `probe.yml` run 51761417131, two tests at
the least ε, this one red. It is green at the default ε. The test came in with
`fb39fa437ad` (2026-12-25). Found by CENSUSREAD's PR 11045, which touches
nothing that it calls. No cause is known.
