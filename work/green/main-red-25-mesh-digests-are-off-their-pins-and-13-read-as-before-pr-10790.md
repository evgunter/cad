---
id: main-red-25-mesh-digests-are-off-their-pins-and-13-read-as-before-pr-10790
kind: issue
title: Main red (slow set): 25 of d9_mesh_goldens' 46 digests are off their pins, and 13 of them read again what they read before PR 10790
status: closed
opened: 2026-12-27
priority: P1
cost: E
closed: 2026-12-27
---

Found by BOXFINISH's slow run for PR 11851 (2026-12-27), which has the same answers with that PR's one
file of `geom` put back to main's. The nightly of 2026-12-27 (run 52062352842, at 654cfd53fab, job
161021252671) reads the same 25 digests.

## What

At the default ε these rows of the slow set are red:

- `d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest` and
  `…::the_corpus_digests_the_same_bytes_at_one_and_four_threads`: the 25 pairs below;
- `route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes`: the rounded prism (run
  0x63b0d24f0aa0cc65, bytes 0x5622b1f27998884f) and the washer (run 0xb6e4755f621436e5, bytes
  0x9b3abecaae05c58c);
- `trimmed::collapsed_rows::the_class_meshes_to_one_digest_at_every_eps`: see also
  `main-red-the-last-lunes-mesh-digest-moved-before-206ab86912`.

**13 of the 25 read what they read before PR 10790**, whose move PR 11173 pinned
(`main-red-the-d9-mesh-goldens-moved-with-pr-10790`). So something since then took that move back for
those bodies. **Not bisected.** Two merges of 2026-12-26 say in their bodies that they re-choose triangles
and move other pins of `mesh`: PR 11642 (a frame is twelve numbers) and PR 11713 (a stored direction).
Neither names `d9_mesh_goldens.rs`.

## The digests

    l_prism at delta=0.05: 56fe6d857e52407c, committed 8da6dbde092437f4
    l_prism at delta=0.15: 56fe6d857e52407c, committed 8da6dbde092437f4
    holed_prism at delta=0.05: 7f0838266bd75197, committed 2704779bce329597
    holed_prism at delta=0.15: 7f0838266bd75197, committed 2704779bce329597
    rounded_prism at delta=0.05: a2392176ce3bd2a9, committed 75f26dcd0fdf7228
    rounded_prism at delta=0.15: a2392176ce3bd2a9, committed 75f26dcd0fdf7228
    washer at delta=0.05: 4c2c5629bad02b45, committed e61a1e9bea84cac5
    wide_tilted_above at delta=0.03926997841830231: 8017d2bbb8db1689, committed 20a503cbdb7ad812
    wide_tilted_above at delta=1: c4f1462d51a5fb30, committed 5385884ca13ab1fe
    notched_wall at delta=0.1: 974d6718eb5fc806, committed d072141302ecf309
    notched_wall at delta=0.01: 9cc14d91b888a327, committed 5fb793301cc40a68
    holed_wall at delta=0.1: 85ffa576c5f5794a, committed ce37b1223a1751ca
    holed_wall at delta=0.01: d2de29311b875a36, committed 410caee012bdc6b6
    loft_prism at delta=0.006: d3cedece149de356, committed 734b41136deb4d66
    loft_prism at delta=0.02: 6d45152aef26f951, committed 2083bf81d42920e9
    pinned_wedge at delta=0.01: 85150ebcdedfcb80, committed 3b8aff1d7e162c9a
    pinned_wedge at delta=0.03: 8c4e63f51bb8b49a, committed 996860854381e98e
    corner_pinned_through_three at delta=0.01: 74d371da58424f1f, committed e0c13c3a13e42749
    corner_pinned_through_three at delta=0.03: 2f3e1da86cb39265, committed 45d086888b9cc155
    swept_elbow at delta=0.003: ca972f708e56d5a9, committed 98c1fbab7a268043
    swept_elbow at delta=0.01: e8f8263bc3406dd9, committed 3acbebecc79a65a5
    filleted_hole_three_arcs at delta=0.001: 6634e156aefe5160, committed f154fb0f8aa8d160
    filleted_hole_three_arcs at delta=0.0003: f5f708c8e0f1be85, committed 696acbd6761c3e85
    filleted_hole_five_arcs at delta=0.003: f78fe8df8bc6ae3d, committed 7b8af3422551c3bd
    filleted_hole_five_arcs at delta=0.001: dbe638041cabb6d8, committed bf341a29fc1686f8

## Done when

The meshes are compared across the merge that moved them, as the file's docs ask, and re-pinned with a line
beside each if only the choice or the order of triangles moved. A vertex that moved is looked at first.

## Closed (2026-12-27): re-taken to main, three moves

Green on the 12-26 nightly (`8ac85a28f17`) and red on the 12-27 nightly
(`654cfd53fab`), at every ε. Bisected locally on main's first parents
between them (GREEN, lane A, round 12):

1. **ONEROUND's PR 11713** (`57c015e2e1b`, "a stored direction is a unit
   vector, and a rigid motion changes no parameter"): 23 of the 25 digests
   (green on `44d334ab7a0`, #11753, the merge before, but for the next item),
   and the route row's rounded prism and washer bytes (that row passes on
   `44d334ab7a0` and fails on the merge). Dumped on each side: every
   position the same to the bit, every face and boundary the same, and in
   each body 2 to 46 triangles re-chosen (the washer's at δ 0.05 only
   re-ordered). A direction is now divided by its length where it is made,
   so a frame's axes can move by a rounding, and a tie between two diagonals
   of a quad falls the other way. That is the 13 that read their pre-10790
   bytes again: PR 10790's move was the same kind.
2. **ONEROUND's PR 11642** (`67358acea42`, "no door takes twelve numbers as a
   rigid motion"), before it: `corner_pinned_through_three`'s two digests
   (green on `6d6e2c69068`, #11701, the merge before). PR 11713 then moved
   them again.
3. **BOXFINISH's PR 11156** (`bd104e0bf97`, "a join compares no two pairs
   whose order moves nothing"), after it: `notched_wall`'s two (green on
   `0baf723a35c`, #11362, the merge before). Every position the same to the
   bit; its faces and edges are keyed otherwise, and one quad takes its
   other diagonal.

Each is what its PR set out to do, and no vertex of a mesh moved, so
GREEN's round 12 PR re-takes the digests: `d9_mesh_goldens`' 25 with a
comment by each body that names its PR, and `route_rows`' two bytes. The
collapsed lune's digest is
`main-red-the-last-lunes-mesh-digest-moved-before-206ab86912`, not this row.
Not from nearpoint.
