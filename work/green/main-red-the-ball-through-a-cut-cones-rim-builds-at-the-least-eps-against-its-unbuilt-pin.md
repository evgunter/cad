---
id: main-red-the-ball-through-a-cut-cones-rim-builds-at-the-least-eps-against-its-unbuilt-pin
kind: issue
title: main red: the ball through a cut cone's rim corner builds at Interval at the least eps, where its row pins it unbuilt
status: open
opened: 2026-12-29
---

`sweep::all self_intersection_proves_injectivity::a_ball_through_a_cut_cones_wall_at_its_rim_corner_never_reads_embedded`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs:12206`) is red at
the least ε, 1.37e-12, on clean main `17b15543f9c` (hosted, slow set, run
52405102262):

    ((2.0, 0.5, 0.1), (0.05, 0.03, 0.0), true), AsBuilt at Interval is pinned unbuilt and builds: pin what it reads

It is the same cut cone, at `Interval`, as in
`a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`,
whose pins are behind in the same way at the same ε
(`work/embedcone/the-line-corner-rows-pins-are-behind-at-the-least-eps-where-ten-cone-cut-legs-read-embedded.md`).
What the leg reads now has not been looked at.
