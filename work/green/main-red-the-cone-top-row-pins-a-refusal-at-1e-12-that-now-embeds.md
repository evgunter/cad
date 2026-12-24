---
id: main-red-the-cone-top-row-pins-a-refusal-at-1e-12-that-now-embeds
kind: issue
title: main red (slow set, ε 1e-12): the cone top against a box edge embeds in every pose, where its row pins a refusal
status: open
opened: 2026-12-24
---

## Finding

Found while running the slow rows for PR 10210 (2026-12-24).
`self_intersection_proves_injectivity::a_cone_top_against_a_box_edge_across_its_apex_is_embedded_in_every_pose`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs`) is red at
ε 1e-12 on main at `4c7a1ec00f`. Below ε 1e-9 the row asks that each of its
30 poses refuse `Uncertified { Departure }` at a shared edge between a cone
and a plane. All 30 now read `Embedded`, which is what the bodies are.

It is green at ε 1e-9 there, and it passed at 1e-12 on main at `ad6bf5f51a`,
so a merge between the two moved it. Not bisected.

## What a fix needs

The branch of the row for ε below 1e-9 goes, and the row asks `Embedded` at
every ε.
`work/embedcone/the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex.md`
cites those refusals, so its text moves too. The row is in the slow set.
