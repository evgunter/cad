---
id: main-red-large-turned-balls-split-no-pair-at-the-least-eps
kind: issue
title: Main red at the least ε: large_turned_balls_are_read_at_their_own_radius sees no pair split
status: open
opened: 2026-12-27
priority: P2
cost: E
---


`sweep::all self_intersection_proves_injectivity::large_turned_balls_are_read_at_their_own_radius` fails at the
least ε (1.37e-12), alone, on main fa41d1ce43d (probe run 52181404956), at
`crates/sweep/tests/self_intersection_proves_injectivity.rs:796`: "0 splits".

The row asks that at the least ε one of three large turned balls has a pair of faces split and read by halves.
Its doc says that whether one ball splits rests on rounding. The balls hold; none splits now. **Not traced**
whether the reading grew sharper or the three radii only round the other way.
