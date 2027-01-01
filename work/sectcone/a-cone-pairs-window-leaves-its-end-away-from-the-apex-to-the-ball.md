---
id: a-cone-pairs-window-leaves-its-end-away-from-the-apex-to-the-ball
kind: issue
title: A cone pair's window along its axis leaves its end away from the apex to the cover's ball, so a pair is read out past its faces' far rim
status: open
opened: 2027-01-01
priority: P3
cost: M
---


Filed by the cone-pairs-own-region unit (`sectcone/cone-pairs-own-region`, PR 12227) in its review fix pass; its review (round one, S8) named the narrowing unscheduled.

## What

The cone pairs are read over the region their own faces can share (C3): the ruling sweep, its march and its debug coverage are cut by the cover's window along the ruled cone's axis from its apex, with the cover's ball (`pair_section/cones.rs` `Over::window`, `ruling::Window`). Only the ends that bound the window toward the apex are applied: an end the apex stands past (a frustum's faces) and an end within `cone_window_apex_reach` of the apex. The end away from the apex, where the pair's faces end, is left to the ball, as over a ball. So past the faces' far rim the pair is read out to the cover's ball: arcs no face holds are swept, marched and classified away downstream, and a sheet there that meets the ball's sphere in band escalates where a cut at the rim would not have read it.

Cutting there was the unit's first build and lost a build main has: the window's far end stands where the faces end, within the band, so every arc crossing that rim ended within the band of it, and a crossing tangency `10⁻³` inside a cone face's base rim left its arc no room past the node's cube: `sweep` `a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band` refused `Carry(March(SeedInNode { node: 0, depth: 1.04e-3 }))` (probe 52439342545; mutant `window-both-ends` in PR 12227's body). No row is known to need the far cut: P3.

## Done when

The far end cuts the sweep too, without losing the base-rim row's build (for instance, the end moved past the faces' rim by the node cube's reach, or read only where no crossing tangency stands within that reach of it), and a row holds it: a cone pair whose sheet meets the cover's ball's sphere past the faces' far rim in band, which builds or keeps a named refusal, with the base-rim row still green.
