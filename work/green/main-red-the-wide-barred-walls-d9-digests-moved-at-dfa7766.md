---
id: main-red-the-wide-barred-walls-d9-digests-moved-at-dfa7766
kind: issue
title: Main red: d9_mesh_goldens' wide_barred_wall digests read other bytes at dfa7766e55
status: open
opened: 2026-12-19
---


`mesh::all d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest`
and `::the_corpus_digests_the_same_bytes_at_one_and_four_threads`
(`crates/mesh/tests/d9_mesh_goldens.rs`, slow set) are red on main
`dfa7766e55` on one body:

    wide_barred_wall at delta=0.1: 1db3e932f2c5847b, committed e64a491b7fc78d4b
    wide_barred_wall at delta=0.01: e7b09df8c2108a33, committed 152e959438226fad

The `GOLDEN` entry is `crates/mesh/tests/d9_mesh_goldens.rs:384`. PR
9031's head (`313142f4ce`) and its fix pass read the same two digests,
with identical vertex counts, positions and triangles between them, so
that PR does not move this body. Which merge moved it on main is not
traced, and main after `dfa7766e55` (which still pins the old values)
was not run.

Found by ONEROUND (PR 9031's fix pass, whose diff moves `swept_elbow`'s
digests and not this body's).
