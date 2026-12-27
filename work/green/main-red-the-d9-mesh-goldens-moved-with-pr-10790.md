---
id: main-red-the-d9-mesh-goldens-moved-with-pr-10790
kind: issue
title: Main red (slow set): 21 of d9_mesh_goldens' 46 digests are off their pins since PR 10790
status: closed
closed: 2026-12-25
pr: 11173
opened: 2026-12-25
priority: P1
cost: E
---


## What

`crates/mesh/tests/d9_mesh_goldens.rs` (slow set) is red on main in both rows,
`every_corpus_body_meshes_to_its_committed_digest` and
`the_corpus_digests_the_same_bytes_at_one_and_four_threads`, at the default ε:
21 of the 46 digests, on eleven bodies.

**The cause is PR 10790** (`be97e3ab4e8`, "every frame is a rotation by its
construction"). Bisected over main's merges of 2026-12-24 that touch the kernel:
none of the 46 is off at `22241d2718a`, the last such merge before it, and the
same 21 are off at the merge and after it.

The PR re-pins five digests that moved in the fast set (`route_rows.rs`,
`the_one_face_ball.rs`) and says why: of eleven bodies dumped from both trees no
vertex moves, to the bit, and on five of them 4 to 11 triangles take the other
diagonal of the same faces. It does not name this file, which the fast set does
not run. Whether these eleven moved in the same way alone has not been looked at.

## The digests on main

As the row prints them:

    l_prism at delta=0.05: 8da6dbde092437f4, committed 56fe6d857e52407c
    l_prism at delta=0.15: 8da6dbde092437f4, committed 56fe6d857e52407c
    holed_prism at delta=0.05: 2704779bce329597, committed 7f0838266bd75197
    holed_prism at delta=0.15: 2704779bce329597, committed 7f0838266bd75197
    rounded_prism at delta=0.05: 75f26dcd0fdf7228, committed a2392176ce3bd2a9
    rounded_prism at delta=0.15: 75f26dcd0fdf7228, committed a2392176ce3bd2a9
    washer at delta=0.05: e61a1e9bea84cac5, committed 4c2c5629bad02b45
    wide_tilted_above at delta=0.03926997841830231: 904274fcc1f8ef09, committed 92024bf579cf0cd2
    wide_tilted_above at delta=1: 9e84cd3544c4b95a, committed f7bf3ffc3d099d94
    loft_prism at delta=0.006: 734b41136deb4d66, committed d3cedece149de356
    loft_prism at delta=0.02: 2083bf81d42920e9, committed 6d45152aef26f951
    pinned_wedge at delta=0.01: 3b8aff1d7e162c9a, committed fba5609fdc2b9c4a
    pinned_wedge at delta=0.03: 996860854381e98e, committed 8c4e63f51bb8b49a
    corner_pinned_through_three at delta=0.01: e0c13c3a13e42749, committed aaf685ab7476fc55
    corner_pinned_through_three at delta=0.03: 45d086888b9cc155, committed ac62579558e13fb5
    swept_elbow at delta=0.003: 98c1fbab7a268043, committed 26f1f31dd6451400
    swept_elbow at delta=0.01: 3acbebecc79a65a5, committed 0c4a153db0c6ff05
    filleted_hole_three_arcs at delta=0.001: f154fb0f8aa8d160, committed 6634e156aefe5160
    filleted_hole_three_arcs at delta=0.0003: 696acbd6761c3e85, committed f5f708c8e0f1be85
    filleted_hole_five_arcs at delta=0.003: 7b8af3422551c3bd, committed f78fe8df8bc6ae3d
    filleted_hole_five_arcs at delta=0.001: bf341a29fc1686f8, committed dbe638041cabb6d8

## Done when

The meshes of the eleven bodies are compared between `be97e3ab4e8` and its first
parent, as the file's docs ask ("A moved digest is not a re-cut"). If vertices
stand still and only diagonals move, the pins are re-cut with a line on PR 10790
beside the others. A vertex that moved is looked at first.

`wide_barred_wall`, which `main-red-the-wide-barred-walls-d9-digests-moved-at-dfa7766`
names, reads its pins at both ends of the bisection, so that row looks settled.

## Closed (GREEN, lane C, 2026-12-25, PR 11173)

The meshes were compared on both sides of PR 10790 (`a7896e1c6a2` against `be97e3ab4e8`), as the
file's docs ask. Of the 21 pairs, every position stands still, to the bit, but the swept elbow's
(666 and 259 points within one rounding, 1.1e-16 m); the triangles are re-chosen (2 to 34) or the
same triangles re-ordered. Faces, counts and boundaries are the same. Re-cut with that line
beside each (this PR).

Four more pairs moved later, both halves of the tilted cylinder, and `wide_tilted_above` a second
time: hosted probes put the move between `eb050a33d21` and `07d5cbcc678`, and the meshes on the
two sides of **PR 10682** (`dd770831337` against `a6d8a9c36aa`, a split pairs its crossings face by
face) show it. The tilted halves keep every position and triangle, renumbered, with their faces
keyed otherwise; the wide half moves two rim points within an ulp at radius 100 (7.1e-15 m) and
re-chooses 10 and 2 triangles. Re-cut with that line too. The row passes on the branch, local.
