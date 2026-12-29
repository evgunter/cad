---
id: a-cone-pairs-node-at-a-held-apex-cuts-its-far-nappe-by-the-ball-alone
kind: issue
title: A cone pair's node at an apex its region holds cuts its sheet by the cover's ball alone, so an arc on the far nappe no face reaches can still meet the ball's sphere
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Filed by the cone-pairs-own-region unit (`sectcone/cone-pairs-own-region`), which narrowed its window there.

## What

The cone pairs are read over the region their own faces can share (C3): the ruling sweep and its march are cut by the cover's window along the ruled cone's axis from its apex, with the cover's ball (`pair_section/cones.rs` `Over::window`, `ruling::Window`, `Sweeper::bounds`; `ssi::march::BallExit`). At a node at the apex the region holds (`ConeStance::Node`), the window is dropped and the sheet is cut by the ball alone (`ConeRuledPose::decide_read`, the `ruled.window = None` beside the stance). The node's arcs leave the apex on both nappes, and where the region holds the apex the window's end on its side stands within the band of it: cut there, every pass of the divided sheet through the node lies on the domain's boundary, and `Sweeper::passes` escalated (`RulingRead::BranchStraddle`, margin about `−4e-8` at the default ε) on `sweep` `a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_cones_apex_builds_in_every_order`, `…_moved_cones_apex_…` and `a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order` (probe 52432184039, before the exception).

So at such a node an arc on the far nappe, which no face of a cone face holding one nappe reaches, is still read out to the cover's ball, and a sheet there that meets the ball's sphere in band escalates as the cylinder resting on a cone's apex did before the window (`the-cone-pairs-decide-their-apex-where-no-face-holds-it.md`, the 2026-12-28 measurement). No row is known to meet it: P2 rather than the *Not yet* default of P1.

## Done when

At a node at a held apex the sweep is cut on the far nappe by the window too, without putting the node's passes on the domain's boundary (for instance, the window's end on the apex's side read only past the node's own cube, or a nappe read as its own window), and a row holds it: a node at the apex of a cone face holding one nappe whose far-nappe arc meets the cover's ball's sphere, which builds or keeps its named refusal.

