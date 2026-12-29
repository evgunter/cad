---
id: main-red-a-spheroid-lanterns-edge-does-not-certify
kind: issue
title: Main red (the slow set): tier 3 refuses the lantern of spheroids, whose edge's stored curve does not certify
status: open
opened: 2026-12-29
priority: P2
cost: E
---

A slow row of `sweep`, red on plain main `4c336bbfb19` and `365fdae3026` at each of ε 1e-9, 1e-6 and
1.37e-12, alone (`cargo nextest run -p sweep --test all --ignore-default-filter -E
'test(tier_3_answers_a_spheroids_body)'`):
`a_spheroid_face_is_read_at_rest_as_its_spheres::tier_3_answers_a_spheroids_body_as_its_spheres`
(`crates/sweep/tests/a_spheroid_face_is_read_at_rest_as_its_spheres.rs:115`):

    assertion `left == right` failed: lantern
      left: ["an edge's stored curve does not certify against its faces: the kernel cannot yet check an edge of this kind"]
     right: []

So the lantern whose sphere is restated as a spheroid is refused at rest, where the lantern itself is
not. The ball, the bands and the dome before it in the row's list agree. The three bodies after it
are not reached.

**Between `0a429e6f53a` and `4c336bbfb19`.** The row passed on a branch with the first merged in and
fails on plain main at the second. Not bisected. The merges between them that touch how an edge is
certified or read at rest are PR 10868 (an edge whose faces run on is open), PR 11692 and PR 12016
(the circle of two coaxial cones). It is in the slow set, so a merge's fast set does not show it.

**Done when** the lantern of spheroids is at rest again, with what turned it named.
